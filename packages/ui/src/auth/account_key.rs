//! The account master key a device holds, and what happens when another device changes it
//! (docs/plans/key-lifecycle.md §3).
//!
//! At epoch 0 the master key is the password-derived key itself. Past it, `amk_wrap` holds a random
//! master key under the password-derived key, and every account-key write names the epoch it was
//! made under: the server refuses a stale one with 409 `ACCOUNT_KEY_CHANGED`, which lands here.

use api::auth::auth_controller::{logout, me};
use dioxus::prelude::*;
use shared::{errors, Account};
use uuid::Uuid;

use crate::common::{flush_session, read_from_ls, write_to_ls, Flash, LocalStorageState};
use crate::crypto::{forget_decrypted, key_from_fragment, key_to_fragment, open_amh, open_amk, public_key_of, unwrap_key, WrapUse};

/// Set by any write the server refused with `ACCOUNT_KEY_CHANGED`; `use_app_contexts` settles it.
pub static ACCOUNT_KEY_STALE: GlobalSignal<bool> = Signal::global(|| false);

/// The epoch of the key this device holds, for every account-key write.
pub fn held_amk_epoch() -> Option<i32> {
    Some(read_from_ls().held_amk_epoch())
}

pub fn is_account_key_changed(e: &ServerFnError) -> bool {
    matches!(e, ServerFnError::ServerError { message, .. } if message == errors::ACCOUNT_KEY_CHANGED)
}

/// The one handler for a refused account-key write, whatever wrote it.
pub fn note<T>(result: &Result<T, ServerFnError>) {
    if let Err(e) = result {
        if is_account_key_changed(e) {
            *ACCOUNT_KEY_STALE.write() = true;
        }
    }
}

/// The master key `pw_key` opens for `account`: at epoch 0 `pw_key` itself; past it, the strictly
/// typed `amk_wrap` of the served epoch, which only a holder of `pw_key` can have written. `None`
/// when that wrap does not open, the account having moved to a key `pw_key` does not hold, or below
/// the epoch this device pinned. Used only if [`usable`].
pub fn master_key(account: &Account, pw_key: &[u8; 32], pinned: Option<i32>) -> Option<[u8; 32]> {
    if rewound(account.amk_epoch, pinned) {
        return None;
    }
    if account.amk_epoch == 0 {
        return account.amk_wrap.is_none().then_some(*pw_key);
    }
    open_amk(pw_key, account.id, account.amk_epoch, account.amk_wrap.as_ref()?)
}

/// A device that opened a marked wrap: it keeps no key and sends nothing until the compromise
/// rotation lands (backlog 0.552 (b2)).
pub const ACCOUNT_SECURING: &str = "The account is being secured";

pub fn securing_error() -> ServerFnError {
    crate::common::refused(ACCOUNT_SECURING, 409)
}

pub fn is_securing(e: &ServerFnError) -> bool {
    matches!(e, ServerFnError::ServerError { message, .. } if message == ACCOUNT_SECURING)
}

/// "Securing..." at a sign-in, carrying the served `has_recovery_key` so the login page names the
/// way out: the recovery key, else a reset (SPEC 7.5 "The held key", backlog 37.137 (iii)).
pub fn securing_error_for(account: &Account) -> ServerFnError {
    ServerFnError::ServerError { message: ACCOUNT_SECURING.into(), code: 409, details: Some(serde_json::Value::Bool(account.has_recovery_key)) }
}

/// For a "Securing..." error, whether its account has a recovery key; `None` for any other error.
pub fn securing_has_recovery_key(e: &ServerFnError) -> Option<bool> {
    match e {
        ServerFnError::ServerError { message, details, .. } if message == ACCOUNT_SECURING => Some(details.as_ref().and_then(|d| d.as_bool()).unwrap_or(false)),
        _ => None,
    }
}

