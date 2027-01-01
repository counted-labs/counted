use dioxus::prelude::*;
use shared::{EditableProject, HistoryAction, HistoryEntity, HistoryPayload, ProjectPayload};
use uuid::Uuid;

use crate::common::{amount, error_message, haptic, month_abbrev, month_title, update_project_fresh, Haptic, SheetBar, SheetFooter, SHEET_TITLE};
use crate::crypto::{decrypt_json, encrypt_padded_json};
use crate::expenses::helpers::wallets::{apply_edit, guess_emoji, live, new_wallet_id, next_debit, Wallet, WalletEdit, WalletError, WalletMonth, MAX_WALLETS};
use crate::icons::PlusIcon;
use crate::tid;

pub async fn save_wallet(project_id: Uuid, key: [u8; 32], edit: WalletEdit, name: String) -> Result<(), String> {
    let summary = match &edit {
        WalletEdit::Add { .. } => tid!("history-wallet-added", name: name),
        WalletEdit::Update { .. } => tid!("history-wallet-edited", name: name),
        WalletEdit::Archive { .. } => tid!("history-wallet-archived", name: name),
    };
    let refused: std::cell::Cell<Option<WalletError>> = std::cell::Cell::new(None);
    let result = update_project_fresh(project_id, |stored| {
        let mut payload: ProjectPayload = decrypt_json(&key, &stored.payload)?;
        if let Err(e) = apply_edit(&mut payload.extra, &edit) {
            refused.set(Some(e));
            return Err(e.key().to_string());
        }
        let history = crate::entity_ids::sealed_history(
            &key,
            HistoryPayload {
                summary: summary.clone(),
                actor_user_id: None,
                action: Some(HistoryAction::Updated),
                entity: Some(HistoryEntity::Project),
                entity_id: None,
                extra: Default::default(),
            },
        )
        .ok();
        Ok(EditableProject {
            claim_secret_hash: None,
            id: project_id,
            payload: Some(encrypt_padded_json(&key, &payload)?),
            status: None,
            history,
            expected_iv: None,
            notify_closed: false,
            expected_rev: None,
        })
    })
    .await;
    result.map(|_| ()).map_err(|e| match refused.get() {
        Some(w) => tid!(w.key()),
        None => error_message(&e),
    })
}

/// F3: the month by card or account, "Non précisé" for the rest, the group shares on their own line.
#[component]
pub fn WalletsSheet(
    wallets: Vec<Wallet>,
    month: WalletMonth,
    shown_month: shared::time::Date,
    groups: f64,
    currency: String,
    on_open: EventHandler<Wallet>,
    on_edit: EventHandler<Option<Wallet>>,
    on_close: EventHandler<()>,
) -> Element {
    crate::common::use_modal_focus("wallets-sheet");
    let full = live(&wallets).count() >= MAX_WALLETS;
    rsx! {
        div {
            id: "wallets-sheet",
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "wallets-sheet-title",
            tabindex: "-1",
            div { class: "modal-box max-w-md p-0 flex flex-col",
                SheetBar { close_id: "wallets-sheet-close", on_close,
                    h2 { id: "wallets-sheet-title", class: SHEET_TITLE, {tid!("wallets-title")} }
                }
                div { class: "flex-1 overflow-y-auto flex flex-col gap-4 px-5 pt-1 pb-6",
                    section { class: "flex flex-col",
                        h3 { id: "wallets-month", class: "list-header", {month_title(shown_month.month0() as usize)} }
                        ul { class: "list-group", aria_labelledby: "wallets-month",
                            for (wallet, total) in month.lines.iter().cloned() {
                                WalletLine {
                                    key: "{wallet.id}",
                                    subtitle: wallet.debit_day.map(|day| {
                                        let on = next_debit(day, shown_month);
                                        tid!("wallet-debit-on", day: on.day() as i64, month: month_abbrev(on.month0() as usize))
                                    }),
                                    total: amount(total, &currency),
                                    on_open: {
                                        let wallet = wallet.clone();
                                        move |_| on_open.call(wallet.clone())
                                    },
                                    on_edit: {
                                        let wallet = wallet.clone();
                                        move |_| on_edit.call(Some(wallet.clone()))
                                    },
                                    wallet,
                                }
                            }
                            if month.unspecified > 0.0 {
                                li { id: "wallets-unspecified", class: "flex items-center gap-3 min-h-11 px-4 py-2.5",
                                    span { class: "size-8 grid place-items-center shrink-0 text-base-content/50", aria_hidden: "true", "·" }
                                    span { class: "flex-1 min-w-0 text-base-content/70", {tid!("wallets-unspecified")} }
                                    span { class: "tabular-nums", {amount(month.unspecified, &currency)} }
                                }
                            }
                            li {
                                button {
                                    id: "wallets-add",
                                    r#type: "button",
                                    class: "flex items-center gap-3 w-full min-h-11 px-4 py-2.5 text-left text-primary font-semibold row-press disabled:opacity-50",
                                    disabled: full,
                                    aria_describedby: if full { "wallets-full" },
                                    onclick: move |_| {
                                        haptic(Haptic::Light);
                                        on_edit.call(None);
                                    },
                                    span { class: "size-8 grid place-items-center shrink-0", PlusIcon { size: 18 } }
                                    {tid!("add")}
                                }
                            }
                        }
                        if full {
                            p { id: "wallets-full", class: "px-4 pt-1.5 text-xs text-base-content/70", {tid!("wallets-error-too-many")} }
                        }
                    }
                    if groups > 0.0 {
                        ul { class: "list-group",
                            li { id: "wallets-groups", class: "flex items-center gap-3 min-h-11 px-4 py-2.5 text-base-content/70",
                                span { class: "flex-1 min-w-0", {tid!("wallets-groups")} }
                                span { class: "tabular-nums", {amount(groups, &currency)} }
                            }
                        }
                    }
                }
            }
            div { class: "modal-backdrop", onclick: move |_| on_close.call(()) }
        }
    }
}

