use dioxus::prelude::*;
use crate::tid;
use shared::Account;

use super::friend_sheets::{changed_friend_avatar, AddFriendSheet, FriendSheet, FriendsSheet, IncomingRow, OwnCodeSheet};
use super::friend_projects::Person;
use super::friends_service::{notify_address, FriendRow, OutgoingRow, RequestRow};
use super::person::{account_color, clue_text, PersonAvatar, PersonText, SharedProjectsList};
use super::use_friends::use_friends;
use crate::common::{
    email_initials, format_date, haptic, AppHeader, AuthResolved, Avatar, ConfirmModal, GroupedListSkeleton,
    Haptic, ListRow, SegmentThumb, PullToRefresh, RowTile, SizeClass,
};
use crate::expenses::project_actions_sheet::Row;
use crate::icons::{CloseIcon, SendIcon, ShieldIcon, UserPlusIcon, UsersIcon, ICON_HEADER};
use crate::projects::me_page::Wall;
use crate::route::Route;

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Friends,
    Requests,
}

#[derive(Clone, PartialEq)]
enum Open {
    Friend(FriendRow),
    OwnCode,
    Outgoing(OutgoingRow),
    Incoming(RequestRow),
}

/// Friends in two tabs (docs/plans/friends-settings-redesign.md, track B). A changed code sits above
/// the tabs, never behind one; every row opens on a tap, a long press being only a shortcut.
#[component]
pub fn FriendsPage() -> Element {
    let nav = use_navigator();
    let auth_ctx = use_context::<Signal<Option<Account>>>();
    let auth_resolved = use_context::<Signal<AuthResolved>>();
    let friends = use_friends(false);
    let mut tab = use_signal(|| Tab::Friends);
    let mut adding = use_signal(|| false);
    let mut open = use_signal(|| None::<Open>);
    let mut removing = use_signal(|| None::<FriendRow>);

    // A sheet shows the row it was opened on. If a reload changes that row (a new key served, the
    // friend removed elsewhere), the sheet closes rather than show or pin something stale; a name that
    // lands, or the Verified mark it set itself, only refreshes it.
    use_effect(move || {
        let current = friends.current();
        let remarked = match &*open.peek() {
            Some(Open::Friend(row)) => current
                .as_ref()
                .and_then(|l| l.friends.iter().find(|f| f.id == row.id && *f != row && **f == FriendRow { verified: f.verified, name: f.name.clone(), ..row.clone() }))
                .map(|f| Open::Friend(f.clone())),
            Some(Open::Incoming(req)) => current.as_ref().and_then(|l| l.incoming.iter().find(|r| r.id == req.id && *r != req)).map(|r| Open::Incoming(r.clone())),
            _ => None,
        };
        if let Some(refreshed) = remarked {
            open.set(Some(refreshed));
            return;
        }
        let stale = match &*open.peek() {
            Some(Open::Friend(row)) => current.as_ref().is_none_or(|l| !l.friends.contains(row)),
            Some(Open::OwnCode) => current.as_ref().is_none_or(|l| l.my_fingerprint.is_none()),
            Some(Open::Outgoing(out)) => current.as_ref().is_none_or(|l| !l.outgoing.contains(out)),
            Some(Open::Incoming(req)) => current.as_ref().is_none_or(|l| !l.incoming.contains(req)),
            None => false,
        };
        if stale {
            open.set(None);
        }
        if removing.peek().as_ref().is_some_and(|row| current.as_ref().is_none_or(|l| !l.friends.iter().any(|f| f.id == row.id))) {
            removing.set(None);
        }
    });

    // A new account arriving from an invitation has requests and no friends yet: open on them.
    let mut first_load = use_signal(|| true);
    use_effect(move || {
        let Some(lists) = friends.current().filter(|_| friends.answered()) else { return };
        if !*first_load.peek() {
            return;
        }
        first_load.set(false);
        if lists.friends.is_empty() && !lists.incoming.is_empty() {
            tab.set(Tab::Requests);
        }
    });

    let signed_in = auth_resolved().0 && auth_ctx().is_some();
    let lists = friends.current();
    let load_error = friends.load_error();
    let load_failed = load_error.is_some();
    let changed: Vec<FriendRow> = lists.iter().flat_map(|l| &l.friends).filter(|f| f.key_changed).cloned().collect();
    let settled: Vec<FriendRow> = lists.iter().flat_map(|l| &l.friends).filter(|f| !f.key_changed).cloned().collect();
    let incoming = lists.as_ref().map_or(0, |l| l.incoming.len());
    let shared = friends.shared_projects();
    let clue = |person: Person| shared.clue(person).map(clue_text);

    rsx! {
        div { class: "container app-container bg-base-100 p-4 pb-24 max-w-md mx-auto flex flex-col gap-4 overflow-auto",
            PullToRefresh { on_refresh: move |_| friends.reload(), busy: (friends.busy)() }
            AppHeader { title: tid!("friends-title"), back_button_route: Route::ProjectsPage {}, back: false,
                if signed_in {
                    button {
                        id: "friends-add-open",
                        r#type: "button",
                        class: "btn btn-circle size-11 min-h-11 border-0 bg-primary/10 text-secondary-content",
                        aria_label: tid!("friends-add-title"),
                        aria_haspopup: "dialog",
                        onclick: move |_| {
                            haptic(Haptic::Light);
                            adding.set(true);
                        },
                        UserPlusIcon { size: ICON_HEADER }
                    }
                }
            }

            if !auth_resolved().0 {
                GroupedListSkeleton { rows: 3 }
            } else if auth_ctx().is_none() {
                Wall {
                    id: "friends-signed-out",
                    art: rsx! {
                        span { class: "size-[5.25rem] rounded-[26px] bg-tile-violet text-tile-violet-content flex items-center justify-center [&>svg]:size-10", aria_hidden: "true", UsersIcon {} }
                    },
                    title: tid!("friends-signedout-title"),
                    line: tid!("personal-signedout-line"),
                    button {
                        id: "friends-signup",
                        r#type: "button",
                        class: "btn btn-primary mt-2 w-full max-w-80",
                        onclick: move |_| { nav.push(Route::RegisterPage {}); },
                        {tid!("personal-create-signup")}
                    }
                    button {
                        id: "friends-login",
                        r#type: "button",
                        class: "min-h-11 text-[0.9375rem] font-semibold text-primary",
                        onclick: move |_| { nav.push(Route::LoginPage {}); },
                        {tid!("personal-signedout-login")}
                    }
                }
            } else {
                if let Some(err) = (friends.error)().filter(|_| !adding()) {
                    div { role: "alert", class: "alert alert-error text-sm", "{err}" }
                }
                if let Some(err) = load_error {
                    div { role: "alert", class: "alert alert-error text-sm", "{err}" }
                }
                            if !changed.is_empty() {
                                section { id: "friends-to-check", class: "flex flex-col",
                                    h2 { class: "list-header", {tid!("friends-to-check")} }
                                    ul { class: "list-group", style: "--separator-inset: 4.25rem",
                                        {changed.into_iter().map(|row| {
                                                let opened = row.clone();
                                                rsx! {
                                                    ListRow {
                                                        key: "{row.id}",
                                                        text: rsx! {
                                                            PersonText { name: row.name.clone(), email: row.email.clone(), clue: clue(Person::Friend(row.account_id)), note: tid!("friends-code-changed-row"), note_class: "text-error font-medium" }
                                                        },
                                                        chevron: true,
                                                        long_press: format!("long-press-changed-{}", row.id),
                                                        onclick: move |_| open.set(Some(Open::Friend(opened.clone()))),
                                                        {changed_friend_avatar(&row)}
                                                    }
                                                }
                                            })}
                                    }
                                }
                            }

                            div { role: "tablist", class: "segmented tabs tabs-box bg-base-300 shadow-none grid grid-cols-2",
                                SegmentThumb { index: (tab() == Tab::Requests) as usize, count: 2 }
                                button {
                                    id: "friends-tab-friends",
                                    r#type: "button",
                                    role: "tab",
                                    aria_controls: "friends-panel",
                                    aria_selected: tab() == Tab::Friends,
                                    class: if tab() == Tab::Friends { "tab px-1 tab-active font-semibold" } else { "tab px-1 text-base-content/70" },
                                    onclick: move |_| {
                                        if tab() != Tab::Friends {
                                            haptic(Haptic::Selection);
                                        }
                                        tab.set(Tab::Friends);
                                    },
                                    {tid!("friends-title")}
                                }
                                button {
                                    id: "friends-tab-requests",
                                    r#type: "button",
                                    role: "tab",
                                    aria_controls: "friends-panel",
                                    aria_selected: tab() == Tab::Requests,
                                    class: if tab() == Tab::Requests { "tab px-1 tab-active font-semibold gap-1.5" } else { "tab px-1 text-base-content/70 gap-1.5" },
                                    onclick: move |_| {
                                        if tab() != Tab::Requests {
                                            haptic(Haptic::Selection);
                                        }
                                        tab.set(Tab::Requests);
                                    },
                                    {tid!("friends-incoming-title")}
                                    if incoming > 0 {
                                        span { class: "badge badge-xs badge-soft badge-primary font-semibold tabular-nums", "{incoming}" }
                                    }
                                }
                            }

                            div {
                                id: "friends-panel",
                                role: "tabpanel",
                                aria_labelledby: if tab() == Tab::Friends { "friends-tab-friends" } else { "friends-tab-requests" },
                                class: "flex flex-col gap-4",
                            match lists {
                            None if load_failed => rsx! {},
                            None => rsx! { GroupedListSkeleton { rows: 3 } },
                            Some(lists) => rsx! {
                            if tab() == Tab::Friends {
                                if lists.key_mismatch {
                                    div { id: "friends-key-mismatch", role: "alert", class: "alert alert-error alert-soft text-sm flex flex-col items-start gap-1",
                                        span { class: "font-semibold", {tid!("friends-code-hidden")} }
                                        span { {tid!("friends-code-hidden-body")} }
                                    }
                                } else if let Some(code) = lists.my_fingerprint.clone() {
                                    ul { class: "list-group",
                                        ListRow {
                                            id: "friends-own-code",
                                            text: rsx! {
                                                span { class: "flex-1 basis-32 min-w-0 flex flex-col",
                                                    span { class: "wrap-anywhere hyphens-auto", {tid!("friends-own-code")} }
                                                    span { class: "text-sm font-mono text-base-content/70 tracking-wide", "{code}" }
                                                }
                                            },
                                            chevron: true,
                                            onclick: move |_| open.set(Some(Open::OwnCode)),
                                            RowTile { tint: "bg-tile-green text-tile-green-content", ShieldIcon {} }
                                        }
                                    }
                                }
                                if lists.friends.is_empty() {
                                    div { id: "friends-empty", class: "flex flex-col items-center text-center gap-3 pt-10",
                                        span { class: "size-20 rounded-3xl grid place-items-center bg-primary/10 text-secondary-content", UsersIcon { size: 40 } }
                                        h2 { class: "font-display font-bold text-lg", {tid!("friends-empty-title")} }
                                        p { class: "text-sm text-base-content/70 max-w-64", {tid!("friends-empty-body")} }
                                        button {
                                            r#type: "button",
                                            class: "btn btn-primary",
                                            aria_haspopup: "dialog",
                                            onclick: move |_| {
                                                haptic(Haptic::Light);
                                                adding.set(true);
                                            },
                                            UserPlusIcon { size: ICON_HEADER }
                                            {tid!("friends-add-title")}
                                        }
                                    }
                                } else if !settled.is_empty() {
                                    section { class: "flex flex-col",
                                        h2 { class: "list-header flex justify-between", span { {tid!("friends-list-title")} } span { class: "tabular-nums", "{settled.len()}" } }
                                        ul { id: "friends-list", class: "list-group", style: "--separator-inset: 4.25rem",
                                            {settled.into_iter().map(|row| {
                                                    let opened = row.clone();
                                                    let note = row.fingerprint.is_none().then(|| tid!("friends-no-key"));
                                                    rsx! {
                                                        ListRow {
                                                            key: "{row.id}",
                                                            text: rsx! {
                                                                PersonText { name: row.name.clone(), email: row.email.clone(), clue: clue(Person::Friend(row.account_id)), note }
                                                            },
                                                            chevron: true,
                                                            long_press: format!("long-press-friend-{}", row.id),
                                                            onclick: move |_| open.set(Some(Open::Friend(opened.clone()))),
                                                            PersonAvatar { name: row.name.clone(), email: row.email.clone(), color: account_color(row.account_id) }
                                                        }
                                                    }
                                                })}
                                        }
                                    }
                                }
                            } else if lists.incoming.is_empty() && lists.outgoing.is_empty() {
                                div { id: "requests-empty", class: "flex flex-col items-center text-center gap-2 pt-12",
                                    h2 { class: "font-display font-bold text-lg", {tid!("friends-requests-empty-title")} }
                                    p { class: "text-sm text-base-content/70 max-w-64", {tid!("friends-requests-empty-body")} }
                                }
                            } else {
                                if !lists.incoming.is_empty() {
                                    section { class: "flex flex-col",
                                        h2 { class: "list-header", {tid!("friends-received")} }
                                        ul { id: "friends-incoming", class: "list-group", style: "--separator-inset: 4.25rem",
                                            for req in lists.incoming.clone() {
                                                IncomingRow { key: "{req.id}", shared: shared.with(Person::Asking(req.id)).to_vec(), req, friends, on_open: move |req| open.set(Some(Open::Incoming(req))) }
                                            }
                                        }
                                    }
                                }
                                if !lists.outgoing.is_empty() {
                                    section { class: "flex flex-col",
                                        h2 { class: "list-header", {tid!("friends-outgoing-title")} }
                                        ul { id: "friends-outgoing", class: "list-group", style: "--separator-inset: 4.25rem",
                                            {lists.outgoing.clone().into_iter().map(|out| {
                                                    let opened = out.clone();
                                                    let from_project = notify_address(&out.label).is_none();
                                                    rsx! {
                                                        ListRow {
                                                            key: "{out.id}",
                                                            title: out.label.clone(),
                                                            title_class: "font-medium break-all",
                                                            subtitle: if from_project { tid!("friends-from-project") } else { tid!("friends-pending") },
                                                            subtitle_class: "text-base-content/70",
                                                            chevron: true,
                                                            long_press: format!("long-press-outgoing-{}", out.id),
                                                            onclick: move |_| open.set(Some(Open::Outgoing(opened.clone()))),
                                                            Avatar { initials: email_initials(&out.label), size: SizeClass::W10, guest: true }
                                                        }
                                                    }
                                                })}
                                        }
                                    }
                                }
                            }
                            },
                            }
                            }
            }

            if adding() {
                AddFriendSheet { friends, on_close: move |_| adding.set(false) }
            }

            match open() {
                Some(Open::Friend(row)) => rsx! {
                    FriendSheet {
                        shared: friends.shared_projects().with(Person::Friend(row.account_id)).to_vec(),
                        row,
                        busy: (friends.busy)(),
                        on_close: move |_| open.set(None),
                        on_trust: move |row| friends.trust_new_key(row),
                        on_verified: move |(row, on): (FriendRow, bool)| friends.set_verified(row, on),
                        on_remove: move |row| {
                            open.set(None);
                            removing.set(Some(row));
                        },
                    }
                },
                Some(Open::OwnCode) => match friends.current().and_then(|l| l.my_fingerprint) {
                    Some(code) => rsx! { OwnCodeSheet { code, on_close: move |_| open.set(None) } },
                    None => rsx! {},
                },
                Some(Open::Outgoing(out)) => {
                    let address = notify_address(&out.label).map(str::to_string);
                    let id = out.id;
                    rsx! {
                        FriendsSheet { id: "outgoing-sheet", title: out.label.clone(), on_close: move |_| open.set(None),
                            p { class: "text-sm text-base-content/70 -mt-2", {tid!("friends-pending-sheet")} }
                            div { class: "bg-base-200 rounded-box overflow-hidden divide-y divide-base-300",
                            if let Some(address) = address {
                                Row {
                                    id: "row-action-notify",
                                    label: tid!("friends-notify"),
                                    onclick: move |_| {
                                        open.set(None);
                                        friends.notify(address.clone());
                                    },
                                    SendIcon { size: ICON_HEADER }
                                }
                            }
                            Row {
                                id: "row-action-withdraw",
                                label: tid!("friends-withdraw-row"),
                                danger: true,
                                onclick: move |_| {
                                    open.set(None);
                                    friends.decline_or_withdraw(id);
                                },
                                CloseIcon { size: ICON_HEADER }
                            }
                            }
                        }
                    }
                }
                Some(Open::Incoming(req)) => {
                    let id = req.id;
                    rsx! {
                        FriendsSheet { id: "incoming-sheet", title: req.shown().to_string(), address: req.name.is_some().then(|| req.email.clone()), on_close: move |_| open.set(None),
                            div { class: "flex flex-col gap-0.5 text-sm text-base-content/70",
                                if req.name.is_none() {
                                    p { id: "request-no-name", {tid!("friends-name-pending")} }
                                }
                                p { {tid!("friends-received-on", date: format_date(req.created_at.date()))} }
                            }
                            SharedProjectsList { shared: friends.shared_projects().with(Person::Asking(id)).to_vec(), name: req.name.clone() }
                            div { class: "flex flex-wrap-reverse gap-2.5",
                                button {
                                    id: "row-action-decline",
                                    r#type: "button",
                                    class: "btn flex-auto h-auto min-h-11 py-2",
                                    onclick: move |_| {
                                        open.set(None);
                                        friends.decline_or_withdraw(id);
                                    },
                                    {tid!("friends-decline")}
                                }
                                button {
                                    id: "row-action-accept",
                                    r#type: "button",
                                    class: "btn btn-primary flex-auto h-auto min-h-11 py-2",
                                    onclick: move |_| {
                                        open.set(None);
                                        friends.accept(id);
                                    },
                                    {tid!("friends-accept")}
                                }
                            }
                        }
                    }
                }
                None => rsx! {},
            }

            if let Some(row) = removing() {
                ConfirmModal {
                    title: tid!("friends-remove-confirm-title"),
                    message: tid!("friends-remove-confirm-message", email: row.named_address()),
                    confirm_label: tid!("friends-remove"),
                    action_sheet: true,
                    on_cancel: move |_| removing.set(None),
                    on_confirm: move |_| {
                        removing.set(None);
                        friends.remove(row.clone());
                    },
                }
            }
        }
    }
}