/// The master keys this device holds for `account` at `epoch`, current then set aside: the only
/// ones a marked wrap at that epoch may give back (SPEC 7.5 "The held key", backlogs 37.137, 37.140).
pub fn held_at(state: &LocalStorageState, account: Uuid, epoch: i32) -> Vec<[u8; 32]> {
    let current = state.account_key.as_deref().filter(|_| state.account_key_owner == Some(account) && state.held_amk_epoch() == epoch);
    let aside = state.previous_account_keys.get(&account).into_iter().flatten().filter(|p| p.epoch == epoch).map(|p| p.key.as_str());
    current.into_iter().chain(aside).filter_map(|k| key_from_fragment(k).ok()).collect()
}

/// What a plain sign-out leaves of the account key: nothing, but while this device shows
/// "Securing..." for the account, the key set aside with its epoch for the next sign-in here to
/// finish (SPEC 7.5 "The held key", 11). An erase or a deletion passes `keep_securing` false.
/// Keys set aside before stay, as they always have at a deletion; an erase empties the store.
pub fn drop_account_key(state: &mut LocalStorageState, keep_securing: bool) {
    if keep_securing && state.account_key_owner.is_some_and(|a| state.securing.contains(&a)) {
        state.set_aside_account_key(None);
    }
    state.account_key = None;
    state.account_key_owner = None;
    state.account_key_epoch = None;
}

/// The old master key `pw_key` opens from a marked wrap at the served epoch: the account is between
/// the routine change of a held compromise rotation and its landing (backlog 0.552 (b2)).
pub fn marked_key(account: &Account, pw_key: &[u8; 32]) -> Option<[u8; 32]> {
    open_amh(pw_key, account.id, account.amk_epoch, account.amk_wrap.as_ref()?)
}

/// Served below the epoch this device pinned: a rollback or a restore, the account fault of SPEC
/// 15.10.7 A5, which no password undoes. A device with no pin cannot tell.
pub fn rewound(served: i32, pinned: Option<i32>) -> bool {
    pinned.is_some_and(|pin| served < pin)
}

/// Past epoch 0, an opened master key is used only if it opens the private key whose public half
/// the server serves (SPEC 7.5). One that does not is a keypair the server lost or altered, a server
/// fault (SPEC 15.8.1), never a changed key.
pub fn usable(account: &Account, key: &[u8; 32]) -> bool {
    account.amk_epoch == 0 || opens_private_key(account, key)
}

fn opens_private_key(account: &Account, key: &[u8; 32]) -> bool {
    match (&account.private_key, &account.public_key) {
        (Some(wrapped), Some(public)) => {
            unwrap_key(key, WrapUse::PrivateKey, wrapped, false).is_some_and(|sk| &public_key_of(&sk) == public)
        }
        _ => false,
    }
}

#[derive(Debug, PartialEq)]
pub enum Reconciled {
    Unchanged,
    CaughtUp([u8; 32]),
    Lost,
    /// Served below the epoch this device holds: a server fault (SPEC 15.10.7 A5), never a sign-out.
    Rewound,
    /// The served wrap opens with the held key but its master key opens no served private key: a
    /// server fault (SPEC 15.8.1), the held key kept.
    KeypairFault,
}

/// What the held key is worth against the account the server serves. A device behind tries the
/// served wrap with what it holds, which works for an epoch-0 device after a rotation that kept the
/// password; anything else needs the password again, but an epoch below the held one, which no
/// password brings back.
pub fn reconcile(account: &Account, held: &[u8; 32], held_epoch: i32) -> Reconciled {
    if account.amk_epoch == held_epoch {
        return Reconciled::Unchanged;
    }
    if account.amk_epoch < held_epoch {
        return Reconciled::Rewound;
    }
    match master_key(account, held, Some(held_epoch)) {
        Some(amk) if usable(account, &amk) => Reconciled::CaughtUp(amk),
        Some(_) => Reconciled::KeypairFault,
        None => Reconciled::Lost,
    }
}

