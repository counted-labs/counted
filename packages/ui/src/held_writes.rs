//! Key changes the server held back with a 503 `NOT_DURABLE` or a 409 `PINNED_WRITES_FROZEN` (SPEC
//! 15.10.7 A1, A4, backlog 0.36): shown as queued with a clock, never as an error or a toast, and
//! sent again on their own. A project key change is kept in the device store; a held password change
//! (backlog 0.60), or the rotation of one made during a freeze, and a recovery-key save (backlog
//! 0.56) are kept in memory only, their secrets never written down: if the app closed before one
//! landed, Security shows it to redo. Restoring a key generation, made signed out, is sent again in
//! place by [`until_not_held`].

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use shared::Account;
use std::collections::HashMap;
use uuid::Uuid;

use crate::auth::account_rotation::{finish_held, finish_held_recovery, Changed, HeldPassword, HeldRecovery, Rotated};
use crate::common::local_storage::{key_of, read_from_ls, LocalStorageState};
use crate::common::{answered, error_key, hold_retry_ms, update_ls, update_ls_if_changed, Flash, ProjectKey};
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
    Dropped(&'static str),
}

/// A held rotation sent again: off the queue once it lands or is refused for another reason, kept
/// with its next wait while the server still holds it, kept as is while nothing answers.
pub fn after_retry(state: &mut LocalStorageState, held: &HeldRotation, result: &Result<Landed, ServerFnError>, refusals: u32) -> Retried {
    let outcome = match result {
        Ok(landed) => {
            if let Some(entry) = state.projects.iter_mut().find(|p| p.project_id == held.project_id) {
                entry.landed.push(landed.clone());
            }
            Retried::Landed
        }
        Err(e) => match resend_outcome(e, refusals) {
            dropped @ Retried::Dropped(_) => dropped,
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
}

/// A sign-in with the held key on a marked wrap shows "Securing..." and its finish; one on an
/// unmarked wrap above the pin has seen the rotation land elsewhere (SPEC 7.5 "The held key").
pub fn securing_at_sign_in(state: &mut LocalStorageState, account: &Account, pinned: Option<i32>, marked: bool) {
    if marked {
        set_securing(state, account.id, true);
    } else if pinned.is_some_and(|pin| account.amk_epoch > pin) {
        set_securing(state, account.id, false);
    }
}

/// A held change marked in the store, its secrets kept out of it: a compromise rotation as
/// "Securing...", a routine change on the Password row.
pub fn mark_held(state: &mut LocalStorageState, held: &HeldPassword) {
    let accounts = if held.compromise { &mut state.securing } else { &mut state.password_held };
    mark(accounts, held.account, true);
}

/// A change landed: a compromise rotation ends "Securing..." and any routine change owed, a routine
/// change only its own mark.
fn clear_held(state: &mut LocalStorageState, account: Uuid, compromise: bool) {
    mark(&mut state.password_held, account, false);
    if compromise {
        mark(&mut state.securing, account, false);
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
/// once they are gone (the app closed, or the change was refused when sent again).
pub fn password_row(state: &LocalStorageState, held: Option<&HeldPassword>, account: Uuid) -> HeldRow {
    match held {
        _ if !state.password_held.contains(&account) => HeldRow::Idle,
        Some(h) if h.account == account && !h.compromise => HeldRow::Pending,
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
        update_ls(ls_ctx, |state| mark_held(state, &held));
        *HELD_PASSWORD.write() = Some(held);
    }
    (flash, recovery_key)
}

fn now_ms() -> i64 {
    shared::time::DateTime::now_utc().unix_secs() * 1_000
}

#[derive(Clone, Copy)]
struct Due {
    refusals: u32,
    at: i64,
}

impl Due {
    fn after(refusals: u32, wait_ms: u32) -> Self {
        Due { refusals, at: now_ms() + i64::from(wait_ms) }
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
/// pass ends there and nothing is sent under the keys it replaced. A recovery-key save carries the
/// proof of the password in place, so it waits while a password change is held.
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
            let slot = self.due.entry(Slot::Rotation(h.project_id, h.removee, h.reset)).or_insert_with(|| Due::after(0, FIRST_WAIT_MS));
            if slot.at > now_ms() {
                continue;
            }
            let Some((k1, sent)) = send_rotation(self.ls_ctx, &h, account, key).await else { continue };
            let k2 = sent.as_ref().ok().map(|(k2, _)| *k2);
            let result = sent.map(|(_, landed)| landed);
            let refusals = slot.refusals + 1;
            let mut retried = Retried::Unanswered;
            update_ls_if_changed(self.ls_ctx, |state| retried = after_retry(state, &h, &result, refusals));
            match retried {
                Retried::Landed => {
                    if *self.page_key.peek() == Some(k1) {
                        self.page_key.set(k2);
                    }
                    *self.resource_version.write() += 1;
                }
                Retried::Wait(ms) => *slot = Due::after(refusals, ms),
                Retried::Unanswered => *slot = Due::after(slot.refusals, FIRST_WAIT_MS),
                Retried::Dropped(message) => self.flash.set(Some(Flash::err(crate::tid!(message)))),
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
        assert_eq!(after_retry(&mut state, &held, &Err(status(shared::errors::PINNED_WRITES_FROZEN, 409)), 2), Retried::Wait(120_000));
        assert_eq!(after_retry(&mut state, &held, &Err(status(shared::errors::NOT_DURABLE, 503)), 1), Retried::Wait(60_000));
        assert_eq!(after_retry(&mut state, &held, &Err(status("x", 502)), 1), Retried::Unanswered);
        assert_eq!(state.held_rotations.len(), 1);

        assert_eq!(after_retry(&mut state, &held, &Ok(Landed { removee: Some(3), boxed: 1, by_link: 0 }), 3), Retried::Landed);
        assert!(state.held_rotations.is_empty());

        let mut state = queued();
        assert_eq!(after_retry(&mut state, &held, &Err(status(shared::errors::NOT_PROJECT_ADMIN, 403)), 1), Retried::Dropped("error-not-project-admin"));
        assert!(state.held_rotations.is_empty());
    }

    /// Review of 25.65 (d), Medium 2: a held key change sent again on a device that cannot read the
    /// claims is refused on the device, an answer, so it leaves the queue with its message rather
    /// than being sent every minute.
    #[test]
    fn a_held_key_change_refused_for_unreadable_claims_is_dropped() {
        let held = HeldRotation { project_id: Uuid::from_u128(1), removee: None, reset: false };
        let mut state = LocalStorageState { held_rotations: vec![held.clone()], ..Default::default() };
        let refusal = crate::rotation_flow::claims_refusal(crate::rotation_flow::ClaimsAtKeyChange::ResetOnly);
        assert_eq!(after_retry(&mut state, &held, &Err(refusal), 1), Retried::Dropped("claims-reset-first"));
        assert!(state.held_rotations.is_empty());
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

        assert_eq!(after_retry(&mut state, &removal, &Err(status(shared::errors::PINNED_WRITES_FROZEN, 409)), 1), Retried::Wait(60_000));
        assert_eq!(landed_change(&state, project), None, "nothing landed while held");
        assert_eq!(after_retry(&mut state, &removal, &Ok(landed.clone()), 2), Retried::Landed);
        assert_eq!(landed_change(&state, project), Some(landed.clone()));
        assert_eq!(landed_change(&state, Uuid::from_u128(2)), None, "another project");
        assert_eq!(after_retry(&mut state, &rotation, &Err(status(shared::errors::NOT_PROJECT_ADMIN, 403)), 1), Retried::Dropped("error-not-project-admin"));
        assert_eq!(landed_change(&state, project), Some(landed), "a refusal owes no sheet");

        dismiss_landed(&mut state, project);
        assert_eq!(landed_change(&state, project), None);
        assert_eq!(state.projects, vec![entry], "nothing left behind, as the stores written before");
    }

    fn held(compromise: bool) -> HeldPassword {
        HeldPassword { account: Uuid::from_u128(9), compromise, current_proof: vec![1], new_proof: vec![2], kdf_salt: vec![3], pw_key: [4; 32] }
    }

    /// Backlog 0.60: a held routine change marks the Password row, a held compromise rotation
    /// "Securing...", and nothing secret is written to the store; both clear once it lands.
    #[test]
    fn a_held_change_is_marked_without_its_secrets_and_cleared_once_landed() {
        let account = Uuid::from_u128(9);
        let mut state = LocalStorageState::default();
        mark_held(&mut state, &held(false));
        mark_held(&mut state, &held(false));
        assert_eq!((state.password_held.clone(), state.securing.clone()), (vec![account], vec![]));
        mark_held(&mut state, &held(true));
        assert_eq!(state.securing, vec![account]);
        let stored = serde_json::to_string(&state).unwrap();
        assert!(!stored.contains("pw_key") && !stored.contains("proof") && !stored.contains("[4,4,"), "{stored}");
        clear_held(&mut state, account, false);
        assert_eq!((state.password_held.clone(), state.securing.clone()), (vec![], vec![account]), "a routine change leaves the rotation owed");
        mark_held(&mut state, &held(false));
        clear_held(&mut state, account, true);
        assert_eq!(state, LocalStorageState::default());
    }

    /// Backlog 0.60: Pending while this run holds the change and sends it again; To redo after a
    /// restart, the secrets gone with the app, or once the change was refused when sent again.
    #[test]
    fn the_password_row_is_pending_while_held_and_to_redo_once_the_secrets_are_gone() {
        let account = Uuid::from_u128(9);
        let mut state = LocalStorageState::default();
        assert_eq!(password_row(&state, None, account), HeldRow::Idle);
        mark_held(&mut state, &held(false));
        assert_eq!(password_row(&state, Some(&held(false)), account), HeldRow::Pending);
        assert_eq!(password_row(&state, None, account), HeldRow::ToRedo, "after a restart");
        assert_eq!(password_row(&state, Some(&held(true)), account), HeldRow::ToRedo, "a later compromise took its place");
        assert_eq!(password_row(&state, Some(&held(false)), Uuid::from_u128(8)), HeldRow::Idle, "another account");
        assert_eq!(password_row(&LocalStorageState::default(), Some(&held(false)), account), HeldRow::Idle);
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
    /// and its finish; an unmarked one above the pin ends it, one at the pin leaves it as it was.
    #[test]
    fn a_sign_in_with_the_held_key_lands_in_securing() {
        let account = Account { id: Uuid::from_u128(9), amk_epoch: 2, ..Default::default() };
        let mut state = LocalStorageState::default();
        securing_at_sign_in(&mut state, &account, Some(2), true);
        assert_eq!(state.securing, vec![account.id]);
        securing_at_sign_in(&mut state, &account, Some(2), false);
        assert_eq!(state.securing, vec![account.id], "at the pin, a server could serve the old password's wrap");
        securing_at_sign_in(&mut state, &account, Some(1), false);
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
