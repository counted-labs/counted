use dioxus::prelude::*;
use shared::merge::{Conflict, Side};

use super::offline_queue::{Entry, Queue, Slot};
use super::queue_choice::{all_picked, entered, Failure, part_kind, side_card, Asked, Basis, Card, Field, Kind, PartKind, Picks, Removal, View};
use super::use_choice::{close_choice, use_choice, Choice, Shown, CHOICE_OPEN};
use super::write_fresh::Later;
use super::{amount, format_date_str, haptic, Haptic, SheetBar, SheetFooter, SHEET_TITLE};
use crate::expenses::tabs::expenses_tab::{expense_type_label, payor_connector};
use crate::icons::{CopyIcon, RefreshIcon};
use crate::tid;

/// The sheet of the parked entry `CHOICE_OPEN` names, mounted on its live version: a new version
/// (parked again) mounts a new sheet, and one no longer parked closes it.
#[component]
pub fn ChoiceSheetHost() -> Element {
    let pending = use_context::<Signal<Queue>>();
    let open = CHOICE_OPEN();
    let entry = open.and_then(|id| pending.read().iter().find(|e| e.id == Some(id) && e.parked()).cloned());
    use_effect(move || {
        let open = CHOICE_OPEN();
        if open.is_some() && !pending.read().iter().any(|e| e.id == open && e.parked()) {
            close_choice();
        }
    });
    rsx! {
        if let Some(entry) = entry {
            ChoiceSheet { key: "{entry.key}", entry }
        }
    }
}

fn kind_title(kind: Option<Kind>) -> String {
    match kind {
        Some(Kind::Delete) => tid!("choice-kind-delete"),
        Some(Kind::Add) => tid!("choice-kind-add"),
        Some(Kind::Project) => tid!("choice-kind-project"),
        _ => tid!("choice-kind-edit"),
    }
}

fn unreadable(kind: Option<Kind>) -> String {
    match kind {
        Some(Kind::Project) => tid!("choice-unreadable-project"),
        _ => tid!("choice-unreadable-expense"),
    }
}

fn heading(view: &Option<View>, kind: Option<Kind>) -> (String, Option<String>) {
    match view {
        Some(View::Conflict(asked)) if asked.on_device => (tid!("choice-conflict-title"), Some(tid!("choice-on-device-body"))),
        Some(View::Conflict(_)) => (tid!("choice-conflict-title"), Some(tid!("choice-conflict-body"))),
        Some(View::Remove(removal)) if removal.changed => (tid!("choice-remove-title"), Some(tid!("choice-remove-body"))),
        Some(View::Remove(_)) => (tid!("choice-remove-confirm-title"), Some(tid!("choice-remove-confirm-body"))),
        Some(View::Unreachable(Later::Unreachable)) => (kind_title(kind), Some(unreadable(kind))),
        Some(View::GoneExpense(_)) => (tid!("choice-gone-title"), Some(tid!("choice-gone-body"))),
        Some(View::RemovedGone) => (tid!("choice-gone-title"), None),
        Some(View::NotAdded(_)) => (tid!("choice-gone-new-title"), Some(tid!("choice-gone-new-body"))),
        Some(View::GoneProject(_)) => (tid!("choice-gone-project-title"), Some(tid!("choice-gone-project-body"))),
        Some(View::Move(_)) => (tid!("choice-remove-title"), Some(tid!("choice-move-body"))),
        Some(View::Moved(moved)) => (tid!("choice-remove-title"), Some(tid!("choice-moved-body", project: moved.project.clone()))),
        _ => (kind_title(kind), None),
    }
}

#[component]
fn ChoiceSheet(entry: Entry) -> Element {
    super::use_modal_focus("choice-sheet");
    let choice = use_choice(entry);
    let view = choice.view.read().clone();
    let close = use_callback(move |_: ()| choice.close());
    let (title, body) = heading(&view, choice.kind());

    rsx! {
        div {
            id: "choice-sheet",
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "choice-title",
            aria_describedby: if body.is_some() { "choice-body" },
            tabindex: "-1",
            div { class: "modal-box max-w-md p-0 flex flex-col",
                SheetBar { close_id: "choice-close", task: true, on_close: close,
                    h2 { id: "choice-title", class: SHEET_TITLE, "{title}" }
                }
                FailureLine { failure: *choice.failure.read() }
                match view {
                    None | Some(View::Redirect(_)) => rsx! {
                        div { class: "flex-1 flex flex-col gap-3 px-5 pt-1 pb-6",
                            NameLine { name: choice.label() }
                            p { id: "choice-loading", role: "status", class: "flex items-center justify-center gap-2 text-sm text-base-content/70",
                                span { class: "loading loading-spinner loading-sm", aria_hidden: "true" }
                                {tid!("loading")}
                            }
                        }
                    },
                    Some(View::Conflict(asked)) => rsx! {
                        ConflictBody { choice, asked: *asked, body: body.clone().unwrap_or_default() }
                    },
                    Some(View::GoneExpense(mine) | View::NotAdded(mine)) => rsx! {
                        EnteredBody { choice, fields: entered(Slot::Expense, &mine), body: body.clone().unwrap_or_default() }
                    },
                    Some(View::GoneProject(mine)) => rsx! {
                        ProjectBody { choice, fields: entered(Slot::Project, &mine), body: body.clone().unwrap_or_default() }
                    },
                    Some(View::Remove(removal)) => rsx! {
                        RemoveBody { choice, removal: *removal, body: body.clone().unwrap_or_default() }
                    },
                    Some(View::Move(removal)) => rsx! {
                        MoveBody { choice, removal: *removal, body: body.clone().unwrap_or_default() }
                    },
                    Some(View::Moved(moved)) => rsx! {
                        MoveBody { choice, removal: moved.removal, body: body.clone().unwrap_or_default() }
                    },
                    Some(View::DiscardOnly | View::RemovedGone) => rsx! {
                        DiscardOnlyBody { choice }
                    },
                    Some(View::Unreachable(_)) => rsx! {
                        div { class: "flex-1 flex flex-col gap-3 px-5 pt-1 pb-4",
                            NameLine { name: choice.label() }
                            if let Some(body) = body.clone() {
                    p { id: "choice-body", class: "text-sm text-base-content/70", "{body}" }
                }
                        }
                        SheetFooter { on_cancel: close,
                            DiscardMine { choice }
                        }
                    },
                }
            }
            div { class: "modal-backdrop", onclick: move |_| close.call(()) }
        }
    }
}

