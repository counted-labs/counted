use dioxus::prelude::*;


use super::friend_qr::FriendQr;
use super::friend_qr_read::QrCheck;
use super::use_friend_qr_read::use_friend_qr_read;
use super::friend_projects::{leading, SharedProject};
use super::friends_service::{FriendRow, RequestRow};
use super::person::{account_color, clue_text, person_initials, Address, PersonAvatar, PersonText, SharedProjectsList};
use super::shown_name::shown_name;
use super::use_friends::Friends;
use crate::common::{haptic, Avatar, Haptic, LEAD_AND_TEXT, SheetBar, SheetFooter, SizeClass, SHEET_TITLE};
use crate::icons::{CameraIcon, CheckIcon, QrCodeIcon, SendIcon, UserMinusIcon, ICON_HEADER};
use crate::route::Route;
use crate::tid;

/// A content sheet for the friends pages. The title wraps instead of truncating: an address cut at
/// its domain is how a lookalike account would pass. `address` is the one of the person `title` names.
#[component]
pub fn FriendsSheet(id: &'static str, title: String, #[props(default)] address: Option<String>, on_close: EventHandler<()>, children: Element) -> Element {
    crate::common::use_modal_focus(id);
    rsx! {
        div {
            id,
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "{id}-title",
            tabindex: "-1",
            div { class: "modal-box max-w-md p-0 flex flex-col",
                SheetBar { close_id: "{id}-close", on_close,
                    h2 { id: "{id}-title", tabindex: "-1", class: "flex-1 min-w-0 wrap-anywhere font-bold text-lg font-display sheet-bar-title", Address { email: title } }
                }
                div { class: "flex-1 overflow-y-auto flex flex-col gap-4 px-5 pt-1 pb-6 wrap-anywhere hyphens-auto [&_.btn]:h-auto [&_.btn]:min-h-11 [&_.btn]:py-2",
                    if let Some(email) = address {
                        p { class: "text-sm text-base-content/70 -mt-2", Address { email } }
                    }
                    {children}
                }
            }
            div { class: "modal-backdrop", onclick: move |_| on_close.call(()) }
        }
    }
}

/// A safety code large enough to read aloud, each group read as letters: the 80-bit code's four
/// groups on one line, the 128-bit code's five (SPEC 9.2) wrapping where the screen is narrow.
#[component]
pub fn SafetyCode(code: String, #[props(default)] changed: bool) -> Element {
    let groups: Vec<String> = code.split([' ', '-']).filter(|g| !g.is_empty()).map(str::to_string).collect();
    let tint = if changed { "bg-error/10" } else { "bg-base-200" };
    rsx! {
        div { class: "flex flex-wrap justify-center gap-x-3 gap-y-1 rounded-box px-3 py-4 font-mono font-semibold text-xl tracking-wider hyphens-none {tint}",
            for group in groups {
                span { aria_label: group.chars().map(String::from).collect::<Vec<_>>().join(" "), "{group}" }
            }
        }
    }
}

