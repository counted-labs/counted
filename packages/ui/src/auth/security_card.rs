use dioxus::prelude::*;
use crate::common::{haptic, use_error_haptic, Haptic};
use shared::Account;

use crate::auth::account_rotation::{change_password, compromise_rotation};
use crate::auth::credentials::password_error_key;
use crate::common::{error_message, Flash, ListFooter, ListRow, LocalStorageState, RowTile, SheetBar, SheetFooter, SHEET_TITLE};
use crate::held_writes::{password_row, password_sent, HeldRow, HELD_PASSWORD};
use crate::icons::{ClockIcon, LockIcon};
use crate::server_fault::{account_banner, Banner, ServerFaultBanner};
use crate::tid;

/// Password, recovery and key rotation (docs/plans/key-lifecycle.md). Shown only once the floor
/// guarantees every client reads the account master key (`Account.key_lifecycle`). After a day an
/// account fault points to `on_erase` if rewound, else to the compromise rotation (SPEC 15.10.7 A5,
/// backlog 0.119, 0.123).
#[component]
pub fn SecurityCard(account: Account, on_erase: EventHandler<()>) -> Element {
    let ls_ctx = use_context::<Signal<LocalStorageState>>();
    let mut sheet_open = use_signal(|| false);
    let mut finish_open = use_signal(|| false);
    let mut new_recovery_key: Signal<Option<String>> = use_signal(|| None);
    let email = account.email.clone();
    let securing = ls_ctx.read().securing.contains(&account.id);
    let retrying = HELD_PASSWORD.read().as_ref().is_some_and(|p| p.account == account.id && p.compromise);
    let password = password_row(&ls_ctx.read(), HELD_PASSWORD.read().as_ref(), &account);
    let fault_since = ls_ctx.read().account_faults.get(&account.id).copied();
    let rewound = crate::auth::account_key::rewound(account.amk_epoch, ls_ctx.read().amk_epoch_pins.get(&account.id).copied());
    let fault = fault_since.map(|since| account_banner(since, rewound, shared::time::DateTime::now_utc().unix_secs()));
    let open_sheet = use_callback(move |_: ()| sheet_open.set(true));
    let replace_keys = use_callback(move |_| finish_open.set(true));
    let (on_ask, ask_label) = match fault {
        Some(Banner::EraseDevice) => (Some(on_erase), tid!("erase-device-row")),
        Some(Banner::ReplaceKeys) => (Some(replace_keys), tid!("fault-replace-keys")),
        _ => (None, String::new()),
    };
    let has_recovery_key = account.has_recovery_key || account.recovery_pending_at.is_some();

    let footnote = match account.recovery_pending_at {
        Some(at) if account.has_recovery_key => Some(("recovery-key-pending", tid!("settings-recovery-key-pending", when: crate::auth::recovery_ui::format_moment(at)))),
        Some(at) => Some(("recovery-key-pending", tid!("settings-recovery-key-pending-new", when: crate::auth::recovery_ui::format_moment(at)))),
        None if !account.has_recovery_key => Some(("recovery-key-missing", tid!("settings-recovery-key-footnote"))),
        None => None,
    };

    rsx! {
        section { id: "security-card", class: "flex flex-col",
            h2 { class: "list-header", {tid!("settings-security")} }
            if fault.is_some() {
                ServerFaultBanner { id: "account-fault", asking: on_ask.is_some(), on_ask, ask_label }
            }
            ul { class: "list-group", style: "--separator-inset: 3.75rem",
                if securing {
                    ListRow {
                        id: "security-securing",
                        title: tid!("security-securing"),
                        chevron: !retrying,
                        onclick: (!retrying).then(|| EventHandler::new(move |_| finish_open.set(true))),
                        RowTile { tint: "bg-base-200 text-base-content/70", ClockIcon {} }
                    }
                }
                crate::auth::recovery_ui::RecoveryKeyRow { account: account.clone() }
                match password {
                    HeldRow::Pending => rsx! {
                        ListRow {
                            id: "change-password-pending",
                            title: tid!("settings-password"),
                            subtitle: tid!("expense-pending"),
                            subtitle_class: "text-tile-amber-content",
                            RowTile { tint: "bg-tile-amber text-tile-amber-content", ClockIcon {} }
                        }
                    },
                    HeldRow::ToRedo => rsx! {
                        ListRow {
                            id: "change-password-redo",
                            title: tid!("settings-password"),
                            subtitle: tid!("fault-to-redo"),
                            subtitle_class: "text-tile-amber-content",
                            chevron: true,
                            onclick: open_sheet,
                            RowTile { tint: "bg-tile-amber text-tile-amber-content", LockIcon {} }
                        }
                    },
                    HeldRow::Idle => rsx! {
                        ListRow {
                            id: "change-password-open",
                            title: tid!("settings-password"),
                            chevron: true,
                            onclick: open_sheet,
                            RowTile { tint: "bg-base-200 text-base-content/70", LockIcon {} }
                        }
                    },
                }
            }
            if let Some((id, footnote)) = footnote {
                ListFooter { id, "{footnote}" }
            }
        }
        if sheet_open() || finish_open() {
            ChangePasswordSheet {
                has_recovery_key,
                compromised: finish_open(),
                on_close: move |_| {
                    sheet_open.set(false);
                    finish_open.set(false);
                },
                on_new_recovery_key: move |key: String| new_recovery_key.set(Some(key)),
            }
        }
        if let Some(key_text) = new_recovery_key() {
            NewRecoveryKeySheet { key_text, email: email.clone(), on_close: move |_| new_recovery_key.set(None) }
        }
    }
}