#[component]
fn FailureLine(failure: Option<Failure>) -> Element {
    rsx! {
        if let Some(failure) = failure {
            div { id: "choice-failure", role: "alert", class: "alert alert-error text-sm mx-5 mb-2",
                match failure {
                    Failure::NotSaved => tid!("queue-not-saved"),
                    Failure::NotDiscarded => tid!("unsent-discard-failed"),
                }
            }
        }
    }
}

#[component]
fn NameLine(name: String) -> Element {
    rsx! {
        if !name.is_empty() {
            p { id: "choice-name", class: "text-center font-semibold break-words", "{name}" }
        }
    }
}

#[component]
fn DiscardMine(choice: Choice) -> Element {
    rsx! {
        button {
            id: "choice-discard-mine",
            r#type: "button",
            class: "btn btn-ghost btn-sm self-center min-h-11 h-11 text-error font-semibold",
            onclick: move |_| choice.discard(),
            {tid!("choice-discard-mine")}
        }
    }
}

#[component]
fn DiscardButton(choice: Choice) -> Element {
    rsx! {
        button {
            id: "choice-discard",
            r#type: "button",
            class: "btn btn-error",
            onclick: move |_| choice.discard(),
            {tid!("choice-discard")}
        }
    }
}

#[component]
fn ChangedAgain() -> Element {
    rsx! {
        div { id: "choice-changed-again", role: "status", class: "rounded-box border border-warning/50 bg-base-100 p-3 flex items-start gap-2.5",
            span { class: "text-warning shrink-0 pt-0.5", RefreshIcon { size: 20 } }
            p { class: "text-sm leading-snug", {tid!("choice-changed-again")} }
        }
    }
}

#[component]
fn RowNow(choice: Choice, row: shared::merge::Payload) -> Element {
    let shown = choice.shown.read().clone();
    let rows: Vec<(String, String)> = entered(Slot::Expense, &row).iter().map(|f| (field_label(f), field_value(f, &shown))).filter(|(_, v)| !v.is_empty()).collect();
    rsx! {
        section { class: "flex flex-col",
            h3 { id: "choice-now", class: "list-header", {tid!("choice-theirs")} }
            ul { class: "list-group", aria_labelledby: "choice-now",
                for (i, (label, value)) in rows.into_iter().enumerate() {
                    li { key: "{i}", class: "flex flex-col pl-4 pr-1 py-1.5 min-h-11",
                        span { class: "text-xs text-base-content/70", "{label}" }
                        span { class: "text-[0.9375rem] break-words", "{value}" }
                    }
                }
            }
        }
    }
}

/// Sheets 13 and 14 (boards M1, M2): the expense as it is now, "Cancel the move" and "Move anyway".
#[component]
fn MoveBody(choice: Choice, removal: Removal, body: String) -> Element {
    rsx! {
        div { class: "flex-1 overflow-y-auto flex flex-col gap-3 px-5 pt-1 pb-4",
            p { id: "choice-body", class: "text-sm text-base-content/70", "{body}" }
            RowNow { choice, row: removal.row.clone() }
        }
        SheetFooter { on_cancel: move |_| choice.close(),
            button {
                id: "choice-move-cancel",
                r#type: "button",
                class: "btn bg-base-200 border-0 h-auto min-h-10 py-2 leading-tight",
                onclick: move |_| choice.cancel_move(),
                {tid!("choice-move-cancel")}
            }
            button {
                id: "choice-move-anyway",
                r#type: "button",
                class: "btn btn-primary h-auto min-h-10 py-2 leading-tight",
                onclick: move |_| choice.move_anyway(),
                {tid!("choice-move-anyway")}
            }
        }
    }
}

#[component]
fn RemoveBody(choice: Choice, removal: Removal, body: String) -> Element {
    rsx! {
        div { class: "flex-1 overflow-y-auto flex flex-col gap-3 px-5 pt-1 pb-4",
            if removal.again {
                ChangedAgain {}
            }
            p { id: "choice-body", class: "text-sm text-base-content/70", "{body}" }
            RowNow { choice, row: removal.row.clone() }
        }
        SheetFooter { on_cancel: move |_| choice.close(),
            button {
                id: "choice-remove-keep",
                r#type: "button",
                class: "btn bg-base-200 border-0 h-auto min-h-10 py-2 leading-tight",
                onclick: move |_| choice.discard(),
                {tid!("choice-remove-keep")}
            }
            button {
                id: "choice-remove-anyway",
                r#type: "button",
                class: "btn btn-error h-auto min-h-10 py-2 leading-tight",
                onclick: move |_| choice.delete_anyway(),
                if removal.changed { {tid!("choice-remove-anyway")} } else { {tid!("delete")} }
            }
        }
    }
}

#[component]
fn ConflictBody(choice: Choice, asked: Asked, body: String) -> Element {
    let picks = choice.picks.read().clone();
    let ready = all_picked(&asked, &picks);
    let conflicts: Vec<Conflict> = match &asked.basis {
        Basis::Pick(pending) => pending.choice.conflicts.clone(),
        Basis::Ready(_) => Vec::new(),
    };
    let shown = choice.shown.read().clone();
    rsx! {
        div { class: "flex-1 overflow-y-auto flex flex-col gap-3 px-5 pt-1 pb-4",
            NameLine { name: asked.name.clone() }
            if asked.again && asked.slot == Slot::Expense {
                ChangedAgain {}
            }
            p { id: "choice-body", class: "text-sm text-base-content/70", "{body}" }
            for (i, conflict) in conflicts.into_iter().enumerate() {
                PartPair { key: "{i}", choice, index: i, on_device: asked.on_device, kind: part_kind(asked.slot, &conflict.group), theirs: side_card(&asked, &conflict, Side::Theirs), mine: side_card(&asked, &conflict, Side::Mine), conflict, picks: picks.clone(), shown: shown.clone() }
            }
        }
        SheetFooter { on_cancel: move |_| choice.close(),
            div { class: "flex-1 flex flex-col gap-2",
                if !ready {
                    p { id: "choice-pick-each", class: "text-center text-[0.8125rem] text-base-content/70", {tid!("choice-pick-each")} }
                }
                button {
                    id: "choice-apply",
                    r#type: "button",
                    class: "btn btn-primary w-full",
                    disabled: !ready,
                    aria_describedby: if !ready { "choice-pick-each" },
                    onclick: move |_| choice.apply(),
                    {tid!("choice-apply")}
                }
                DiscardMine { choice }
            }
        }
    }
}

