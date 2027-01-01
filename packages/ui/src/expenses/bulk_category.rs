//! Several expenses, one category (docs/plans/category-stats.md part 2): one queued write per
//! expense that changes nothing but its category, and what takes each one back.

use std::collections::{HashMap, HashSet};

use dioxus::prelude::*;
use serde_json::{Map, Value};
use shared::{EncryptedPair, Expense, ExpensePayload, ExpenseType, ExpenseWithPayments, ProjectStatus};
use uuid::Uuid;

use crate::categories::{ProjectCategories, ShownCategory};
use crate::common::offline_queue::{discard, enqueue_all, read_queue, OpKind, Queue, QueuedOp, Slot, WriteOp};
use crate::common::write_fresh::expense_check;
use crate::common::REFUSED;
use crate::common::{haptic, use_escape_exit, use_modal_focus, Flash, Haptic, SheetBar, SHEET_TITLE};
use crate::crypto::{decrypt_json, encrypt_padded_json_from};
use crate::decrypted::DecryptedPayment;
use crate::expenses::expense_search::Marked;
use crate::expenses::helpers::delete_expense_action::can_edit_expense;
use crate::expenses::helpers::expense_modal_helpers::with_shares;
use crate::expenses::helpers::project_data::{LiveData, ProjectData, RowExpense};
use crate::expenses::tabs::expenses_tab::ExpenseMutation;
use crate::ids::ExpenseId;
use crate::icons::{CheckIcon, CloseIcon, ICON_HEADER, ICON_INLINE};
use crate::tid;

type Payload = Map<String, Value>;

/// One expense's change, and what puts the category it had back.
#[derive(Clone, Debug)]
pub struct Change {
    pub name: String,
    category: Option<Value>,
    pad: usize,
    served: Expense,
    intent: EncryptedPair,
    undo: EncryptedPair,
}

/// Whether the row can be ticked: an expense of this project under one category, whose last change
/// has landed. `waiting` holds the rows with a change queued or waiting for its user.
pub fn can_tick(row: &RowExpense, data: &ProjectData, status: &ProjectStatus, waiting: &HashSet<i32>) -> bool {
    let id = row.expense.id;
    row.expense.expense_type == ExpenseType::Expense
        && can_edit_expense(status, data.read_only, &row.expense.expense_type)
        && row.counted.len() == 1
        && !data.inconsistent.contains(&id)
        && id.legacy_row().is_some_and(|r| !crate::common::is_pending_expense(r) && !waiting.contains(&r))
}

/// `None` when the expense is already filed under `category`. The payload is the served one with
/// that key alone changed; a legacy one also gets its shares, without which the write is refused.
pub fn change(key: &[u8; 32], served: &Expense, payments: &[&DecryptedPayment], category: &str, pad: usize) -> Result<Option<Change>, String> {
    let mut before: Payload = decrypt_json(key, &served.payload)?;
    if before.get("category").and_then(Value::as_str) == Some(category) {
        return Ok(None);
    }
    if before.get("shares").is_none_or(Value::is_null) {
        let side = |is_debt: bool| -> Option<Vec<(i32, f64)>> {
            payments.iter().filter(|p| p.is_debt == is_debt).map(|p| Some((p.user_id.legacy_row()?, p.amount))).collect()
        };
        let (Some(payers), Some(debtors)) = (side(false), side(true)) else { return Err("a share without its participant".into()) };
        let typed: ExpensePayload = decrypt_json(key, &served.payload)?;
        let author = typed.author_id.or(served.author_id);
        let Value::Object(whole) = serde_json::to_value(with_shares(typed, author, &payers, &debtors)).map_err(|e| e.to_string())? else {
            return Err("not a payload".into());
        };
        before = whole;
    }
    let mut after = before.clone();
    after.insert("category".into(), category.into());
    if !expense_check(&after).is_empty() {
        return Err("the queue would refuse it".into());
    }
    let seal = |p: &Payload| encrypt_padded_json_from(key, p, pad, usize::MAX);
    Ok(Some(Change {
        name: before.get("name").and_then(Value::as_str).unwrap_or_default().to_string(),
        category: before.get("category").cloned(),
        pad,
        served: served.clone(),
        intent: seal(&after)?,
        undo: seal(&before)?,
    }))
}

