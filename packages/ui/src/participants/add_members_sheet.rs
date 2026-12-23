use dioxus::prelude::*;
use uuid::Uuid;

use super::participant_add::use_add_members;
use super::participants_service::DraftParticipant;
use super::{use_friend_list, ParticipantsEditor};
use crate::common::{use_modal_focus, DiscardConfirm, SheetBar, SheetFooter, SHEET_TITLE};
use crate::friends::{use_member_friends, use_sent_invitations};
use crate::tid;

/// "Ajouter" from the Membres sheet and the menu's Inviter tile (docs/plans/members-add.md): the
/// participant block of Nouveau projet and Modifier le projet, saved on its own.
#[component]
pub fn AddMembersSheet(
    project_id: Uuid,
    encryption_key: [u8; 32],
    project_name: String,
    taken: Vec<String>,
    on_close: EventHandler<()>,
    on_added: EventHandler<usize>,
) -> Element {
    use_modal_focus("add-members-sheet");
    let drafts: Signal<Vec<DraftParticipant>> = use_signal(Vec::new);
    let friend_list = use_friend_list();
    let member_friends = use_member_friends(project_id);
    let sent = use_sent_invitations(project_id, use_signal(|| 0).into());
    let adding = use_add_members(project_id, encryption_key);
    let is_online = use_context::<Signal<bool>>();
    let mut discarding = use_signal(|| false);

    let count = drafts.read().len();
    let dirty = count > 0;
    let busy = (adding.busy)();
    let mut request_close = move || {
        if dirty {
            discarding.set(true);
        } else {
            on_close.call(());
        }
    };
    let present: Vec<Uuid> = member_friends
        .friend_accounts()
        .into_iter()
        .chain(sent.read().iter().flatten().map(|s| s.to_account_id))
        .collect();

    rsx! {
        div {
            id: "add-members-sheet",
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            "data-sheet-dirty": if dirty { "true" },
            aria_modal: "true",
            aria_labelledby: "add-members-title",
            tabindex: "-1",
            div { class: "modal-box max-w-md p-0 flex flex-col",
                SheetBar { close_id: "add-members-close", task: true, on_close: move |_| request_close(),
                    h2 { id: "add-members-title", class: SHEET_TITLE, {tid!("members-add")} }
                }
                div { class: "flex-1 overflow-y-auto px-5 pt-1 pb-4 flex flex-col gap-2",
                    if !is_online() {
                        div { id: "add-members-offline", role: "status", class: "alert alert-warning alert-soft text-sm", {tid!("offline-banner")} }
                    }
                    ParticipantsEditor {
                        drafts,
                        taken: taken.clone(),
                        friends: friend_list.friends.clone(),
                        signed_in: friend_list.signed_in,
                        id_prefix: "add-members",
                        present,
                    }
                    if let Some(msg) = (adding.error)() {
                        div { id: "add-members-error", role: "alert", class: "alert alert-error text-sm", "{msg}" }
                    }
                }
                SheetFooter { on_cancel: move |_| request_close(),
                    button {
                        id: "add-members-confirm",
                        r#type: "button",
                        class: "btn btn-primary",
                        disabled: busy || count == 0 || !is_online(),
                        onclick: move |_| adding.save(drafts, project_name.clone(), on_added),
                        if busy {
                            span { class: "loading loading-spinner loading-sm", role: "status", aria_label: tid!("loading") }
                        }
                        if count > 0 {
                            {tid!("members-add-confirm", count: count as i64)}
                        } else {
                            {tid!("members-add")}
                        }
                    }
                }
            }
            div { class: "modal-backdrop", onclick: move |_| request_close() }
        }
        if discarding() {
            DiscardConfirm {
                on_keep: move |_| discarding.set(false),
                on_discard: move |_| {
                    discarding.set(false);
                    on_close.call(());
                },
            }
        }
    }
}