pub fn remember(ls_ctx: Signal<LocalStorageState>, account: &Account, key: &[u8; 32]) {
    let mut ls_ctx = ls_ctx;
    let mut state = read_from_ls();
    state.remember_account_key(account.id, account.amk_epoch, key_to_fragment(key));
    write_to_ls(&state);
    ls_ctx.set(state);
}

/// Signs this device out of an account whose key it can no longer use, keeping that key aside for
/// what a reset retired. The projects and their keys stay.
pub async fn sign_out_stale(
    mut ls_ctx: Signal<LocalStorageState>,
    mut key_ctx: Signal<Option<[u8; 32]>>,
    mut auth: Signal<Option<Account>>,
) {
    let _ = logout().await;
    flush_session();
    let mut state = read_from_ls();
    state.set_aside_account_key(None);
    state.account_key_owner = None;
    write_to_ls(&state);
    ls_ctx.set(state);
    forget_decrypted();
    crate::common::request_once::forget_all();
    key_ctx.set(None);
    auth.set(None);
    if let Some(mut flash) = try_consume_context::<Signal<Option<Flash>>>() {
        flash.set(Some(Flash::err(crate::tid!("error-account-key-changed"))));
    }
}

/// After a refused write: catch up if the held key opens the new epoch, sign out otherwise.
pub async fn settle_stale(
    ls_ctx: Signal<LocalStorageState>,
    key_ctx: Signal<Option<[u8; 32]>>,
    auth: Signal<Option<Account>>,
) {
    let mut key_ctx = key_ctx;
    let mut auth = auth;
    let (Ok(Some(account)), Some(held)) = (me().await, key_ctx()) else { return };
    let reconciled = reconcile(&account, &held, read_from_ls().held_amk_epoch());
    if reconciled != Reconciled::Lost {
        note_fault(ls_ctx, &account, &reconciled, &held);
    }
    match reconciled {
        Reconciled::CaughtUp(amk) => {
            remember(ls_ctx, &account, &amk);
            key_ctx.set(Some(amk));
        }
        Reconciled::Lost => return sign_out_stale(ls_ctx, key_ctx, auth).await,
        _ => {}
    }
    if let Some(account) = settled_account(account, &reconciled) {
        auth.set(Some(account));
    }
}

/// The account `auth` holds once a refused write has re-read `served`, as at app start: a rewound
/// one too, so the Security card points to Erase this device at once (backlog 0.124). `None` on a
/// sign-out.
pub fn settled_account(served: Account, reconciled: &Reconciled) -> Option<Account> {
    (*reconciled != Reconciled::Lost).then_some(served)
}

/// A served epoch below the held one, or a keypair half the server lost or altered (SPEC 15.8.1).
pub fn faulted(account: &Account, reconciled: &Reconciled, held: &[u8; 32], raw_ok: bool) -> bool {
    let opened = match reconciled {
        Reconciled::CaughtUp(amk) => amk,
        _ => held,
    };
    matches!(reconciled, Reconciled::Rewound | Reconciled::KeypairFault) || crate::auth::credentials::identity_fault(account, opened, raw_ok)
}

/// The account-level fault state, set or lifted after each comparison with the served account.
pub fn note_fault(ls_ctx: Signal<LocalStorageState>, account: &Account, reconciled: &Reconciled, held: &[u8; 32]) {
    let fault = faulted(account, reconciled, held, ls_ctx.peek().raw_wraps_ok(account.id));
    crate::common::update_ls_if_changed(ls_ctx, |state| crate::server_fault::mark_account(state, account.id, fault, shared::time::DateTime::now_utc().unix_secs()));
}

/// The fault judged again once this device rotated the account: a fresh keypair ends a keypair fault
/// (backlog 0.123), an epoch still below the pin stays a rewind.
pub fn note_rotated(ls_ctx: Signal<LocalStorageState>, account: &Account, master: &[u8; 32]) {
    let pin = ls_ctx.peek().amk_epoch_pins.get(&account.id).copied().unwrap_or(account.amk_epoch);
    note_fault(ls_ctx, account, &reconcile(account, master, pin), master);
}

