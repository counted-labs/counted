//! The account master key a device holds, and what happens when another device changes it
//! (docs/plans/key-lifecycle.md §3).
//!
//! At epoch 0 the master key is the password-derived key itself. Past it, `amk_wrap` holds a random
//! master key under the password-derived key, and every account-key write names the epoch it was
//! made under: the server refuses a stale one with 409 `ACCOUNT_KEY_CHANGED`, which lands here.

use api::auth::auth_controller::{logout, me};
use dioxus::prelude::*;
use shared::{errors, Account, EncryptedPair};
use uuid::Uuid;

use crate::common::{flush_session, read_from_ls, write_to_ls, Flash, LocalStorageState};
use crate::crypto::{forget_decrypted, key_from_fragment, key_to_fragment, open_amh, open_amk, public_key_of, unwrap_key, wrap_key, WrapUse};

/// Set by any write the server refused with `ACCOUNT_KEY_CHANGED`; `use_app_contexts` settles it.
pub static ACCOUNT_KEY_STALE: GlobalSignal<bool> = Signal::global(|| false);

/// The re-reads `settle_stale` was asked for, numbered in asking order, and the last of them that
/// answered: a held key change refused for a changed key waits for one asked after the refusal
/// (backlogs 0.1035, 0.1038).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ReReads {
    pub asked: u64,
    pub answered: u64,
}

impl ReReads {
    pub fn ask(&mut self) -> u64 {
        self.asked += 1;
        self.asked
    }

    /// Whether the re-read numbered `asked` is the latest answered, so the one to settle from: an
    /// earlier one answering after a later is not.
    pub fn answer(&mut self, asked: u64) -> bool {
        let latest = asked > self.answered;
        self.answered = self.answered.max(asked);
        latest
    }
}

pub static RE_READS: GlobalSignal<ReReads> = Signal::global(ReReads::default);

thread_local! {
    /// The master key this run last opened when the store did not take it (a store that does not
    /// read, a full disk or quota), with its account and the epoch it was opened at (backlog 0.1036).
    static UNSTORED: std::cell::Cell<Option<(Uuid, [u8; 32], i32)>> = const { std::cell::Cell::new(None) };
}

fn unstored() -> Option<(Uuid, [u8; 32], i32)> {
    UNSTORED.get()
}

/// The key this run opened that the store did not take, with its epoch, while the store holds no
/// key or an older one of the same account, a sign-out write having failed too (backlog 0.1037).
/// A key stored at an equal or higher epoch, another tab's, or another account's, wins, and so does
/// a pin above its epoch, a key another tab stored there then dropped at a sign-out.
fn unstored_held(state: &LocalStorageState) -> Option<([u8; 32], i32)> {
    unstored_held_by(state).map(|(_, key, epoch)| (key, epoch))
}

fn unstored_held_by(state: &LocalStorageState) -> Option<(Uuid, [u8; 32], i32)> {
    let (account, key, epoch) = unstored()?;
    let older = state.account_key.is_none() || (state.account_key_owner == Some(account) && state.held_amk_epoch() < epoch);
    let pinned_above = state.amk_epoch_pins.get(&account).is_some_and(|pin| *pin > epoch);
    (older && !pinned_above).then_some((account, key, epoch))
}

/// The account this device holds the master key of, and that key: the one this run opened that the
/// store did not take ([`unstored_held`]), else the one stored (backlog 0.1040).
pub fn held_master(state: &LocalStorageState) -> Option<(Uuid, [u8; 32])> {
    match unstored_held_by(state) {
        Some((account, key, _)) => Some((account, key)),
        None => Some((state.account_key_owner?, key_from_fragment(state.account_key.as_deref()?).ok()?)),
    }
}

pub fn forget_unstored() {
    UNSTORED.set(None);
}

/// The epoch of the key this device holds, for a write that wraps nothing under it.
pub fn held_amk_epoch() -> Option<i32> {
    Some(held_epoch(&read_from_ls()))
}

/// The epoch of the key this run opened that the store did not take ([`unstored_held`]), else of
/// the key held in `state`.
pub fn held_epoch(state: &LocalStorageState) -> i32 {
    unstored_held(state).map_or_else(|| state.held_amk_epoch(), |(_, epoch)| epoch)
}

/// The epoch a write made under `key` names, read from `state` together with the key it belongs
/// to: `None` once `key` is not the key held there, replaced while the write was being made (a
/// catch-up, a held change taken as landed, another tab), so no write goes out under a replaced key
/// at the epoch of the next (backlog 0.1032). The epoch `key` was opened at if it is the one this
/// run opened and the store did not take, while the store holds no key or an older one of the same
/// account ([`unstored_held`], backlogs 0.1036, 0.1037).
pub fn epoch_of(state: &LocalStorageState, key: &[u8; 32]) -> Option<i32> {
    match unstored_held(state) {
        Some((opened, epoch)) => (opened == *key).then_some(epoch),
        None => state.account_key.as_ref().is_some_and(|stored| *stored == key_to_fragment(key)).then(|| state.held_amk_epoch()),
    }
}

