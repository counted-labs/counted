use dioxus::prelude::*;
use crate::tid;
use shared::Account;

use crate::common::{amount, haptic, Haptic, ListRow, RowTile, COUNT_BUBBLE};
use crate::expenses::project_actions_sheet::MenuSheet;
use crate::expenses::OPEN_REIMBURSEMENTS;
use crate::projects::reminders::{drop_seen, mark_seen, OpenReminder};
use crate::icons::{BellIcon, WalletIcon, ICON_HEADER};
use crate::route::Route;

/// The debt reminders opened on this device; what waits among friends is counted on the Amis tab.
/// Renders nothing for a device without an account that holds no reminder. Its sheet is [`NotificationsSheet`], rendered beside the page header,
/// never in it: the sticky bar is a
/// stacking context under the dock (and once scrolled a containing block), so a sheet inside it
/// would sit under the dock.
#[component]
pub fn NotificationsBell(reminders: Signal<Vec<OpenReminder>>, open: Signal<bool>) -> Element {
    let auth_ctx = use_context::<Signal<Option<Account>>>();
    let mut open = open;

    if auth_ctx().is_none() && reminders.read().is_empty() {
        return rsx! {};
    }

    let count = reminders.read().len();

    rsx! {
        button {
            id: "notifications",
            r#type: "button",
            class: "btn btn-ghost btn-circle size-11 min-h-11 relative",
            aria_label: tid!("notifications-label"),
            aria_haspopup: "dialog",
            aria_expanded: open(),
            onclick: move |_| {
                haptic(Haptic::Light);
                open.set(true);
            },
            if count > 0 {
                span { id: "notifications-count", class: "{COUNT_BUBBLE} top-1 left-[calc(50%+0.25rem)] bg-primary text-primary-content", "{count}" }
            }
            BellIcon { size: ICON_HEADER }
        }
    }
}

#[component]
pub fn NotificationsSheet(reminders: Signal<Vec<OpenReminder>>, open: Signal<bool>) -> Element {
    let nav = use_navigator();
    let mut open = open;
    let posted = use_signal(Vec::new);
    use_effect(move || {
        if open() {
            mark_seen(reminders, posted);
        }
    });
    let mut close = move || {
        open.set(false);
        drop_seen(reminders, posted);
    };
    let waiting = reminders();
    rsx! {
        if open() {
            MenuSheet { id: "notifications-sheet", title: tid!("notifications-title"), on_close: move |_| close(),
                if waiting.is_empty() {
                    p { class: "text-sm text-base-content/70", {tid!("notifications-empty")} }
                }
                if !waiting.is_empty() {
                    ul { id: "notifications-reminders", class: "list-group", style: "--separator-inset: 4.25rem; background-color: var(--color-base-200)",
                        for r in waiting {
                            ListRow {
                                key: "{r.id}",
                                id: "reminder-{r.id}",
                                title: tid!("notifications-reminder", amount: amount(r.amount, &r.currency), project: r.project.clone()),
                                title_class: "font-medium",
                                chevron: true,
                                onclick: move |_| {
                                    close();
                                    *OPEN_REIMBURSEMENTS.write() = Some(r.project_id);
                                    nav.push(Route::ExpensesPage { project_id: r.project_id });
                                },
                                RowTile { tint: "bg-tile-amber text-tile-amber-content", WalletIcon {} }
                            }
                        }
                    }
                }
            }
        }
    }
}
