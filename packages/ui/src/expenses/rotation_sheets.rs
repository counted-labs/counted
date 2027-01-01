use dioxus::prelude::*;
use shared::{Account, User};
use uuid::Uuid;

use crate::common::{copy_text, error_message, haptic, share_link_for, share_message, share_note, update_ls, whole_amount, Flash, Haptic, LocalStorageState, SheetBar, SheetFooter, SHEET_TITLE};
use crate::held_writes::{rotation_failed, RotationFailure};
use crate::decrypted::user_name;
use crate::icons::{CheckIcon, LockIcon, UsersIcon, ICON_HEADER, ICON_INLINE};
use crate::rotation_flow::{cached_claims, load_audience, names_and_others, rotate, short_link, Audience, ClaimsAtKeyChange, Removal, Rotated};
use crate::tid;

/// The key change, from the confirmation (artboard T8) to the new link (T9). `removee` is the
/// participant the rotation removes, or `None` for "Change the project key". `reset`: the reset of
/// the claims, the only key change a device with no usable claim secret makes (SPEC 8.5).
#[component]
pub fn ProjectRotation(
    project_id: Uuid,
    k1: [u8; 32],
    users: Vec<User>,
    removee: Option<i32>,
    #[props(default)] reset: bool,
    my_user_id: Option<i32>,
    on_close: EventHandler<()>,
    on_switched: EventHandler<[u8; 32]>,
) -> Element {
    let ls_ctx = use_context::<Signal<LocalStorageState>>();
    let auth_ctx = use_context::<Signal<Option<Account>>>();
    let account_key_ctx = use_context::<Signal<Option<[u8; 32]>>>();
    let mut busy = use_signal(|| false);
    let mut sealed = use_signal(|| 0usize);
    let mut error: Signal<Option<String>> = use_signal(|| None);
    let mut done: Signal<Option<Rotated>> = use_signal(|| None);
    let mut resetting = use_signal(|| reset);
    let rotation_id = use_hook(Uuid::new_v4);
    let reset_claims = use_callback(move |_| {
        haptic(Haptic::Light);
        resetting.set(true);
    });
    let claims = cached_claims(&ls_ctx.read(), project_id, &k1);
    let refused = match claims {
        ClaimsAtKeyChange::ResetOnly => Some(tid!("claims-reset-first")),
        ClaimsAtKeyChange::Refused => Some(tid!("fault-title")),
        ClaimsAtKeyChange::Unsynced => Some(tid!("claims-unsynced")),
        ClaimsAtKeyChange::Newer => Some(tid!("update-required-title")),
        ClaimsAtKeyChange::Restage(_) | ClaimsAtKeyChange::CarryPin(_) | ClaimsAtKeyChange::Fresh => None,
    }
    .filter(|_| !busy());
    let on_reset = (claims == ClaimsAtKeyChange::ResetOnly && removee.is_none()).then_some(reset_claims);

    let removal = removee.and_then(|id| users.iter().find(|u| u.id == id)).map(|u| Removal { user_id: u.id, name: user_name(&k1, u) });
    let audience_users = users.clone();
    let audience = use_resource(move || {
        let users = audience_users.clone();
        async move {
            let me = auth_ctx.peek().as_ref().map(|a| a.id).unwrap_or_default();
            load_audience(project_id, k1, users, me, removee).await.map_err(|e| error_message(&e))
        }
    });
    let loaded = audience.read().clone();
    let load_error = loaded.as_ref().and_then(|r| r.as_ref().err().cloned());

    let confirm_removal = removal.clone();
    let on_confirm = move |_| {
        let removal = confirm_removal.clone();
        let (Some(account), Some(account_key)) = (auth_ctx.peek().clone(), *account_key_ctx.peek()) else {
            error.set(Some(tid!("error-generic")));
            return;
        };
        busy.set(true);
        sealed.set(0);
        error.set(None);
        let reset = resetting();
        spawn(async move {
            match rotate(ls_ctx, project_id, k1, &account, account_key, my_user_id, removal, reset, rotation_id, move |n| sealed.set(n)).await {
                Ok(rotated) => {
                    if !crate::badges::award(crate::badges::CLE_CHANGEE) {
                        haptic(Haptic::Success);
                    }
                    on_switched.call(rotated.k2);
                    done.set(Some(rotated));
                }
                Err(e) => {
                    let mut failure = RotationFailure::Shown("error-generic");
                    update_ls(ls_ctx, |state| failure = rotation_failed(state, project_id, removee, reset, &e));
                    match failure {
                        RotationFailure::Queued { .. } => {
                            haptic(Haptic::Light);
                            on_close.call(());
                            return;
                        }
                        RotationFailure::Shown(_) => error.set(Some(crate::common::refusal_message(&e, crate::common::local_storage::reads_newer_format(&ls_ctx.peek(), project_id)))),
                    }
                }
            }
            busy.set(false);
        });
    };

    if let Some(rotated) = done() {
        return rsx! {
            NewLink {
                project_id,
                k2: rotated.k2,
                removed: removal.map(|r| r.name),
                boxed: rotated.boxed,
                by_link: loaded.and_then(Result::ok).map_or(0, |a| a.by_link.len()),
                on_close,
            }
        };
    }

    if resetting() {
        return rsx! {
            ResetClaimsSheet {
                audience: loaded.and_then(Result::ok),
                busy: busy(),
                sealed: sealed(),
                error: error().or(load_error),
                on_confirm,
                on_cancel: on_close,
            }
        };
    }

    rsx! {
        RotateSheet {
            removee: removal.map(|r| r.name),
            audience: loaded.and_then(Result::ok),
            busy: busy(),
            sealed: sealed(),
            error: error().or(load_error),
            refused,
            on_reset,
            on_confirm,
            on_cancel: on_close,
        }
    }
}