/// The account `key` is held for in `state`, named beside the epoch on a write made under it: the
/// server refuses it once the session names another account, moved by another tab before this one
/// learnt of it, which no check of the store here can see in time (backlog 0.1047).
pub fn account_of(state: &LocalStorageState, key: &[u8; 32]) -> Option<Uuid> {
    held_master(state).and_then(|(account, held)| (held == *key).then_some(account))
}

/// [`epoch_of`] and [`account_of`] read from one store, for a write that cannot go without its
/// blob: a key no longer held is refused here, as the server refuses a stale epoch.
pub fn amk_named_in(state: &LocalStorageState, key: &[u8; 32]) -> Result<(Option<i32>, Option<Uuid>), ServerFnError> {
    let epoch = epoch_of(state, key).ok_or_else(|| crate::common::refused(errors::ACCOUNT_KEY_CHANGED, 409))?;
    Ok((Some(epoch), account_of(state, key)))
}

/// [`amk_named_in`] read from the store, a refusal settled as the server's is.
pub fn amk_named_for(key: &[u8; 32]) -> Result<(Option<i32>, Option<Uuid>), ServerFnError> {
    let named = amk_named_in(&read_from_ls(), key);
    note(&named);
    named
}

/// `project_key` escrowed under `account_key`, with the epoch to send and the account it is held for
/// ([`account_of`]), all read from `state`: no escrow and no account once `account_key` is not the key
/// held there, the membership going up without it and the next sync escrowing under the key held
/// then (`account_sync::to_push`).
pub fn escrow(state: &LocalStorageState, account_key: Option<&[u8; 32]>, project_id: Uuid, project_key: &[u8; 32]) -> (Option<EncryptedPair>, Option<i32>, Option<Uuid>) {
    let held = account_key.filter(|ak| epoch_of(state, ak).is_some());
    let key = held.and_then(|ak| wrap_key(ak, WrapUse::Escrow(project_id), project_key));
    (key, Some(held_epoch(state)), held.and_then(|ak| account_of(state, ak)))
}

/// The key a re-read settles from, with its epoch: the one this run opened that the store did not
/// take over an older one ([`unstored_held`]), else the one stored for `account`, which another tab
/// may have moved on since this one read it, else the one in memory. `None` while the store holds
/// another account's key, whose epoch says nothing of this one's.
pub fn held_for(state: &LocalStorageState, account: Uuid, in_memory: [u8; 32]) -> Option<([u8; 32], i32)> {
    if state.account_key.is_some() && state.account_key_owner.is_some_and(|owner| owner != account) {
        return None;
    }
    let stored = || state.account_key.as_deref().and_then(|k| key_from_fragment(k).ok());
    let held = unstored_held(state).map(|(key, _)| key).or_else(stored).unwrap_or(in_memory);
    Some((held, epoch_of(state, &held).unwrap_or(state.held_amk_epoch())))
}

/// Asks for the re-read that moves this tab to the key stored for `account` when `key`, the one in
/// memory, is not it: another tab replaced it, and every write under it is skipped or refused until
/// then (backlog 0.1032).
pub fn note_replaced(state: &LocalStorageState, account: Uuid, key: &[u8; 32]) {
    if replaced(state, account, key) {
        *ACCOUNT_KEY_STALE.write() = true;
    }
}

