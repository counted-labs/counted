//! The way into Réglages, on Projets only (docs/plans/dock-places.md §3.4).

use dioxus::prelude::*;
use shared::Account;

use crate::common::local_storage::initials;
use crate::common::{account_color_class, haptic, unsent_count, AuthResolved, Avatar, Haptic, LocalStorageState, Queue, REFUSED};
use crate::crypto::decrypt_json;
use crate::auth::account_rotation::{HeldPassword, HeldRecovery};
use crate::held_writes::{password_row, recovery_row, HeldRow, HELD_PASSWORD, HELD_RECOVERY};
use crate::icons::{SettingsIcon, ICON_HEADER};
use crate::route::Route;
use crate::tid;

/// I-3: whether something on the Réglages page waits for the user, as its rows show it.
fn settings_wait(state: &LocalStorageState, account: Option<&Account>, password: Option<&HeldPassword>, recovery: Option<&HeldRecovery>, unsent: usize) -> bool {
    if unsent > 0 {
        return true;
    }
    let Some(account) = account.filter(|a| a.key_lifecycle) else { return false };
    let retrying = password.is_some_and(|p| p.account == account.id && p.compromise);
    state.account_faults.contains_key(&account.id)
        || (state.securing.contains(&account.id) && !retrying)
        || password_row(state, password, account) == HeldRow::ToRedo
        || recovery_row(state, recovery, account.id) == HeldRow::ToRedo
}

#[component]
pub fn SettingsButton() -> Element {
    let nav = use_navigator();
    let auth_ctx = use_context::<Signal<Option<Account>>>();
    let account_key = use_context::<Signal<Option<[u8; 32]>>>();
    let ls_ctx = use_context::<Signal<LocalStorageState>>();
    let resolved = use_context::<Signal<AuthResolved>>();
    let queue = use_context::<Signal<Queue>>();

    let name = use_memo(move || {
        let (auth, key) = (auth_ctx.read(), account_key());
        let name = decrypt_json::<String>(&key?, &auth.as_ref()?.display_name).ok()?;
        Some(initials(&name)).filter(|i| !i.is_empty())
    });
    let tint = auth_ctx.read().as_ref().map(|a| account_color_class(a.id).to_string());
    let waits = resolved().0 && {
        let state = ls_ctx.read();
        let unsent = unsent_count(&queue.read(), &state, &REFUSED.read());
        settings_wait(&state, auth_ctx.read().as_ref(), HELD_PASSWORD.read().as_ref(), HELD_RECOVERY.read().as_ref(), unsent)
    };

    rsx! {
        button {
            id: "settings-open",
            r#type: "button",
            class: "btn btn-ghost btn-circle size-11 min-h-11 relative shrink-0",
            aria_label: if waits { format!("{}, {}", tid!("nav-settings"), tid!("settings-waiting")) } else { tid!("nav-settings") },
            onclick: move |_| {
                haptic(Haptic::Light);
                nav.push(Route::SettingsPage {});
            },
            if !resolved().0 {
                span { class: "size-8 rounded-full bg-base-300" }
            } else if let Some(initials) = name() {
                Avatar { initials, color_class: tint }
            } else {
                span { class: "size-8 rounded-full bg-base-300 grid place-items-center", SettingsIcon { size: ICON_HEADER } }
            }
            if waits {
                span { id: "settings-waiting", class: "absolute top-1 right-1 size-3 rounded-full bg-primary border-2 border-base-100", aria_hidden: "true" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn account() -> Account {
        Account { id: Uuid::from_u128(7), key_lifecycle: true, ..Default::default() }
    }

    #[test]
    fn each_thing_that_waits_in_settings_shows_the_dot() {
        let me = account();
        let waits = |state: LocalStorageState| settings_wait(&state, Some(&me), None, None, 0);
        assert!(!waits(LocalStorageState::default()));
        assert!(waits(LocalStorageState { securing: vec![me.id], ..Default::default() }));
        assert!(waits(LocalStorageState { password_held: vec![me.id], ..Default::default() }));
        assert!(waits(LocalStorageState { recovery_held: vec![me.id], ..Default::default() }));
        assert!(waits(LocalStorageState { account_faults: [(me.id, 1)].into(), ..Default::default() }));
        assert!(settings_wait(&LocalStorageState::default(), Some(&me), None, None, 1));
        assert!(settings_wait(&LocalStorageState::default(), None, None, None, 1), "signed out, a change can still wait");
    }

    /// Backlog 0.1028: a routine change outlived by a compromise rotation retrying in memory waits
    /// for nothing the user can do; after a restart "Securing..." shows the dot.
    #[test]
    fn a_routine_change_under_a_retrying_compromise_rotation_shows_no_dot() {
        let me = account();
        let state = LocalStorageState { securing: vec![me.id], password_held: vec![me.id], ..Default::default() };
        let retrying = crate::auth::account_rotation::HeldPassword {
            account: me.id,
            compromise: true,
            current_proof: vec![],
            new_proof: vec![],
            kdf_salt: vec![],
            pw_key: [0; 32],
            recovery: None,
        };
        assert!(!settings_wait(&state, Some(&me), Some(&retrying), None, 0));
        assert!(settings_wait(&state, Some(&me), None, None, 0));
    }

    #[test]
    fn what_another_account_left_waiting_shows_nothing() {
        let me = account();
        let other = Uuid::from_u128(8);
        let state = LocalStorageState {
            securing: vec![other],
            password_held: vec![other],
            recovery_held: vec![other],
            account_faults: [(other, 1)].into(),
            ..Default::default()
        };
        assert!(!settings_wait(&state, Some(&me), None, None, 0));
        assert!(!settings_wait(&state, None, None, None, 0));
    }
}