fn part_heading(kind: PartKind) -> Option<String> {
    match kind {
        PartKind::Money => Some(tid!("choice-part-money")),
        PartKind::Name => Some(tid!("field-name")),
        PartKind::Date => Some(tid!("field-date")),
        PartKind::Description => Some(tid!("field-description")),
        PartKind::Category => Some(tid!("expense-category")),
        PartKind::ProjectName => Some(tid!("choice-part-project")),
        PartKind::Emoji => Some(tid!("emoji-picker-label")),
        PartKind::Status => Some(tid!("choice-part-status")),
        PartKind::DefaultShares(_) => Some(tid!("default-shares-title")),
        PartKind::Newer => None,
    }
}

#[component]
fn PartPair(choice: Choice, index: usize, on_device: bool, kind: PartKind, theirs: Card, mine: Card, conflict: Conflict, picks: Picks, shown: Shown) -> Element {
    let heading_id = format!("choice-part-{index}");
    let picked = picks.get(&conflict.group).copied();
    rsx! {
        section { class: "flex flex-col",
            if let Some(heading) = part_heading(kind) {
                h3 { id: "{heading_id}", class: "list-header", "{heading}" }
            }
            if kind == PartKind::Newer {
                p { id: "{heading_id}", class: "rounded-box bg-base-200 p-3 text-sm", {tid!("choice-part-newer")} }
            } else {
                div { role: "radiogroup", aria_labelledby: "{heading_id}", class: "grid grid-cols-2 gap-2",
                    SideCard { choice, group_index: index, on_device, group: conflict.group.clone(), side: Side::Theirs, card: theirs, checked: picked == Some(Side::Theirs), shown: shown.clone() }
                    SideCard { choice, group_index: index, on_device, group: conflict.group.clone(), side: Side::Mine, card: mine, checked: picked == Some(Side::Mine), shown: shown.clone() }
                }
                if picked == Some(Side::Theirs) {
                    p { class: "px-4 pt-1.5 text-xs text-base-content/70", {tid!("choice-keep-theirs-hint")} }
                }
            }
        }
    }
}

#[component]
fn SideCard(choice: Choice, group_index: usize, on_device: bool, group: shared::merge::Group, side: Side, card: Card, checked: bool, shown: Shown) -> Element {
    let (label, keep, id) = match side {
        Side::Theirs => (tid!("choice-theirs"), tid!("choice-keep-theirs"), format!("choice-part-{group_index}-theirs")),
        Side::Mine => (if on_device { tid!("choice-on-device") } else { tid!("choice-mine") }, tid!("choice-keep-mine"), format!("choice-part-{group_index}-mine")),
    };
    let class = if checked {
        "flex flex-col items-stretch gap-2 p-3 rounded-2xl border-2 border-primary bg-primary/10 text-left min-w-0 cursor-pointer has-[:focus-visible]:ring-2 has-[:focus-visible]:ring-primary"
    } else {
        "flex flex-col items-stretch gap-2 p-3 rounded-2xl border-2 border-transparent bg-base-200 text-left min-w-0 cursor-pointer has-[:focus-visible]:ring-2 has-[:focus-visible]:ring-primary"
    };
    rsx! {
        label { class,
            input {
                id: "{id}",
                r#type: "radio",
                class: "sr-only",
                name: "choice-part-{group_index}",
                checked,
                onchange: move |_| choice.pick(group.clone(), side),
            }
            span { class: "text-xs font-semibold text-base-content/70 break-words", "{label}" }
            CardValue { card, shown }
            span { class: "mt-auto flex items-center gap-2 text-[0.8125rem] font-semibold min-w-0",
                span {
                    class: if checked { "size-5 shrink-0 rounded-full border-[6px] border-primary bg-base-100" } else { "size-5 shrink-0 rounded-full border-[1.5px] border-base-content/60 bg-base-100" },
                    aria_hidden: "true",
                }
                span { class: "min-w-0 break-words hyphens-auto", "{keep}" }
            }
        }
    }
}

fn names(ids: &[i32], shown: &Shown) -> String {
    ids.iter().filter_map(|id| shown.names.get(id).cloned()).collect::<Vec<_>>().join(", ")
}

