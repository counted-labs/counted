//! Key changes the server held back with a 503 `NOT_DURABLE` or a 409 `PINNED_WRITES_FROZEN` (SPEC
//! 15.10.7 A1, A4, backlog 0.36): shown as queued with a clock, never as an error or a toast, and
//! sent again on their own, but a routine password change past epoch 0, which no honest server
//! holds and which is never sent again (backlog 0.801 (b)). A project key change is kept in the device store; a held password change
//! (backlog 0.60), or the rotation of one made during a freeze, and a recovery-key save (backlog
//! 0.56) are kept in memory only, their secrets never written down: if the app closed before one
//! landed, Security shows it to redo. Restoring a key generation, made signed out, is sent again in
//! place by [`until_not_held`].

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use shared::Account;
use std::collections::HashMap;
use uuid::Uuid;

use crate::auth::account_rotation::{finish_held, finish_held_recovery, held_outlived, keep_landed_rpk, own_landing, Changed, HeldPassword, HeldRecovery, Rotated};
use crate::common::local_storage::{key_of, read_from_ls, reads_newer_format, LocalStorageState};
use crate::common::{answered, error_key, hold_retry_ms, refusal_key, update_ls, update_ls_if_changed, Flash, ProjectKey};
use crate::decrypted::user_name;
use crate::rotation_flow::{load_audience, rotate, Removal};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HeldRotation {
    pub project_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removee: Option<i32>,
    /// The confirmed reset of the claims (backlog 25.65 (d)), sent again as one.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reset: bool,
}

/// A held key change that landed, kept on its project until the new-link sheet it owes is closed
/// (backlog 0.57): who left, if anyone, how many members got the key and how many need the link.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Landed {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removee: Option<i32>,
    pub boxed: usize,
    pub by_link: usize,
}

pub static HELD_PASSWORD: GlobalSignal<Option<HeldPassword>> = Signal::global(|| None);
pub static HELD_RECOVERY: GlobalSignal<Option<HeldRecovery>> = Signal::global(|| None);
pub static RECOVERY_KEY_TO_SHOW: GlobalSignal<Option<String>> = Signal::global(|| None);

const TICK_MS: u32 = 5_000;