impl Change {
    fn write(&self, base: &EncryptedPair, base_rev: Option<i64>, intent: &EncryptedPair) -> OpKind {
        OpKind::Write(WriteOp {
            project_id: self.served.project_id,
            slot: Slot::Expense,
            eid: self.served.eid,
            row: Some(self.served.id.into()),
            base_rev,
            base: Some(base.clone()),
            intent: intent.clone(),
        })
    }

    pub fn op(&self) -> OpKind {
        self.write(&self.served.payload, self.served.rev.filter(|r| *r >= 1), &self.intent)
    }

    /// Follows [`Change::op`] on its row, so it is merged onto what that one wrote.
    pub fn undo_op(&self) -> OpKind {
        self.write(&self.intent, None, &self.undo)
    }

    fn row(&self, payload: &EncryptedPair) -> ExpenseWithPayments {
        ExpenseWithPayments { expense: Expense { payload: payload.clone(), author_id: None, ..self.served.clone() }, payments: Vec::new() }
    }

    pub fn changed_row(&self) -> ExpenseWithPayments {
        self.row(&self.intent)
    }

    /// `live`, the row as the list shows it now, with the category it had: what was changed on it
    /// since stays. `None` for a row without its shares, whose payments the patch would drop.
    pub fn restored(&self, key: &[u8; 32], live: &Expense) -> Option<Expense> {
        let mut payload: Payload = decrypt_json(key, &live.payload).ok()?;
        payload.get("shares").filter(|s| !s.is_null())?;
        match &self.category {
            Some(category) => payload.insert("category".into(), category.clone()),
            None => payload.remove("category"),
        };
        Some(Expense { payload: encrypt_padded_json_from(key, &payload, self.pad, usize::MAX).ok()?, ..live.clone() })
    }

    fn is_deleted(&self, stored: &Queue, live: Option<&LiveData>) -> bool {
        let row = Some(self.served.id.into());
        stored.iter().any(|e| e.row() == row && matches!(e.op.as_ref().map(|op| &op.op), Some(OpKind::Remove(_))))
            || live.is_some_and(|l| l.project_id == self.served.project_id && !l.expenses.iter().any(|e| e.id == self.served.id))
    }
}

/// Queues every change or none. The ids, to undo them by.
pub fn queue(pending: Signal<Queue>, changes: &[Change]) -> Option<Vec<Uuid>> {
    let ops: Vec<QueuedOp> = changes.iter().map(|c| QueuedOp::new(Uuid::new_v4(), &c.name, c.op())).collect();
    let ids = ops.iter().map(|op| op.id).collect();
    enqueue_all(pending, ops).then_some(ids)
}

/// Takes `changes` back: one the server refused or that waits for its user is dropped, one whose
/// expense was deleted since is left alone, and any other gets a second write behind it, whether it
/// was sent or not. Whether any was dropped, which only the server can show; `None` when the queue
/// could not hold them.
pub fn undo(pending: Signal<Queue>, changes: &[Change], ids: &[Uuid], live: Option<&LiveData>) -> Option<bool> {
    let stored = read_queue();
    let refused = REFUSED.peek().clone();
    let mut ops = Vec::new();
    let mut stuck = Vec::new();
    for (change, id) in changes.iter().zip(ids) {
        match stored.iter().find(|e| e.id == Some(*id)).filter(|e| e.parked() || refused.contains_key(id)) {
            Some(entry) => stuck.push(entry),
            None if change.is_deleted(&stored, live) => {}
            None => ops.push(QueuedOp::new(Uuid::new_v4(), &change.name, change.undo_op())),
        }
    }
    if !ops.is_empty() && !enqueue_all(pending, ops) {
        return None;
    }
    let dropped = !stuck.is_empty();
    for entry in stuck {
        discard(pending, entry);
    }
    Some(dropped)
}

/// The change of every ticked expense that is not filed under `category` yet, and how many a write
/// would be refused for: an old expense with no payer left to read.
pub fn changes_for(key: &[u8; 32], live: &LiveData, data: &ProjectData, ticked: &HashSet<ExpenseId>, category: &str, pad: usize) -> (Vec<Change>, usize) {
    let mut payments: HashMap<ExpenseId, Vec<&DecryptedPayment>> = HashMap::new();
    for p in data.payments.iter().filter(|p| ticked.contains(&p.expense_id)) {
        payments.entry(p.expense_id).or_default().push(p);
    }
    let mut changes = Vec::new();
    let mut refused = 0;
    for (id, e) in live.expenses.iter().map(|e| (data.directory.expense(e.id), e)).filter(|(id, _)| ticked.contains(id)) {
        match change(key, e, payments.get(&id).map_or(&[], |p| p), category, pad) {
            Ok(Some(change)) => changes.push(change),
            Ok(None) => {}
            Err(_) => refused += 1,
        }
    }
    (changes, refused)
}