/// The new-link sheet of a key change in place under `k2`, seen landing or found landed later
/// (backlog 0.57), its link copied or shared.
#[component]
pub fn NewLink(project_id: Uuid, k2: [u8; 32], removed: Option<String>, boxed: usize, by_link: usize, on_close: EventHandler<()>) -> Element {
    let mut flash = use_context::<Signal<Option<Flash>>>();
    let link = share_link_for(project_id, &k2);
    let copy_link = link.clone();
    rsx! {
        NewLinkSheet {
            removed,
            boxed,
            by_link,
            link: short_link(&link),
            on_copy: move |_| {
                    let url = copy_link.clone();
                    spawn(async move {
                        if copy_text(&url).await {
                            flash.set(Some(Flash::ok(tid!("link-copied"))));
                        } else {
                            flash.set(Some(Flash::err(tid!("copy-link-failed"))));
                        }
                    });
                },
                on_share: move |_| {
                    let url = link.clone();
                    spawn(async move {
                        if share_message(&share_note(&url)).await {
                            return;
                        }
                        if copy_text(&url).await {
                            flash.set(Some(Flash::ok(tid!("link-copied"))));
                        } else {
                            flash.set(Some(Flash::err(tid!("copy-link-failed"))));
                        }
                    });
                },
            on_close,
        }
    }
}

