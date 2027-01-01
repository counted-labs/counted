use dioxus::prelude::*;
use shared::time::DateTime;
use shared::User;
use uuid::Uuid;

use super::shown::{self, ANNIVERSAIRE};
use crate::common::{
    haptic, initials, use_modal_focus, user_color_class, Avatar, AvatarGroup, Haptic, ListRow, RowTile, SheetBar, SizeClass,
    SHEET_TITLE,
};
use crate::decrypted::user_name_opt;
use crate::friends::invite_participant::sent_row;
use crate::friends::{use_member_friends, use_sent_invitations, MemberRelation};
use crate::icons::{CheckIcon, ClockIcon, ShareIcon, UserPlusIcon, ICON_INLINE};
use crate::tid;

type Shown = Option<(&'static str, u8)>;

pub fn label(id: &str, years: u8) -> String {
    if id == ANNIVERSAIRE {
        format!("{} · {years}", tid!("badge-anniversaire"))
    } else {
        tid!("badge-premiere-heure")
    }
}

pub fn fact(id: &str, years: u8) -> String {
    if id == ANNIVERSAIRE {
        tid!("badge-anniversaire-how", years: years as i64)
    } else {
        tid!("badge-premiere-heure-how")
    }
}

/// The project page's avatar group, made a button that opens the member sheet
/// (docs/plans/gamification.md §5).
#[component]
pub fn MembersButton(users: Vec<User>, encryption_key: [u8; 32], on_open: EventHandler<()>) -> Element {
    let count = users.len() as i64;
    // What leaves the count whole beside the statistics button on a 360 px phone.
    let max = if users.len() > 4 { 3 } else { 4 };
    rsx! {
        button {
            id: "members-button",
            r#type: "button",
            class: "row-press relative after:absolute after:-inset-y-1 after:inset-x-0 min-w-0 flex items-center gap-2 rounded-full bg-base-100 shadow-soft py-1 pl-1 pr-3.5",
            aria_haspopup: "dialog",
            onclick: move |_| {
                haptic(Haptic::Light);
                on_open.call(());
            },
            div { class: "shrink-0",
                AvatarGroup { users: users.clone(), encryption_key: Some(encryption_key), size: SizeClass::W7, max }
            }
            span { class: "truncate text-[0.8125rem] font-semibold", {tid!("move-members", count: count)} }
        }
    }
}

/// Names and, at most, the one badge each member chose to show, once both of the server's
/// signatures hold for that very membership. No amount; on another claimed member, where this
/// account stands with them: friends, request sent, Accept, or Add. Above the list, the two ways in
/// (docs/plans/members-add.md).
#[component]
pub fn MembersSheet(
    users: Vec<User>,
    project_id: Uuid,
    encryption_key: [u8; 32],
    me: Option<i32>,
    #[props(default)] pending: Vec<i32>,
    added: ReadSignal<u32>,
    #[props(default)] on_add: Option<EventHandler<()>>,
    #[props(default)] on_share: Option<EventHandler<()>>,
    on_close: EventHandler<()>,
) -> Element {
    use_modal_focus("members-sheet");
    let keys = use_resource(shown::keys);
    let mut opened = use_signal(|| Shown::None);
    let now = DateTime::now_utc().unix_secs();
    let keys_now = keys.read().clone().flatten();
    let friends = use_member_friends(project_id);
    let sent = use_sent_invitations(project_id, added);
    let account_key = use_context::<Signal<Option<[u8; 32]>>>();
    let invited: Vec<i32> = sent
        .read()
        .iter()
        .flatten()
        .filter_map(|s| sent_row(s, account_key().as_ref(), project_id, &encryption_key, &users))
        .collect();
    let rows: Vec<(User, String, Shown, Option<MemberRelation>)> = users
        .iter()
        .map(|u| {
            let badge = keys_now.as_ref().and_then(|k| shown::verified(k, u, project_id, &encryption_key, now));
            let relation = if u.claimed && Some(u.id) != me { friends.relation(u.id) } else { None };
            (u.clone(), user_name_opt(Some(&encryption_key), u), badge, relation)
        })
        .collect();
    let any_badge = rows.iter().any(|(_, _, b, _)| b.is_some());

    rsx! {
        div {
            id: "members-sheet",
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "members-sheet-title",
            tabindex: "-1",
            div { class: "modal-box max-w-md p-0 flex flex-col",
                SheetBar { close_id: "members-sheet-close", on_close: move |_| on_close.call(()),
                    h2 { id: "members-sheet-title", class: SHEET_TITLE, {tid!("members-title")} }
                }
                div { class: "flex-1 overflow-y-auto flex flex-col gap-4 px-5 pt-1 pb-6",
                    if on_add.is_some() || on_share.is_some() {
                        ul { class: "list-group", style: "--separator-inset: 3.75rem",
                            if let Some(on_add) = on_add {
                                ListRow {
                                    id: "members-add",
                                    title: tid!("members-add"),
                                    title_class: "font-semibold text-primary",
                                    onclick: move |_| {
                                        haptic(Haptic::Light);
                                        on_add.call(());
                                    },
                                    RowTile { tint: "bg-primary/15 text-primary", UserPlusIcon { size: 18 } }
                                }
                            }
                            if let Some(on_share) = on_share {
                                ListRow {
                                    id: "members-share",
                                    title: tid!("members-share-link"),
                                    onclick: move |_| {
                                        haptic(Haptic::Light);
                                        on_share.call(());
                                    },
                                    RowTile { tint: "bg-base-200", ShareIcon { size: 18 } }
                                }
                            }
                        }
                    }
                    ul { class: "list-group",
                        for (user , name , badge , relation) in rows {
                            li { key: "{user.id}", class: "flex items-center gap-3 px-4 py-2.5",
                                Avatar { initials: initials(&name), color_class: user_color_class(user.id).to_string(), size: SizeClass::W8 }
                                span { class: "flex-1 min-w-0 flex flex-wrap items-center gap-1.5",
                                    span { class: "break-words", "{name}" }
                                    if Some(user.id) == me {
                                        span { class: "badge badge-sm badge-soft", {tid!("participants-you-badge")} }
                                    }
                                    if invited.contains(&user.id) && !user.claimed {
                                        span { id: "member-invited-{user.id}", class: "badge badge-sm badge-ghost gap-1 text-base-content/70",
                                            ClockIcon { size: 14 }
                                            {tid!("participants-invited-badge")}
                                        }
                                    }
                                    if pending.contains(&user.id) {
                                        span { id: "member-pending-{user.id}", class: "badge badge-sm badge-ghost gap-1 text-base-content/70",
                                            ClockIcon { size: 14 }
                                            {tid!("expense-pending")}
                                        }
                                    }
                                    if let Some((id , years)) = badge {
                                        button {
                                            id: "member-badge-{user.id}",
                                            r#type: "button",
                                            class: "badge badge-sm badge-soft badge-primary relative after:absolute after:-inset-3",
                                            aria_haspopup: "dialog",
                                            onclick: move |_| {
                                                haptic(Haptic::Light);
                                                opened.set(Some((id, years)));
                                            },
                                            {label(id, years)}
                                        }
                                    }
                                }
                                match relation {
                                    Some(MemberRelation::Friend) => rsx! {
                                        span { id: "member-friend-{user.id}", class: "badge badge-soft badge-success gap-1 shrink-0",
                                            CheckIcon { size: 14 }
                                            {tid!("friends-status-friend")}
                                        }
                                    },
                                    Some(MemberRelation::Sent) => rsx! {
                                        span { id: "member-sent-{user.id}", class: "badge badge-ghost gap-1 shrink-0 text-base-content/70",
                                            ClockIcon { size: 14 }
                                            {tid!("friends-status-sent")}
                                        }
                                    },
                                    Some(MemberRelation::Incoming(request_id)) => rsx! {
                                        button {
                                            id: "member-accept-friend-{user.id}",
                                            r#type: "button",
                                            class: "btn btn-sm btn-primary rounded-full shrink-0 relative after:absolute after:-inset-1.5",
                                            aria_label: tid!("friends-accept-label", email: name.clone()),
                                            onclick: move |_| {
                                                haptic(Haptic::Light);
                                                friends.accept(request_id);
                                            },
                                            {tid!("friends-accept")}
                                        }
                                    },
                                    Some(MemberRelation::Addable) => rsx! {
                                        button {
                                            id: "member-add-friend-{user.id}",
                                            r#type: "button",
                                            class: "btn btn-sm btn-soft btn-primary rounded-full gap-1 shrink-0 relative after:absolute after:-inset-1.5",
                                            aria_label: format!("{}, {name}", tid!("friends-add-from-project")),
                                            onclick: move |_| {
                                                haptic(Haptic::Light);
                                                friends.add(user.id, name.clone());
                                            },
                                            UserPlusIcon { size: ICON_INLINE }
                                            {tid!("members-add-friend")}
                                        }
                                    },
                                    None => rsx! {},
                                }
                            }
                        }
                    }
                    if any_badge {
                        p { class: "text-xs text-base-content/60 px-1", {tid!("members-hint")} }
                    }
                }
            }
            div { class: "modal-backdrop", onclick: move |_| on_close.call(()) }
            if let Some((id , years)) = opened() {
                ShownBadgeSheet { id, years, on_close: move |_| opened.set(None) }
            }
        }
    }
}

#[component]
fn ShownBadgeSheet(id: &'static str, years: u8, on_close: EventHandler<()>) -> Element {
    use_modal_focus("shown-badge-sheet");
    let title = if id == ANNIVERSAIRE { tid!("badge-anniversaire") } else { tid!("badge-premiere-heure") };
    let fact = fact(id, years);
    rsx! {
        div {
            id: "shown-badge-sheet",
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "shown-badge-sheet-title",
            tabindex: "-1",
            div { class: "modal-box max-w-md p-0 flex flex-col",
                SheetBar { close_id: "shown-badge-sheet-close", on_close: move |_| on_close.call(()),
                    h2 { id: "shown-badge-sheet-title", class: SHEET_TITLE, "{title}" }
                }
                div { class: "flex flex-col gap-2 px-5 pt-1 pb-6",
                    p { id: "shown-badge-fact", class: "font-semibold", "{fact}" }
                    p { class: "text-sm text-base-content/70", {tid!("badge-shown-note")} }
                }
            }
            div { class: "modal-backdrop", onclick: move |_| on_close.call(()) }
        }
    }
}