#[derive(Debug, Clone, PartialEq)]
pub enum RotationFailure {
    Queued { retry_ms: u32 },
    Shown(&'static str),
}

/// A rotation the sheet could not finish: queued when the server held it back, shown otherwise.
pub fn rotation_failed(state: &mut LocalStorageState, project_id: Uuid, removee: Option<i32>, reset: bool, e: &ServerFnError) -> RotationFailure {
    let Some(retry_ms) = hold_retry_ms(e, 1) else { return RotationFailure::Shown(error_key(e)) };
    let held = HeldRotation { project_id, removee, reset };
    if !state.held_rotations.contains(&held) {
        state.held_rotations.push(held);
    }
    RotationFailure::Queued { retry_ms }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Retried {
    Landed,
    Wait(u32),
    Unanswered,
    /// Kept until the re-read of the account answers, then sent once more (backlog 0.1035).
    AfterReRead,
    Dropped(&'static str),
}

/// A held rotation sent again: off the queue once it lands or is refused for another reason, kept
/// with its next wait while the server still holds it, kept as is while nothing answers or while
/// the account key it was sent under is no longer the one stored, so the next pass sends it under
/// the key held then, once (backlog 0.1032). Refused for a changed key while the key stored is still
/// the one it went under, another device having changed it, it is kept until the re-read answers
/// and sent once more, `re_read` set: refused then, it leaves the queue (backlog 0.1035). A refusal
/// reads as the rotation sheet's (backlog 0.395, 0.780).
pub fn after_retry(state: &mut LocalStorageState, held: &HeldRotation, sent_under: &[u8; 32], result: &Result<Landed, ServerFnError>, refusals: u32, re_read: bool) -> Retried {
    let outcome = match result {
        Ok(landed) => {
            if let Some(entry) = state.projects.iter_mut().find(|p| p.project_id == held.project_id) {
                entry.landed.push(landed.clone());
            }
            Retried::Landed
        }
        Err(e) if crate::auth::account_key::is_account_key_changed(e) && crate::auth::account_key::epoch_of(state, sent_under).is_none() => return Retried::Unanswered,
        Err(e) if crate::auth::account_key::is_account_key_changed(e) && !re_read => return Retried::AfterReRead,
        Err(e) => match resend_outcome(e, refusals) {
            Retried::Dropped(_) => Retried::Dropped(refusal_key(e, reads_newer_format(state, held.project_id))),
            kept => return kept,
        },
    };
    state.held_rotations.retain(|h| h != held);
    outcome
}

/// A held write sent again and failed: kept with its next wait while the server still holds it,
/// kept as is while nothing answers, dropped once refused, on the device too (backlog 0.75).
fn resend_outcome(e: &ServerFnError, refusals: u32) -> Retried {
    match hold_retry_ms(e, refusals) {
        Some(ms) => Retried::Wait(ms),
        None if !answered(e) => Retried::Unanswered,
        None => Retried::Dropped(error_key(e)),
    }
}

pub fn landed_change(state: &LocalStorageState, project_id: Uuid) -> Option<Landed> {
    state.projects.iter().find(|p| p.project_id == project_id)?.landed.first().cloned()
}

pub fn dismiss_landed(state: &mut LocalStorageState, project_id: Uuid) {
    if let Some(entry) = state.projects.iter_mut().find(|p| p.project_id == project_id).filter(|p| !p.landed.is_empty()) {
        entry.landed.remove(0);
    }
}

pub fn held_removals(state: &LocalStorageState, project_id: Uuid) -> Vec<i32> {
    state.held_rotations.iter().filter(|h| h.project_id == project_id).filter_map(|h| h.removee).collect()
}

pub fn key_change_held(state: &LocalStorageState, project_id: Uuid) -> bool {
    state.held_rotations.iter().any(|h| h.project_id == project_id && h.removee.is_none())
}

fn mark(accounts: &mut Vec<Uuid>, account: Uuid, on: bool) {
    accounts.retain(|a| *a != account);
    if on {
        accounts.push(account);
    }
}

pub fn set_securing(state: &mut LocalStorageState, account: Uuid, on: bool) {
    mark(&mut state.securing, account, on);
    if !on {
        state.securing_keys.remove(&account);
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SecuringKey {
    pub epoch: i32,
    pub public_key: Vec<u8>,
}

fn mark_securing(state: &mut LocalStorageState, account: Uuid, served: Option<&Account>) {
    set_securing(state, account, true);
    if let Some(noted) = served.and_then(|a| Some(SecuringKey { epoch: a.amk_epoch, public_key: a.public_key.clone()? })) {
        state.securing_keys.entry(account).or_insert(noted);
    }
}

/// A sign-in with the held key on a marked wrap shows "Securing..." and its finish; one on an
/// unmarked wrap above the pin has seen the rotation land elsewhere, a routine change it outlived
/// with it (SPEC 7.5 "The held key", backlog 0.1028), but above a pin at epoch 0, where nothing was
/// marked and another device's routine change lands too: there only the `held` rotation's own
/// landing ends it (backlog 0.1049).
pub fn securing_at_sign_in(state: &mut LocalStorageState, account: &Account, pinned: Option<i32>, marked: bool, held: Option<&HeldPassword>, key: &[u8; 32]) {
    if marked {
        mark_securing(state, account.id, Some(account));
    } else if pinned.is_some_and(|pin| account.amk_epoch > pin) && state.securing.contains(&account.id) && rotation_landed(state, account, pinned, held, key) {
        clear_held(state, account.id, true);
    }
}

/// Above a pin past epoch 0, a mark that noted its served public key gives way only to another one
/// whose private key `key` opens: a restored generation brings its keypair back (backlog 0.1055).
/// One noted at epoch 0, under the password the rotation replaces, gives way to its own landing only.
fn rotation_landed(state: &LocalStorageState, account: &Account, pinned: Option<i32>, held: Option<&HeldPassword>, key: &[u8; 32]) -> bool {
    let noted = state.securing_keys.get(&account.id);
    let past_epoch_0 = pinned.is_some_and(|pin| pin > 0) && noted.is_none_or(|n| n.epoch > 0);
    let replaced = noted.is_none_or(|n| account.public_key.as_ref() != Some(&n.public_key) && crate::auth::account_key::usable(account, key));
    (past_epoch_0 && replaced) || held.is_some_and(|h| h.compromise && own_landing(h, account, pinned).is_some())
}

/// A held change marked in the store, its secrets kept out of it: a compromise rotation as
/// "Securing...", with the public key `served` then, a routine change on the Password row.
pub fn mark_held(state: &mut LocalStorageState, held: &HeldPassword, served: Option<&Account>) {
    if held.compromise {
        mark_securing(state, held.account, served);
    } else {
        mark(&mut state.password_held, held.account, true);
    }
}

/// A change landed: a compromise rotation ends "Securing..." and any routine change owed, a routine
/// change only its own mark.
fn clear_held(state: &mut LocalStorageState, account: Uuid, compromise: bool) {
    mark(&mut state.password_held, account, false);
    if compromise {
        set_securing(state, account, false);
    }
}

pub fn mark_recovery_held(state: &mut LocalStorageState, held: &HeldRecovery) {
    mark(&mut state.recovery_held, held.account, true);
}

pub fn clear_recovery_held(state: &mut LocalStorageState, account: Uuid) {
    mark(&mut state.recovery_held, account, false);
}

/// The Recovery key row, as [`password_row`]: pending while this run holds the save, to redo once
/// it is gone.
pub fn recovery_row(state: &LocalStorageState, held: Option<&HeldRecovery>, account: Uuid) -> HeldRow {
    match held {
        _ if !state.recovery_held.contains(&account) => HeldRow::Idle,
        Some(h) if h.account == account => HeldRow::Pending,
        _ => HeldRow::ToRedo,
    }
}

/// A write made signed out, sent again in place while the server holds it back (SPEC 15.10.7 A4,
/// backlog 0.56), its secrets living in this call only: after `Retry-After`, the wait doubling up
/// to 15 minutes, and once held, after the first wait again when a resend gets no answer.
/// `on_held` is told at each hold; a landing or a refusal is returned.
pub async fn until_not_held<T, F, W>(mut send: impl FnMut() -> F, mut wait: impl FnMut(u32) -> W, mut on_held: impl FnMut()) -> Result<T, ServerFnError>
where
    F: std::future::Future<Output = Result<T, ServerFnError>>,
    W: std::future::Future<Output = ()>,
{
    let first = shared::errors::NOT_DURABLE_RETRY_AFTER_SECS * 1_000;
    let mut refusals = 0;
    loop {
        let sent = send().await;
        let Err(e) = &sent else { return sent };
        match hold_retry_ms(e, refusals + 1) {
            Some(ms) => {
                refusals += 1;
                on_held();
                wait(ms).await;
            }
            None if refusals > 0 && !answered(e) => wait(first).await,
            None => return sent,
        }
    }
}

/// A recovery-key save sent from the sheet, applied, or kept in memory and marked in the store
/// while the server holds it. Returns whether it landed.
pub fn recovery_sent(
    ls_ctx: Signal<LocalStorageState>,
    auth: Signal<Option<Account>>,
    key_ctx: Signal<Option<[u8; 32]>>,
    changed: Changed<(Account, [u8; 32]), HeldRecovery>,
) -> bool {
    match changed {
        Changed::Done(saved) => {
            recovery_landed(ls_ctx, auth, key_ctx, saved);
            true
        }
        Changed::Held(held) => {
            update_ls(ls_ctx, |state| mark_recovery_held(state, &held));
            *HELD_RECOVERY.write() = Some(held);
            false
        }
    }
}

fn recovery_landed(ls_ctx: Signal<LocalStorageState>, auth: Signal<Option<Account>>, key_ctx: Signal<Option<[u8; 32]>>, saved: (Account, [u8; 32])) {
    let (mut auth, mut key_ctx) = (auth, key_ctx);
    let (account, master) = saved;
    crate::auth::account_key::remember(ls_ctx, &account, &master);
    update_ls(ls_ctx, |state| clear_recovery_held(state, account.id));
    key_ctx.set(Some(master));
    auth.set(Some(account));
    *HELD_RECOVERY.write() = None;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HeldRow {
    Idle,
    Pending,
    ToRedo,
}

/// The Password row: pending while this run holds the change's secrets and sends it again, to redo
/// once they are gone (the app closed, or the change was refused when sent again, as at a resend
/// past epoch 0), or once `account` is served past epoch 0, where it will not be sent again. Idle
/// while "Securing...", whose finish changes the password too (backlog 0.1028).
pub fn password_row(state: &LocalStorageState, held: Option<&HeldPassword>, account: &Account) -> HeldRow {
    match held {
        _ if !state.password_held.contains(&account.id) || state.securing.contains(&account.id) => HeldRow::Idle,
        Some(h) if h.account == account.id && !h.compromise && !held_outlived(h, account) => HeldRow::Pending,
        _ => HeldRow::ToRedo,
    }
}

/// What the sheet says once a change is sent: done, the password changed while its rotation waits,
/// or nothing while the whole change waits.
pub fn done_flash<T, U>(compromise: bool, changed: &Changed<T, (Option<T>, U)>) -> Option<&'static str> {
    match changed {
        Changed::Done(_) if compromise => Some("compromised-done"),
        Changed::Held((None, _)) => None,
        _ => Some("change-password-done"),
    }
}

/// A change sent from the sheet, applied: the account and key it landed with, the change it held
/// kept in memory and marked in the store. Returns the flash to show and a recovery key to show once.
pub fn password_sent(
    ls_ctx: Signal<LocalStorageState>,
    auth: Signal<Option<Account>>,
    key_ctx: Signal<Option<[u8; 32]>>,
    compromise: bool,
    changed: Changed<Rotated, (Option<Rotated>, HeldPassword)>,
) -> (Option<&'static str>, Option<String>) {
    let flash = done_flash(compromise, &changed);
    let (rotated, held) = match changed {
        Changed::Done(rotated) => (Some(rotated), None),
        Changed::Held((rotated, held)) => (rotated, Some(held)),
    };
    let mut recovery_key = None;
    if let Some(Rotated { account, master, recovery_key: key }) = rotated {
        let (mut auth, mut key_ctx) = (auth, key_ctx);
        crate::auth::account_key::remember(ls_ctx, &account, &master);
        crate::auth::account_key::note_rotated(ls_ctx, &account, &master);
        update_ls(ls_ctx, |state| clear_held(state, account.id, compromise));
        key_ctx.set(Some(master));
        auth.set(Some(account));
        recovery_key = key;
    }
    if let Some(held) = held {
        let served = auth.peek().clone().filter(|a| a.id == held.account);
        update_ls(ls_ctx, |state| mark_held(state, &held, served.as_ref()));
        *HELD_PASSWORD.write() = Some(held);
    }
    (flash, recovery_key)
}

fn now_ms() -> i64 {
    shared::time::DateTime::now_utc().unix_secs() * 1_000
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Due {
    refusals: u32,
    at: i64,
    /// The number of the last re-read asked when a refusal for a changed key asked for one: it waits
    /// for one asked after it (backlogs 0.1035, 0.1038).
    re_read_at: Option<u64>,
}

impl Due {
    fn after(refusals: u32, wait_ms: u32) -> Self {
        Due { refusals, at: now_ms() + i64::from(wait_ms), re_read_at: None }
    }

    fn awaits_re_read(&self, reads: crate::auth::account_key::ReReads) -> bool {
        self.re_read_at.is_some_and(|asked| reads.answered <= asked)
    }
}

/// The next wait of a held key change kept after a resend, the re-read it asked for kept with it
/// whatever wait or silence follows, so it goes once more and no more.
fn next_due(slot: Due, retried: &Retried, refusals: u32, reads: crate::auth::account_key::ReReads) -> Due {
    match retried {
        Retried::Wait(ms) => Due { re_read_at: slot.re_read_at, ..Due::after(refusals, *ms) },
        Retried::AfterReRead => Due { re_read_at: Some(reads.asked), ..Due::after(slot.refusals, 0) },
        _ => Due { re_read_at: slot.re_read_at, ..Due::after(slot.refusals, FIRST_WAIT_MS) },
    }
}

#[derive(Hash, PartialEq, Eq, Clone)]
enum Slot {
    Password,
    Recovery,
    Rotation(Uuid, Option<i32>, bool),
}

async fn send_rotation(ls_ctx: Signal<LocalStorageState>, held: &HeldRotation, account: &Account, account_key: [u8; 32]) -> Option<([u8; 32], Result<([u8; 32], Landed), ServerFnError>)> {
    let state = read_from_ls();
    let entry = state.projects.iter().find(|p| p.project_id == held.project_id)?;
    let k1 = key_of(entry)?;
    let users = entry.cached_users.clone().unwrap_or_default();
    let removal = match held.removee {
        Some(id) => {
            let user = users.iter().find(|u| u.id == id)?;
            Some(Removal { user_id: id, name: user_name(&k1, user) })
        }
        None => None,
    };
    let by_link = load_audience(held.project_id, k1, users, account.id, held.removee).await.map_or(0, |a| a.by_link.len());
    let rotated = rotate(ls_ctx, held.project_id, k1, account, account_key, entry.user_id, removal, held.reset, Uuid::new_v4(), |_| {}).await;
    Some((k1, rotated.map(|r| (r.k2, Landed { removee: held.removee, boxed: r.boxed, by_link }))))
}

const FIRST_WAIT_MS: u32 = shared::errors::NOT_DURABLE_RETRY_AFTER_SECS * 1_000;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Step {
    Idle,
    Waiting,
    Landed,
}

trait Resends {
    fn keys(&self) -> Option<(Account, [u8; 32])>;
    async fn password(&mut self, account: &Account, key: [u8; 32]) -> Step;
    async fn recovery(&mut self, account: &Account, key: [u8; 32]) -> Step;
    async fn rotations(&mut self, account: &Account, key: [u8; 32]);
}

/// One pass over the held writes, under the account and master key read at its start. A password
/// change or recovery-key save that lands replaces them, and a compromise the keypair too, so the
/// pass ends there and nothing is sent under the keys it replaced, nor once the key changed while
/// it waited, a re-read having taken a held change as landed (backlog 0.1029). A recovery-key save
/// carries the proof of the password in place, so it waits while a password change is held.
async fn tick(io: &mut impl Resends) {
    let Some((account, key)) = io.keys() else { return };
    match io.password(&account, key).await {
        Step::Landed => return,
        Step::Waiting => {}
        Step::Idle => {
            if io.recovery(&account, key).await == Step::Landed {
                return;
            }
        }
    }
    if io.keys().map(|(_, k)| k) != Some(key) {
        return;
    }
    io.rotations(&account, key).await;
}

/// A held recovery-key save made under a password since replaced, here or on another device: its
/// proof would be refused, so it goes to To redo unsent.
fn recovery_outlived(held: &HeldRecovery, account: &Account) -> bool {
    held.kdf_salt != account.kdf_salt
}

struct Live {
    ls_ctx: Signal<LocalStorageState>,
    auth: Signal<Option<Account>>,
    key_ctx: Signal<Option<[u8; 32]>>,
    page_key: Signal<Option<[u8; 32]>>,
    resource_version: Signal<u64>,
    flash: Signal<Option<Flash>>,
    due: HashMap<Slot, Due>,
}

impl Live {
    fn forget_gone(&mut self) {
        let (pending, recovery) = (HELD_PASSWORD.peek().is_some(), HELD_RECOVERY.peek().is_some());
        let held = read_from_ls().held_rotations;
        self.due.retain(|slot, _| match slot {
            Slot::Password => pending,
            Slot::Recovery => recovery,
            Slot::Rotation(p, r, reset) => held.iter().any(|h| h.project_id == *p && h.removee == *r && h.reset == *reset),
        });
    }
}

impl Resends for Live {
    fn keys(&self) -> Option<(Account, [u8; 32])> {
        Some((self.auth.peek().clone()?, (*self.key_ctx.peek())?))
    }

    async fn password(&mut self, account: &Account, key: [u8; 32]) -> Step {
        let Some(pending) = HELD_PASSWORD.peek().clone() else { return Step::Idle };
        if pending.account != account.id {
            *HELD_PASSWORD.write() = None;
            return Step::Idle;
        }
        let slot = self.due.entry(Slot::Password).or_insert_with(|| Due::after(0, FIRST_WAIT_MS));
        if slot.at > now_ms() {
            return Step::Waiting;
        }
        let refusals = slot.refusals + 1;
        match finish_held(&pending, key).await {
            Ok(_) if HELD_PASSWORD.peek().is_none() => return Step::Landed,
            Ok(rotated) => {
                password_landed(self.ls_ctx, self.auth, self.key_ctx, rotated, pending.compromise);
                return Step::Landed;
            }
            Err(e) => match resend_outcome(&e, refusals) {
                Retried::Wait(ms) => *slot = Due::after(refusals, ms),
                Retried::Unanswered => *slot = Due::after(slot.refusals, FIRST_WAIT_MS),
                _ => {
                    *HELD_PASSWORD.write() = None;
                    return Step::Idle;
                }
            },
        }
        Step::Waiting
    }

    async fn recovery(&mut self, account: &Account, key: [u8; 32]) -> Step {
        let Some(recovery) = HELD_RECOVERY.peek().clone() else { return Step::Idle };
        if recovery.account != account.id || recovery_outlived(&recovery, account) {
            *HELD_RECOVERY.write() = None;
            return Step::Idle;
        }
        let slot = self.due.entry(Slot::Recovery).or_insert_with(|| Due::after(0, FIRST_WAIT_MS));
        if slot.at > now_ms() {
            return Step::Waiting;
        }
        let refusals = slot.refusals + 1;
        match finish_held_recovery(&recovery, key).await {
            Ok(saved) => {
                recovery_landed(self.ls_ctx, self.auth, self.key_ctx, saved);
                return Step::Landed;
            }
            Err(e) => match resend_outcome(&e, refusals) {
                Retried::Wait(ms) => *slot = Due::after(refusals, ms),
                Retried::Unanswered => *slot = Due::after(slot.refusals, FIRST_WAIT_MS),
                _ => *HELD_RECOVERY.write() = None,
            },
        }
        Step::Waiting
    }

    async fn rotations(&mut self, account: &Account, key: [u8; 32]) {
        for h in read_from_ls().held_rotations {
            if *crate::auth::account_key::ACCOUNT_KEY_STALE.peek() {
                return;
            }
            let slot_key = Slot::Rotation(h.project_id, h.removee, h.reset);
            let slot = self.due.entry(slot_key.clone()).or_insert_with(|| Due::after(0, FIRST_WAIT_MS));
            if slot.at > now_ms() {
                continue;
            }
            if slot.awaits_re_read(*crate::auth::account_key::RE_READS.peek()) {
                slot.at = now_ms() + i64::from(FIRST_WAIT_MS);
                *crate::auth::account_key::ACCOUNT_KEY_STALE.write() = true;
                continue;
            }
            let Some((k1, sent)) = send_rotation(self.ls_ctx, &h, account, key).await else { continue };
            let k2 = sent.as_ref().ok().map(|(k2, _)| *k2);
            let result = sent.map(|(_, landed)| landed);
            let refusals = slot.refusals + 1;
            let mut retried = Retried::Unanswered;
            let re_read = slot.re_read_at.is_some();
            update_ls_if_changed(self.ls_ctx, |state| retried = after_retry(state, &h, &key, &result, refusals, re_read));
            *slot = next_due(*slot, &retried, refusals, *crate::auth::account_key::RE_READS.peek());
            match retried {
                Retried::Landed => {
                    self.due.remove(&slot_key);
                    if *self.page_key.peek() == Some(k1) {
                        self.page_key.set(k2);
                    }
                    *self.resource_version.write() += 1;
                }
                Retried::AfterReRead => *crate::auth::account_key::ACCOUNT_KEY_STALE.write() = true,
                Retried::Dropped(message) => {
                    self.due.remove(&slot_key);
                    self.flash.set(Some(Flash::err(crate::tid!(message))));
                }
                Retried::Wait(_) | Retried::Unanswered => {}
            }
        }
    }
}

/// Sends every held key change again once its wait is over, from the app's lifetime: an effect, so
/// never on the server render.
pub fn use_held_writes() {
    let ls_ctx = use_context::<Signal<LocalStorageState>>();
    let auth = use_context::<Signal<Option<Account>>>();
    let key_ctx = use_context::<Signal<Option<[u8; 32]>>>();
    let is_online = use_context::<Signal<bool>>();
    let resource_version = use_context::<Signal<u64>>();
    let flash = use_context::<Signal<Option<Flash>>>();
    let page_key = use_context::<ProjectKey>().0;
    use_effect(move || {
        spawn(async move {
            let mut live = Live { ls_ctx, auth, key_ctx, page_key, resource_version, flash, due: HashMap::new() };
            loop {
                crate::common::sleep(TICK_MS).await;
                if !*is_online.peek() {
                    continue;
                }
                live.forget_gone();
                tick(&mut live).await;
            }
        });
    });
}

/// A held change served as its own landing when a re-read is about to sign this device out, the
/// key it holds opening nothing there: taken as landed, as its next resend would (backlog 0.1029).
/// Returns the master key it landed with.
pub fn landed_before_sign_out(ls_ctx: Signal<LocalStorageState>, auth: Signal<Option<Account>>, key_ctx: Signal<Option<[u8; 32]>>, served: &Account) -> Option<[u8; 32]> {
    let held = HELD_PASSWORD.peek().clone()?;
    let landed = unseen_landing(Some(&held), served, read_from_ls().amk_epoch_pins.get(&served.id).copied())?;
    keep_landed_rpk(&held, &landed);
    let master = landed.master;
    password_landed(ls_ctx, auth, key_ctx, landed, held.compromise);
    Some(master)
}

fn unseen_landing(held: Option<&HeldPassword>, served: &Account, pinned: Option<i32>) -> Option<Rotated> {
    own_landing(held?, served, pinned)
}

fn password_landed(ls_ctx: Signal<LocalStorageState>, auth: Signal<Option<Account>>, key_ctx: Signal<Option<[u8; 32]>>, rotated: Rotated, compromise: bool) {
    let (mut auth, mut key_ctx) = (auth, key_ctx);
    let Rotated { account, master, recovery_key } = rotated;
    crate::auth::account_key::remember(ls_ctx, &account, &master);
    crate::auth::account_key::note_rotated(ls_ctx, &account, &master);
    update_ls(ls_ctx, |state| clear_held(state, account.id, compromise));
    key_ctx.set(Some(master));
    auth.set(Some(account));
    *HELD_PASSWORD.write() = None;
    if recovery_key.is_some() {
        *RECOVERY_KEY_TO_SHOW.write() = recovery_key;
    }
}

/// The recovery key a held rotation drew, shown once wherever the app is when it lands.
#[component]
pub fn HeldRecoveryKey() -> Element {
    let auth = use_context::<Signal<Option<Account>>>();
    let Some(key_text) = RECOVERY_KEY_TO_SHOW() else { return rsx! {} };
    let email = auth.read().as_ref().map(|a| a.email.clone()).unwrap_or_default();
    rsx! {
        crate::auth::security_card::NewRecoveryKeySheet { key_text, email, on_close: move |_| *RECOVERY_KEY_TO_SHOW.write() = None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(message: &str, code: u16) -> ServerFnError {
        ServerFnError::ServerError { message: message.into(), code, details: None }
    }

    /// SPEC 15.10.7 (backlog 0.36): a 503 `NOT_DURABLE` or a 409 `PINNED_WRITES_FROZEN` on a key
    /// change queues it, with no message to show, to be sent again after `Retry-After`; a removal
    /// shows its member as pending meanwhile.
    #[test]
    fn a_held_rotation_is_queued_without_a_message_and_retried_after_retry_after() {
        let project = Uuid::from_u128(1);
        for held in [status(shared::errors::NOT_DURABLE, 503), status(shared::errors::PINNED_WRITES_FROZEN, 409)] {
            let mut state = LocalStorageState::default();
            assert_eq!(rotation_failed(&mut state, project, Some(3), false, &held), RotationFailure::Queued { retry_ms: 60_000 });
            assert_eq!(rotation_failed(&mut state, project, Some(3), false, &held), RotationFailure::Queued { retry_ms: 60_000 });
            assert_eq!(rotation_failed(&mut state, project, None, false, &held), RotationFailure::Queued { retry_ms: 60_000 });
            assert_eq!(rotation_failed(&mut state, project, None, true, &held), RotationFailure::Queued { retry_ms: 60_000 });
            assert!(state.held_rotations.iter().any(|h| h.reset), "a held reset of the claims is sent again as one");
            state.held_rotations.retain(|h| !h.reset);
            assert_eq!(state.held_rotations.len(), 2, "queued once each");
            assert_eq!(held_removals(&state, project), vec![3]);
            assert!(key_change_held(&state, project));
        }
        let mut state = LocalStorageState::default();
        assert_eq!(rotation_failed(&mut state, project, None, false, &status(shared::errors::NOT_PROJECT_ADMIN, 403)), RotationFailure::Shown("error-not-project-admin"));
        assert!(state.held_rotations.is_empty());
    }

    #[test]
    fn a_retry_waits_while_held_and_leaves_the_queue_once_answered() {
        let held = HeldRotation { project_id: Uuid::from_u128(1), removee: Some(3), reset: false };
        let queued = || LocalStorageState { held_rotations: vec![held.clone()], ..Default::default() };

        let mut state = queued();
        assert_eq!(after_retry(&mut state, &held, &[0; 32], &Err(status(shared::errors::PINNED_WRITES_FROZEN, 409)), 2, false), Retried::Wait(120_000));
        assert_eq!(after_retry(&mut state, &held, &[0; 32], &Err(status(shared::errors::NOT_DURABLE, 503)), 1, false), Retried::Wait(60_000));
        assert_eq!(after_retry(&mut state, &held, &[0; 32], &Err(status("x", 502)), 1, false), Retried::Unanswered);
        assert_eq!(state.held_rotations.len(), 1);

        assert_eq!(after_retry(&mut state, &held, &[0; 32], &Ok(Landed { removee: Some(3), boxed: 1, by_link: 0 }), 3, false), Retried::Landed);
        assert!(state.held_rotations.is_empty());

        let mut state = queued();
        assert_eq!(after_retry(&mut state, &held, &[0; 32], &Err(status(shared::errors::NOT_PROJECT_ADMIN, 403)), 1, false), Retried::Dropped("error-not-project-admin"));
        assert!(state.held_rotations.is_empty());
    }

    /// Backlog 0.1032: a held key change refused because the account key changed while it was being
    /// made, by the server or on the device, stays queued while the key it went under is no longer
    /// the one stored: the next pass sends it under the key held then, where dropping it lost it.
    /// Refused again under the key stored, it waits for the re-read once (backlog 0.1035), then
    /// leaves the queue as any refusal does, so a server answering that refusal for ever gets no
    /// rotation every minute.
    #[test]
    fn a_held_key_change_refused_for_a_changed_account_key_stays_queued_once() {
        let held = HeldRotation { project_id: Uuid::from_u128(1), removee: None, reset: false };
        let (replaced, current) = ([1; 32], [2; 32]);
        let mut state = LocalStorageState { held_rotations: vec![held.clone()], ..Default::default() };
        state.remember_account_key(Uuid::nil(), 1, crate::crypto::key_to_fragment(&replaced));
        state.remember_account_key(Uuid::nil(), 2, crate::crypto::key_to_fragment(&current));
        let changed = || Err(status(shared::errors::ACCOUNT_KEY_CHANGED, 409));
        assert_eq!(after_retry(&mut state, &held, &replaced, &changed(), 1, false), Retried::Unanswered);
        assert_eq!(state.held_rotations, vec![held.clone()]);
        assert_eq!(after_retry(&mut state, &held, &current, &changed(), 2, false), Retried::AfterReRead);
        assert_eq!(after_retry(&mut state, &held, &current, &changed(), 2, true), Retried::Dropped("error-account-key-changed"));
        assert!(state.held_rotations.is_empty());
    }

    /// Backlog 0.1035: refused for a changed account key while the key stored is still the one it
    /// went under, another device having changed it, a held key change waits for the re-read, then
    /// goes once under the key it leaves: landed, it is off the queue; refused again, it leaves with
    /// its message, whatever wait or silence came in between.
    #[test]
    fn a_held_key_change_refused_under_the_key_stored_waits_for_the_re_read() {
        let held = HeldRotation { project_id: Uuid::from_u128(1), removee: None, reset: false };
        let (current, caught_up) = ([2; 32], [3; 32]);
        let fresh = || {
            let mut state = LocalStorageState { held_rotations: vec![held.clone()], ..Default::default() };
            state.remember_account_key(Uuid::nil(), 2, crate::crypto::key_to_fragment(&current));
            state
        };
        let changed = || Err(status(shared::errors::ACCOUNT_KEY_CHANGED, 409));
        let mut state = fresh();
        assert_eq!(after_retry(&mut state, &held, &current, &changed(), 1, false), Retried::AfterReRead);
        assert_eq!(state.held_rotations, vec![held.clone()]);

        state.remember_account_key(Uuid::nil(), 3, crate::crypto::key_to_fragment(&caught_up));
        assert_eq!(after_retry(&mut state, &held, &caught_up, &Ok(Landed { removee: None, boxed: 1, by_link: 0 }), 1, true), Retried::Landed);
        assert!(state.held_rotations.is_empty());

        let mut state = fresh();
        assert_eq!(after_retry(&mut state, &held, &current, &Err(status("x", 502)), 1, true), Retried::Unanswered);
        assert_eq!(after_retry(&mut state, &held, &current, &changed(), 1, true), Retried::Dropped("error-account-key-changed"));
        assert!(state.held_rotations.is_empty());
    }

    /// Backlog 0.1035: the re-read a refusal asked for stays asked through a wait or a silence, so
    /// the change goes once more after it answers and is then refused as any other; it waits until
    /// a re-read answered after it.
    #[test]
    fn the_re_read_a_held_key_change_waits_for_outlives_a_wait_or_a_silence() {
        let reads = |asked, answered| crate::auth::account_key::ReReads { asked, answered };
        let first = Due::after(0, FIRST_WAIT_MS);
        let asked = next_due(first, &Retried::AfterReRead, 1, reads(4, 4));
        assert_eq!(asked.re_read_at, Some(4));
        assert!(asked.awaits_re_read(reads(4, 4)), "no re-read answered since");
        assert!(!asked.awaits_re_read(reads(5, 5)));
        let waited = next_due(asked, &Retried::Wait(60_000), 2, reads(5, 5));
        let silent = next_due(waited, &Retried::Unanswered, 3, reads(5, 5));
        assert_eq!((waited.re_read_at, silent.re_read_at, silent.refusals), (Some(4), Some(4), 2));
        assert!(!first.awaits_re_read(reads(0, 0)));
        assert_eq!(next_due(first, &Retried::Unanswered, 1, reads(0, 0)).re_read_at, None);
    }

    /// Backlog 0.1038: a re-read already under way when the refusal lands can answer with the
    /// account as it was before the change; only one asked after the refusal lets it go again.
    #[test]
    fn a_re_read_asked_before_the_refusal_does_not_release_the_held_change() {
        let mut reads = crate::auth::account_key::ReReads::default();
        let under_way = reads.ask();
        let refused = next_due(Due::after(0, FIRST_WAIT_MS), &Retried::AfterReRead, 1, reads);
        let asked_after = reads.ask();
        assert!(refused.awaits_re_read(reads), "asked, not yet answered");
        assert!(reads.answer(under_way));
        assert!(refused.awaits_re_read(reads), "answered with the account as it was before");
        assert!(reads.answer(asked_after));
        assert!(!refused.awaits_re_read(reads));

        let (earlier, later) = (reads.ask(), reads.ask());
        assert!(reads.answer(later));
        assert!(!reads.answer(earlier), "an earlier re-read answering last is not settled from");
        assert!(!refused.awaits_re_read(reads), "and moves nothing back");
    }

    /// Review of 25.65 (d), Medium 2: a held key change sent again on a device that cannot read the
    /// claims is refused on the device, an answer, so it leaves the queue with its message rather
    /// than being sent every minute.
    #[test]
    fn a_held_key_change_refused_for_unreadable_claims_is_dropped() {
        let held = HeldRotation { project_id: Uuid::from_u128(1), removee: None, reset: false };
        let mut state = LocalStorageState { held_rotations: vec![held.clone()], ..Default::default() };
        let refusal = crate::rotation_flow::claims_refusal(crate::rotation_flow::ClaimsAtKeyChange::ResetOnly);
        assert_eq!(after_retry(&mut state, &held, &[0; 32], &Err(refusal), 1, false), Retried::Dropped("claims-reset-first"));
        assert!(state.held_rotations.is_empty());
    }

    /// Backlog 0.780: a held key change dropped with `FORMAT_NEWER` reads "update the app" on a
    /// device keeping a manifest pin or floor for the project, as the rotation sheet does (0.395).
    #[test]
    fn a_held_key_change_dropped_as_newer_reads_update_where_a_manifest_is_kept() {
        use crate::common::local_storage::LocalStorageProject;
        let project = Uuid::from_u128(1);
        let held = HeldRotation { project_id: project, removee: None, reset: false };
        let pin = crate::v2_manifest::Pin { epoch: 1, mepoch: 1, mac: [7; 32], ext: vec![] };
        for (manifest_pin, manifest_floor, key) in [(None, None, "error-generic"), (Some(pin.clone()), None, "error-rev-required"), (None, Some(pin), "error-rev-required")] {
            let entry = LocalStorageProject { project_id: project, manifest_pin, manifest_floor, ..Default::default() };
            let mut state = LocalStorageState { held_rotations: vec![held.clone()], projects: vec![entry], ..Default::default() };
            assert_eq!(after_retry(&mut state, &held, &[0; 32], &Err(status(shared::errors::FORMAT_NEWER, 409)), 1, false), Retried::Dropped(key));
            assert!(state.held_rotations.is_empty());
        }
    }

    /// Backlog 0.57: a held key change that lands is kept on its project, wherever the user was, so
    /// the new-link sheet shows the next time the project opens; closing it forgets it. A change
    /// still held, or refused when sent again, owes no sheet.
    #[test]
    fn a_landed_held_change_waits_on_its_project_for_the_new_link_sheet() {
        use crate::common::local_storage::LocalStorageProject;
        let project = Uuid::from_u128(1);
        let removal = HeldRotation { project_id: project, removee: Some(3), reset: false };
        let rotation = HeldRotation { project_id: project, removee: None, reset: false };
        let entry = LocalStorageProject { project_id: project, ..Default::default() };
        let mut state = LocalStorageState { held_rotations: vec![removal.clone(), rotation.clone()], projects: vec![entry.clone()], ..Default::default() };
        let landed = Landed { removee: Some(3), boxed: 2, by_link: 1 };

        assert_eq!(after_retry(&mut state, &removal, &[0; 32], &Err(status(shared::errors::PINNED_WRITES_FROZEN, 409)), 1, false), Retried::Wait(60_000));
        assert_eq!(landed_change(&state, project), None, "nothing landed while held");
        assert_eq!(after_retry(&mut state, &removal, &[0; 32], &Ok(landed.clone()), 2, false), Retried::Landed);
        assert_eq!(landed_change(&state, project), Some(landed.clone()));
        assert_eq!(landed_change(&state, Uuid::from_u128(2)), None, "another project");
        assert_eq!(after_retry(&mut state, &rotation, &[0; 32], &Err(status(shared::errors::NOT_PROJECT_ADMIN, 403)), 1, false), Retried::Dropped("error-not-project-admin"));
        assert_eq!(landed_change(&state, project), Some(landed), "a refusal owes no sheet");

        dismiss_landed(&mut state, project);
        assert_eq!(landed_change(&state, project), None);
        assert_eq!(state.projects, vec![entry], "nothing left behind, as the stores written before");
    }

    fn held(compromise: bool) -> HeldPassword {
        HeldPassword { account: Uuid::from_u128(9), compromise, current_proof: vec![1], new_proof: vec![2], kdf_salt: vec![3], pw_key: [4; 32], recovery: None }
    }

    /// Backlog 0.60: a held routine change marks the Password row, a held compromise rotation
    /// "Securing...", and nothing secret is written to the store; both clear once it lands.
    #[test]
    fn a_held_change_is_marked_without_its_secrets_and_cleared_once_landed() {
        let account = Uuid::from_u128(9);
        let mut state = LocalStorageState::default();
        mark_held(&mut state, &held(false), None);
        mark_held(&mut state, &held(false), None);
        assert_eq!((state.password_held.clone(), state.securing.clone()), (vec![account], vec![]));
        mark_held(&mut state, &held(true), None);
        assert_eq!(state.securing, vec![account]);
        let stored = serde_json::to_string(&state).unwrap();
        assert!(!stored.contains("pw_key") && !stored.contains("proof") && !stored.contains("[4,4,"), "{stored}");
        clear_held(&mut state, account, false);
        assert_eq!((state.password_held.clone(), state.securing.clone()), (vec![], vec![account]), "a routine change leaves the rotation owed");
        mark_held(&mut state, &held(false), None);
        clear_held(&mut state, account, true);
        assert_eq!(state, LocalStorageState::default());
    }

    /// Backlog 0.60: Pending while this run holds the change and sends it again; To redo after a
    /// restart, the secrets gone with the app, or once the change was refused when sent again.
    #[test]
    fn the_password_row_is_pending_while_held_and_to_redo_once_the_secrets_are_gone() {
        let account = Account { id: Uuid::from_u128(9), ..Default::default() };
        let mut state = LocalStorageState::default();
        assert_eq!(password_row(&state, None, &account), HeldRow::Idle);
        mark_held(&mut state, &held(false), None);
        assert_eq!(password_row(&state, Some(&held(false)), &account), HeldRow::Pending);
        assert_eq!(password_row(&state, None, &account), HeldRow::ToRedo, "after a restart");
        assert_eq!(password_row(&state, Some(&held(false)), &Account { id: Uuid::from_u128(8), ..Default::default() }), HeldRow::Idle, "another account");
        assert_eq!(password_row(&LocalStorageState::default(), Some(&held(false)), &account), HeldRow::Idle);
    }

    /// Backlog 0.833: a routine change held at epoch 0 and still in memory is to redo as soon as
    /// the account is served past epoch 0, where it is never sent again, not once its next resend
    /// is refused; served as its own landing, at epoch 1 under the salt it drew, it stays pending
    /// for the resend that takes it as landed (0.835).
    #[test]
    fn a_held_routine_change_is_to_redo_once_the_account_is_served_past_epoch_0() {
        let mut state = LocalStorageState::default();
        mark_held(&mut state, &held(false), None);
        let served = |amk_epoch, kdf_salt| Account { id: Uuid::from_u128(9), amk_epoch, kdf_salt, ..Default::default() };
        assert_eq!(password_row(&state, Some(&held(false)), &served(0, vec![7])), HeldRow::Pending);
        for (epoch, salt) in [(1, vec![7]), (2, vec![3]), (4, vec![7])] {
            assert_eq!(password_row(&state, Some(&held(false)), &served(epoch, salt.clone())), HeldRow::ToRedo, "{epoch} {salt:?}");
        }
        assert_eq!(password_row(&state, Some(&held(false)), &served(1, vec![3])), HeldRow::Pending, "its own landing");
    }

    /// Backlog 0.1028 (a): a routine change held at epoch 0, then a compromise rotation held whole,
    /// leaves the Password row Idle while "Securing...", whose routine sheet refuses (0.834); the
    /// rotation's landing, seen here or at a sign-in, changes the password too, nothing left to redo.
    #[test]
    fn a_routine_change_outlived_by_a_held_compromise_rotation_is_idle_while_securing() {
        let account = Account { id: Uuid::from_u128(9), ..Default::default() };
        let held_both = || {
            let mut state = LocalStorageState::default();
            mark_held(&mut state, &held(false), None);
            mark_held(&mut state, &held(true), None);
            state
        };
        let state = held_both();
        assert!(crate::auth::account_rotation::routine_change_open(&state, account.id).is_err(), "its routine sheet refuses");
        assert_eq!(password_row(&state, Some(&held(true)), &account), HeldRow::Idle, "the rotation in memory");
        assert_eq!(password_row(&state, None, &account), HeldRow::Idle, "after a restart");
        assert_eq!(password_row(&state, Some(&held(false)), &account), HeldRow::Idle, "its routine change no longer pending");

        for (pinned, marked) in [(Some(2), false), (Some(1), true), (None, false)] {
            let mut kept = held_both();
            securing_at_sign_in(&mut kept, &Account { amk_epoch: 2, ..account.clone() }, pinned, marked, None, &[0; 32]);
            assert_eq!(kept, held_both(), "{pinned:?} {marked}");
        }

        let mut landed = held_both();
        clear_held(&mut landed, account.id, true);
        assert_eq!(password_row(&landed, None, &account), HeldRow::Idle);
        assert_eq!(landed, LocalStorageState::default());

        let mut signed_in = held_both();
        securing_at_sign_in(&mut signed_in, &Account { amk_epoch: 2, ..account.clone() }, Some(1), false, None, &[0; 32]);
        assert_eq!(password_row(&signed_in, None, &account), HeldRow::Idle, "landed elsewhere");
        assert_eq!(signed_in, LocalStorageState::default());

        let mut outlived = LocalStorageState::default();
        mark_held(&mut outlived, &held(false), None);
        securing_at_sign_in(&mut outlived, &Account { amk_epoch: 2, ..account.clone() }, Some(0), false, None, &[0; 32]);
        assert_eq!(password_row(&outlived, None, &account), HeldRow::ToRedo, "outlived by no rotation of this device's");
    }

    /// Backlog 0.1029: a held change that landed unseen is served past the epoch of the key this
    /// device holds, which opens nothing there, so a re-read reconciles to Lost; the landing the
    /// sign-out path then consults takes the held change under the key its wrap opens to, a routine
    /// change at epoch 1, a compromise rotation past its epoch. None held, one held for another
    /// account, a served account that is not its landing, its own wrap served at another epoch, or
    /// one below the pin, gives none.
    #[test]
    fn a_held_change_landed_unseen_is_taken_before_a_re_read_signs_out() {
        use crate::auth::account_key::{reconcile, Reconciled};
        use crate::crypto::{encrypt_padded_json, generate_key, public_key_of, wrap_amk, wrap_key, WrapUse};
        let (old, fresh, pw_key, sk) = (generate_key(), generate_key(), generate_key(), generate_key());
        let id = Uuid::from_u128(9);
        let at = |epoch: i32, pw: &[u8; 32], salt: Vec<u8>| Account {
            id,
            amk_epoch: epoch,
            kdf_salt: salt,
            amk_wrap: wrap_amk(pw, id, epoch, &fresh),
            display_name: encrypt_padded_json(&fresh, &"Marie".to_string()).unwrap(),
            public_key: Some(public_key_of(&sk)),
            private_key: wrap_key(&fresh, WrapUse::PrivateKey, &sk),
            ..Default::default()
        };
        let landed = at(1, &pw_key, vec![3]);
        assert_eq!(reconcile(&landed, &old, 0), Reconciled::Lost, "the old key opens nothing at epoch 1");
        let routine = HeldPassword { pw_key, ..held(false) };
        for pinned in [None, Some(0), Some(1)] {
            assert_eq!(unseen_landing(Some(&routine), &landed, pinned).map(|r| r.master), Some(fresh), "{pinned:?}");
        }
        let compromise = HeldPassword { pw_key, ..held(true) };
        assert_eq!(unseen_landing(Some(&compromise), &at(3, &pw_key, vec![3]), Some(2)).map(|r| r.master), Some(fresh));

        assert!(unseen_landing(None, &landed, None).is_none(), "none held");
        assert!(unseen_landing(Some(&HeldPassword { account: Uuid::from_u128(8), ..routine.clone() }), &landed, None).is_none(), "another account");
        assert!(unseen_landing(Some(&routine), &at(1, &pw_key, vec![4]), None).is_none(), "another salt");
        assert!(unseen_landing(Some(&routine), &at(1, &generate_key(), vec![3]), None).is_none(), "a wrap under a key this device did not draw");
        assert!(unseen_landing(Some(&routine), &landed, Some(2)).is_none(), "below the pin");
        assert!(unseen_landing(Some(&routine), &at(2, &pw_key, vec![3]), None).is_none(), "a routine change past epoch 1");
        let moved = Account { amk_epoch: 4, ..at(3, &pw_key, vec![3]) };
        assert!(unseen_landing(Some(&compromise), &moved, None).is_none(), "its own wrap served at another epoch");
    }

    /// Backlog 0.1049: a compromise rotation held whole at epoch 0 marked nothing, so another
    /// device's routine change at epoch 0 to 1 is an unmarked wrap above the pin too; a sign-in on it
    /// keeps "Securing...", in memory or not, the keypair still to replace. Only the held rotation's
    /// own landing, under the salt it drew and opening under its new password's key, ends it there.
    #[test]
    fn a_sign_in_past_another_devices_routine_change_keeps_securing() {
        use crate::crypto::{encrypt_padded_json, generate_key, public_key_of, wrap_amk, wrap_key, WrapUse};
        let (fresh, sk, pw_key) = (generate_key(), generate_key(), generate_key());
        let id = Uuid::from_u128(9);
        let at = |epoch: i32, pw: &[u8; 32], salt: Vec<u8>| Account {
            id,
            amk_epoch: epoch,
            kdf_salt: salt,
            amk_wrap: wrap_amk(pw, id, epoch, &fresh),
            display_name: encrypt_padded_json(&fresh, &"Marie".to_string()).unwrap(),
            public_key: Some(public_key_of(&sk)),
            private_key: wrap_key(&fresh, WrapUse::PrivateKey, &sk),
            ..Default::default()
        };
        let securing = || {
            let mut state = LocalStorageState::default();
            mark_held(&mut state, &held(false), None);
            mark_held(&mut state, &held(true), None);
            state
        };
        let rotation = HeldPassword { pw_key, ..held(true) };
        let routine = HeldPassword { pw_key, ..held(false) };
        let elsewhere = at(1, &generate_key(), vec![7]);
        for in_memory in [Some(&rotation), Some(&routine), None] {
            let mut state = securing();
            securing_at_sign_in(&mut state, &elsewhere, Some(0), false, in_memory, &[0; 32]);
            assert_eq!(state, securing(), "another device's routine change at epoch 0 to 1, {:?}", in_memory.map(|h| h.compromise));
        }
        let mut state = securing();
        securing_at_sign_in(&mut state, &at(1, &pw_key, vec![3]), Some(0), false, Some(&routine), &[0; 32]);
        assert_eq!(state, securing(), "a routine change's landing replaces no keypair");

        let mut state = securing();
        securing_at_sign_in(&mut state, &at(1, &pw_key, vec![3]), Some(0), false, Some(&rotation), &[0; 32]);
        assert_eq!(state, LocalStorageState::default(), "its own landing");
        let mut state = securing();
        securing_at_sign_in(&mut state, &at(2, &generate_key(), vec![7]), Some(1), false, None, &[0; 32]);
        assert_eq!(state, LocalStorageState::default(), "above a pin past epoch 0, where a marked wrap gives way to a rotation only");
    }

    /// Backlog 0.1055: a mark that noted the public key served then ends above a pin past epoch 0
    /// only on another public key whose private key the signed-in key opens, the finish landed
    /// elsewhere; the one it noted, which a restored generation brings back, or one the key opens no
    /// private key for, keeps it. Above a pin at epoch 0 only the held rotation's own landing ends
    /// it still, and a mark that noted nothing keeps the rule of 0.1049.
    #[test]
    fn securing_ends_above_the_pin_only_once_the_keypair_is_replaced() {
        use crate::crypto::{generate_key, public_key_of, wrap_amk, wrap_key, WrapUse};
        let (old, new, pw, old_sk, new_sk) = (generate_key(), generate_key(), generate_key(), generate_key(), generate_key());
        let id = Uuid::from_u128(9);
        let at = |epoch: i32, master: &[u8; 32], sk: &[u8; 32]| Account {
            id,
            amk_epoch: epoch,
            amk_wrap: wrap_amk(&pw, id, epoch, master),
            public_key: Some(public_key_of(sk)),
            private_key: wrap_key(master, WrapUse::PrivateKey, sk),
            ..Default::default()
        };
        let marked_at = at(2, &old, &old_sk);
        let noted = || {
            let mut state = LocalStorageState::default();
            mark_held(&mut state, &held(true), Some(&marked_at));
            state
        };
        assert_eq!(noted().securing_keys.get(&id).map(|k| (k.epoch, &k.public_key)), Some((2, marked_at.public_key.as_ref().unwrap())));
        let mut signed_in = LocalStorageState::default();
        securing_at_sign_in(&mut signed_in, &marked_at, Some(2), true, None, &old);
        assert_eq!(signed_in, noted(), "a sign-in on a marked wrap notes it too");

        let mut state = noted();
        securing_at_sign_in(&mut state, &at(3, &new, &new_sk), Some(2), false, None, &new);
        assert_eq!(state, LocalStorageState::default(), "the finish landed elsewhere");
        for (served, key, why) in [(at(3, &old, &old_sk), old, "the keypair it noted"), (at(3, &new, &new_sk), old, "a private key the key does not open")] {
            let mut state = noted();
            securing_at_sign_in(&mut state, &served, Some(2), false, None, &key);
            assert_eq!(state, noted(), "{why}");
        }
        let mut state = noted();
        securing_at_sign_in(&mut state, &at(1, &new, &new_sk), Some(0), false, None, &new);
        assert_eq!(state, noted(), "above a pin at epoch 0");

        let mut unnoted = LocalStorageState::default();
        mark_held(&mut unnoted, &held(true), None);
        securing_at_sign_in(&mut unnoted, &at(3, &old, &old_sk), Some(2), false, None, &old);
        assert_eq!(unnoted, LocalStorageState::default(), "a mark that noted nothing");

        let mut state = noted();
        securing_at_sign_in(&mut state, &at(2, &old, &new_sk), Some(2), true, None, &old);
        mark_held(&mut state, &held(true), None);
        assert_eq!(state, noted(), "a later mark keeps the key noted first");
    }

    /// Review of 0.1055: a mark set by the whole rotation held at epoch 0, where the password in
    /// place is the one it replaces, keeps that rule once the pin moved past epoch 0, a re-read
    /// having caught up on a wrap under that password: a new keypair alone never ends it.
    #[test]
    fn a_mark_set_at_epoch_0_ends_only_on_its_own_landing_whatever_the_pin() {
        use crate::crypto::{generate_key, public_key_of, wrap_amk, wrap_key, WrapUse};
        let (thief, pw, sk, thief_sk) = (generate_key(), generate_key(), generate_key(), generate_key());
        let id = Uuid::from_u128(9);
        let at_0 = Account { id, public_key: Some(public_key_of(&sk)), ..Default::default() };
        let mut state = LocalStorageState::default();
        mark_held(&mut state, &held(true), Some(&at_0));
        let marked = state.clone();
        let thiefs = Account {
            id,
            amk_epoch: 2,
            amk_wrap: wrap_amk(&pw, id, 2, &thief),
            public_key: Some(public_key_of(&thief_sk)),
            private_key: wrap_key(&thief, WrapUse::PrivateKey, &thief_sk),
            ..Default::default()
        };
        securing_at_sign_in(&mut state, &thiefs, Some(1), false, None, &thief);
        assert_eq!(state, marked);
    }

    /// The sheet shows no success while the whole change waits, and "Password changed" once the
    /// password did, its rotation waiting.
    #[test]
    fn no_success_is_shown_while_the_whole_change_waits() {
        assert_eq!(done_flash::<u8, ()>(false, &Changed::Done(1)), Some("change-password-done"));
        assert_eq!(done_flash::<u8, ()>(true, &Changed::Done(1)), Some("compromised-done"));
        assert_eq!(done_flash::<u8, ()>(true, &Changed::Held((Some(1), ()))), Some("change-password-done"));
        assert_eq!(done_flash::<u8, ()>(true, &Changed::Held((None, ()))), None);
        assert_eq!(done_flash::<u8, ()>(false, &Changed::Held((None, ()))), None);
    }

    fn recovery(account: u128) -> HeldRecovery {
        HeldRecovery { account: Uuid::from_u128(account), key: [5; 32], current_proof: vec![1], pw_key: [4; 32], kdf_salt: vec![1; 16] }
    }

    /// Backlog 0.56: a held recovery-key save marks the Recovery key row, nothing secret written to
    /// the store: Pending while this run holds it and sends it again, To redo once it is gone.
    #[test]
    fn a_held_recovery_key_save_is_pending_then_to_redo_once_its_secrets_are_gone() {
        let account = Uuid::from_u128(9);
        let mut state = LocalStorageState::default();
        assert_eq!(recovery_row(&state, Some(&recovery(9)), account), HeldRow::Idle);
        mark_recovery_held(&mut state, &recovery(9));
        mark_recovery_held(&mut state, &recovery(9));
        assert_eq!(state.recovery_held, vec![account]);
        let stored = serde_json::to_string(&state).unwrap();
        assert!(!stored.contains("[5,5,") && !stored.contains("[4,4,") && !stored.contains("proof"), "{stored}");
        assert_eq!(recovery_row(&state, Some(&recovery(9)), account), HeldRow::Pending);
        assert_eq!(recovery_row(&state, None, account), HeldRow::ToRedo, "after a restart");
        assert_eq!(recovery_row(&state, Some(&recovery(8)), account), HeldRow::ToRedo, "held for another account");
        assert_eq!(recovery_row(&state, Some(&recovery(8)), Uuid::from_u128(8)), HeldRow::Idle);
        clear_recovery_held(&mut state, account);
        assert_eq!(state, LocalStorageState::default());
    }

    fn ready<T>(future: impl std::future::Future<Output = T>) -> T {
        use std::task::{Context, Poll, Waker};
        let mut future = std::pin::pin!(future);
        let Poll::Ready(out) = future.as_mut().poll(&mut Context::from_waker(Waker::noop())) else {
            panic!("waited");
        };
        out
    }

    fn resend(answers: Vec<Result<u8, ServerFnError>>) -> (Result<u8, ServerFnError>, Vec<u32>, u32, usize) {
        let left = answers.len();
        let answers = std::cell::RefCell::new(answers.into_iter());
        let waits = std::cell::RefCell::new(Vec::new());
        let mut held = 0;
        let out = ready(until_not_held(
            || std::future::ready(answers.borrow_mut().next().expect("a send past the stub")),
            |ms| {
                waits.borrow_mut().push(ms);
                std::future::ready(())
            },
            || held += 1,
        ));
        let unsent = answers.borrow().len();
        assert!(unsent < left);
        (out, waits.into_inner(), held, unsent)
    }

    /// Backlog 0.56: restoring a key generation, made signed out, is sent again in place while the
    /// server holds it back, after `Retry-After` and doubling; once held, a resend with no answer
    /// is tried again after the first wait. A refusal, or a first try with no answer, is the
    /// write's own answer, as before.
    #[test]
    fn a_held_restore_is_sent_again_until_it_lands_or_is_refused() {
        let not_durable = || status(shared::errors::NOT_DURABLE, 503);
        let frozen = || status(shared::errors::PINNED_WRITES_FROZEN, 409);
        let (out, waits, held, _) = resend(vec![Err(not_durable()), Err(frozen()), Err(status("x", 502)), Err(not_durable()), Ok(7)]);
        assert_eq!(out.ok(), Some(7));
        assert_eq!((waits, held), (vec![60_000, 120_000, 60_000, 240_000], 3));

        let (out, waits, _, _) = resend(vec![Err(not_durable()), Err(status(shared::errors::INVALID_CREDENTIALS, 401))]);
        assert!(matches!(out, Err(ServerFnError::ServerError { code: 401, .. })));
        assert_eq!(waits, vec![60_000]);

        let (out, waits, held, unsent) = resend(vec![Err(status("x", 502)), Ok(7)]);
        assert!(matches!(out, Err(ServerFnError::ServerError { code: 502, .. })), "no answer before any hold is shown as before");
        assert_eq!((waits, held, unsent), (vec![], 0, 1));
    }

    #[test]
    fn securing_is_marked_once_per_account() {
        let mut state = LocalStorageState::default();
        let account = Uuid::from_u128(9);
        set_securing(&mut state, account, true);
        set_securing(&mut state, account, true);
        assert_eq!(state.securing, vec![account]);
        set_securing(&mut state, account, false);
        assert!(state.securing.is_empty());
    }

    /// SPEC 7.5 "The held key": a sign-in on a marked wrap with the held key lands in "Securing..."
    /// and its finish; an unmarked one above a pin past epoch 0 ends it, one at the pin leaves it as it was.
    #[test]
    fn a_sign_in_with_the_held_key_lands_in_securing() {
        let account = Account { id: Uuid::from_u128(9), amk_epoch: 2, ..Default::default() };
        let mut state = LocalStorageState::default();
        securing_at_sign_in(&mut state, &account, Some(2), true, None, &[0; 32]);
        assert_eq!(state.securing, vec![account.id]);
        securing_at_sign_in(&mut state, &account, Some(2), false, None, &[0; 32]);
        assert_eq!(state.securing, vec![account.id], "at the pin, a server could serve the old password's wrap");
        securing_at_sign_in(&mut state, &account, Some(1), false, None, &[0; 32]);
        assert!(state.securing.is_empty(), "landed elsewhere");
    }

    type Keys = (Account, [u8; 32]);

    fn keys(tag: u8) -> Keys {
        (Account { id: Uuid::from_u128(9), public_key: Some(vec![tag; 32]), kdf_salt: vec![tag; 16], ..Default::default() }, [tag; 32])
    }

    #[derive(Default)]
    struct Fake {
        keys: Option<Keys>,
        password: Option<Option<Keys>>,
        recovery: Option<Option<Keys>>,
        landed_meanwhile: Option<Keys>,
        sent: Vec<(&'static str, u8, u8)>,
    }

    impl Fake {
        fn record(&mut self, what: &'static str, account: &Account, key: [u8; 32]) {
            self.sent.push((what, account.public_key.as_ref().map_or(0, |k| k[0]), key[0]));
        }

        fn land(&mut self, lands: Option<Keys>) -> Step {
            match lands {
                Some(landed) => {
                    self.keys = Some(landed);
                    Step::Landed
                }
                None => Step::Waiting,
            }
        }
    }

    impl Resends for Fake {
        fn keys(&self) -> Option<Keys> {
            self.keys.clone()
        }

        async fn password(&mut self, account: &Account, key: [u8; 32]) -> Step {
            let Some(lands) = self.password.clone() else { return Step::Idle };
            self.record("password", account, key);
            if let Some(meanwhile) = self.landed_meanwhile.take() {
                self.keys = Some(meanwhile);
                self.password = None;
            }
            if lands.is_some() {
                self.password = None;
            }
            self.land(lands)
        }

        async fn recovery(&mut self, account: &Account, key: [u8; 32]) -> Step {
            let Some(lands) = self.recovery.clone() else { return Step::Idle };
            self.record("recovery", account, key);
            if lands.is_some() {
                self.recovery = None;
            }
            self.land(lands)
        }

        async fn rotations(&mut self, account: &Account, key: [u8; 32]) {
            self.record("rotation", account, key);
        }
    }

    /// Review F1 (backlog 0.88): a held compromise rotation, routine password change or epoch-0
    /// recovery-key save that lands replaces the master key, and a compromise the keypair too; a key
    /// change due in the same tick is sent in the next one, under the keys that replaced them.
    #[test]
    fn a_key_change_due_with_a_landing_account_change_is_sent_under_the_new_keys() {
        let mut fake = Fake { keys: Some(keys(1)), password: Some(Some(keys(2))), ..Default::default() };
        ready(tick(&mut fake));
        ready(tick(&mut fake));
        assert_eq!(fake.sent, vec![("password", 1, 1), ("rotation", 2, 2)]);

        let mut fake = Fake { keys: Some(keys(1)), recovery: Some(Some(keys(2))), ..Default::default() };
        ready(tick(&mut fake));
        ready(tick(&mut fake));
        assert_eq!(fake.sent, vec![("recovery", 1, 1), ("rotation", 2, 2)]);
    }

    /// Backlog 0.1029: a re-read that takes a held change as landed while its resend waits replaces
    /// the keys mid-pass; the pass then sends nothing more under the keys it read at its start, and
    /// the next one goes under the new keys.
    #[test]
    fn a_landing_taken_while_the_resend_waits_ends_the_pass() {
        let mut fake = Fake { keys: Some(keys(1)), password: Some(None), landed_meanwhile: Some(keys(2)), ..Default::default() };
        ready(tick(&mut fake));
        assert_eq!(fake.sent, vec![("password", 1, 1)], "no key change under the replaced keys");
        ready(tick(&mut fake));
        assert_eq!(fake.sent, vec![("password", 1, 1), ("rotation", 2, 2)]);
    }

    /// Review F4 (backlog 0.90): a recovery-key save carries the proof of the password it was made
    /// under, so it waits while a password change is held; key changes still go.
    #[test]
    fn a_recovery_key_save_waits_while_a_password_change_is_held() {
        let mut fake = Fake { keys: Some(keys(1)), password: Some(None), recovery: Some(Some(keys(1))), ..Default::default() };
        ready(tick(&mut fake));
        assert_eq!(fake.sent, vec![("password", 1, 1), ("rotation", 1, 1)]);
        fake.password = None;
        fake.sent.clear();
        ready(tick(&mut fake));
        assert_eq!(fake.sent, vec![("recovery", 1, 1)], "sent once the password change is gone, the tick ending at its landing");
    }

    /// Review F4 (backlog 0.90): once the password change lands, the save it outlived is dropped
    /// to To redo with no request, rather than refused for its old proof.
    #[test]
    fn a_recovery_key_save_outlived_by_a_password_change_goes_to_redo_unsent() {
        assert!(!recovery_outlived(&recovery(9), &keys(1).0));
        assert!(recovery_outlived(&recovery(9), &keys(2).0), "the password changed since");
    }
}