/// Artboard T8: what changing the key does and who it reaches. No recipient checklist (D11).
/// `refused`: why this device makes no key change, with the reset of the claims where it applies.
#[component]
pub fn RotateSheet(
    removee: Option<String>,
    audience: Option<Audience>,
    busy: bool,
    sealed: usize,
    error: Option<String>,
    #[props(default)] refused: Option<String>,
    #[props(default)] on_reset: Option<EventHandler<()>>,
    on_confirm: EventHandler<()>,
    on_cancel: EventHandler<()>,
) -> Element {
    crate::common::use_modal_focus("rotate-sheet");
    let cancel = move |_| {
        if !busy {
            on_cancel.call(());
        }
    };
    let removing = removee.is_some();
    let (title, body, confirm) = match removee {
        Some(name) => (tid!("rotation-remove-title", name: name), tid!("rotation-remove-body"), tid!("rotation-confirm-remove")),
        None => (tid!("rotation-rotate-title"), tid!("rotation-rotate-body"), tid!("rotation-confirm-rotate")),
    };
    let waiting = audience.is_none() || refused.is_some();
    rsx! {
        div {
            id: "rotate-sheet",
            class: "modal modal-open modal-bottom sm:modal-middle",
            "data-sheet-locked": if busy { "true" },
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "rotate-sheet-title",
            aria_describedby: "rotate-sheet-body",
            tabindex: "-1",
            div { class: "modal-box max-w-md p-0 flex flex-col",
                SheetBar { close_id: "rotate-close", task: true, on_close: cancel,
                    h2 { id: "rotate-sheet-title", class: SHEET_TITLE, "{title}" }
                }
                div { class: "flex-1 overflow-y-auto flex flex-col gap-3 px-5 pt-1 pb-4",
                p { id: "rotate-sheet-body", class: "text-sm text-base-content/80 leading-snug", "{body}" }
                if let Some(why) = refused.clone() {
                    div { id: "rotate-refused", role: "alert", class: "alert alert-warning alert-soft text-sm flex flex-col items-stretch gap-2",
                        span { "{why}" }
                        if let Some(on_reset) = on_reset {
                            button {
                                id: "rotate-reset-claims",
                                r#type: "button",
                                class: "btn btn-sm btn-outline border-warning/50 bg-base-100",
                                onclick: move |_| on_reset.call(()),
                                UsersIcon { size: ICON_INLINE }
                                {tid!("claims-reset")}
                            }
                        }
                    }
                } else {
                    RotationStatus { audience, busy, sealed, error: error.clone() }
                }
                }
                SheetFooter {
                    on_cancel: cancel,
                    button {
                        id: "rotate-confirm",
                        r#type: "button",
                        class: if removing { "btn btn-error leading-tight" } else { "btn btn-primary leading-tight" },
                        disabled: busy || waiting,
                        onclick: move |_| {
                            if !busy && !waiting {
                                on_confirm.call(());
                            }
                        },
                        if busy {
                            span { class: "loading loading-spinner loading-sm" }
                        }
                        "{confirm}"
                    }
                }
            }
            div { class: "modal-backdrop", onclick: move |_| cancel(()) }
        }
    }
}

/// Who the new key reaches, the rows sealed so far and what failed, under a key change's sheet.
#[component]
fn RotationStatus(audience: Option<Audience>, busy: bool, sealed: usize, error: Option<String>) -> Element {
    rsx! {
        if let Some(a) = audience {
            div { class: "flex items-center gap-3 min-h-11",
                if a.boxed > 0 {
                    span { class: "size-8 shrink-0 rounded-full bg-secondary text-secondary-content flex items-center justify-center", aria_hidden: "true",
                        CheckIcon { size: ICON_INLINE }
                    }
                }
                p { id: "rotate-boxed", class: "flex-1 text-sm", {tid!("rotation-boxed", count: a.boxed as i64)} }
            }
            if !a.by_link.is_empty() {
                div { id: "rotate-by-link", class: "bg-base-200 rounded-box px-4 py-3 flex flex-col gap-1",
                    span { class: "text-xs font-semibold text-base-content/70", {tid!("rotation-by-link-title")} }
                    span { class: "text-sm", {names_and_others(&a.by_link)} }
                    span { class: "text-xs text-base-content/70 leading-snug", {tid!("rotation-by-link-hint")} }
                }
            }
        } else if error.is_none() {
            span { class: "loading loading-spinner loading-sm self-center", aria_label: tid!("loading") }
        }
        if busy && sealed > 0 {
            p { id: "rotate-sealed", role: "status", class: "flex items-center gap-2 text-sm text-base-content/70 tabular-nums",
                LockIcon { size: ICON_INLINE }
                span { {tid!("rotation-sealed", count: sealed as i64, shown: whole_amount(sealed as f64, ""))} }
            }
        }
        if let Some(msg) = error {
            div { role: "alert", class: "alert alert-error alert-soft text-sm", "{msg}" }
        }
    }
}

