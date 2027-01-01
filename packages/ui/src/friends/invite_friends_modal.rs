use dioxus::prelude::*;
use crate::tid;
use shared::{Account, Friend};
use uuid::Uuid;

use super::friend_checklist::FriendChecklist;
use super::friends_service::{get_pinned_friends, invite_each, invitee_emails, sender, Invitee, Unsent};
use crate::common::{error_message, use_switch_tab, DockTab, Flash, LocalStorageState, SheetBar, SheetFooter, SHEET_TITLE};

#[derive(PartialEq, Props, Clone)]
pub struct InviteFriendsModalProps {
    pub project_id: Uuid,
    pub project_key: [u8; 32],
    pub on_close: EventHandler<()>,
    /// Friends ticked on open, with the participant each was created as: "Invite again" after a
    /// create or edit whose invitations did not go out.
    #[props(default)]
    pub preselected: Vec<Invitee>,
}

/// Picks friends to hand this project's key to. Every friend with a public key is a checkbox; the
/// key is boxed to each one on this device and the server only ever stores the boxes.
#[component]
pub fn InviteFriendsModal(props: InviteFriendsModalProps) -> Element {
    crate::common::use_modal_focus("invite-friends-modal");
    let auth_ctx = use_context::<Signal<Option<Account>>>();
    let account_key = use_context::<Signal<Option<[u8; 32]>>>();
    let mut flash = use_context::<Signal<Option<Flash>>>();
    let ls_ctx = use_context::<Signal<LocalStorageState>>();
    let preselected = props.preselected.clone();
    let selected: Signal<Vec<Uuid>> =
        use_signal(|| preselected.iter().map(|i| i.friend.account_id).collect());
    let mut busy = use_signal(|| false);
    let mut error: Signal<Option<String>> = use_signal(|| None);

    let friends = use_resource(move || async move { get_pinned_friends(ls_ctx).await.map(|(v, _)| v.friends) });

    let from = auth_ctx().zip(account_key()).and_then(|(a, k)| sender(&a, &k, &ls_ctx.peek()));
    let project_id = props.project_id;
    let project_key = props.project_key;
    let on_close = props.on_close;
    let switch = use_switch_tab();

    let on_invite = move |_| {
        if from.is_none() {
            error.set(Some(tid!("friends-no-account-key")));
            return;
        }
        let chosen: Vec<Invitee> = friends
            .read()
            .as_ref()
            .and_then(|r| r.as_ref().ok())
            .map(|all| {
                all.iter()
                    .filter(|f| selected().contains(&f.account_id))
                    .map(|f| {
                        let before = preselected.iter().find(|i| i.friend.account_id == f.account_id);
                        Invitee { friend: f.clone(), user_id: before.and_then(|i| i.user_id), participant: before.and_then(|i| i.participant) }
                    })
                    .collect()
            })
            .unwrap_or_default();
        if chosen.is_empty() {
            return;
        }
        spawn(async move {
            busy.set(true);
            error.set(None);
            let unsent = invite_each(ls_ctx, project_id, &chosen, from, &project_key).await;
            if unsent.is_empty() {
                flash.set(Some(Flash::ok(tid!("invite-sent", count: chosen.len()))));
                on_close.call(());
            } else {
                error.set(Some(unsent_message(&unsent)));
            }
            busy.set(false);
        });
    };

    rsx! {
        div {
            id: "invite-friends-modal",
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "invite-friends-title",
            tabindex: "-1",
            div { class: "modal-box p-0 flex flex-col",
                SheetBar { close_id: "invite-friends-close", task: true, on_close,
                    h2 { id: "invite-friends-title", class: SHEET_TITLE, {tid!("invite-friends-title")} }
                }
                div { class: "flex-1 overflow-y-auto px-5 pt-1 pb-4 flex flex-col gap-3",
                    p { class: "text-sm text-base-content/70", {tid!("invite-friends-hint")} }
                    if let Some(err) = error() {
                        div { role: "alert", class: "alert alert-error text-sm", "{err}" }
                    }
                    match &*friends.read() {
                        None => rsx! { div { class: "skeleton h-24 w-full", aria_hidden: "true" } },
                        Some(Err(e)) => rsx! {
                            div { role: "alert", class: "alert alert-error text-sm", {error_message(e)} }
                        },
                        Some(Ok(list)) if list.is_empty() => rsx! {
                            p { class: "text-sm text-base-content/70", {tid!("invite-friends-empty")} }
                            button {
                                id: "invite-friends-open",
                                r#type: "button",
                                class: "link link-primary text-sm self-start",
                                onclick: move |_| {
                                    on_close.call(());
                                    switch.call(DockTab::Friends);
                                },
                                {tid!("friends-title")}
                            }
                        },
                        Some(Ok(list)) => rsx! {
                            FriendChecklist { friends: list.clone(), selected, disabled: busy() }
                        },
                    }
                }
                SheetFooter {
                    on_cancel: on_close,
                    button {
                        id: "invite-friends-confirm",
                        r#type: "button",
                        class: "btn btn-primary",
                        disabled: busy() || selected().is_empty(),
                        onclick: on_invite,
                        if busy() {
                            span { class: "loading loading-spinner loading-sm", role: "status", aria_label: tid!("loading") }
                        }
                        {tid!("invite-friends-button")}
                    }
                }
            }
            div { class: "modal-backdrop", onclick: move |_| on_close.call(()) }
        }
    }
}