/// The app's own handles, which outlive the page.
#[derive(Clone, Copy)]
pub struct Handles {
    pub pending: Signal<Queue>,
    pub flash: Signal<Option<Flash>>,
    pub live: Signal<Option<LiveData>>,
    pub on_changed: Callback<ExpenseMutation>,
    pub resource_version: Signal<u64>,
}

/// Queues `changes`, shows them at once, and offers to take them back. False when the queue could
/// not hold them: nothing changed then.
pub fn apply(handles: Handles, key: [u8; 32], changes: Vec<Change>, count: usize, category: &ShownCategory) -> bool {
    let Handles { pending, mut flash, live, on_changed, resource_version } = handles;
    let message = tid!("bulk-category-done", count: count as i64, category: category.label());
    if changes.is_empty() {
        flash.set(Some(Flash::ok(message)));
        return true;
    }
    let Some(ids) = queue(pending, &changes) else { return false };
    for change in &changes {
        on_changed.call(ExpenseMutation::Edited(change.changed_row()));
    }
    flash.set(Some(Flash::undoable(message, move || {
        let Some(dropped) = undo(pending, &changes, &ids, live.peek().as_ref()) else { return };
        let restored: Vec<Expense> = live.peek().as_ref().map_or_else(Vec::new, |l| {
            let of: HashMap<_, _> = changes.iter().filter(|c| c.served.project_id == l.project_id).map(|c| (c.served.id, c)).collect();
            l.expenses.iter().filter_map(|e| of.get(&e.id)?.restored(&key, e)).collect()
        });
        for expense in restored {
            on_changed.call(ExpenseMutation::Edited(ExpenseWithPayments { expense, payments: Vec::new() }));
        }
        if dropped {
            let mut version = resource_version;
            version += 1;
        }
    })));
    true
}

/// A row while expenses are being ticked: no swipe, no long press, and a tap ticks it.
#[component]
pub fn TickRow(
    expense_id: i32,
    name: String,
    subtitle: String,
    amount: String,
    highlight: Vec<String>,
    ticked: bool,
    can_tick: bool,
    on_toggle: EventHandler<()>,
) -> Element {
    rsx! {
        li { id: "expense-row-{expense_id}",
            button {
                r#type: "button",
                role: "checkbox",
                aria_checked: ticked,
                disabled: !can_tick,
                class: if can_tick { "w-full flex items-center gap-3 p-3 bg-base-100 text-left row-press" } else { "w-full flex items-center gap-3 p-3 bg-base-100 text-left opacity-45" },
                onclick: move |_| {
                    haptic(Haptic::Light);
                    on_toggle.call(());
                },
                span { class: "size-10 shrink-0 flex items-center justify-center", aria_hidden: "true",
                    span { class: if ticked { "size-6 rounded-full flex items-center justify-center bg-primary text-primary-content" } else { "size-6 rounded-full border-2 border-base-content/40" },
                        if ticked {
                            CheckIcon { size: 16 }
                        }
                    }
                }
                span { class: "flex-1 min-w-0 flex flex-col",
                    span { class: "font-medium line-clamp-2 wrap-anywhere", Marked { text: name, words: highlight } }
                    span { class: "text-xs text-base-content/70 truncate", dir: "auto", "{subtitle}" }
                }
                span { class: "shrink-0 text-sm font-semibold tabular-nums", "{amount}" }
            }
        }
    }
}