/// The reset of the claims (SPEC 8.5, backlog 25.65 (d)): a key change whose commit names the new
/// secret alone, so every tag is cleared and every member confirms their participant again.
#[component]
pub fn ResetClaimsSheet(
    audience: Option<Audience>,
    busy: bool,
    sealed: usize,
    error: Option<String>,
    on_confirm: EventHandler<()>,
    on_cancel: EventHandler<()>,
) -> Element {
    crate::common::use_modal_focus("reset-claims-sheet");
    let cancel = move |_| {
        if !busy {
            on_cancel.call(());
        }
    };
    let waiting = audience.is_none();
    rsx! {
        div {
            id: "reset-claims-sheet",
            class: "modal modal-open modal-bottom sm:modal-middle",
            "data-sheet-locked": if busy { "true" },
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "reset-claims-sheet-title",
            aria_describedby: "reset-claims-sheet-body",
            tabindex: "-1",
            div { class: "modal-box max-w-md p-0 flex flex-col",
                SheetBar { close_id: "reset-claims-close", task: true, on_close: cancel,
                    h2 { id: "reset-claims-sheet-title", class: SHEET_TITLE, {tid!("claims-reset-title")} }
                }
                div { class: "flex-1 overflow-y-auto flex flex-col gap-3 px-5 pt-1 pb-4",
                div { class: "flex items-center gap-3",
                    span { class: "size-11 shrink-0 rounded-full bg-warning/15 text-warning flex items-center justify-center", aria_hidden: "true",
                        UsersIcon { size: ICON_HEADER }
                    }
                    p { id: "reset-claims-sheet-body", class: "text-sm text-base-content/80 leading-snug", {tid!("claims-reset-body")} }
                }
                RotationStatus { audience, busy, sealed, error }
                }
                SheetFooter {
                    on_cancel: cancel,
                    button {
                        id: "reset-claims-confirm",
                        r#type: "button",
                        class: "btn btn-error leading-tight",
                        disabled: busy || waiting,
                        onclick: move |_| {
                            if !busy && !waiting {
                                on_confirm.call(());
                            }
                        },
                        if busy {
                            span { class: "loading loading-spinner loading-sm" }
                        }
                        {tid!("claims-reset")}
                    }
                }
            }
            div { class: "modal-backdrop", onclick: move |_| cancel(()) }
        }
    }
}