/// One friend: the code to compare, or why there is none; a changed key, with "The code matches"
/// only when comparing can prove something. Takes the row by value: the code shown and the key
/// `trust_new_key` pins come from the same row, never from a newer load. `on_verified` answers false
/// when the pin moved off the key this row shows: the sheet then closes rather than show a mark it
/// did not set.
#[component]
pub fn FriendSheet(
    row: FriendRow,
    #[props(default)] shared: Vec<SharedProject>,
    busy: bool,
    on_close: EventHandler<()>,
    on_remove: EventHandler<FriendRow>,
    on_trust: EventHandler<FriendRow>,
    on_verified: Callback<(FriendRow, bool), bool>,
) -> Element {
    let mut qr_open = use_signal(|| false);
    let qr_read = use_friend_qr_read();
    let mut marked = use_signal(|| None::<bool>);
    let verified = marked().unwrap_or(row.verified);
    let remove_row = row.clone();
    let remove = move |_| on_remove.call(remove_row.clone());

    if row.unsigned {
        return rsx! {
            FriendsSheet { id: "friend-sheet", title: tid!("friends-kem-changed-title"), on_close,
                p { class: "flex", PersonText { name: row.name.clone(), email: row.email.clone() } }
                div { id: "friend-unsigned", role: "alert", class: "alert alert-error alert-soft text-sm", {tid!("friends-key-unsigned-body")} }
                button { id: "friend-remove", r#type: "button", class: "btn btn-ghost text-error", disabled: busy, onclick: remove, {tid!("friends-remove-row")} }
            }
        };
    }

    if row.kem_only_change() {
        return rsx! {
            FriendsSheet { id: "friend-sheet", title: tid!("friends-kem-changed-title"), on_close,
                p { class: "flex", PersonText { name: row.name.clone(), email: row.email.clone() } }
                div { role: "alert", class: "alert alert-error alert-soft text-sm", {tid!("friends-kem-changed-body")} }
                p { class: "text-sm text-base-content/70", {tid!("friends-kem-changed-hint")} }
                button { id: "friend-remove", r#type: "button", class: "btn btn-ghost text-error", disabled: busy, onclick: remove, {tid!("friends-remove-row")} }
            }
        };
    }

    if row.key_changed {
        let trusted = row.clone();
        let title = if row.verified { tid!("friends-compare-again") } else { tid!("friends-code-changed-row") };
        return rsx! {
            FriendsSheet { id: "friend-sheet", title, on_close,
                p { class: "flex", PersonText { name: row.name.clone(), email: row.email.clone() } }
                if let Some(code) = row.new_fingerprint() {
                    div { class: "flex flex-col gap-1.5",
                        span { class: "text-sm font-medium text-base-content/70", {tid!("friends-new-code")} }
                        SafetyCode { code, changed: true }
                    }
                }
                p { class: "text-sm text-base-content/70", {tid!("friends-key-changed-hint-short")} }
                if row.new_fingerprint().is_some() {
                    button {
                        id: "friend-trust",
                        r#type: "button",
                        class: "btn",
                        disabled: busy,
                        onclick: move |_| {
                            on_trust.call(trusted.clone());
                            on_close.call(());
                        },
                        {tid!("friends-code-matches")}
                    }
                }
                button { id: "friend-remove", r#type: "button", class: "btn btn-ghost text-error", disabled: busy, onclick: remove, {tid!("friends-remove-row")} }
            }
        };
    }

    rsx! {
        FriendsSheet { id: "friend-sheet", title: row.shown().to_string(), address: row.name.is_some().then(|| row.email.clone()), on_close,
            SharedProjectsList { shared, name: row.name.clone() }
            match row.fingerprint.clone() {
                Some(code) => rsx! {
                    div { class: "flex flex-col gap-1.5",
                        span { class: "text-sm font-medium text-base-content/70", {tid!("friends-their-code")} }
                        SafetyCode { code }
                    }
                    if let Some(text) = row.qr.clone() {
                        if qr_open() {
                            FriendQr { text: text.clone() }
                        }
                        button {
                            id: "friend-qr-toggle",
                            r#type: "button",
                            class: "btn btn-ghost justify-start text-left",
                            aria_expanded: qr_open(),
                            onclick: move |_| {
                                haptic(Haptic::Light);
                                qr_open.toggle();
                            },
                            span { class: "shrink-0", QrCodeIcon { size: ICON_HEADER } }
                            {tid!("friends-qr")}
                        }
                        if qr_read.available() {
                            button {
                                id: "friend-qr-scan",
                                r#type: "button",
                                class: "btn btn-ghost justify-start text-left",
                                disabled: qr_read.busy(),
                                aria_busy: qr_read.busy(),
                                onclick: move |_| qr_read.start.call(text.clone()),
                                if qr_read.busy() {
                                    span { class: "loading loading-spinner loading-sm" }
                                } else {
                                    span { class: "shrink-0", CameraIcon { size: ICON_HEADER } }
                                }
                                {tid!("friends-qr-scan")}
                            }
                        }
                        match (qr_read.outcome)() {
                            Some(QrCheck::Match) => rsx! {
                                div { id: "friend-qr-match", role: "status", class: "alert alert-success alert-soft text-sm",
                                    CheckIcon { size: ICON_HEADER }
                                    span { {tid!("friends-qr-match")} }
                                }
                                if row.verifiable && !verified {
                                    button {
                                        id: "friend-qr-mark",
                                        r#type: "button",
                                        class: "btn btn-primary",
                                        disabled: busy,
                                        onclick: {
                                            let row = row.clone();
                                            move |_| {
                                                if on_verified.call((row.clone(), true)) {
                                                    marked.set(Some(true));
                                                } else {
                                                    on_close.call(());
                                                }
                                            }
                                        },
                                        {tid!("friends-qr-mark")}
                                    }
                                }
                            },
                            Some(QrCheck::Mismatch) => rsx! {
                                div { id: "friend-qr-mismatch", role: "alert", class: "alert alert-error alert-soft text-sm", {tid!("friends-qr-mismatch")} }
                            },
                            Some(QrCheck::NoCode) => rsx! {
                                div { id: "friend-qr-none", role: "status", class: "alert alert-warning alert-soft text-sm", {tid!("friends-qr-none")} }
                            },
                            None => rsx! {},
                        }
                    }
                    p { class: "text-sm text-base-content/70", {tid!("friends-code-compare-hint")} }
                    if row.verifiable {
                        label { class: "flex items-center gap-3 min-h-11 cursor-pointer", r#for: "friend-verified",
                            span { class: "flex-1 min-w-0 flex flex-col",
                                span { class: "font-medium", {tid!("friends-verified")} }
                                span { id: "friend-verified-hint", class: "text-sm text-base-content/70", {tid!("friends-verified-hint")} }
                            }
                            input {
                                id: "friend-verified",
                                r#type: "checkbox",
                                role: "switch",
                                class: "toggle toggle-primary",
                                aria_describedby: "friend-verified-hint",
                                checked: verified,
                                disabled: busy,
                                onchange: {
                                    let row = row.clone();
                                    move |e: Event<FormData>| {
                                        haptic(Haptic::Toggle(e.checked()));
                                        if on_verified.call((row.clone(), e.checked())) {
                                            marked.set(Some(e.checked()));
                                        } else {
                                            on_close.call(());
                                        }
                                    }
                                },
                            }
                        }
                    }
                },
                None => rsx! {
                    p { class: "rounded-box bg-base-200 p-3 text-sm", {tid!("friends-no-key-hint")} }
                },
            }
            button {
                id: "friend-remove",
                r#type: "button",
                class: "btn btn-ghost text-error justify-start text-left",
                disabled: busy,
                onclick: remove,
                span { class: "shrink-0", UserMinusIcon { size: ICON_HEADER } }
                {tid!("friends-remove-row")}
            }
        }
    }
}

#[component]
pub fn OwnCodeSheet(code: String, on_close: EventHandler<()>) -> Element {
    rsx! {
        FriendsSheet { id: "own-code-sheet", title: tid!("friends-own-code"), on_close,
            SafetyCode { code }
            p { class: "text-sm text-base-content/70", {tid!("friends-own-code-hint")} }
        }
    }
}

/// Adding by address, then the sent state in the same sheet. The server answers the same whether
/// or not the address has an account, and the sheet never says which.
#[component]
pub fn AddFriendSheet(friends: Friends, on_close: EventHandler<()>) -> Element {
    crate::common::use_modal_focus("add-friend-sheet");
    let mut email = friends.email;
    let mut sent_to = friends.sent_to;
    let invite_mail = friends.current().is_some_and(|lists| lists.invite_mail);
    let mut close = move || {
        sent_to.set(None);
        on_close.call(());
    };

    rsx! {
        div {
            id: "add-friend-sheet",
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "add-friend-title",
            tabindex: "-1",
            div { class: "modal-box max-w-md p-0 flex flex-col",
                if let Some(sent) = sent_to() {
                    SheetBar { close_id: "add-friend-close", on_close: move |_| close() }
                    div { id: "friend-request-sent", role: "status", class: "flex flex-col items-center gap-3 px-6 pb-6 text-center",
                        span { class: "size-16 rounded-2xl grid place-items-center bg-primary/10 text-secondary-content", CheckIcon { size: 32 } }
                        h2 { id: "add-friend-title", class: "font-display font-bold text-lg", {tid!("friends-request-sent")} }
                        bdi { class: "text-sm text-base-content/70 break-all", "{sent}" }
                        match (friends.sent_mail)() {
                            Some(true) => rsx! { p { id: "friend-sent-mail", class: "text-sm text-base-content/70", {tid!("friends-sent-mail-hint")} } },
                            Some(false) => rsx! { p { id: "friend-sent-private", class: "text-sm text-base-content/70", {tid!("friends-sent-private-hint")} } },
                            None => rsx! {},
                        }
                        p { class: "text-sm text-base-content/70", {tid!("friends-sent-hint")} }
                        button {
                            id: "friend-notify",
                            r#type: "button",
                            class: "btn btn-primary w-full",
                            onclick: move |_| friends.notify(sent.clone()),
                            SendIcon { size: ICON_HEADER }
                            {tid!("friends-notify")}
                        }
                        button { id: "friend-add-another", r#type: "button", class: "btn w-full", onclick: move |_| friends.add_another(), {tid!("friends-add-another")} }
                    }
                } else {
                    SheetBar {
                        close_id: "add-friend-close",
                        task: true,
                        on_close: move |_| close(),
                        h2 { id: "add-friend-title", class: SHEET_TITLE, {tid!("friends-add-title")} }
                    }
                    form {
                        id: "add-friend-form",
                        class: "flex flex-col flex-1 min-h-0",
                        onsubmit: move |e| {
                            e.prevent_default();
                            friends.add_by_email();
                        },
                        div { class: "flex-1 overflow-y-auto px-5 pt-1 pb-4 flex flex-col gap-3",
                        label { class: "flex flex-col gap-1.5", r#for: "friend-email",
                            span { class: "text-sm font-medium text-base-content/70", {tid!("field-email")} }
                            input {
                                id: "friend-email",
                                r#type: "email",
                                class: "input w-full",
                                inputmode: "email",
                                autocapitalize: "off",
                                autocorrect: "off",
                                spellcheck: "false",
                                autocomplete: "off",
                                autofocus: true,
                                required: true,
                                placeholder: tid!("field-email-placeholder"),
                                value: "{email}",
                                oninput: move |e| email.set(e.value()),
                            }
                        }
                        if let Some((name, email)) = friends.own_identity() {
                            p { id: "friend-add-shares", class: "text-sm text-base-content/70 wrap-anywhere",
                                match shown_name(&name) {
                                    Some(name) => rsx! { {tid!("friends-add-shares", name: name, email: email)} },
                                    None => rsx! { {tid!("name-not-shown")} },
                                }
                            }
                        }
                        if invite_mail {
                            label { class: "flex items-center gap-3 min-h-11 cursor-pointer", r#for: "friend-send-mail",
                                input {
                                    id: "friend-send-mail",
                                    r#type: "checkbox",
                                    class: "checkbox checkbox-primary",
                                    checked: (friends.send_mail)(),
                                    aria_describedby: "friend-send-mail-hint",
                                    onchange: move |e| friends.set_send_mail(e.checked()),
                                }
                                span { class: "text-sm font-medium", {tid!("friends-mail-checkbox")} }
                            }
                            p { id: "friend-send-mail-hint", class: "text-sm text-base-content/70",
                                {tid!("friends-mail-helper")}
                                " "
                                Link { to: Route::PrivacyPage {}, class: "link", {tid!("friends-mail-learn-more")} }
                            }
                        }
                        if let Some(err) = (friends.error)() {
                            p { role: "alert", class: "text-sm text-error", "{err}" }
                        }
                        }
                        SheetFooter {
                            on_cancel: move |_| close(),
                            button {
                                id: "friend-add",
                                r#type: "submit",
                                class: "btn btn-primary",
                                disabled: (friends.busy)() || email().trim().is_empty(),
                                {tid!("friends-send")}
                            }
                        }
                    }
                }
            }
            div { class: "modal-backdrop", onclick: move |_| close() }
        }
    }
}

/// An incoming request: who asks, opening their sheet, and Accept and Decline under it so the row
/// holds at large text sizes and in long languages.
#[component]
pub fn IncomingRow(
    req: RequestRow,
    #[props(default)] shared: Vec<SharedProject>,
    friends: Friends,
    on_open: EventHandler<RequestRow>,
) -> Element {
    let id = req.id;
    let busy = (friends.busy)();
    let hidden = format!("long-press-request-{id}");
    let (opened, held) = (req.clone(), req.clone());
    let who = req.named_address();
    let badge = if req.name.is_some() { shared.len() } else { 0 };
    rsx! {
        li { class: "request-row flex flex-col",
            button {
                r#type: "button",
                "data-long-press": hidden.clone(),
                class: "row-press flex w-full min-h-11 px-4 pt-3 pb-2 text-left",
                aria_haspopup: "dialog",
                onclick: move |_| {
                    haptic(Haptic::Light);
                    on_open.call(opened.clone());
                },
                span { class: LEAD_AND_TEXT,
                    PersonAvatar { name: req.name.clone(), email: req.email.clone(), color: account_color(id), shared: badge }
                    PersonText { name: req.name.clone(), email: req.email.clone(), clue: leading(&shared).map(clue_text) }
                }
            }
            div { class: "flex flex-wrap gap-x-2 gap-y-3 pl-[clamp(1rem,100vw-15.75rem,4.25rem)] pr-4 pb-3",
                button {
                    r#type: "button",
                    class: "btn btn-primary btn-sm h-auto min-h-8 py-1",
                    aria_label: tid!("friends-accept-label", email: who.clone()),
                    disabled: busy,
                    onclick: move |_| friends.accept(id),
                    {tid!("friends-accept")}
                }
                button {
                    r#type: "button",
                    class: "btn btn-sm h-auto min-h-8 py-1",
                    aria_label: tid!("friends-decline-label", email: who),
                    disabled: busy,
                    onclick: move |_| friends.decline_or_withdraw(id),
                    {tid!("friends-decline")}
                }
            }
            button {
                id: hidden,
                r#type: "button",
                hidden: true,
                tabindex: "-1",
                onclick: move |_| {
                    crate::common::haptic(crate::common::Haptic::Medium);
                    on_open.call(held.clone());
                },
            }
        }
    }
}

pub fn changed_friend_avatar(row: &FriendRow) -> Element {
    rsx! {
        Avatar { initials: person_initials(row.name.as_deref(), &row.email), color_class: "bg-tile-red text-tile-red-content".to_string(), size: SizeClass::W10 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_dom::texts;
    use dioxus::dioxus_core::VirtualDom;
    use uuid::Uuid;

    #[component]
    fn Harness(row: FriendRow) -> Element {
        crate::i18n::use_test_i18n();
        rsx! {
            FriendSheet { row, busy: false, on_close: |_| {}, on_remove: |_| {}, on_trust: |_| {}, on_verified: |_| true }
        }
    }

    fn shown(row: FriendRow) -> Vec<String> {
        let mut dom = VirtualDom::new_with_props(Harness, HarnessProps { row });
        texts(&dom.rebuild_to_vec())
    }

    fn row(fingerprint: Option<&str>, key_changed: bool, new_key: Option<Vec<u8>>) -> FriendRow {
        FriendRow {
            id: Uuid::nil(),
            account_id: Uuid::nil(),
            email: "bob@x.io".into(),
            name: None,
            fingerprint: fingerprint.map(str::to_string),
            key_changed,
            new_key,
            new_kem_key: None,
            new_identity_key: None,
            unsigned: false,
            f2a_floor: false,
            verified: false,
            verifiable: false,
            qr: None,
            compared: None,
        }
    }

    /// Security review 2026-11-07 H1: trusting a changed key is offered only beside its new code.
    #[test]
    fn the_code_matches_is_offered_only_beside_the_new_code() {
        let (new_key, _) = crate::crypto::generate_keypair();
        let changed = row(None, true, Some(new_key));
        let code = changed.new_fingerprint().expect("a served key has a code");
        let shown = shown(changed);
        assert!(shown.iter().any(|t| t == "The code matches"), "{shown:?}");
        assert!(shown.iter().any(|t| code.split_whitespace().any(|group| t == group)), "{shown:?}");
    }

    /// D8: only the post-quantum half changed, which the code does not cover, so no comparison
    /// can vouch for it and the sheet offers removal only.
    #[test]
    fn a_kem_only_change_offers_no_trust() {
        let shown = shown(row(Some("ABCD EFGH IJKL MNOP"), true, None));
        assert!(shown.iter().any(|t| t == "Remove from my friends"), "{shown:?}");
        assert!(!shown.iter().any(|t| t == "The code matches"), "{shown:?}");
    }

    /// SPEC 9.2: keys the identity key does not sign are no comparison's to vouch for.
    #[test]
    fn keys_unsigned_by_the_identity_key_offer_removal_only() {
        let shown = shown(FriendRow { unsigned: true, ..row(None, true, None) });
        assert!(shown.iter().any(|t| t == "Their keys don’t match their code. Invitations with them stay blocked."), "{shown:?}");
        assert!(shown.iter().any(|t| t == "Remove from my friends"), "{shown:?}");
        assert!(!shown.iter().any(|t| t == "The code matches"), "{shown:?}");
    }

    /// SPEC 9.2: a friend marked Verified is compared again on any change of key, the code the
    /// same or not.
    #[test]
    fn a_verified_friend_held_is_compared_again() {
        let (new_key, _) = crate::crypto::generate_keypair();
        let shown = shown(FriendRow { verified: true, ..row(None, true, Some(new_key)) });
        assert!(shown.iter().any(|t| t == "Compare again"), "{shown:?}");
        assert!(shown.iter().any(|t| t == "The code matches"), "{shown:?}");
    }

    /// The opt-in mark sits beside the code once the record holds the friend's pin, never before.
    #[test]
    fn the_verified_mark_is_offered_beside_a_code_the_record_pins() {
        let settled = row(Some("ABCDE-FGHIJ-KLMNO-PQRST-UVWXYZ"), false, None);
        let shown = shown(FriendRow { verifiable: true, ..settled.clone() });
        assert!(shown.iter().any(|t| t == "Verified"), "{shown:?}");
        assert!(["ABCDE", "FGHIJ", "KLMNO", "PQRST", "UVWXYZ"].iter().all(|g| shown.iter().any(|t| t == g)), "five groups: {shown:?}");
        assert!(!self::shown(settled).iter().any(|t| t == "Verified"));
    }

    /// SPEC 9.2: the QR is offered on the friend's sheet, only with the 128-bit code it goes with.
    #[test]
    fn the_qr_is_offered_only_with_its_code() {
        let settled = row(Some("ABCDE-FGHIJ-KLMNO-PQRST-UVWXYZ"), false, None);
        assert!(!shown(settled.clone()).iter().any(|t| t == "QR code"));
        let shown = shown(FriendRow { qr: Some("COUNTED-FC1:AB".into()), ..settled });
        assert!(shown.iter().any(|t| t == "QR code"), "{shown:?}");
    }

    #[test]
    fn a_settled_friend_offers_no_trust() {
        let shown = shown(row(Some("ABCD EFGH IJKL MNOP"), false, None));
        assert!(!shown.iter().any(|t| t == "The code matches"), "{shown:?}");
    }
}