/// The form's own check, before any Argon2 run: a key, never a sentence.
pub fn change_password_error(new: &str, confirm: &str) -> Option<&'static str> {
    password_error_key(new).or((new != confirm).then_some("change-password-mismatch"))
}

/// The switch turns the password change into a compromise rotation, which also replaces the
/// master key and the keypair.
#[component]
fn ChangePasswordSheet(has_recovery_key: bool, compromised: bool, on_close: EventHandler<()>, on_new_recovery_key: EventHandler<String>) -> Element {
    crate::common::use_modal_focus("change-password-sheet");
    let mut compromise = use_signal(|| compromised);
    let auth = use_context::<Signal<Option<Account>>>();
    let key_ctx = use_context::<Signal<Option<[u8; 32]>>>();
    let ls_ctx = use_context::<Signal<LocalStorageState>>();
    let mut flash = use_context::<Signal<Option<Flash>>>();
    let mut current = use_signal(String::new);
    let mut new = use_signal(String::new);
    let mut confirm = use_signal(String::new);
    let mut error: Signal<Option<String>> = use_signal(|| None);
    use_error_haptic(error);
    let mut saving = use_signal(|| false);

    let on_submit = move |e: FormEvent| {
        e.prevent_default();
        if let Some(key) = change_password_error(&new(), &confirm()) {
            error.set(Some(tid!(key)));
            return;
        }
        let (current_val, new_val, compromise) = (current(), new(), compromise());
        spawn(async move {
            saving.set(true);
            error.set(None);
            let changed = if compromise {
                compromise_rotation(&current_val, &new_val).await
            } else {
                change_password(&current_val, &new_val).await
            };
            match changed {
                Ok(changed) => {
                    let (done, recovery_key) = password_sent(ls_ctx, auth, key_ctx, compromise, changed);
                    if let Some(done) = done {
                        flash.set(Some(Flash::ok(tid!(done))));
                    }
                    on_close.call(());
                    if let Some(key) = recovery_key {
                        on_new_recovery_key.call(key);
                    }
                }
                Err(e) => {
                    error.set(Some(error_message(&e)));
                    saving.set(false);
                }
            }
        });
    };
    let compromising = compromise();

    rsx! {
        div {
            id: "change-password-sheet",
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "change-password-title",
            tabindex: "-1",
            div { class: "modal-box max-w-md p-0 flex flex-col",
                SheetBar { close_id: "change-password-close", task: true, on_close: move |_| if !saving() { on_close.call(()) },
                    h2 { id: "change-password-title", class: SHEET_TITLE,
                        if compromising {
                            {tid!("compromised-title")}
                        } else {
                            {tid!("change-password-title")}
                        }
                    }
                }
                form { class: "flex flex-col flex-1 min-h-0", onsubmit: on_submit,
                    div { class: "flex-1 overflow-y-auto flex flex-col gap-3 px-5 pt-1 pb-4",
                    if let Some(err) = error() {
                        div { id: "change-password-error", role: "alert", class: "alert alert-error text-sm", "{err}" }
                    }
                    fieldset { class: "fieldset",
                        label { class: "fieldset-legend", r#for: "change-password-current", {tid!("change-password-current")} }
                        input {
                            id: "change-password-current",
                            class: "input w-full",
                            r#type: "password",
                            required: true,
                            autocomplete: "current-password",
                            value: "{current}",
                            oninput: move |e| current.set(e.value()),
                        }
                        label { class: "fieldset-legend", r#for: "change-password-new", {tid!("change-password-new")} }
                        input {
                            id: "change-password-new",
                            class: "input w-full",
                            r#type: "password",
                            required: true,
                            minlength: "12",
                            autocomplete: "new-password",
                            value: "{new}",
                            oninput: move |e| new.set(e.value()),
                        }
                        label { class: "fieldset-legend", r#for: "change-password-confirm", {tid!("change-password-confirm")} }
                        input {
                            id: "change-password-confirm",
                            class: "input w-full",
                            r#type: "password",
                            required: true,
                            autocomplete: "new-password",
                            value: "{confirm}",
                            oninput: move |e| confirm.set(e.value()),
                        }
                        if !compromising {
                            p { class: "label whitespace-normal", {tid!("settings-change-password-hint")} }
                        }
                    }
                    label {
                        class: if compromising { "flex items-start gap-3 px-4 py-3 rounded-field cursor-pointer bg-tile-red" } else { "flex items-start gap-3 px-4 py-3 rounded-field cursor-pointer bg-base-200" },
                        span { class: "flex-1 min-w-0",
                            span { class: "block font-medium", {tid!("compromised-switch")} }
                            span {
                                id: "compromised-switch-hint",
                                class: if compromising { "block text-sm leading-snug text-tile-red-content" } else { "block text-sm leading-snug text-base-content/70" },
                                {tid!("compromised-switch-hint")}
                            }
                        }
                        input {
                            id: "compromised-switch",
                            r#type: "checkbox",
                            role: "switch",
                            class: if compromising { "toggle toggle-error mt-0.5" } else { "toggle toggle-primary mt-0.5" },
                            aria_describedby: "compromised-switch-hint",
                            checked: compromising,
                            disabled: saving(),
                            onchange: move |e| {
                                haptic(Haptic::Toggle(e.checked()));
                                compromise.set(e.checked());
                            },
                        }
                    }
                    div { id: "compromised-details", aria_live: "polite", class: "flex flex-col gap-2 text-sm text-base-content/70",
                        if compromising {
                            p { {tid!("compromised-body")} }
                            if has_recovery_key {
                                p { {tid!("compromised-recovery-note")} }
                            }
                        }
                    }
                    }
                    SheetFooter {
                        on_cancel: move |_| if !saving() { on_close.call(()) },
                        button {
                            id: "change-password-submit",
                            r#type: "submit",
                            class: if compromising { "btn btn-error" } else { "btn btn-primary" },
                            disabled: saving(),
                            if saving() {
                                span { class: "loading loading-spinner loading-sm", role: "status", aria_label: tid!("loading") }
                                {tid!("change-password-submitting")}
                            } else if compromising {
                                {tid!("compromised-submit")}
                            } else {
                                {tid!("change-password-submit")}
                            }
                        }
                    }
                }
            }
            div { class: "modal-backdrop", onclick: move |_| if !saving() { on_close.call(()) } }
        }
    }
}

/// After a compromise rotation: the replacement recovery key, shown once, in effect at once from a
/// trusted session, else 72 hours later (key-replacement.md §4.2).
#[component]
pub(crate) fn NewRecoveryKeySheet(key_text: String, email: String, on_close: EventHandler<()>) -> Element {
    crate::common::use_modal_focus("new-recovery-key-sheet");
    rsx! {
        div {
            id: "new-recovery-key-sheet",
            class: "modal modal-open modal-bottom sm:modal-middle",
            "data-sheet-locked": "true",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "new-recovery-key-title",
            tabindex: "-1",
            div { class: "modal-box max-w-md p-0 flex flex-col",
                SheetBar {
                    h2 { id: "new-recovery-key-title", class: SHEET_TITLE, {tid!("recovery-key-title")} }
                }
                div { class: "flex-1 overflow-y-auto flex flex-col gap-3 px-5 pt-1 pb-4",
                    p { class: "text-sm", {tid!("compromised-new-key")} }
                    crate::auth::recovery_ui::KeyDisplay { key_text, email }
                }
                SheetFooter {
                    button { id: "new-recovery-key-done", r#type: "button", class: "btn btn-primary", onclick: move |_| on_close.call(()), {tid!("recovery-key-next")} }
                }
            }
            // Inert: Android back, Escape and a drag click it and the key stays on screen. Without
            // it back fell through to the page under the sheet (navigation_sync.rs).
            div { class: "modal-backdrop" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_form_checks_length_then_confirmation() {
        assert_eq!(change_password_error("short", "short"), Some("error-password-too-short"));
        assert_eq!(change_password_error("long enough pass", "long enough pasS"), Some("change-password-mismatch"));
        assert_eq!(change_password_error("long enough pass", "long enough pass"), None);
    }

    #[component]
    fn Card(account: Account, state: LocalStorageState) -> Element {
        crate::i18n::use_test_i18n();
        use_context_provider(|| Signal::new(state.clone()));
        use_context_provider(|| Signal::new(None::<[u8; 32]>));
        rsx! {
            SecurityCard { account, on_erase: |_| {} }
        }
    }

    /// Backlog 0.124: a write refused with `ACCOUNT_KEY_CHANGED` that re-reads a rewound account
    /// hands it to the card, which points to Erase this device without waiting for the next start.
    #[test]
    fn a_rewound_account_a_refused_write_read_points_to_erasing_this_device() {
        use crate::auth::account_key::{settled_account, Reconciled};
        let id = uuid::Uuid::from_u128(7);
        let read_before = Account { id, amk_epoch: 3, key_lifecycle: true, ..Default::default() };
        let served = Account { amk_epoch: 2, ..read_before.clone() };
        let state = LocalStorageState {
            account_faults: [(id, shared::time::DateTime::now_utc().unix_secs() - 2 * 86_400)].into(),
            amk_epoch_pins: [(id, 3)].into(),
            ..Default::default()
        };
        let account = settled_account(served, &Reconciled::Rewound).unwrap_or(read_before);
        let mut dom = dioxus::dioxus_core::VirtualDom::new_with_props(Card, CardProps { account, state });
        let shown = crate::common::test_dom::texts(&dom.rebuild_to_vec());
        assert!(shown.iter().any(|t| t == "Erase this device"), "{shown:?}");
    }

    /// Backlog 0.123: a keypair fault, served at the pinned epoch, offers to replace the keys after a
    /// day and waits before.
    #[test]
    fn a_keypair_fault_offers_to_replace_the_keys_after_a_day() {
        let id = uuid::Uuid::from_u128(7);
        let account = Account { id, amk_epoch: 1, key_lifecycle: true, ..Default::default() };
        let shown = |age: i64| {
            let state = LocalStorageState {
                account_faults: [(id, shared::time::DateTime::now_utc().unix_secs() - age)].into(),
                amk_epoch_pins: [(id, 1)].into(),
                ..Default::default()
            };
            let mut dom = dioxus::dioxus_core::VirtualDom::new_with_props(Card, CardProps { account: account.clone(), state });
            crate::common::test_dom::texts(&dom.rebuild_to_vec())
        };
        let later = shown(2 * 86_400);
        assert!(later.iter().any(|t| t == "Replace keys") && !later.iter().any(|t| t == "Erase this device"), "{later:?}");
        let before = shown(3_600);
        assert!(before.iter().any(|t| t == "Waiting") && !before.iter().any(|t| t == "Replace keys"), "{before:?}");
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn its_keys_exist_in_the_fallback_locale() {
        let known = crate::i18n::locale_ids(crate::i18n::FALLBACK);
        assert!(known.contains("change-password-mismatch"));
    }
}