pub fn replaced(state: &LocalStorageState, account: Uuid, key: &[u8; 32]) -> bool {
    held_for(state, account, *key).is_some_and(|(held, _)| held != *key)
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
/// ones a marked wrap at that epoch may give back (SPEC 7.5 "The held key", backlogs 37.137, 37.140),
/// the one this run opened that the store did not take first ([`unstored_held`], backlog 0.1040).
pub fn held_at(state: &LocalStorageState, account: Uuid, epoch: i32) -> Vec<[u8; 32]> {
    let unstored = unstored_held_by(state).filter(|(a, _, e)| *a == account && *e == epoch).map(|(_, key, _)| key);
    let current = state.account_key.as_deref().filter(|_| state.account_key_owner == Some(account) && state.held_amk_epoch() == epoch);
    let aside = state.previous_account_keys.get(&account).into_iter().flatten().filter(|p| p.epoch == epoch).map(|p| p.key.as_str());
    unstored.into_iter().chain(current.into_iter().chain(aside).filter_map(|k| key_from_fragment(k).ok())).collect()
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
    forget_unstored();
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

/// Keeps the account key across a reload: once the session is restored from the cookie, the
/// password is gone. A different key this device held for the account is set aside, not dropped.
/// Every sign-in goes through here before `auth` is set, so the account never shows the personal
/// project of the one before it on a shared device (backlog 37.144).
pub fn remember(ls_ctx: Signal<LocalStorageState>, account: &Account, key: &[u8; 32]) {
    let mut ls_ctx = ls_ctx;
    let mut state = read_from_ls();
    state.remember_account_key(account.id, account.amk_epoch, key_to_fragment(key));
    crate::preferences::settle_personal(&mut state, account, Some(key));
    UNSTORED.set((!write_to_ls(&state)).then_some((account.id, *key, account.amk_epoch)));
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
    forget_unstored();
    let mut state = read_from_ls();
    state.set_aside_account_key(None);
    state.account_key_owner = None;
    write_to_ls(&state);
    ls_ctx.set(state);
    forget_session_memory();
    key_ctx.set(None);
    auth.set(None);
    if let Some(mut flash) = try_consume_context::<Signal<Option<Flash>>>() {
        flash.set(Some(Flash::err(crate::tid!("error-account-key-changed"))));
    }
}

fn forget_session_memory() {
    forget_decrypted();
    crate::widgets::clear();
    crate::evening_reminder::clear();
    crate::common::request_once::forget_all();
    crate::common::drop_undos();
    crate::common::claim_tags::forget_tags_sent();
    crate::expenses::helpers::my_spending::forget_parked_rules();
}

/// Whether the tab follows `served`, the account the session cookie names, as a new sign-in: it is
/// not the one signed in, or, none signed in, not the one the store holds `in_memory` for, a key the
/// store holds for nobody included (another tab signed the browser in to it, backlog 0.1034, or
/// replaced the key since this tab read it). A tab holding neither follows nothing.
pub fn follows_another(state: &LocalStorageState, signed_in: Option<&Account>, in_memory: Option<&[u8; 32]>, served: &Account) -> bool {
    let holder = |in_memory: &[u8; 32]| held_master(state).filter(|(_, key)| key == in_memory).map(|(owner, _)| owner);
    match (signed_in, in_memory) {
        (Some(a), _) => a.id != served.id,
        (None, Some(key)) => holder(key) != Some(served.id),
        (None, None) => false,
    }
}

/// The store as a sign-in of `account` leaves it (backlog 37.144): another account's key set aside, no
/// longer the key held, the personal project settled by owner. Returns the key stored for `account`, if any.
pub fn follow(state: &mut LocalStorageState, account: &Account) -> Option<[u8; 32]> {
    if state.account_key_owner != Some(account.id) {
        state.set_aside_account_key(None);
        state.account_key_owner = None;
    }
    let key = state.account_key.as_deref().and_then(|k| key_from_fragment(k).ok());
    crate::preferences::settle_personal(state, account, key.as_ref());
    key
}

/// Follows the cookie another tab moved to `account` as a sign-in would, never logging it out: the
/// first account's keys, held changes, recovery key on show and session memory dropped, the key
/// stored for `account` taken, none when the store holds none (backlogs 0.1034, 0.1045).
pub fn follow_session(
    mut ls_ctx: Signal<LocalStorageState>,
    mut key_ctx: Signal<Option<[u8; 32]>>,
    mut auth: Signal<Option<Account>>,
    account: &Account,
) -> Option<[u8; 32]> {
    forget_unstored();
    let mut state = read_from_ls();
    let key = follow(&mut state, account);
    write_to_ls(&state);
    ls_ctx.set(state);
    forget_session_memory();
    *crate::held_writes::HELD_PASSWORD.write() = None;
    *crate::held_writes::HELD_RECOVERY.write() = None;
    *crate::held_writes::RECOVERY_KEY_TO_SHOW.write() = None;
    key_ctx.set(key);
    auth.set(Some(account.clone()));
    key
}

/// The re-read `settle_stale` makes, apart so a test can answer it (backlog 0.1042).
trait ReRead {
    async fn me(&self) -> Result<Option<Account>, ServerFnError>;
}

struct Server;

impl ReRead for Server {
    async fn me(&self) -> Result<Option<Account>, ServerFnError> {
        me().await
    }
}

/// After a refused write: catch up if the held key ([`held_for`]) opens the new epoch, take a held
/// change served as its own landing as landed (backlog 0.1029), sign out otherwise.
pub async fn settle_stale(
    ls_ctx: Signal<LocalStorageState>,
    key_ctx: Signal<Option<[u8; 32]>>,
    auth: Signal<Option<Account>>,
) {
    settle_stale_through(&Server, ls_ctx, key_ctx, auth).await
}

async fn settle_stale_through(
    calls: &impl ReRead,
    ls_ctx: Signal<LocalStorageState>,
    key_ctx: Signal<Option<[u8; 32]>>,
    auth: Signal<Option<Account>>,
) {
    let mut key_ctx = key_ctx;
    let mut auth = auth;
    let asked = RE_READS.write().ask();
    let Ok(Some(account)) = calls.me().await else { return };
    if !RE_READS.write().answer(asked) {
        return;
    }
    let another = follows_another(&read_from_ls(), auth.peek().as_ref(), key_ctx.peek().as_ref(), &account);
    let in_memory = match another {
        true => follow_session(ls_ctx, key_ctx, auth, &account),
        false => key_ctx(),
    };
    let Some(in_memory) = in_memory else { return };
    let Some((held, held_epoch)) = held_for(&read_from_ls(), account.id, in_memory) else { return };
    let reconciled = reconcile(&account, &held, held_epoch);
    if reconciled != Reconciled::Lost {
        note_fault(ls_ctx, &account, &reconciled, &held);
    }
    match reconciled {
        Reconciled::CaughtUp(amk) => {
            remember(ls_ctx, &account, &amk);
            key_ctx.set(Some(amk));
        }
        Reconciled::Lost if another => return key_ctx.set(None),
        Reconciled::Lost if crate::held_writes::landed_before_sign_out(ls_ctx, auth, key_ctx, &account).is_some() => return,
        Reconciled::Lost => return sign_out_stale(ls_ctx, key_ctx, auth).await,
        _ if held != in_memory => key_ctx.set(Some(held)),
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
    let now = shared::time::DateTime::now_utc().unix_secs();
    crate::common::update_ls_if_changed(ls_ctx, |state| judge(state, account, reconciled, held, now));
}

/// [`note_fault`] on `state`: the own identity pin raised in the same write, and its fault counted
/// with the others (SPEC 15.8.1, 15.10.7 "When a pin is written", backlog 0.763 (c)), never as a
/// keypair fault, which would drop the held key and lock a planted key's owner out.
pub fn judge(state: &mut LocalStorageState, account: &Account, reconciled: &Reconciled, held: &[u8; 32], now: i64) {
    let fault = faulted(account, reconciled, held, state.raw_wraps_ok(account.id));
    let identity = match reconciled {
        Reconciled::Unchanged => crate::auth::identity_key::note_own(state, account, held),
        Reconciled::CaughtUp(amk) => crate::auth::identity_key::note_own(state, account, amk),
        _ => false,
    };
    crate::server_fault::mark_account(state, account.id, fault || identity, now);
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

    /// Backlog 0.1032: a write names the epoch of the key it was made under, read with that key,
    /// and none once the store replaced it; an escrow then goes up without its key.
    #[test]
    fn a_write_names_the_epoch_of_its_own_key_or_none() {
        let (a, project) = (Uuid::from_u128(1), Uuid::from_u128(2));
        let (k1, k2, pk) = (generate_key(), generate_key(), generate_key());
        let mut state = LocalStorageState::default();
        state.remember_account_key(a, 1, key_to_fragment(&k1));
        assert_eq!(epoch_of(&state, &k1), Some(1));
        state.remember_account_key(a, 2, key_to_fragment(&k2));
        assert_eq!((epoch_of(&state, &k1), epoch_of(&state, &k2)), (None, Some(2)));
        assert_eq!(epoch_of(&LocalStorageState::default(), &k2), None, "no key held");

        assert_eq!(escrow(&state, Some(&k1), project, &pk).0, None);
        assert_eq!(escrow(&state, None, project, &pk).0, None);
        let (wrapped, epoch, named) = escrow(&state, Some(&k2), project, &pk);
        assert_eq!((epoch, named), (Some(2), Some(a)), "the account named beside the epoch (backlog 0.1047)");
        assert_eq!((account_of(&state, &k2), account_of(&state, &k1)), (Some(a), None));
        assert_eq!(amk_named_in(&state, &k2).unwrap(), (Some(2), Some(a)));
        assert!(amk_named_in(&state, &k1).is_err());
        let ownerless = LocalStorageState { account_key: Some(key_to_fragment(&k2)), ..Default::default() };
        assert_eq!((epoch_of(&ownerless, &k2), account_of(&ownerless, &k2)), (Some(0), None), "a key stored with no owner names no account");
        assert_eq!(crate::crypto::open_wrap(&k2, WrapUse::Escrow(project), &wrapped.unwrap()).map(|o| o.key), Some(pk));
    }

    /// Backlog 0.1032: in a tab whose key another tab replaced, the re-read settling a write refused
    /// on the device takes the key stored for the account, at its epoch, so the next write goes
    /// under it; one stored for another account is not taken.
    #[test]
    fn a_re_read_settles_from_the_key_stored_for_the_account() {
        let (a, b) = (Uuid::from_u128(1), Uuid::from_u128(2));
        let (in_memory, stored) = (generate_key(), generate_key());
        let mut state = LocalStorageState::default();
        state.remember_account_key(a, 2, key_to_fragment(&stored));
        assert_eq!(held_for(&state, a, in_memory), Some((stored, 2)));
        assert_eq!(held_for(&state, b, in_memory), None, "no epoch of another account's key");
        assert_eq!(held_for(&LocalStorageState::default(), a, in_memory), Some((in_memory, 0)));

        assert!(replaced(&state, a, &in_memory), "a re-read is asked for");
        assert!(!replaced(&state, a, &stored), "none once the tab holds the key stored, so it asks once");
        assert!(!replaced(&state, b, &in_memory), "nor for another account's key");
    }

    /// Backlog 0.1036: a sign-in whose store write fails (a store that does not read, a full disk or
    /// quota) holds the key in memory only. Its writes name the epoch it was opened at, as before
    /// 0.1032, and a key it did not open, or one the store has since replaced, names none.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_key_the_store_did_not_take_names_the_epoch_it_was_opened_at() {
        use crate::common::local_storage::LS_KEY;
        use dioxus::dioxus_core::{ScopeId, VirtualDom};
        let mut dom = VirtualDom::new(|| rsx! {});
        dom.rebuild_in_place();
        crate::common::test_fixtures::with_data_dir("unstored_account_key", |_| {
            dom.in_scope(ScopeId::APP, || {
                let (pw, amk, sk, project, pk) = (generate_key(), generate_key(), generate_key(), Uuid::from_u128(3), generate_key());
                let at_zero = account(0, None, &pw, &sk);
                let at_two = account(2, wrap_amk(&pw, at_zero.id, 2, &amk), &amk, &sk);
                let ls = Signal::new(LocalStorageState::default());
                let unwritable = crate::common::persist::file_for(LS_KEY);
                std::fs::create_dir_all(&unwritable).unwrap();

                remember(ls, &at_zero, &pw);
                let stored = read_from_ls();
                assert_eq!(stored.account_key, None, "the store did not take it");
                assert_eq!(epoch_of(&stored, &pw), Some(0));
                assert!(escrow(&stored, Some(&pw), project, &pk).0.is_some());
                assert_eq!(held_for(&stored, at_zero.id, pw), Some((pw, 0)));
                assert_eq!(epoch_of(&stored, &generate_key()), None, "a key this device did not open");
                assert_eq!(escrow(&stored, Some(&pw), project, &pk).1, Some(0));

                remember(ls, &at_two, &amk);
                let stored = read_from_ls();
                assert_eq!((epoch_of(&stored, &amk), epoch_of(&stored, &pw)), (Some(2), None), "only the last key opened");
                assert_eq!(held_for(&stored, at_two.id, amk), Some((amk, 2)));
                assert_eq!((held_epoch(&stored), escrow(&stored, Some(&amk), project, &pk).1), (2, Some(2)));

                std::fs::remove_dir(&unwritable).unwrap();
                let mut another_tab = read_from_ls();
                let replacing = generate_key();
                another_tab.remember_account_key(at_two.id, 4, key_to_fragment(&replacing));
                assert!(write_to_ls(&another_tab));
                let stored = read_from_ls();
                assert_eq!(unstored(), Some((at_two.id, amk, 2)), "the record is still held");
                assert_eq!((epoch_of(&stored, &amk), epoch_of(&stored, &replacing), held_epoch(&stored)), (None, Some(4), 4), "replaced by another tab");
                assert_eq!(escrow(&stored, Some(&amk), project, &pk), (None, Some(4), None));
                assert_eq!(held_for(&stored, at_two.id, amk), Some((replacing, 4)));

                let other = generate_key();
                remember(ls, &account(3, wrap_amk(&pw, at_zero.id, 3, &other), &other, &sk), &other);
                let stored = read_from_ls();
                assert_eq!(stored.account_key, Some(key_to_fragment(&other)));
                assert_eq!((epoch_of(&stored, &amk), epoch_of(&stored, &other)), (None, Some(3)), "replaced in the store");
                assert_eq!(unstored(), None, "stored, nothing held aside");
                assert_eq!(escrow(&stored, Some(&amk), project, &pk).0, None);
            })
        });
    }

    /// Backlog 0.1037: a key the store did not take while it still holds an older key of the same
    /// account (a sign-out write failed too) is the key held, at the epoch it was opened at. One
    /// stored at an equal or higher epoch, or for another account, still wins, so a replaced key
    /// names nothing and no key is paired with an epoch it was not opened at.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_key_the_store_did_not_take_wins_over_an_older_key_of_the_account() {
        use crate::common::local_storage::LS_KEY;
        use dioxus::dioxus_core::{ScopeId, VirtualDom};
        let mut dom = VirtualDom::new(|| rsx! {});
        dom.rebuild_in_place();
        crate::common::test_fixtures::with_data_dir("unstored_over_older", |_| {
            dom.in_scope(ScopeId::APP, || {
                let (pw, amk, sk, project, pk) = (generate_key(), generate_key(), generate_key(), Uuid::from_u128(3), generate_key());
                let at_zero = account(0, None, &pw, &sk);
                let at_two = account(2, wrap_amk(&pw, at_zero.id, 2, &amk), &amk, &sk);
                let ls = Signal::new(LocalStorageState::default());
                remember(ls, &at_zero, &pw);
                std::fs::create_dir_all(crate::common::persist::file_for(LS_KEY).with_extension("json.tmp")).unwrap();

                remember(ls, &at_two, &amk);
                let stored = read_from_ls();
                assert_eq!((stored.account_key.clone(), stored.held_amk_epoch()), (Some(key_to_fragment(&pw)), 0), "the store kept the older key");
                assert_eq!((epoch_of(&stored, &amk), epoch_of(&stored, &pw)), (Some(2), None));
                assert_eq!((held_epoch(&stored), held_for(&stored, at_two.id, amk)), (2, Some((amk, 2))));
                assert_eq!(reconcile(&at_two, &amk, 2), Reconciled::Unchanged, "no catch-up loop, no sign-out");
                let (wrapped, epoch, _) = escrow(&stored, Some(&amk), project, &pk);
                assert_eq!((wrapped.is_some(), epoch), (true, Some(2)));

                let mut another_account = stored.clone();
                another_account.account_key_owner = Some(Uuid::from_u128(99));
                assert_eq!((epoch_of(&another_account, &amk), held_epoch(&another_account)), (None, 0), "another account's key");
                assert_eq!(held_for(&another_account, at_two.id, amk), None);
                assert_eq!(stored.amk_epoch_pins.get(&at_two.id), Some(&0), "no pin stored from the key not stored");

                for at in [2, 3] {
                    let mut another_tab = stored.clone();
                    let replacing = generate_key();
                    another_tab.remember_account_key(at_two.id, at, key_to_fragment(&replacing));
                    assert_eq!((epoch_of(&another_tab, &amk), epoch_of(&another_tab, &replacing)), (None, Some(at)), "replaced by another tab at {at}");
                    assert_eq!((held_epoch(&another_tab), held_for(&another_tab, at_two.id, amk)), (at, Some((replacing, at))));
                    assert_eq!(escrow(&another_tab, Some(&amk), project, &pk), (None, Some(at), None));
                }

                let mut replaced_then_signed_out = stored.clone();
                replaced_then_signed_out.remember_account_key(at_two.id, 4, key_to_fragment(&generate_key()));
                (replaced_then_signed_out.account_key, replaced_then_signed_out.account_key_owner, replaced_then_signed_out.account_key_epoch) = (None, None, None);
                assert_eq!(epoch_of(&replaced_then_signed_out, &amk), None, "replaced, then the store emptied by a sign-out");
                assert_eq!(escrow(&replaced_then_signed_out, Some(&amk), project, &pk).0, None);
            })
        });
    }

    /// Backlog 0.1040: friend pins, the held `rpk`, the keys a marked wrap may give back and the
    /// compromise rotation take the key held as `epoch_of` does: the one not stored over an older
    /// stored key of the account, the one stored once it is at an equal or higher epoch, another
    /// account's, or below a pin.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn every_reader_of_the_held_key_takes_the_one_not_stored_over_an_older() {
        use crate::common::local_storage::LS_KEY;
        use dioxus::dioxus_core::{ScopeId, VirtualDom};
        let mut dom = VirtualDom::new(|| rsx! {});
        dom.rebuild_in_place();
        crate::common::test_fixtures::with_data_dir("unstored_readers", |_| {
            dom.in_scope(ScopeId::APP, || {
                forget_unstored();
                let (pw, amk, sk) = (generate_key(), generate_key(), generate_key());
                let at_zero = account(0, None, &pw, &sk);
                let at_two = account(2, wrap_amk(&pw, at_zero.id, 2, &amk), &amk, &sk);
                let ls = Signal::new(LocalStorageState::default());
                remember(ls, &at_zero, &pw);
                std::fs::create_dir_all(crate::common::persist::file_for(LS_KEY).with_extension("json.tmp")).unwrap();
                remember(ls, &at_two, &amk);
                let stored = read_from_ls();
                let id = at_two.id;
                let readers = |state: &LocalStorageState| {
                    (crate::friends::friend_pins::held_master(state), crate::auth::held_rpk::held_master(state, id), held_at(state, id, 2), held_at(state, id, 0))
                };
                assert_eq!(readers(&stored), (Some((id, amk)), Some(amk), vec![amk], vec![pw]), "the key not stored, the older stored still held at its epoch");

                for at in [2, 3] {
                    let mut another_tab = stored.clone();
                    let replacing = generate_key();
                    another_tab.remember_account_key(id, at, key_to_fragment(&replacing));
                    let at_two_held = if at == 2 { vec![replacing] } else { vec![] };
                    assert_eq!(readers(&another_tab), (Some((id, replacing)), Some(replacing), at_two_held, vec![pw]), "replaced by another tab at {at}");
                }

                let mut another_account = stored.clone();
                let other = Uuid::from_u128(99);
                another_account.account_key_owner = Some(other);
                assert_eq!(readers(&another_account), (Some((other, pw)), None, vec![], vec![]), "another account's key");

                let mut signed_out = stored.clone();
                (signed_out.account_key, signed_out.account_key_owner, signed_out.account_key_epoch) = (None, None, None);
                assert_eq!(readers(&signed_out), (Some((id, amk)), Some(amk), vec![amk], vec![]), "a store holding no key");

                let mut replaced_then_signed_out = stored.clone();
                replaced_then_signed_out.remember_account_key(id, 4, key_to_fragment(&generate_key()));
                (replaced_then_signed_out.account_key, replaced_then_signed_out.account_key_owner, replaced_then_signed_out.account_key_epoch) = (None, None, None);
                assert_eq!(readers(&replaced_then_signed_out), (None, None, vec![], vec![pw]), "a pin above it");
            })
        });
    }

    /// Answers each re-read when the test says, in the order it chooses, and notes the number
    /// `RE_READS` had asked when each call went out.
    #[cfg(not(target_arch = "wasm32"))]
    #[derive(Default)]
    struct Answers {
        asked_at_call: std::cell::RefCell<Vec<u64>>,
        served: std::cell::RefCell<Vec<Option<Account>>>,
    }

    #[cfg(not(target_arch = "wasm32"))]
    impl ReRead for Answers {
        async fn me(&self) -> Result<Option<Account>, ServerFnError> {
            let call = self.served.borrow().len();
            self.asked_at_call.borrow_mut().push(RE_READS.peek().asked);
            self.served.borrow_mut().push(None);
            let account = std::future::poll_fn(|_| self.served.borrow()[call].clone().map_or(std::task::Poll::Pending, std::task::Poll::Ready)).await;
            Ok(Some(account))
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn poll<T>(future: std::pin::Pin<&mut impl std::future::Future<Output = T>>) -> std::task::Poll<T> {
        future.poll(&mut std::task::Context::from_waker(std::task::Waker::noop()))
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn signed_in_settling(name: &str, test: impl FnOnce(Signal<LocalStorageState>, Signal<Option<[u8; 32]>>, Signal<Option<Account>>, &dyn Fn(&str) -> Account)) {
        use dioxus::dioxus_core::{ScopeId, VirtualDom};
        let mut dom = VirtualDom::new(|| rsx! {});
        dom.rebuild_in_place();
        crate::common::test_fixtures::with_data_dir(name, |_| {
            dom.in_scope(ScopeId::APP, || {
                forget_unstored();
                let (pw, sk) = (generate_key(), generate_key());
                let served = |email: &str| Account { email: email.into(), ..account(0, None, &pw, &sk) };
                test(Signal::new(LocalStorageState::default()), Signal::new(Some(pw)), Signal::new(Some(served("signed-in"))), &served);
            })
        });
    }

    /// Backlog 0.1042: a re-read asked earlier and answering after a later one is not settled from,
    /// so the account it served, older, never replaces the later one's.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn an_earlier_re_read_answering_last_is_not_settled_from() {
        signed_in_settling("re_read_order", |ls, key, auth, served| {
            let answers = Answers::default();
            let mut earlier = std::pin::pin!(settle_stale_through(&answers, ls, key, auth));
            assert!(poll(earlier.as_mut()).is_pending());
            let mut later = std::pin::pin!(settle_stale_through(&answers, ls, key, auth));
            assert!(poll(later.as_mut()).is_pending());

            answers.served.borrow_mut()[1] = Some(served("later"));
            assert!(poll(later.as_mut()).is_ready());
            assert_eq!(auth.peek().as_ref().map(|a| a.email.clone()).as_deref(), Some("later"));

            answers.served.borrow_mut()[0] = Some(served("earlier"));
            assert!(poll(earlier.as_mut()).is_ready());
            assert_eq!(auth.peek().as_ref().map(|a| a.email.clone()).as_deref(), Some("later"), "not settled from the earlier");
            assert_eq!(*RE_READS.peek(), ReReads { asked: 2, answered: 2 });
        });
    }

    /// Backlog 0.1042: a re-read is numbered before it asks the server, so a held change refused
    /// while it is under way waits for the next one asked.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_re_read_is_numbered_before_it_asks_the_server() {
        signed_in_settling("re_read_numbered", |ls, key, auth, served| {
            let answers = Answers::default();
            let mut settling = std::pin::pin!(settle_stale_through(&answers, ls, key, auth));
            assert!(poll(settling.as_mut()).is_pending());
            assert_eq!(*answers.asked_at_call.borrow(), [1]);
            assert_eq!(*RE_READS.peek(), ReReads { asked: 1, answered: 0 });

            answers.served.borrow_mut()[0] = Some(served("served"));
            assert!(poll(settling.as_mut()).is_ready());
            assert_eq!(*RE_READS.peek(), ReReads { asked: 1, answered: 1 });
        });
    }

    /// Tab A, holding `a_key` for `a` over `store`, settles a refused write whose re-read names `b`:
    /// the store, the key and the account it is left with.
    #[cfg(not(target_arch = "wasm32"))]
    fn settled_on(store: LocalStorageState, a: &Account, a_key: Option<[u8; 32]>, b: &Account) -> (LocalStorageState, Option<[u8; 32]>, Option<Uuid>) {
        assert!(write_to_ls(&store));
        let (ls, key, auth) = (Signal::new(store), Signal::new(a_key), Signal::new(Some(a.clone())));
        let answers = Answers::default();
        let mut settling = std::pin::pin!(settle_stale_through(&answers, ls, key, auth));
        assert!(poll(settling.as_mut()).is_pending());
        answers.served.borrow_mut()[0] = Some(b.clone());
        assert!(poll(settling.as_mut()).is_ready());
        (read_from_ls(), key(), auth().map(|signed_in| signed_in.id))
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn two_accounts(name: &str, test: impl FnOnce(Account, [u8; 32], Account, [u8; 32], LocalStorageState)) {
        use dioxus::dioxus_core::{ScopeId, VirtualDom};
        let mut dom = VirtualDom::new(|| rsx! {});
        dom.rebuild_in_place();
        crate::common::test_fixtures::with_data_dir(name, |_| {
            dom.in_scope(ScopeId::APP, || {
                forget_unstored();
                let (a_key, b_pw, b_key, sk) = (generate_key(), generate_key(), generate_key(), generate_key());
                let a = account(0, None, &a_key, &sk);
                let b_id = Uuid::from_u128(8);
                let b = Account { id: b_id, email: "b@example.com".into(), ..account(2, wrap_amk(&b_pw, b_id, 2, &b_key), &b_key, &sk) };
                let mut tab_a = LocalStorageState::default();
                tab_a.remember_account_key(a.id, 0, key_to_fragment(&a_key));
                (tab_a.personal_project, tab_a.personal_project_owner) = (Some(Uuid::from_u128(5)), Some(a.id));
                test(a, a_key, b, b_key, tab_a);
            })
        });
    }

    /// Backlog 0.1034: a re-read naming another account than the tab's, another tab having moved
    /// the cookie, settles as a sign-in of that account would: the first account's key set aside,
    /// its personal project dropped, the key stored for the account the cookie names taken, none
    /// when the store holds none, and no pin raised from an epoch this device has not opened.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_re_read_naming_another_account_follows_it_as_a_sign_in() {
        two_accounts("re_read_another_account", |a, a_key, b, b_key, tab_a| {
            let (stored, key, signed_in) = settled_on(tab_a.clone(), &a, Some(a_key), &b);
            assert_eq!((signed_in, key), (Some(b.id), None), "B's store write failed: B, with no key");
            assert_eq!((stored.account_key.clone(), stored.account_key_owner), (None, None));
            assert!(stored.previous_account_keys[&a.id].iter().any(|p| p.key == key_to_fragment(&a_key)), "A's key set aside");
            assert_eq!(stored.personal_project, None, "A's personal project is not B's");
            assert_eq!(stored.amk_epoch_pins.get(&b.id), None);
            assert_eq!(*RE_READS.peek(), ReReads { asked: 1, answered: 1 });

            let (_, key, signed_in) = settled_on(tab_a.clone(), &a, None, &b);
            assert_eq!((signed_in, key), (Some(b.id), None), "a tab holding no key follows too");

            let mut b_stored = tab_a.clone();
            b_stored.remember_account_key(b.id, 2, key_to_fragment(&b_key));
            let (stored, key, signed_in) = settled_on(b_stored, &a, Some(a_key), &b);
            assert_eq!((signed_in, key), (Some(b.id), Some(b_key)), "B's key, stored by the other tab");
            assert_eq!((stored.account_key_owner, stored.amk_epoch_pins.get(&b.id)), (Some(b.id), Some(&2)));
            assert_eq!(stored.personal_project, None);

            let mut b_behind = tab_a;
            b_behind.remember_account_key(b.id, 1, key_to_fragment(&generate_key()));
            let (stored, key, signed_in) = settled_on(b_behind, &a, Some(a_key), &b);
            assert_eq!((signed_in, key), (Some(b.id), None), "a key of B that opens nothing new: B with no key, the cookie not logged out");
            assert_eq!(stored.amk_epoch_pins.get(&b.id), Some(&1));
        });
    }

    /// Backlog 0.1034: a refused write, or a start, whose session names another account than the one
    /// signed in, or than the one the store holds the tab's key for, follows the session.
    #[test]
    fn a_session_naming_another_account_than_the_tab_is_followed() {
        forget_unstored();
        let (a, b, a_key, b_key) = (Uuid::from_u128(7), Uuid::from_u128(8), generate_key(), generate_key());
        let (a_account, b_account) = (Account { id: a, ..Default::default() }, Account { id: b, ..Default::default() });
        let (mut store_a, mut store_b) = (LocalStorageState::default(), LocalStorageState::default());
        store_a.remember_account_key(a, 0, key_to_fragment(&a_key));
        store_b.remember_account_key(b, 0, key_to_fragment(&b_key));
        assert!(!follows_another(&store_a, Some(&a_account), Some(&a_key), &a_account));
        assert!(follows_another(&store_a, Some(&a_account), Some(&a_key), &b_account), "a refused write");
        assert!(follows_another(&store_b, Some(&a_account), Some(&a_key), &b_account), "B's key stored by the other tab");
        assert!(!follows_another(&store_a, None, Some(&a_key), &a_account));
        assert!(follows_another(&store_a, None, Some(&a_key), &b_account), "a start whose store holds A's key");
        assert!(follows_another(&store_b, None, Some(&a_key), &b_account), "a start whose key the store replaced by B's");
        assert!(!follows_another(&store_b, None, Some(&b_key), &b_account));
        assert!(follows_another(&LocalStorageState::default(), None, Some(&a_key), &b_account), "a key the store holds for nobody");
        assert!(!follows_another(&LocalStorageState::default(), None, None, &b_account), "a tab holding neither");

        let (mut replaced, newer) = (store_a.clone(), generate_key());
        replaced.remember_account_key(a, 2, key_to_fragment(&newer));
        assert!(follows_another(&replaced, None, Some(&a_key), &a_account), "a start whose key another tab replaced");
        assert_eq!(follow(&mut replaced, &a_account), Some(newer), "which ends on the key stored for the account");
        assert_eq!(replaced.previous_account_keys[&a].len(), 1, "nothing more set aside");
    }

    /// Backlog 0.1045: once it follows the cookie to B, the tab holds no key of A, stored or not,
    /// so no friend pin record goes to B sealed under A's key (`friends_service::pinned_view`).
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_tab_following_another_account_holds_no_key_of_the_first() {
        two_accounts("follow_holds_none_of_the_first", |a, a_key, b, _, tab_a| {
            let (stored, _, _) = settled_on(tab_a, &a, Some(a_key), &b);
            assert_eq!(crate::friends::friend_pins::held_master(&stored), None, "A's stored key");

            UNSTORED.set(Some((a.id, a_key, 0)));
            let (stored, _, _) = settled_on(LocalStorageState::default(), &a, Some(a_key), &b);
            assert_eq!((crate::friends::friend_pins::held_master(&stored), unstored()), (None, None), "A's key the store did not take");
        });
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

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_account_key_error_has_a_message() {
        let known = crate::i18n::locale_ids(crate::i18n::FALLBACK);
        assert!(known.contains("error-account-key-changed"));
        assert_eq!(crate::common::error_key(&ServerFnError::new(errors::ACCOUNT_KEY_CHANGED)), "error-account-key-changed");
    }
}
