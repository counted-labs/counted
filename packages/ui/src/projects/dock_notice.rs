//! Said once after the update that changed the dock: where Mes dépenses, Amis, Statistiques and
//! Réglages are now (docs/plans/dock-places.md §3.7).

use dioxus::prelude::*;

use crate::common::persist::is_demo;
use crate::common::{update_ls, AuthResolved, ListRow, LocalStorageState, RowTile};
use crate::expenses::project_actions_sheet::MenuSheet;
use crate::icons::{ChartIcon, SettingsIcon, UsersIcon, WalletIcon};
use crate::tid;

/// A device that never used the old dock has nothing to be told.
fn never_used(state: &LocalStorageState) -> bool {
    state.projects.is_empty() && state.account_key.is_none() && !state.onboarding_seen
}

/// Decided from the store as the app opened, before a link adds its project to it.
pub fn use_dock_notice_decided() {
    let ls_ctx = use_context::<Signal<LocalStorageState>>();
    let seen = use_hook(|| never_used(&ls_ctx.peek()));
    use_effect(move || {
        if ls_ctx.peek().dock_notice_seen.is_none() && !is_demo() {
            update_ls(ls_ctx, |state| state.dock_notice_seen = state.dock_notice_seen.or(Some(seen)));
        }
    });
}

/// `hold`: another sheet of the page is open.
#[component]
pub fn DockNotice(hold: bool) -> Element {
    let ls_ctx = use_context::<Signal<LocalStorageState>>();
    let resolved = use_context::<Signal<AuthResolved>>();
    if hold || !resolved().0 || ls_ctx.read().dock_notice_seen != Some(false) || is_demo() {
        return rsx! {};
    }
    rsx! {
        MenuSheet {
            id: "dock-notice",
            title: tid!("dock-notice-title"),
            on_close: move |_| update_ls(ls_ctx, |state| state.dock_notice_seen = Some(true)),
            ul { class: "list-group", style: "--separator-inset: 3.75rem; background-color: var(--color-base-200)",
                ListRow { title: tid!("personal-default-name"), subtitle: tid!("dock-notice-personal"), subtitle_class: "text-base-content/70",
                    RowTile { tint: "bg-tile-green text-tile-green-content", WalletIcon {} }
                }
                ListRow { title: tid!("friends-title"), subtitle: tid!("dock-notice-friends"), subtitle_class: "text-base-content/70",
                    RowTile { tint: "bg-tile-violet text-tile-violet-content", UsersIcon {} }
                }
                ListRow { title: tid!("nav-charts"), subtitle: tid!("dock-notice-charts"), subtitle_class: "text-base-content/70",
                    RowTile { tint: "bg-tile-blue text-tile-blue-content", ChartIcon {} }
                }
                ListRow { title: tid!("nav-settings"), subtitle: tid!("dock-notice-settings"), subtitle_class: "text-base-content/70",
                    RowTile { tint: "bg-base-100 text-base-content/70", SettingsIcon {} }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::LocalStorageProject;

    #[test]
    fn only_a_device_that_had_the_old_dock_is_told() {
        assert!(never_used(&LocalStorageState::default()));
        assert!(!never_used(&LocalStorageState { onboarding_seen: true, ..Default::default() }));
        assert!(!never_used(&LocalStorageState { account_key: Some("k".into()), ..Default::default() }));
        assert!(!never_used(&LocalStorageState { projects: vec![LocalStorageProject::default()], ..Default::default() }));
    }
}