/// The owner of a key remembered before owners were recorded: the session's account, since the
/// key and the session are set and cleared together.
pub fn adopt_owner(state: &mut LocalStorageState, account_id: Uuid) -> bool {
    if state.account_key.is_some() && state.account_key_owner.is_none() {
        state.account_key_owner = Some(account_id);
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use shared::time::DateTime;
    use super::*;
    use crate::crypto::{encrypt_json, generate_key, wrap_amh, wrap_amk, wrap_key};

    fn account(epoch: i32, amk_wrap: Option<shared::EncryptedPair>, sk_key: &[u8; 32], sk: &[u8; 32]) -> Account {
        Account {
            id: Uuid::from_u128(7),
            email: "a@example.com".into(),
            display_name: encrypt_json(sk_key, &"A".to_string()).unwrap(),
            created_at: DateTime::default(),
            email_verified: true,
            kdf_salt: vec![0; 16],
            kdf_version: 1,
            preferences: None,
            payment_methods: None,
            public_key: Some(public_key_of(sk)),
            private_key: wrap_key(sk_key, WrapUse::PrivateKey, sk),
            amk_epoch: epoch,
            amk_wrap,
            key_lifecycle: true,
            ..Default::default()
        }
    }

    #[test]
    fn at_epoch_zero_the_master_key_is_the_password_key() {
        let (pw, sk) = (generate_key(), generate_key());
        assert_eq!(master_key(&account(0, None, &pw, &sk), &pw, None), Some(pw));
    }

    #[test]
    fn past_epoch_zero_the_wrap_must_open_the_served_private_key() {
        let (pw, amk, sk) = (generate_key(), generate_key(), generate_key());
        let id = Uuid::from_u128(7);
        let good = account(1, wrap_amk(&pw, id, 1, &amk), &amk, &sk);
        assert_eq!(master_key(&good, &pw, None), Some(amk));

        let forged = generate_key();
        let substituted = account(1, wrap_amk(&pw, id, 1, &forged), &amk, &sk);
        assert!(!usable(&substituted, &forged), "a key that opens no private key");
    }

    #[test]
    fn a_served_epoch_below_the_pin_is_refused() {
        let (pw, sk) = (generate_key(), generate_key());
        assert_eq!(master_key(&account(0, None, &pw, &sk), &pw, Some(1)), None);
    }

    #[test]
    fn an_epoch_zero_account_serving_a_wrap_is_refused() {
        let (pw, sk) = (generate_key(), generate_key());
        let wrap = wrap_amk(&pw, Uuid::from_u128(7), 0, &generate_key());
        assert_eq!(master_key(&account(0, wrap, &pw, &sk), &pw, None), None);
    }

    #[test]
    fn an_epoch_zero_device_catches_up_after_a_rotation_that_kept_the_password() {
        let (pw, amk, sk) = (generate_key(), generate_key(), generate_key());
        let rotated = account(1, wrap_amk(&pw, Uuid::from_u128(7), 1, &amk), &amk, &sk);

        assert_eq!(reconcile(&rotated, &pw, 0), Reconciled::CaughtUp(amk));
        assert_eq!(reconcile(&rotated, &amk, 1), Reconciled::Unchanged);
    }

    /// Backlog 0.552 (b2), 37.135: a marked wrap holds the old master key of a compromise rotation
    /// not yet landed. It is no master key: no device catches up to it, and the one that wrote it
    /// keeps the key it already held.
    #[test]
    fn a_marked_wrap_is_no_master_key_and_catches_no_device_up() {
        let (pw, amk, sk) = (generate_key(), generate_key(), generate_key());
        let id = Uuid::from_u128(7);
        let marked = account(2, wrap_amh(&pw, id, 2, &amk), &amk, &sk);

        assert_eq!(master_key(&marked, &pw, None), None);
        assert_eq!(marked_key(&marked, &pw), Some(amk));
        assert_eq!(marked_key(&marked, &generate_key()), None, "another password");
        assert_eq!(marked_key(&account(2, wrap_amk(&pw, id, 2, &amk), &amk, &sk), &pw), None, "an unmarked wrap");
        assert_eq!(reconcile(&marked, &pw, 1), Reconciled::Lost);
        assert_eq!(reconcile(&marked, &amk, 2), Reconciled::Unchanged);
    }

    #[test]
    fn a_device_whose_key_opens_nothing_new_must_sign_in_again() {
        let (pw, new_pw, amk, sk) = (generate_key(), generate_key(), generate_key(), generate_key());
        let changed = account(2, wrap_amk(&new_pw, Uuid::from_u128(7), 2, &amk), &amk, &sk);

        assert_eq!(reconcile(&changed, &pw, 1), Reconciled::Lost);
        assert_eq!(reconcile(&changed, &amk, 3), Reconciled::Rewound, "a server serving an older epoch keeps the device signed in, in fault");
    }

    /// SPEC 7.5, 15.8.1: the amk wrap opens under the password key at the served epoch, which only a
    /// holder of that key can have written, so a private-key wrap that then does not open is a server
    /// fault: the master key is not used, nothing is signed out and no key is made.
    #[test]
    fn past_epoch_zero_a_private_key_wrap_that_does_not_open_is_a_fault_not_a_new_key() {
        let (pw, amk, sk) = (generate_key(), generate_key(), generate_key());
        let id = Uuid::from_u128(7);
        let mut tampered = account(1, wrap_amk(&pw, id, 1, &amk), &amk, &sk);
        tampered.private_key = wrap_key(&generate_key(), WrapUse::PrivateKey, &sk);

        assert_eq!(master_key(&tampered, &pw, None), Some(amk), "the wrap opens: the account did not move away");
        assert!(!usable(&tampered, &amk));
        assert!(!crate::auth::credentials::may_create_keypair(&tampered));

        let reconciled = reconcile(&tampered, &pw, 0);
        assert_eq!(reconciled, Reconciled::KeypairFault, "caught up to: no sign-out, the held key kept");
        assert!(faulted(&tampered, &reconciled, &pw, false));
    }

    #[test]
    fn a_newer_epoch_this_password_does_not_open_is_a_changed_key() {
        let (pw, new_pw, amk, sk) = (generate_key(), generate_key(), generate_key(), generate_key());
        let mut moved = account(2, wrap_amk(&new_pw, Uuid::from_u128(7), 2, &amk), &amk, &sk);
        assert_eq!(master_key(&moved, &pw, Some(1)), None);
        assert_eq!(reconcile(&moved, &pw, 0), Reconciled::Lost);

        moved.private_key = wrap_key(&generate_key(), WrapUse::PrivateKey, &sk);
        assert_eq!(master_key(&moved, &pw, Some(1)), None, "a broken keypair does not turn a changed key into a fault");
        assert_eq!(reconcile(&moved, &pw, 0), Reconciled::Lost);
    }

    /// Someone with the password rotates the master key: every other device holds a key the new
    /// wrap does not open, and signs out rather than wait in the fault state, whatever the served
    /// keypair looks like.
    #[test]
    fn a_rotation_by_another_password_holder_signs_the_other_devices_out() {
        let (held_amk, thief_pw, new_amk, sk) = (generate_key(), generate_key(), generate_key(), generate_key());
        let id = Uuid::from_u128(7);
        let rotated = account(2, wrap_amk(&thief_pw, id, 2, &new_amk), &new_amk, &generate_key());
        assert_eq!(reconcile(&rotated, &held_amk, 1), Reconciled::Lost);

        let mut broken = account(2, wrap_amk(&thief_pw, id, 2, &new_amk), &new_amk, &sk);
        broken.private_key = wrap_key(&generate_key(), WrapUse::PrivateKey, &sk);
        assert_eq!(reconcile(&broken, &held_amk, 1), Reconciled::Lost);
        assert!(!faulted(&rotated, &Reconciled::Unchanged, &new_amk, false), "the rotated account itself is healthy");
    }

    #[test]
    fn at_epoch_zero_a_private_key_wrap_that_does_not_open_keeps_the_password_key() {
        let (pw, sk) = (generate_key(), generate_key());
        let mut tampered = account(0, None, &pw, &sk);
        tampered.private_key = wrap_key(&generate_key(), WrapUse::PrivateKey, &sk);
        assert_eq!(master_key(&tampered, &pw, None), Some(pw));
        assert!(usable(&tampered, &pw));
        assert_eq!(reconcile(&tampered, &pw, 0), Reconciled::Unchanged);
        assert!(faulted(&tampered, &Reconciled::Unchanged, &pw, false));
    }

    /// SPEC 7.5 "The held key", 11 (backlog 37.137 (ii+)): a plain sign-out drops the account key,
    /// but sets it aside with its epoch while this device shows "Securing..." for its account; an
    /// erase or a deletion drops it whatever.
    #[test]
    fn a_plain_sign_out_drops_the_key_but_sets_it_aside_while_securing() {
        let a = Uuid::from_u128(1);
        let signed_in = |securing: bool| {
            let mut state = LocalStorageState::default();
            state.remember_account_key(a, 2, "k2".into());
            if securing {
                state.securing.push(a);
            }
            state
        };
        let aside = |state: &LocalStorageState| state.previous_account_keys.get(&a).cloned().unwrap_or_default();
        let kept = vec![crate::common::local_storage::PreviousAccountKey { key: "k2".into(), epoch: 2 }];

        for (securing, plain, expected) in [(false, true, vec![]), (true, true, kept), (true, false, vec![])] {
            let mut state = signed_in(securing);
            drop_account_key(&mut state, plain);
            assert_eq!((state.account_key.clone(), state.account_key_owner, state.account_key_epoch), (None, None, None), "{securing} {plain}");
            assert_eq!(aside(&state), expected, "{securing} {plain}");
        }
    }

    #[test]
    fn a_replaced_key_is_kept_aside_for_its_account_only() {
        let mut state = LocalStorageState::default();
        let (a, b) = (Uuid::from_u128(1), Uuid::from_u128(2));
        state.remember_account_key(a, 0, "k0".into());
        state.remember_account_key(a, 1, "k1".into());
        state.remember_account_key(b, 0, "kb".into());

        assert_eq!(state.previous_account_keys[&a].iter().map(|p| p.key.as_str()).collect::<Vec<_>>(), ["k0", "k1"]);
        assert!(!state.previous_account_keys.contains_key(&b));
        assert_eq!(state.amk_epoch_pins[&a], 1);
        assert_eq!(state.held_amk_epoch(), 0);
    }

    /// SPEC 15.8.1: a private key served without its public half, or a wrap that no longer opens,
    /// puts the account in the fault state at the same epoch, the device signed in.
    #[test]
    fn a_lost_or_altered_keypair_is_an_account_fault() {
        let (amk, sk) = (generate_key(), generate_key());
        let healthy = account(1, None, &amk, &sk);
        assert!(!faulted(&healthy, &Reconciled::Unchanged, &amk, false));
        assert!(faulted(&healthy, &Reconciled::Rewound, &amk, false));

        let mut lost = healthy.clone();
        lost.public_key = None;
        assert!(faulted(&lost, &Reconciled::Unchanged, &amk, false));
        assert!(faulted(&account(1, None, &generate_key(), &sk), &Reconciled::Unchanged, &amk, false), "a wrap that does not open");
        assert!(!faulted(&healthy, &Reconciled::CaughtUp(amk), &generate_key(), false), "checked under the key caught up to");
    }

    #[test]
    fn the_account_key_error_has_a_message() {
        let known = crate::i18n::locale_ids(crate::i18n::FALLBACK);
        assert!(known.contains("error-account-key-changed"));
        assert_eq!(crate::common::error_key(&ServerFnError::new(errors::ACCOUNT_KEY_CHANGED)), "error-account-key-changed");
    }
}