/// The "All friends" picker of the participant block: the same checklist, before the project
/// exists, so it hands the choice back instead of inviting.
#[derive(PartialEq, Props, Clone)]
pub struct FriendPickerModalProps {
    pub friends: Vec<Friend>,
    pub on_pick: EventHandler<Vec<Friend>>,
    pub on_close: EventHandler<()>,
}

#[component]
pub fn FriendPickerModal(props: FriendPickerModalProps) -> Element {
    crate::common::use_modal_focus("friend-picker-modal");
    let selected: Signal<Vec<Uuid>> = use_signal(Vec::new);
    let on_close = props.on_close;
    let on_pick = props.on_pick;
    let friends = props.friends.clone();

    rsx! {
        div {
            id: "friend-picker-modal",
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "friend-picker-title",
            tabindex: "-1",
            div { class: "modal-box p-0 flex flex-col",
                SheetBar { close_id: "friend-picker-close", task: true, on_close,
                    h2 { id: "friend-picker-title", class: SHEET_TITLE, {tid!("friend-picker-title")} }
                }
                div { class: "flex-1 overflow-y-auto px-5 pt-1 pb-4 flex flex-col gap-3",
                    p { class: "text-sm text-base-content/70", {tid!("invite-friends-hint")} }
                    if props.friends.is_empty() {
                        p { class: "text-sm text-base-content/70", {tid!("invite-friends-empty")} }
                    } else {
                        FriendChecklist { friends: props.friends.clone(), selected, disabled: false }
                    }
                }
                SheetFooter {
                    on_cancel: on_close,
                    button {
                        id: "friend-picker-confirm",
                        r#type: "button",
                        class: "btn btn-primary",
                        disabled: selected().is_empty(),
                        onclick: move |_| {
                            let chosen = friends.iter().filter(|f| selected().contains(&f.account_id)).cloned().collect();
                            on_pick.call(chosen);
                        },
                        {tid!("add")}
                    }
                }
            }
            div { class: "modal-backdrop", onclick: move |_| on_close.call(()) }
        }
    }
}

fn unsent_message(unsent: &Unsent) -> String {
    let failed = (!unsent.failed.is_empty()).then(|| tid!("invite-failed", emails: invitee_emails(&unsent.failed)));
    let waiting = (!unsent.waiting.is_empty()).then(|| tid!("invite-waiting", emails: invitee_emails(&unsent.waiting)));
    failed.into_iter().chain(waiting).collect::<Vec<_>>().join(" ")
}