/// The header and the action of a selection, over the page's own header and the dock. Back closes
/// it by the button marked `data-back-exit` (`navigation_sync`).
#[component]
pub fn SelectionBars(count: usize, all_ticked: bool, on_all: EventHandler<()>, on_pick: EventHandler<()>, on_close: EventHandler<()>) -> Element {
    use_escape_exit();
    rsx! {
        div { id: "bulk-header", class: "bulk-header fixed top-0 inset-x-0 z-50 bg-base-100 border-b border-base-300",
            div { class: "max-w-md mx-auto w-full flex items-center gap-2 px-4 min-h-14",
                button {
                    id: "bulk-close",
                    r#type: "button",
                    "data-back-exit": "true",
                    class: "btn btn-ghost btn-circle size-11 min-h-11 shrink-0",
                    aria_label: tid!("close"),
                    onmounted: move |e| async move {
                        let _ = e.data().set_focus(true).await;
                    },
                    onclick: move |_| on_close.call(()),
                    CloseIcon { size: ICON_HEADER }
                }
                span { role: "status", class: "flex-1 min-w-0 text-center font-semibold", {tid!("bulk-selected", count: count as i64)} }
                button {
                    id: "bulk-all",
                    r#type: "button",
                    class: "min-h-11 min-w-11 px-1 text-sm font-semibold text-primary",
                    aria_label: if !all_ticked { tid!("participants-select-all") },
                    onclick: move |_| {
                        haptic(Haptic::Light);
                        on_all.call(());
                    },
                    if all_ticked { {tid!("bulk-none")} } else { {tid!("bulk-all")} }
                }
            }
        }
        div { class: "bulk-action fixed inset-x-0 z-50 px-4 flex justify-center",
            button {
                id: "bulk-category",
                r#type: "button",
                class: "btn btn-primary btn-lg w-full max-w-md shadow-soft",
                disabled: count == 0,
                aria_haspopup: "dialog",
                onclick: move |_| {
                    haptic(Haptic::Light);
                    on_pick.call(());
                },
                {tid!("category-parts-add")}
            }
        }
    }
}

/// One tap files every ticked expense under the category.
#[component]
pub fn CategoryPickSheet(count: usize, categories: ProjectCategories, on_pick: EventHandler<ShownCategory>, on_close: EventHandler<()>) -> Element {
    use_modal_focus("bulk-category-sheet");
    let rows = by_parent(&categories);
    rsx! {
        div {
            id: "bulk-category-sheet",
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "bulk-category-title",
            tabindex: "-1",
            div { class: "modal-box max-w-md p-0 flex flex-col",
                SheetBar { close_id: "bulk-category-close", on_close,
                    h2 { id: "bulk-category-title", class: SHEET_TITLE, {tid!("bulk-category-title", count: count as i64)} }
                }
                div { class: "flex-1 overflow-y-auto px-5 pt-1 pb-6",
                    ul { class: "bg-base-200 rounded-box overflow-hidden divide-y divide-base-300",
                        {rows.into_iter().map(|(category, child)| {
                            let picked = category.clone();
                            rsx! {
                                li { key: "{category.id}",
                                    button {
                                        r#type: "button",
                                        "data-category": "{category.id}",
                                        class: "w-full flex items-center gap-3 py-2 pe-3 min-h-12 text-left row-press",
                                        style: if child { "padding-inline-start: 2.25rem;" } else { "padding-inline-start: 0.75rem;" },
                                        onclick: move |_| on_pick.call(picked.clone()),
                                        span { class: "text-xl w-7 text-center shrink-0", aria_hidden: "true", "{category.emoji}" }
                                        span { class: "flex-1 min-w-0 truncate", dir: "auto", {category.label()} }
                                    }
                                }
                            }
                        })}
                    }
                }
            }
            div { class: "modal-backdrop", onclick: move |_| on_close.call(()) }
        }
    }
}

/// Every category that can be picked, each custom one behind its parent and marked as its child.
fn by_parent(categories: &ProjectCategories) -> Vec<(ShownCategory, bool)> {
    let customs = categories.custom_shown();
    let builtins = categories.builtin_shown();
    let mut out: Vec<(ShownCategory, bool)> = Vec::new();
    for parent in &builtins {
        out.push((parent.clone(), false));
        out.extend(customs.iter().filter(|c| c.parent == parent.id).map(|c| (c.clone(), true)));
    }
    out.extend(customs.iter().filter(|c| !builtins.iter().any(|b| b.id == c.parent)).map(|c| (c.clone(), false)));
    out
}

#[component]
pub fn SelectButton(on_select: EventHandler<()>) -> Element {
    rsx! {
        button {
            id: "bulk-select",
            r#type: "button",
            class: "min-h-11 px-1 inline-flex items-center gap-1 text-[0.8125rem] font-semibold text-primary shrink-0",
            onclick: move |_| {
                haptic(Haptic::Light);
                on_select.call(());
            },
            CheckIcon { size: ICON_INLINE }
            {tid!("bulk-select")}
        }
    }
}

#[cfg(test)]
#[path = "bulk_category_tests.rs"]
mod tests;