/// Artboard T9: the key is in place; the new link goes to the users without an account. Counts
/// only, never the names, so it reads the same for three people or thirty.
#[component]
pub fn NewLinkSheet(
    removed: Option<String>,
    boxed: usize,
    by_link: usize,
    link: String,
    on_copy: EventHandler<()>,
    on_share: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    crate::common::use_modal_focus("new-link-sheet");
    let changed = match removed {
        Some(name) => tid!("rotation-done-removed", name: name),
        None => tid!("rotation-done-rotated"),
    };
    let summary = format!("{changed} {}", tid!("rotation-done-boxed", count: boxed as i64));
    rsx! {
        div {
            id: "new-link-sheet",
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "new-link-sheet-title",
            tabindex: "-1",
            div { class: "modal-box max-w-md p-0 flex flex-col",
                SheetBar { close_id: "new-link-close", on_close,
                    h2 { id: "new-link-sheet-title", class: SHEET_TITLE, {tid!("rotation-done-title")} }
                }
                div { class: "flex-1 overflow-y-auto flex flex-col gap-4 px-5 pt-1 pb-6",
                div { class: "flex items-center gap-3",
                    span { class: "size-11 shrink-0 rounded-full bg-secondary text-secondary-content flex items-center justify-center", aria_hidden: "true",
                        CheckIcon { size: ICON_HEADER }
                    }
                    span { class: "text-sm text-base-content/70 leading-snug", "{summary}" }
                }
                div { class: "rounded-box border border-base-300 p-3 flex flex-col gap-2",
                    span { class: "text-xs font-semibold text-base-content/70", {tid!("rotation-new-link", count: by_link as i64)} }
                    span { class: "font-mono text-sm text-base-content/80 break-all", "{link}" }
                    div { class: "flex gap-2",
                        button { id: "new-link-copy", r#type: "button", class: "btn btn-outline border-base-300 flex-1", onclick: move |_| on_copy.call(()), {tid!("copy")} }
                        button { id: "new-link-share", r#type: "button", class: "btn btn-primary flex-1", onclick: move |_| on_share.call(()), {tid!("share-link")} }
                    }
                }
                div { role: "status", class: "alert alert-success alert-soft text-sm",
                    CheckIcon { size: ICON_INLINE }
                    span { {tid!("rotation-link-renewed")} }
                }
                }
            }
            div { class: "modal-backdrop", onclick: move |_| on_close.call(()) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_dom::{click, listener_ids, texts};
    use dioxus::dioxus_core::VirtualDom;
    use std::cell::RefCell;
    use std::rc::Rc;

    fn clean(m: &dioxus::dioxus_core::Mutations) -> Vec<String> {
        texts(m).into_iter().map(|t| t.replace(['\u{2068}', '\u{2069}'], "")).collect()
    }

    #[derive(Props, Clone, PartialEq)]
    struct RotateProps {
        removee: Option<String>,
        audience: Option<Audience>,
        sealed: Option<usize>,
        calls: Rc<RefCell<Vec<&'static str>>>,
    }

    #[component]
    fn RotateHarness(props: RotateProps) -> Element {
        crate::i18n::use_test_i18n();
        let log = |name: &'static str| {
            let calls = props.calls.clone();
            EventHandler::new(move |_: ()| calls.borrow_mut().push(name))
        };
        rsx! {
            RotateSheet { removee: props.removee.clone(), audience: props.audience.clone(), busy: props.sealed.is_some(), sealed: props.sealed.unwrap_or(0), error: None, on_confirm: log("confirm"), on_cancel: log("cancel") }
        }
    }

    fn rotate_sheet(removee: Option<&str>, audience: Option<Audience>) -> (Vec<String>, Vec<Vec<&'static str>>) {
        rotate_sheet_sealing(removee, audience, None)
    }

    fn rotate_sheet_sealing(removee: Option<&str>, audience: Option<Audience>, sealed: Option<usize>) -> (Vec<String>, Vec<Vec<&'static str>>) {
        let calls = Rc::new(RefCell::new(Vec::new()));
        let props = RotateProps { removee: removee.map(str::to_string), audience, sealed, calls: calls.clone() };
        let mut dom = VirtualDom::new_with_props(RotateHarness, props);
        let edits = dom.rebuild_to_vec();
        let mut runs = Vec::new();
        for id in listener_ids(&edits, "click") {
            calls.borrow_mut().clear();
            dom.runtime().handle_event("click", click(), id);
            runs.push(calls.borrow().clone());
        }
        (clean(&edits), runs)
    }

    fn names(n: usize) -> Vec<String> {
        ["Tom", "Sam", "Hugo"].into_iter().map(str::to_string).chain((3..n).map(|i| format!("P{i}"))).take(n).collect()
    }

    #[test]
    fn removing_someone_says_who_gets_the_key_and_who_gets_the_link() {
        let (text, runs) = rotate_sheet(Some("Léa"), Some(Audience { boxed: 3, by_link: names(30) }));
        for line in [
            "Remove Léa from the project?",
            "3 members will get the key automatically",
            "Tom, Sam, Hugo and 27 others",
            "Users you’ll need to send the new link to",
            "Remove and change the key",
        ] {
            assert!(text.iter().any(|t| t == line), "{line:?} in {text:?}");
        }
        assert!(!text.iter().any(|t| t.contains("P29")), "never every name");
        assert!(runs.contains(&vec!["confirm"]) && runs.contains(&vec!["cancel"]));
    }

    #[test]
    fn a_few_names_are_all_listed_and_none_hide_the_block() {
        let (text, _) = rotate_sheet(None, Some(Audience { boxed: 1, by_link: names(3) }));
        assert!(text.iter().any(|t| t == "Change the project key?"), "{text:?}");
        assert!(text.iter().any(|t| t == "1 member will get the key automatically"), "{text:?}");
        assert!(text.iter().any(|t| t == "Tom, Sam and Hugo"), "{text:?}");
        let (one, _) = rotate_sheet(None, Some(Audience { boxed: 0, by_link: names(1) }));
        assert!(one.iter().any(|t| t == "Tom"), "{one:?}");
        let (none, _) = rotate_sheet(None, Some(Audience { boxed: 2, by_link: vec![] }));
        assert!(!none.iter().any(|t| t == "Users you’ll need to send the new link to"), "{none:?}");
    }

    #[test]
    fn nothing_is_confirmed_before_the_audience_is_known() {
        let (_, runs) = rotate_sheet(Some("Léa"), None);
        assert!(!runs.iter().any(|r| r.contains(&"confirm")), "{runs:?}");
    }

    #[test]
    fn a_running_key_change_counts_the_rows_sealed_and_cannot_be_closed() {
        let audience = Some(Audience { boxed: 2, by_link: vec![] });
        let (text, runs) = rotate_sheet_sealing(None, audience.clone(), Some(1_200));
        assert!(text.iter().any(|t| t == "1 200 items re-encrypted"), "{text:?}");
        assert!(runs.iter().all(|r| r.is_empty()), "{runs:?}");
        let (one, _) = rotate_sheet_sealing(None, audience.clone(), Some(1));
        assert!(one.iter().any(|t| t == "1 item re-encrypted"), "{one:?}");
        let (starting, _) = rotate_sheet_sealing(None, audience.clone(), Some(0));
        assert!(!starting.iter().any(|t| t.contains("re-encrypted")), "{starting:?}");
        let (idle, _) = rotate_sheet(None, audience);
        assert!(!idle.iter().any(|t| t.contains("re-encrypted")), "{idle:?}");
    }

    #[derive(Props, Clone, PartialEq)]
    struct LinkProps {
        removed: Option<String>,
        boxed: usize,
        by_link: usize,
    }

    #[component]
    fn LinkHarness(props: LinkProps) -> Element {
        crate::i18n::use_test_i18n();
        rsx! {
            NewLinkSheet {
                removed: props.removed.clone(),
                boxed: props.boxed,
                by_link: props.by_link,
                link: "counted.fr/projects/8c1e…#k9Fq…",
                on_copy: |_| {},
                on_share: |_| {},
                on_close: |_| {},
            }
        }
    }

    fn link_sheet(removed: Option<&str>, boxed: usize, by_link: usize) -> Vec<String> {
        let mut dom = VirtualDom::new_with_props(LinkHarness, LinkProps { removed: removed.map(str::to_string), boxed, by_link });
        clean(&dom.rebuild_to_vec())
    }

    #[test]
    fn the_new_link_sheet_counts_and_scales_to_thirty() {
        let text = link_sheet(Some("Léa"), 3, 30);
        for line in [
            "Léa is no longer part of the project. 3 members got the key automatically.",
            "New link to send · 30 users without an account",
            "The link was renewed successfully.",
            "counted.fr/projects/8c1e…#k9Fq…",
        ] {
            assert!(text.iter().any(|t| t == line), "{line:?} in {text:?}");
        }
        let plain = link_sheet(None, 1, 1);
        assert!(plain.iter().any(|t| t == "The project key changed. 1 member got the key automatically."), "{plain:?}");
        assert!(plain.iter().any(|t| t == "New link to send · 1 user without an account"), "{plain:?}");
    }
}