/// A tap opens the search on the wallet; a long press, or the screen reader's own button, edits it.
#[component]
fn WalletLine(wallet: Wallet, subtitle: Option<String>, total: String, on_open: EventHandler<()>, on_edit: EventHandler<()>) -> Element {
    let edit_id = format!("wallet-edit-{}", wallet.id);
    rsx! {
        li { class: "wallet-line",
            button {
                id: "wallet-{wallet.id}",
                "data-long-press": "{edit_id}",
                r#type: "button",
                class: "flex items-center gap-3 w-full min-h-11 px-4 py-2.5 text-left row-press",
                onclick: move |_| {
                    haptic(Haptic::Light);
                    on_open.call(());
                },
                span { class: "size-8 grid place-items-center shrink-0 text-xl", aria_hidden: "true", {wallet.emoji()} }
                span { class: "flex-1 min-w-0 flex flex-col",
                    span { class: "font-semibold break-words", dir: "auto", "{wallet.name}" }
                    if let Some(subtitle) = subtitle {
                        span { class: "text-xs text-base-content/70", "{subtitle}" }
                    }
                }
                span { class: "tabular-nums", "{total}" }
            }
            button {
                id: "{edit_id}",
                r#type: "button",
                class: "sr-only",
                onclick: move |_| {
                    haptic(Haptic::Medium);
                    on_edit.call(());
                },
                {format!("{} {}", tid!("edit"), wallet.name)}
            }
        }
    }
}