#[component]
fn CardValue(card: Card, shown: Shown) -> Element {
    match card {
        Card::Money(money) => {
            let paid_by = money.expense_type.as_ref().map(|t| format!("{} {} {}", tid!(expense_type_label(t)), tid!(payor_connector(t)), names(&money.payers, &shown)));
            rsx! {
                span { class: "flex flex-col gap-0.5 min-w-0",
                    if let Some(total) = money.amount {
                        span { class: "font-display font-extrabold text-xl tabular-nums leading-tight break-words", {amount(total, &shown.currency)} }
                    }
                    if let Some(paid_by) = paid_by {
                        span { class: "text-xs text-base-content/70 break-words", "{paid_by}" }
                    }
                }
                span { class: "flex flex-col gap-0.5 text-[0.8125rem] tabular-nums min-w-0",
                    for (user, share) in money.debts.iter().filter(|(user, _)| shown.names.contains_key(user)) {
                        span { class: "flex justify-between gap-1.5 min-w-0",
                            span { class: "truncate", {shown.names.get(user).cloned().unwrap_or_default()} }
                            span { class: "shrink-0", {amount(*share, &shown.currency)} }
                        }
                    }
                }
            }
        }
        Card::Text(text) => rsx! {
            span { class: "text-[0.9375rem] font-medium break-words min-w-0", {text.unwrap_or_default()} }
        },
        Card::Date(date) => rsx! {
            span { class: "text-[0.9375rem] font-medium break-words", {date.map(|d| format_date_str(&d)).unwrap_or_default()} }
        },
        Card::Category(category, name) => rsx! {
            span { class: "text-[0.9375rem] font-medium break-words", {shown.categories.resolve(category.as_deref(), &name).label()} }
        },
        Card::Project { name, description } => rsx! {
            span { class: "flex flex-col gap-0.5 min-w-0",
                span { class: "text-[0.9375rem] font-medium break-words", "{name}" }
                if let Some(description) = description {
                    span { class: "text-xs text-base-content/70 break-words", "{description}" }
                }
            }
        },
        Card::Emoji(emoji) => rsx! {
            span { class: "text-2xl leading-none", {emoji.unwrap_or_default()} }
        },
        Card::Status(status) => rsx! {
            span { class: "text-[0.9375rem] font-medium break-words", {status.or(shown.status).map(|s| status_label(&s)).unwrap_or_default()} }
        },
        Card::Shares(row, count) => rsx! {
            span { class: "flex flex-col gap-0.5 min-w-0",
                span { class: "text-xs text-base-content/70 break-words", {shown.names.get(&row).cloned().unwrap_or_default()} }
                span { class: "text-[0.9375rem] font-medium tabular-nums", {tid!("default-shares-count", count: count as i64)} }
            }
        },
        Card::Newer => rsx! {},
    }
}

fn status_label(status: &shared::ProjectStatus) -> String {
    match status {
        shared::ProjectStatus::Ongoing => tid!("status-ongoing"),
        shared::ProjectStatus::Closed => tid!("status-closed"),
        shared::ProjectStatus::Archived => tid!("status-archived"),
    }
}

fn field_label(field: &Field) -> String {
    match field {
        Field::Name(_) => tid!("field-name"),
        Field::Amount(_) => tid!("field-amount"),
        Field::Date(_) => tid!("field-date"),
        Field::PaidBy(_) => tid!("payers-title-paid-by"),
        Field::For(_) => tid!("debtors-title-for"),
        Field::Category(..) => tid!("expense-category"),
        Field::Description(_) => tid!("field-description"),
        Field::ProjectName(_) => tid!("add-project-name-label"),
        Field::Emoji(_) => tid!("emoji-picker-label"),
    }
}

fn field_value(field: &Field, shown: &Shown) -> String {
    match field {
        Field::Name(text) | Field::Description(text) | Field::ProjectName(text) | Field::Emoji(text) => text.clone(),
        Field::Amount(value) => amount(*value, &shown.currency),
        Field::Date(date) => format_date_str(date),
        Field::PaidBy(ids) | Field::For(ids) => names(ids, shown),
        Field::Category(category, name) => shown.categories.resolve(category.as_deref(), name).label(),
    }
}

fn copy(text: String) {
    haptic(Haptic::Light);
    spawn(async move {
        super::copy_text(&text).await;
    });
}

#[component]
fn EnteredBody(choice: Choice, fields: Vec<Field>, body: String) -> Element {
    let shown = choice.shown.read().clone();
    let rows: Vec<(String, String)> = fields.iter().map(|f| (field_label(f), field_value(f, &shown))).filter(|(_, v)| !v.is_empty()).collect();
    let all = rows.iter().map(|(label, value)| format!("{label}: {value}")).collect::<Vec<_>>().join("\n");
    rsx! {
        div { class: "flex-1 overflow-y-auto flex flex-col gap-3 px-5 pt-1 pb-4",
            p { id: "choice-body", class: "text-sm text-base-content/70", "{body}" }
            section { class: "flex flex-col",
                h3 { id: "choice-entered", class: "list-header", {tid!("choice-entered")} }
                ul { class: "list-group", aria_labelledby: "choice-entered",
                    for (i, (label, value)) in rows.into_iter().enumerate() {
                        li { key: "{i}", class: "flex items-center gap-2 pl-4 pr-1 py-1.5 min-h-11",
                            span { class: "flex-1 min-w-0 flex flex-col",
                                span { class: "text-xs text-base-content/70", "{label}" }
                                span { class: "text-[0.9375rem] break-words", "{value}" }
                            }
                            button {
                                id: "choice-copy-{i}",
                                r#type: "button",
                                class: "btn btn-ghost btn-circle size-11 min-h-11 shrink-0 text-base-content/70",
                                aria_label: tid!("choice-copy-value"),
                                onclick: move |_| copy(value.clone()),
                                CopyIcon { size: 18 }
                            }
                        }
                    }
                }
            }
            button {
                id: "choice-copy-all",
                r#type: "button",
                class: "btn bg-base-200 border-0 shrink-0",
                onclick: move |_| copy(all.clone()),
                CopyIcon { size: 18 }
                {tid!("choice-copy-all")}
            }
        }
        SheetFooter { on_cancel: move |_| choice.close(),
            DiscardButton { choice }
        }
    }
}

#[component]
fn ProjectBody(choice: Choice, fields: Vec<Field>, body: String) -> Element {
    let shown = choice.shown.read().clone();
    rsx! {
        div { class: "flex-1 overflow-y-auto flex flex-col gap-3 px-5 pt-1 pb-4",
            p { id: "choice-body", class: "text-sm text-base-content/70", "{body}" }
            ul { class: "list-group",
                for (i, field) in fields.iter().enumerate() {
                    li { key: "{i}", class: "flex flex-col px-4 py-2 min-h-11",
                        span { class: "text-xs text-base-content/70", {field_label(field)} }
                        span { class: if matches!(field, Field::Emoji(_)) { "text-2xl leading-none pt-1" } else { "text-[0.9375rem] break-words" }, {field_value(field, &shown)} }
                    }
                }
            }
        }
        SheetFooter { on_cancel: move |_| choice.close(),
            DiscardButton { choice }
        }
    }
}

#[component]
fn DiscardOnlyBody(choice: Choice) -> Element {
    rsx! {
        div { class: "flex-1 flex flex-col gap-3 px-5 pt-1 pb-4",
            NameLine { name: choice.label() }
        }
        SheetFooter { on_cancel: move |_| choice.close(),
            DiscardButton { choice }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::offline_queue::{Build, BUILD};
    use crate::common::queue_store::tests::MemStore;
    use crate::common::queue_store::{write_entries, Snapshot};
    use crate::common::test_dom::texts;
    use crate::common::test_fixtures::TEST_KEY;
    use dioxus::dioxus_core::VirtualDom;
    use serde_json::json;
    use uuid::Uuid;

    const ENTRY: Uuid = Uuid::from_u128(0x9a2b0000_0000_4000_8000_000000000002);
    const BOUCHON: &str = "Restaurant Le Bouchon";

    fn payload(v: serde_json::Value) -> shared::merge::Payload {
        v.as_object().unwrap().clone()
    }

    fn priced(category: Option<&str>) -> shared::merge::Payload {
        let mut p = payload(json!({
            "name": BOUCHON, "amount": 30.0, "expenseType": "expense", "date": "2026-11-23",
            "shares": [{"userId": 1, "amount": 30.0, "isDebt": false}, {"userId": 2, "amount": 30.0, "isDebt": true}]
        }));
        if let Some(category) = category {
            p.insert("category".into(), json!(category));
        }
        p
    }

    /// Both sides changed the category: the row's to transport, the user's back to none.
    fn category_asked() -> (Entry, Asked) {
        use crate::common::queue_choice::{view_of, Material};
        use crate::common::write_fresh::{expense_check, KeySealer, Looked, Outcome, Park, Pending, Seen};
        let entry = parked_edit_read_as(Build::V341).remove(0);
        let (base, theirs, mine) = (priced(Some("groceries")), priced(Some("transport")), priced(None));
        let shared::merge::Outcome::Choose(choice) = shared::merge::merge(shared::merge::Kind::Expense, &base, &theirs, &mine, expense_check) else { panic!() };
        let seen = Seen { pair: crate::crypto::encrypt_padded_json(&TEST_KEY, &theirs).unwrap(), payload: theirs, rev: Some(2), eid: None };
        let material = Material::Looked(Looked::Now(Outcome::Parked(Park::Conflict(Box::new(Pending { choice, seen })))));
        match view_of(&entry, material, "", expense_check, &KeySealer(&TEST_KEY)) {
            View::Conflict(asked) => (entry, *asked),
            other => panic!("{other:?}"),
        }
    }

    #[component]
    fn Body(entry: Entry, asked: Asked, picks: Picks, shown: Shown) -> Element {
        crate::i18n::use_test_i18n();
        let choice = crate::common::use_choice::use_test_choice(entry, View::Conflict(Box::new(asked.clone())), picks, shown);
        rsx! { ConflictBody { choice, asked, body: String::new() } }
    }

    #[component]
    fn Label(name: String) -> Element {
        crate::i18n::use_test_i18n();
        let shown = crate::categories::custom::ProjectCategories::default().resolve(None, &name).label();
        rsx! { "{shown}" }
    }

    fn label(name: &str) -> String {
        texts(&VirtualDom::new_with_props(Label, LabelProps { name: name.into() }).rebuild_to_vec()).remove(0)
    }

    #[component]
    fn Failed(failure: Option<Failure>) -> Element {
        crate::i18n::use_test_i18n();
        rsx! { FailureLine { failure } }
    }

    fn failed(failure: Option<Failure>) -> Vec<String> {
        texts(&VirtualDom::new_with_props(Failed, FailedProps { failure }).rebuild_to_vec())
    }

    #[test]
    fn a_failure_is_shown_inside_the_sheet_with_its_existing_message() {
        assert!(failed(None).is_empty());
        assert_eq!(failed(Some(Failure::NotSaved)), vec!["This change could not be saved on this device. Nothing was changed."]);
        let discard = failed(Some(Failure::NotDiscarded));
        assert!(discard.len() == 1 && discard[0].starts_with("This change could not be discarded"), "{discard:?}");
    }

    fn attrs(m: &dioxus::dioxus_core::Mutations, name: &str) -> Vec<dioxus::dioxus_core::AttributeValue> {
        m.edits
            .iter()
            .filter_map(|e| match e {
                dioxus::dioxus_core::Mutation::SetAttribute { name: n, value, .. } if *n == name => Some(value.clone()),
                _ => None,
            })
            .collect()
    }

    fn disabled(m: &dioxus::dioxus_core::Mutations) -> bool {
        attrs(m, "disabled").last() == Some(&dioxus::dioxus_core::AttributeValue::Bool(true))
    }

    #[test]
    fn the_confirm_is_disabled_until_every_part_is_picked() {
        let (entry, asked) = category_asked();
        let group = shared::merge::Group::Known("category");
        let none = VirtualDom::new_with_props(Body, BodyProps { entry: entry.clone(), asked: asked.clone(), picks: Picks::new(), shown: Shown::default() }).rebuild_to_vec();
        assert!(disabled(&none));
        let all = VirtualDom::new_with_props(Body, BodyProps { entry, asked, picks: Picks::from([(group, Side::Mine)]), shown: Shown::default() }).rebuild_to_vec();
        assert!(!disabled(&all));
    }

    /// One `name` per pair is what makes the browser treat the two cards as one radio group: Tab
    /// stops once, the arrow keys move between them, and a screen reader says "1 of 2".
    #[test]
    fn each_pair_is_one_native_radio_group_and_a_change_picks_its_side() {
        let (entry, asked) = category_asked();
        let mut dom = VirtualDom::new_with_props(Body, BodyProps { entry, asked, picks: Picks::new(), shown: Shown::default() });
        let m = dom.rebuild_to_vec();
        let named: Vec<_> = attrs(&m, "name");
        assert_eq!(named, vec![dioxus::dioxus_core::AttributeValue::Text("choice-part-0".into()); 2]);
        let radios = crate::common::test_dom::listener_ids(&m, "change");
        assert_eq!(radios.len(), 2, "the two sides");
        for radio in radios {
            dom.runtime().handle_event("change", crate::common::test_dom::form_input("on"), radio);
        }
        assert!(!disabled(&dom.render_immediate_to_vec()), "picked: the confirm is on");
    }

    #[test]
    fn a_side_with_no_category_shows_the_category_its_row_shows() {
        let (entry, asked) = category_asked();
        let row_shows = label(BOUCHON);
        assert_ne!(row_shows, label(""), "the name gives a category of its own");
        let shown = texts(&VirtualDom::new_with_props(Body, BodyProps { entry, asked, picks: Picks::new(), shown: Shown::default() }).rebuild_to_vec());
        assert!(shown.contains(&row_shows), "{shown:?}");
    }

    fn parked_edit_read_as(build: Build) -> Queue {
        let intent = crate::crypto::encrypt_padded_json(&TEST_KEY, &json!({"name": "Taxi"})).unwrap();
        let raw = json!({ "id": ENTRY, "label": "", "op": { "type": "write", "project_id": Uuid::from_u128(5), "slot": "expense", "eid": null, "row": 41, "base_rev": null, "base": null, "intent": intent } });
        let mut store = MemStore::new();
        assert!(write_entries(&mut store, &[raw]));
        Snapshot::read_as(build, &mut store).queue()
    }

    #[component]
    fn Host(queue: Queue) -> Element {
        crate::i18n::use_test_i18n();
        use_context_provider(|| Signal::new(queue.clone()));
        use_context_provider(|| Signal::new(None::<crate::common::Flash>));
        use_hook(|| *CHOICE_OPEN.write() = Some(ENTRY));
        rsx! { ChoiceSheetHost {} }
    }

    #[component]
    fn Toasting(after: Queue) -> Element {
        crate::i18n::use_test_i18n();
        let mut pending = use_signal(Vec::new);
        let flash = use_signal(|| None::<crate::common::Flash>);
        crate::common::use_choice::use_choice_toast(pending, flash);
        use_effect(move || {
            if pending.peek().is_empty() {
                pending.set(after.clone());
            }
        });
        let shown = flash.read().clone().map(|f| format!("{}|{}", f.kind == crate::common::FlashKind::Neutral, f.msg)).unwrap_or_default();
        rsx! { "{shown}" }
    }

    fn toast_after(after: Queue) -> Vec<String> {
        let mut dom = VirtualDom::new_with_props(Toasting, ToastingProps { after });
        let mut shown = texts(&dom.rebuild_to_vec());
        for _ in 0..5 {
            dom.process_events();
            shown.extend(texts(&dom.render_immediate_to_vec()));
        }
        shown
    }

    #[test]
    fn an_entry_parked_after_the_first_read_raises_the_neutral_toast_and_3_4_0_raises_none() {
        let shown = toast_after(parked_edit_read_as(Build::V341));
        assert!(shown.iter().any(|t| t == "true|A change could not be sent: it needs your choice."), "{shown:?}");
        let shown = toast_after(parked_edit_read_as(Build::V340));
        assert!(shown.iter().all(|t| t.is_empty()), "{shown:?}");
    }

    fn shows(entry: Entry, asked: Asked) -> Vec<String> {
        texts(&VirtualDom::new_with_props(Body, BodyProps { entry, asked, picks: Picks::new(), shown: Shown::default() }).rebuild_to_vec())
    }

    #[test]
    fn the_user_s_side_is_on_this_device_only_for_an_entry_with_no_base() {
        let (entry, asked) = category_asked();
        let conflict = shows(entry.clone(), asked.clone());
        assert!(conflict.iter().any(|t| t == "Yours") && !conflict.iter().any(|t| t == "On this device"), "{conflict:?}");
        let unbased = shows(entry, Asked { on_device: true, ..asked });
        assert!(unbased.iter().any(|t| t == "On this device") && !unbased.iter().any(|t| t == "Yours"), "{unbased:?}");
    }

    #[component]
    fn AskedHeading(asked: Asked) -> Element {
        crate::i18n::use_test_i18n();
        let (_, body) = heading(&Some(View::Conflict(Box::new(asked))), Some(Kind::Edit));
        rsx! { {body.unwrap_or_default()} }
    }

    #[test]
    fn an_entry_with_no_base_is_not_said_to_have_met_a_change_on_the_project() {
        let (_, asked) = category_asked();
        let body = |asked: Asked| texts(&VirtualDom::new_with_props(AskedHeading, AskedHeadingProps { asked }).rebuild_to_vec()).concat();
        assert!(body(asked.clone()).starts_with("The same thing was changed on the project"));
        let unbased = body(Asked { on_device: true, ..asked });
        assert!(unbased.starts_with("This change is waiting for your confirmation.") && !unbased.contains("was changed on the project"), "{unbased}");
    }

    fn status_asked(theirs: shared::merge::Payload, mine: shared::merge::Payload) -> (Entry, Asked) {
        use crate::common::queue_choice::{view_of, Material};
        use crate::common::write_fresh::{project_check, KeySealer, Looked, Outcome, Park, Seen};
        let intent = crate::crypto::encrypt_padded_json(&TEST_KEY, &mine).unwrap();
        let raw = json!({ "id": ENTRY, "label": "", "op": { "type": "write", "project_id": Uuid::from_u128(5), "slot": "project", "eid": null, "row": null, "base_rev": null, "base": null, "intent": intent } });
        let mut store = MemStore::new();
        assert!(write_entries(&mut store, &[raw]));
        let entry = Snapshot::read_as(Build::V341, &mut store).queue().remove(0);
        let seen = Seen { pair: crate::crypto::encrypt_padded_json(&TEST_KEY, &theirs).unwrap(), payload: theirs, rev: Some(2), eid: None };
        let material = Material::Looked(Looked::Now(Outcome::Parked(Park::NoBase { seen, mine: Some(mine) })));
        let View::Conflict(asked) = view_of(&entry, material, "", project_check, &KeySealer(&TEST_KEY)) else { panic!() };
        (entry, *asked)
    }

    #[test]
    fn a_project_s_status_card_is_titled_status_and_shows_each_side() {
        let (entry, asked) = status_asked(payload(json!({"name": "Lyon", "currency": "EUR", "status": "ongoing"})), payload(json!({"name": "Lyon", "currency": "EUR", "status": "closed"})));
        let shown = shows(entry, asked);
        for text in ["Status", "Ongoing", "Closed"] {
            assert!(shown.iter().any(|t| t == text), "{text}: {shown:?}");
        }
        assert!(!shown.iter().any(|t| t.contains("Update the app")), "{shown:?}");
    }

    #[test]
    fn a_side_whose_payload_holds_no_status_shows_the_project_s_column() {
        let (entry, asked) = status_asked(payload(json!({"name": "Lyon", "currency": "EUR"})), payload(json!({"name": "Lyon", "currency": "EUR", "status": "closed"})));
        let shown = Shown { status: Some(shared::ProjectStatus::Archived), ..Shown::default() };
        let texts = texts(&VirtualDom::new_with_props(Body, BodyProps { entry, asked, picks: Picks::new(), shown }).rebuild_to_vec());
        assert!(texts.iter().any(|t| t == "Archived") && texts.iter().any(|t| t == "Closed"), "{texts:?}");
    }

    #[component]
    fn Removing(entry: Entry, removal: crate::common::queue_choice::Removal) -> Element {
        crate::i18n::use_test_i18n();
        let choice = crate::common::use_choice::use_test_choice(entry, View::Remove(Box::new(removal.clone())), Picks::new(), Shown::default());
        let (title, body) = heading(&Some(View::Remove(Box::new(removal.clone()))), Some(Kind::Delete));
        rsx! {
            "{title}"
            RemoveBody { choice, removal, body: body.unwrap_or_default() }
        }
    }

    fn removing(park: fn(crate::common::write_fresh::Seen) -> crate::common::write_fresh::Park) -> (Vec<String>, usize) {
        use crate::common::queue_choice::{view_of, Material};
        use crate::common::write_fresh::{expense_check, KeySealer, Looked, Outcome, Seen};
        let raw = json!({ "id": ENTRY, "label": "", "op": { "type": "remove", "project_id": Uuid::from_u128(5), "slot": "expense", "eid": null, "row": 41, "base_rev": null, "base": null } });
        let mut store = MemStore::new();
        assert!(write_entries(&mut store, &[raw]));
        let entry = Snapshot::read_as(Build::V341, &mut store).queue().remove(0);
        let row = priced(None);
        let seen = Seen { pair: crate::crypto::encrypt_padded_json(&TEST_KEY, &row).unwrap(), payload: row, rev: Some(2), eid: None };
        let material = Material::Looked(Looked::Now(Outcome::Parked(park(seen))));
        let View::Remove(removal) = view_of(&entry, material, "", expense_check, &KeySealer(&TEST_KEY)) else { panic!() };
        let mut dom = VirtualDom::new_with_props(Removing, RemovingProps { entry, removal: *removal });
        let m = dom.rebuild_to_vec();
        (texts(&m), crate::common::test_dom::listener_ids(&m, "click").len())
    }

    #[test]
    fn a_deletion_that_met_a_change_shows_the_expense_now_and_its_two_actions() {
        let (shown, taps) = removing(crate::common::write_fresh::Park::ChangedSinceRemoved);
        for text in [
            "This expense was changed",
            "It was changed on the project before your deletion could be sent. Here is the expense as it is now.",
            "On the project now",
            BOUCHON,
            "Keep the expense",
            "Delete anyway",
        ] {
            assert!(shown.iter().any(|t| t == text), "{text}: {shown:?}");
        }
        assert!(!shown.iter().any(|t| t == "Discard this change"), "{shown:?}");
        assert_eq!(taps, 3, "the centred dialog's cancel, keep and delete anyway");
    }

    #[test]
    fn a_deletion_with_no_change_known_asks_to_confirm_it_and_claims_no_change() {
        let (shown, taps) = removing(|seen| crate::common::write_fresh::Park::NoBase { seen, mine: None });
        for text in ["Delete this expense?", "This deletion is waiting for your confirmation. Here is the expense as it is now.", "On the project now", BOUCHON, "Keep the expense", "Delete"] {
            assert!(shown.iter().any(|t| t == text), "{text}: {shown:?}");
        }
        for text in ["This expense was changed", "Delete anyway", "This expense was changed again on the project since your choice. Choose again."] {
            assert!(!shown.iter().any(|t| t == text), "{text}: {shown:?}");
        }
        assert_eq!(taps, 3);
    }

    #[component]
    fn Heading(kind: Option<Kind>, later: crate::common::write_fresh::Later) -> Element {
        crate::i18n::use_test_i18n();
        let (title, body) = heading(&Some(View::Unreachable(later)), kind);
        let body = body.unwrap_or_default();
        rsx! { "{title}|{body}" }
    }

    #[component]
    fn Titled(gone: bool) -> Element {
        crate::i18n::use_test_i18n();
        let view = if gone { View::RemovedGone } else { View::DiscardOnly };
        let (title, body) = heading(&Some(view), Some(Kind::Delete));
        let body = body.unwrap_or_default();
        rsx! { "{title}|{body}" }
    }

    #[test]
    fn a_deletion_whose_expense_is_gone_says_so_and_one_only_discarded_keeps_the_bare_title() {
        let titled = |gone: bool| texts(&VirtualDom::new_with_props(Titled, TitledProps { gone }).rebuild_to_vec()).remove(0);
        assert_eq!(titled(true), "This expense was deleted|");
        assert_eq!(titled(false), "Expense deletion|");
    }

    fn unreachable(kind: Kind, later: crate::common::write_fresh::Later) -> String {
        texts(&VirtualDom::new_with_props(Heading, HeadingProps { kind: Some(kind), later }).rebuild_to_vec()).remove(0)
    }

    #[test]
    fn a_row_the_sheet_cannot_read_says_it_cannot_be_checked_now_only_when_offline() {
        use crate::common::write_fresh::Later;
        let expense = "This expense can't be checked right now. Try again once you're connected.";
        assert_eq!(unreachable(Kind::Edit, Later::Unreachable), format!("Expense edit|{expense}"));
        assert_eq!(unreachable(Kind::Delete, Later::Unreachable), format!("Expense deletion|{expense}"));
        assert_eq!(unreachable(Kind::Project, Later::Unreachable), "Project change|This project can't be checked right now. Try again once you're connected.");
        for later in [Later::Rotating, Later::Server(503), Later::Server(426), Later::Server(429)] {
            assert_eq!(unreachable(Kind::Edit, later), "Expense edit|", "{later:?}: the bare title, as before");
        }
    }

    #[component]
    fn Moving(entry: Entry, view: View) -> Element {
        crate::i18n::use_test_i18n();
        let choice = crate::common::use_choice::use_test_choice(entry, view.clone(), Picks::new(), Shown::default());
        let (title, body) = heading(&Some(view.clone()), Some(Kind::Delete));
        let removal = match view {
            View::Move(removal) => *removal,
            View::Moved(moved) => moved.removal,
            other => panic!("{other:?}"),
        };
        rsx! {
            "{title}"
            MoveBody { choice, removal, body: body.unwrap_or_default() }
        }
    }

    /// Boards M1 (sheet 13) and M2 (sheet 14): the existing texts, the expense as it is now, and
    /// the two actions; sheet 14 names the project the copy is in.
    fn moving_sheet(copied: bool) -> (Vec<String>, usize) {
        use crate::common::queue_choice::{move_view, CopyRead, MoveCopy};
        use crate::common::write_fresh::{KeySealer, Looked, Outcome, Park, Seen};
        let (remove_id, copy_id, target) = (ENTRY, Uuid::from_u128(0x9a2b0000_0000_4000_8000_0000000000c1), Uuid::from_u128(6));
        let pair = crate::crypto::encrypt_padded_json(&TEST_KEY, &priced(None)).unwrap();
        let remove = json!({ "id": remove_id, "label": "", "after": copy_id, "op": { "type": "remove", "project_id": Uuid::from_u128(5), "slot": "expense", "eid": null, "row": 41, "base_rev": 1, "base": pair } });
        let arrive = json!({ "id": copy_id, "label": "", "op": { "type": "arrive", "project_id": target, "slot": "expense", "eid": copy_id, "intent": pair, "of": remove_id } });
        let mut store = MemStore::new();
        assert!(crate::common::queue_store::write_change_as(Build::V350, &mut store, &[remove, arrive]));
        let live = Snapshot::read_as(Build::V350, &mut store).queue().into_iter().find(|e| e.id == Some(remove_id)).unwrap();
        assert_eq!(crate::common::queue_send::park_move(&mut store, Build::V350, &live, Uuid::from_u128(1)), crate::common::queue_send::Settled::Parked);
        let entry = Snapshot::read_as(Build::V350, &mut store).queue().into_iter().find(|e| e.id == Some(remove_id)).unwrap();
        let row = priced(Some("transport"));
        let seen = Seen { pair: crate::crypto::encrypt_padded_json(&TEST_KEY, &row).unwrap(), payload: row, rev: Some(2), eid: None };
        let looked = Looked::Now(Outcome::Parked(Park::ChangedSinceRemoved(seen.clone())));
        let view = match copied {
            false => move_view(&entry, MoveCopy::Live { committed: false }, looked, None, "", &KeySealer(&TEST_KEY)),
            true => move_view(&entry, MoveCopy::Landed { row: Some(100), into: Some(target) }, looked, Some(CopyRead::Exists(seen)), "Corse", &KeySealer(&TEST_KEY)),
        };
        let mut dom = VirtualDom::new_with_props(Moving, MovingProps { entry, view });
        let m = dom.rebuild_to_vec();
        (texts(&m), crate::common::test_dom::listener_ids(&m, "click").len())
    }

    #[test]
    fn sheet_13_says_nothing_was_moved_and_offers_cancel_or_move_anyway() {
        let (shown, taps) = moving_sheet(false);
        for text in [
            "This expense was changed",
            "It was changed on the project before your move could be sent. Nothing was moved. Here is the expense as it is now. If you move it anyway, that change will be lost.",
            "On the project now",
            BOUCHON,
            "Cancel the move",
            "Move anyway",
        ] {
            assert!(shown.iter().any(|t| t == text), "{text}: {shown:?}");
        }
        assert!(!shown.iter().any(|t| t == "Delete anyway" || t == "Keep the expense"), "{shown:?}");
        assert_eq!(taps, 3, "the centred dialog's cancel, cancel the move and move anyway");
    }

    #[test]
    fn sheet_14_names_the_project_the_copy_is_in() {
        let (shown, taps) = moving_sheet(true);
        let body = shown.iter().find(|t| t.starts_with("It was copied to")).unwrap_or_else(|| panic!("{shown:?}"));
        assert!(body.contains("Corse") && body.ends_with("If you move it anyway, that change will be lost."), "{body}");
        for text in ["This expense was changed", "On the project now", BOUCHON, "Cancel the move", "Move anyway"] {
            assert!(shown.iter().any(|t| t == text), "{text}: {shown:?}");
        }
        assert_eq!(taps, 3);
    }

    #[test]
    fn production_reads_the_queue_as_3_5_0() {
        assert_eq!(BUILD, Build::V350);
    }

    /// The row's tap and the list's line are the only ways in; even with the id set, the stored
    /// entry read as 3.4.0 is held, not parked, and no sheet mounts.
    #[test]
    fn read_as_3_4_0_no_sheet_opens_on_the_same_storage() {
        let mut dom = VirtualDom::new_with_props(Host, HostProps { queue: parked_edit_read_as(Build::V340) });
        assert!(texts(&dom.rebuild_to_vec()).is_empty());
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn read_as_3_4_1_the_sheet_opens_on_the_parked_entry() {
        let shown = crate::common::test_fixtures::with_data_dir("choice_sheet", |_| {
            let mut dom = VirtualDom::new_with_props(Host, HostProps { queue: parked_edit_read_as(Build::V341) });
            texts(&dom.rebuild_to_vec())
        });
        assert!(shown.iter().any(|t| t == "Expense edit"), "{shown:?}");
        assert!(shown.iter().any(|t| t == "Loading…"), "{shown:?}");
    }
}