/// F3 and F2: "Carte ou compte", a name and the deferred-debit switch with its day.
#[component]
pub fn WalletSheet(project_id: Uuid, project_key: [u8; 32], editing: Option<Wallet>, on_saved: EventHandler<()>, on_close: EventHandler<()>) -> Element {
    crate::common::use_modal_focus("wallet-sheet");
    let is_online = try_use_context::<Signal<bool>>();
    let start = editing.clone();
    let mut name = use_signal(|| start.as_ref().map(|w| w.name.clone()).unwrap_or_default());
    let mut deferred = use_signal(|| start.as_ref().is_some_and(|w| w.debit_day.is_some()));
    let mut day = use_signal(|| start.as_ref().and_then(|w| w.debit_day).unwrap_or(5).to_string());
    let mut saving = use_signal(|| false);
    let mut error: Signal<Option<String>> = use_signal(|| None);
    let editing_id = editing.as_ref().map(|w| w.id.clone());

    let mut run = move |edit: WalletEdit| {
        if is_online.is_some_and(|o| !o()) {
            error.set(Some(tid!("wallets-offline")));
            return;
        }
        saving.set(true);
        error.set(None);
        let label = name().trim().to_string();
        spawn(async move {
            match save_wallet(project_id, project_key, edit, label).await {
                Ok(()) => {
                    haptic(Haptic::Success);
                    on_saved.call(());
                }
                Err(message) => error.set(Some(message)),
            }
            saving.set(false);
        });
    };
    let submit = {
        let editing_id = editing_id.clone();
        move |_| {
            let debit_day = deferred().then(|| day().trim().parse::<u32>().ok()).flatten().filter(|d| (1..=31).contains(d));
            let edit = match editing_id.clone() {
                Some(id) => WalletEdit::Update { id, name: name(), debit_day },
                None => match new_wallet_id() {
                    Some(id) => WalletEdit::Add { id, name: name(), debit_day },
                    None => return,
                },
            };
            run(edit);
        }
    };

    rsx! {
        div {
            id: "wallet-sheet",
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "wallet-sheet-title",
            tabindex: "-1",
            div { class: "modal-box max-w-md p-0 flex flex-col",
                SheetBar { close_id: "wallet-sheet-close", task: true, on_close,
                    h2 { id: "wallet-sheet-title", class: SHEET_TITLE, {tid!("wallet-sheet-title")} }
                }
                div { class: "flex-1 overflow-y-auto flex flex-col gap-3 px-5 pt-1 pb-4",
                    if let Some(message) = error() {
                        div { id: "wallet-error", role: "alert", class: "alert alert-error text-sm py-2", "{message}" }
                    }
                    fieldset { class: "fieldset",
                        label { class: "fieldset-legend", r#for: "wallet-name", {tid!("field-name")} }
                        label { class: "input w-full",
                            span { class: "text-xl", aria_hidden: "true", {guess_emoji(&name())} }
                            input {
                                id: "wallet-name",
                                r#type: "text",
                                class: "grow",
                                maxlength: "48",
                                value: "{name}",
                                oninput: move |e| name.set(e.value()),
                            }
                        }
                    }
                    ul { class: "list-group",
                        li { class: "flex items-center gap-3 min-h-11 px-4 py-2",
                            label { class: "flex-1 min-w-0", r#for: "wallet-deferred", {tid!("wallet-deferred")} }
                            input {
                                id: "wallet-deferred",
                                r#type: "checkbox",
                                class: "toggle toggle-primary",
                                checked: deferred(),
                                onchange: move |e| {
                                    haptic(Haptic::Toggle(e.checked()));
                                    deferred.set(e.checked());
                                },
                            }
                        }
                        if deferred() {
                            li { class: "flex items-center gap-3 min-h-11 px-4 py-2",
                                label { class: "flex-1 min-w-0", r#for: "wallet-debit-day", {tid!("wallet-debit-day")} }
                                input {
                                    id: "wallet-debit-day",
                                    r#type: "number",
                                    inputmode: "numeric",
                                    min: "1",
                                    max: "31",
                                    class: "input input-sm w-20 tabular-nums text-right",
                                    value: "{day}",
                                    oninput: move |e| day.set(e.value()),
                                }
                            }
                        }
                    }
                    if let Some(id) = editing_id.clone() {
                        button {
                            id: "wallet-archive",
                            r#type: "button",
                            class: "btn btn-ghost btn-sm self-center text-error",
                            disabled: saving(),
                            onclick: move |_| run(WalletEdit::Archive { id: id.clone() }),
                            {tid!("wallet-archive")}
                        }
                    }
                }
                SheetFooter { on_cancel: on_close,
                    button {
                        id: "wallet-save",
                        r#type: "button",
                        class: "btn btn-primary",
                        disabled: saving() || name().trim().is_empty(),
                        onclick: submit,
                        if editing_id.is_some() { {tid!("save")} } else { {tid!("add")} }
                    }
                }
            }
            div { class: "modal-backdrop", onclick: move |_| on_close.call(()) }
        }
    }
}
