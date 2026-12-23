//! Changing the password, and moving every account blob to a new master key when it does
//! (docs/plans/key-lifecycle.md §4, §5).

use api::auth::auth_controller::{
    cancel_recovery_replacement as cancel_replacement, change_password as put_password, login_salt, me, rotation_set, set_recovery_key,
};
use dioxus::fullstack::Json;
use dioxus::prelude::ServerFnError;
use shared::{
    errors, Account, AccountRotation, ChangePassword, DrainedBox, EncryptedPair, LoginSaltPayload, NewPublicKeys, ProjectMemberKey,
    RecoveryAuth, RecoverySetup, RotatedWrap, RotationSet, SetRecoveryKey,
};
use std::collections::HashMap;
use uuid::Uuid;

use crate::auth::account_key::{marked_key, master_key, rewound, securing_error, usable};
use crate::auth::credentials::{account_key, checked, login_proof, nfc, password_forms};
use crate::common::local_storage::{key_of, LocalStorageState};
use crate::common::{answered, is_pinned_hold, read_from_ls, refused, write_to_ls, CONFIRM_WAITS_MS};
use crate::rotation::member_key_entry;
use crate::rotation_flow::{drain_boxes, Drained};
use crate::crypto::{
    decrypt, encrypt, generate_kdf_salt, generate_key, generate_keypair, open_amk, open_kem_seed, public_key_of, unwrap_key, wrap_amh, wrap_amk, wrap_kem_seed, wrap_key,
    wrap_recovery, WrapUse,
};
use crate::auth::{held_rpk, recovery_key};
use crate::hybrid::{generate_kem_seed, kem_public_key};
use crate::projects::import_source::{pick_file, Read};

/// The same plaintext bytes sealed under the new key: padding, fields a newer build wrote and a
/// blob that never parsed all survive.
fn reseal(old: &[u8; 32], new: &[u8; 32], pair: &EncryptedPair) -> Option<EncryptedPair> {
    encrypt(new, &decrypt(old, pair).ok()?).ok()
}

/// Every account-key blob under `new`. What does not open under `old` is marked `None`: the server
/// retires it with the rest and clears it, and a device holding that project key pushes it again.
/// `None` when the display name does not open, which means `old` is not the account's key.
pub fn build(account: &Account, old: &[u8; 32], new: &[u8; 32], set: &RotationSet, raw_ok: bool) -> Option<AccountRotation> {
    let private_key = account
        .private_key
        .as_ref()
        .and_then(|wrapped| unwrap_key(old, WrapUse::PrivateKey, wrapped, raw_ok))
        .filter(|sk| account.public_key.as_ref() == Some(&public_key_of(sk)))
        .and_then(|sk| wrap_key(new, WrapUse::PrivateKey, &sk));
    let escrow = set
        .escrow
        .iter()
        .map(|row| RotatedWrap {
            id: row.id,
            wrap: row
                .wrap
                .as_ref()
                .and_then(|w| unwrap_key(old, WrapUse::Escrow(row.id), w, raw_ok))
                .and_then(|k| wrap_key(new, WrapUse::Escrow(row.id), &k)),
        })
        .collect();
    let friend_labels = set
        .friend_labels
        .iter()
        .map(|row| RotatedWrap { id: row.id, wrap: row.wrap.as_ref().and_then(|w| reseal(old, new, w)) })
        .collect();
    let kem_private_key = account
        .kem_private_key
        .as_ref()
        .and_then(|wrapped| open_kem_seed(old, wrapped))
        .filter(|seed| account.kem_public_key.as_ref() == Some(&kem_public_key(seed)))
        .and_then(|seed| wrap_kem_seed(new, &seed));
    Some(AccountRotation {
        display_name: reseal(old, new, &account.display_name)?,
        preferences: account.preferences.as_ref().and_then(|p| reseal(old, new, p)),
        payment_methods: account.payment_methods.as_ref().and_then(|p| reseal(old, new, p)),
        private_key,
        escrow,
        friend_labels,
        kem_private_key,
        new_keypair: None,
        member_keys: None,
        drained: vec![],
        friend_pins: set.friend_pins.as_ref().and_then(|p| crate::friends::friend_pins::reseal(old, new, account.id, p)),
    })
}

/// The key the account holds for each of its projects before a replacement: this device's, else
/// the one its escrow opens to under `old`.
fn held_keys(set: &RotationSet, old: &[u8; 32], raw_ok: bool, state: &LocalStorageState) -> HashMap<Uuid, [u8; 32]> {
    set.escrow
        .iter()
        .filter_map(|row| {
            let local = state.projects.iter().find(|p| p.project_id == row.id).and_then(key_of);
            let escrowed = || row.wrap.as_ref().and_then(|w| unwrap_key(old, WrapUse::Escrow(row.id), w, raw_ok));
            Some((row.id, local.or_else(escrowed)?))
        })
        .collect()
}

/// A compromise rotation's project half (backlog 33.2): each drained box's key escrowed under
/// `fresh` in place of the key it replaces, every box listed for the server to delete, and this
/// account's directory entry for each project it holds a key to, naming the new keypair.
fn carry_projects(rotation: &mut AccountRotation, fresh: &[u8; 32], account: Uuid, held: &HashMap<Uuid, [u8; 32]>, drained: &[Drained]) -> Option<()> {
    let keys = rotation.new_keypair.clone()?;
    let mut current = held.clone();
    for d in drained {
        let Some(key) = d.key else { continue };
        current.insert(d.project_id, key);
        if let Some(row) = rotation.escrow.iter_mut().find(|r| r.id == d.project_id) {
            row.wrap = Some(wrap_key(fresh, WrapUse::Escrow(d.project_id), &key)?);
        }
    }
    rotation.drained = drained.iter().map(|d| DrainedBox { project_id: d.project_id, key_epoch: d.key_epoch }).collect();
    let entries = rotation.escrow.iter().filter_map(|row| {
        let member_key = member_key_entry(current.get(&row.id)?, account, &keys.public_key, &keys.kem_public_key)?;
        Some(ProjectMemberKey { project_id: row.id, member_key })
    });
    rotation.member_keys = Some(entries.collect());
    Some(())
}

/// Whether `key` is the account's master key: at epoch 0 nothing else checks it.
fn opens_account(account: &Account, key: &[u8; 32]) -> bool {
    decrypt(key, &account.display_name).is_ok()
}

pub(crate) struct Opened {
    pub form: String,
    pub pw_key: [u8; 32],
    pub master: [u8; 32],
}

/// The master key the current password opens, the password-derived key, and the form of the
/// password it was set as. `fresh_keypair` for the compromise rotation, which replaces the keypair.
pub(crate) async fn open_with(account: &Account, current: &str, fresh_keypair: bool) -> Result<Opened, ServerFnError> {
    let state = read_from_ls();
    let pinned = state.amk_epoch_pins.get(&account.id).copied();
    let held = held_rpk::held_master(&state, account.id);
    for form in password_forms(current) {
        let pw_key = account_key(&form, account.kdf_salt.clone()).await?;
        if let Some(master) = change_key(account, &pw_key, pinned, fresh_keypair, held)? {
            return Ok(Opened { form, pw_key, master });
        }
    }
    Err(ServerFnError::new(errors::INVALID_CREDENTIALS))
}

/// The master key `pw_key` opens for a change, `None` for another password, or a server fault:
/// below this device's pin (SPEC 15.10.7 A5), or a keypair fault (SPEC 15.8.1, backlog 0.117),
/// which only a change that writes a fresh keypair goes through. A marked wrap is "Securing..."
/// (backlog 0.552 (b2)), but for the compromise rotation of a device that already `held` its key.
fn change_key(account: &Account, pw_key: &[u8; 32], pinned: Option<i32>, fresh_keypair: bool, held: Option<[u8; 32]>) -> Result<Option<[u8; 32]>, ServerFnError> {
    if rewound(account.amk_epoch, pinned) {
        return Err(crate::server_fault::fault_error());
    }
    if let Some(old) = marked_key(account, pw_key) {
        return if fresh_keypair && held == Some(old) { Ok(Some(old)) } else { Err(securing_error()) };
    }
    match master_key(account, pw_key, pinned).filter(|k| opens_account(account, k)) {
        Some(k) if !fresh_keypair && !usable(account, &k) => Err(crate::server_fault::fault_error()),
        opened => Ok(opened),
    }
}

/// `Securing` is the routine change a held compromise rotation falls back to (SPEC 7.5).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Change {
    Routine,
    Compromise,
    Securing,
}

/// The master key under the new password key, marked when it is the old key a held compromise
/// rotation is replacing (backlog 0.552 (b2)): `moved` when the change drew a fresh one.
fn new_wrap(change: Change, pw_key: &[u8; 32], account: Uuid, epoch: i32, master: &[u8; 32], moved: bool) -> Option<shared::EncryptedPair> {
    match change {
        Change::Securing if !moved => wrap_amh(pw_key, account, epoch, master),
        _ => wrap_amk(pw_key, account, epoch, master),
    }
}

/// What a rotation hands back: the account as stored, its master key, and the new recovery key a
/// compromise rotation made, to show once.
pub struct Rotated {
    pub account: Account,
    pub master: [u8; 32],
    pub recovery_key: Option<String>,
}

/// Docs/plans/key-lifecycle.md §4. At epoch 0 the account moves to a random master key in the same
/// request; past it only the wrap changes. Returns the account as now stored and its master key, or,
/// at epoch 0, the change held by the server (SPEC 7.5, 15.10.7 A1, A4, backlog 0.60).
pub async fn change_password(current: &str, new: &str) -> Result<Changed<Rotated, (Option<Rotated>, HeldPassword)>, ServerFnError> {
    let derived = derive(current, new, false).await?;
    or_hold(send(&derived, Change::Routine), || (None, derived.held(false))).await
}

/// What a password change came to: done, or held by the server (SPEC 15.10.7 A1, A4), left to
/// [`finish_held`].
pub enum Changed<T, U> {
    Done(T),
    Held(U),
}

/// The secrets a held change needs once the server takes it, drawn while the user is here and kept
/// in memory only: the login proofs of the password in place and of the new one, and the new
/// password's key under its salt. After a routine change landed and its compromise rotation waits,
/// both proofs are the new password's, and the salt is one of its own, so the settling read tells
/// the two changes apart.
#[derive(Clone)]
pub struct HeldPassword {
    pub account: Uuid,
    pub compromise: bool,
    pub current_proof: Vec<u8>,
    pub new_proof: Vec<u8>,
    pub kdf_salt: Vec<u8>,
    pub pw_key: [u8; 32],
}

/// A recovery-key save the server held back (SPEC 15.10.7 A1, A4, backlog 0.56), kept in memory
/// only: the key itself, the proof of the password in place, that password's key, which wraps a
/// fresh master key at epoch 0, and the `kdf_salt` it was made under, which a password change replaces.
#[derive(Clone)]
pub struct HeldRecovery {
    pub account: Uuid,
    pub key: [u8; 32],
    pub current_proof: Vec<u8>,
    pub pw_key: [u8; 32],
    pub kdf_salt: Vec<u8>,
}

async fn or_hold<T, U>(sent: impl std::future::Future<Output = Result<T, ServerFnError>>, held: impl FnOnce() -> U) -> Result<Changed<T, U>, ServerFnError> {
    match sent.await {
        Err(e) if is_pinned_hold(&e) => Ok(Changed::Held(held())),
        done => done.map(Changed::Done),
    }
}

/// Plan §5: "my password leaked", "I lost a device". A new password, a new master key and a new
/// hybrid keypair in one request; friends see this account's code change, and pending invitations
/// are dropped. The thief keeps the project keys they already opened.
/// A recovery key in place is replaced too: the old one may sit where the thief looked. The new one
/// takes effect 72 hours later (plan §6.1), at once from a trusted session (key-replacement.md §4.2).
/// During a freeze the password changes at once, its wrap of the old master key marked so no device
/// keeps that key from the new password (backlog 0.552 (b2)), and the rest waits (SPEC 7.5), but at
/// epoch 0, where the move to epoch 1 is a pinned fact itself and the whole change waits (A4,
/// backlog 0.48): handed back held with no routine change made.
pub async fn compromise_rotation(current: &str, new: &str) -> Result<Changed<Rotated, (Option<Rotated>, HeldPassword)>, ServerFnError> {
    let derived = derive(current, new, true).await?;
    compromise_or_hold(
        derived.account.amk_epoch == 0,
        || send(&derived, Change::Compromise),
        || async {
            let rotated = send(&derived, Change::Securing).await?;
            let kdf_salt = generate_kdf_salt().to_vec();
            let pw_key = account_key(&nfc(new), kdf_salt.clone()).await?;
            let held = HeldPassword { current_proof: derived.new_proof.clone(), kdf_salt, pw_key, ..derived.held(true) };
            Ok((Some(rotated), held))
        },
        || (None, derived.held(true)),
    )
    .await
}

async fn compromise_or_hold<T, U, C, R>(at_epoch_0: bool, compromise: impl FnOnce() -> C, routine: impl FnOnce() -> R, whole: impl FnOnce() -> U) -> Result<Changed<T, U>, ServerFnError>
where
    C: std::future::Future<Output = Result<T, ServerFnError>>,
    R: std::future::Future<Output = Result<U, ServerFnError>>,
{
    match compromise().await {
        Err(e) if is_pinned_hold(&e) && at_epoch_0 => Ok(Changed::Held(whole())),
        Err(e) if is_pinned_hold(&e) => routine().await.map(Changed::Held),
        done => done.map(Changed::Done),
    }
}

/// A held change, sent again under the master key this device holds.
pub async fn finish_held(held: &HeldPassword, master: [u8; 32]) -> Result<Rotated, ServerFnError> {
    let account = still_held(me().await?, held.account, &master)?;
    let derived = Derived {
        account,
        amk: master,
        current_proof: held.current_proof.clone(),
        new_proof: held.new_proof.clone(),
        new_kdf_salt: held.kdf_salt.clone(),
        new_pw_key: held.pw_key,
    };
    send(&derived, if held.compromise { Change::Compromise } else { Change::Routine }).await
}

/// The account a held write is sent again for: still signed in, and still under the master key
/// this device holds.
fn still_held(stored: Option<Account>, account: Uuid, master: &[u8; 32]) -> Result<Account, ServerFnError> {
    let stored = stored.ok_or_else(|| refused(errors::UNAUTHENTICATED, 401))?;
    if stored.id != account || !opens_account(&stored, master) {
        return Err(refused(errors::ACCOUNT_KEY_CHANGED, 409));
    }
    Ok(stored)
}

/// A fresh X25519 and ML-KEM keypair, private halves wrapped under `amk`.
fn new_keypair(rotation: &mut AccountRotation, amk: &[u8; 32]) -> Option<()> {
    let (public_key, private) = generate_keypair();
    let seed = generate_kem_seed();
    rotation.private_key = Some(wrap_key(amk, WrapUse::PrivateKey, &private)?);
    rotation.kem_private_key = Some(wrap_kem_seed(amk, &seed)?);
    rotation.new_keypair = Some(NewPublicKeys { public_key, kem_public_key: kem_public_key(&seed) });
    Some(())
}

struct Derived {
    account: Account,
    amk: [u8; 32],
    current_proof: Vec<u8>,
    new_proof: Vec<u8>,
    new_kdf_salt: Vec<u8>,
    new_pw_key: [u8; 32],
}

impl Derived {
    fn held(&self, compromise: bool) -> HeldPassword {
        HeldPassword {
            account: self.account.id,
            compromise,
            current_proof: self.current_proof.clone(),
            new_proof: self.new_proof.clone(),
            kdf_salt: self.new_kdf_salt.clone(),
            pw_key: self.new_pw_key,
        }
    }
}

async fn derive(current: &str, new: &str, fresh_keypair: bool) -> Result<Derived, ServerFnError> {
    let account = me().await?.ok_or_else(|| ServerFnError::new(errors::UNAUTHENTICATED))?;
    let salt = checked(login_salt(Json(LoginSaltPayload { email: account.email.clone() })).await?)?;
    let Opened { form: current_form, master: amk, .. } = open_with(&account, current, fresh_keypair).await?;
    let current_proof = login_proof(salt.auth_version, &current_form, salt.salt.clone()).await?;
    let new = nfc(new);
    let new_kdf_salt = generate_kdf_salt().to_vec();
    let new_pw_key = account_key(&new, new_kdf_salt.clone()).await?;
    let new_proof = login_proof(salt.auth_version, &new, salt.salt).await?;
    Ok(Derived { account, amk, current_proof, new_proof, new_kdf_salt, new_pw_key })
}

async fn send(derived: &Derived, change: Change) -> Result<Rotated, ServerFnError> {
    let Derived { account, amk, current_proof, new_proof, new_kdf_salt, new_pw_key } = derived;
    let compromise = change == Change::Compromise;
    let mut attempt = 0;
    loop {
        attempt += 1;
        let (rotation, master, epoch) = if account.amk_epoch == 0 || compromise {
            let set = rotation_set().await?;
            let fresh = generate_key();
            let raw_ok = read_from_ls().raw_wraps_ok(account.id);
            let mut rotation = build(account, amk, &fresh, &set, raw_ok).ok_or_else(|| refused(errors::ACCOUNT_KEY_CHANGED, 409))?;
            if compromise {
                new_keypair(&mut rotation, &fresh).ok_or_else(|| refused(errors::INVALID_PAYLOAD, 400))?;
                let held = held_keys(&set, amk, raw_ok, &read_from_ls());
                let drained = drain_boxes(account, amk, raw_ok, &held).await?;
                carry_projects(&mut rotation, &fresh, account.id, &held, &drained).ok_or_else(|| refused(errors::INVALID_PAYLOAD, 400))?;
            }
            (Some(rotation), fresh, account.amk_epoch + 1)
        } else {
            (None, *amk, account.amk_epoch)
        };
        let amk_wrap = new_wrap(change, new_pw_key, account.id, epoch, &master, rotation.is_some()).ok_or_else(|| refused(errors::INVALID_PAYLOAD, 400))?;
        let fresh_recovery = (compromise && (account.has_recovery_key || account.recovery_pending_at.is_some())).then(recovery_key::generate);
        let recovery = match fresh_recovery {
            Some(key) => Some(recovery_setup(&key, account.id, &master)?),
            None => None,
        };

        let changed = put_password(Json(ChangePassword {
            current_proof: current_proof.clone(),
            new_proof: new_proof.clone(),
            new_kdf_salt: new_kdf_salt.clone(),
            amk_wrap,
            expected_amk_epoch: account.amk_epoch,
            rotation,
            recovery,
            lang: crate::i18n::try_current_lang(),
        }))
        .await;
        if matches!(&changed, Err(ServerFnError::ServerError { message, .. }) if message == errors::BOXES_PENDING && attempt < 3) {
            continue;
        }

        let stored = stored_after(changed, me, |a| changed_to(a, epoch, new_kdf_salt), &CONFIRM_WAITS_MS).await?;
        if let Some(key) = &fresh_recovery {
            held_rpk::store(&stored, &master, key, true);
        }
        return Ok(Rotated { account: stored, master, recovery_key: fresh_recovery.map(|k| recovery_key::encode(&k)) });
    }
}

/// The account as stored after `sent`. A write whose answer was lost, a 5xx or none at all, may
/// have landed (backlog 33.31, 33.35): it counts as done when the account read back shows `landed`.
/// While that read gets no answer either, it is made again after each of `waits`.
async fn stored_after<F: std::future::Future<Output = Result<Option<Account>, ServerFnError>>>(
    sent: Result<(), ServerFnError>,
    mut read: impl FnMut() -> F,
    landed: impl Fn(&Account) -> bool,
    waits: &[u32],
) -> Result<Account, ServerFnError> {
    let lost = match sent {
        Ok(()) => return read().await?.ok_or_else(|| refused(errors::UNAUTHENTICATED, 401)),
        Err(e) if answered(&e) => return Err(e),
        Err(e) => e,
    };
    for wait in std::iter::once(0).chain(waits.iter().copied()) {
        if wait > 0 {
            crate::common::sleep(wait).await;
        }
        match read().await {
            Ok(Some(stored)) if landed(&stored) => return Ok(stored),
            Err(e) if !answered(&e) => continue,
            _ => break,
        }
    }
    Err(lost)
}

/// Whether the stored account is the one a password change to `kdf_salt` at `epoch` wrote: the
/// salt is drawn afresh for each change, so another device's change never matches.
fn changed_to(stored: &Account, epoch: i32, kdf_salt: &[u8]) -> bool {
    stored.amk_epoch == epoch && stored.kdf_salt == kdf_salt
}

fn recovery_setup(key: &[u8; 32], account: uuid::Uuid, master: &[u8; 32]) -> Result<RecoverySetup, ServerFnError> {
    let derived = recovery_key::derive(key, account);
    Ok(RecoverySetup {
        recovery_wrap: wrap_recovery(&derived.rk_key, account, master).ok_or_else(|| refused(errors::INVALID_PAYLOAD, 400))?,
        recovery_verifier: recovery_key::verifier(&derived.auth),
    })
}

/// Plan §6.1: the key the user has written down, saved. Needs the current password; at epoch 0 the
/// account first moves to a random master key, which the recovery key then wraps. Past epoch 0 a
/// save whose answer was lost is safe to send again: the server answers a key already in place.
/// Returns the account as stored and its master key, or the save held by the server (SPEC 15.10.7
/// A1, A4, backlog 0.56), left to [`finish_held_recovery`].
pub async fn save_recovery_key(current: &str, key_text: &str) -> Result<Changed<(Account, [u8; 32]), HeldRecovery>, ServerFnError> {
    let key = recovery_key::parse(key_text).ok_or_else(|| ServerFnError::new(errors::RECOVERY_KEY_INVALID))?;
    let account = me().await?.ok_or_else(|| ServerFnError::new(errors::UNAUTHENTICATED))?;
    let salt = checked(login_salt(Json(LoginSaltPayload { email: account.email.clone() })).await?)?;
    let opened = open_with(&account, current, false).await?;
    let current_proof = login_proof(salt.auth_version, &opened.form, salt.salt).await?;
    let held = HeldRecovery { account: account.id, key, current_proof, pw_key: opened.pw_key, kdf_salt: account.kdf_salt.clone() };
    or_hold(send_recovery(&held, &account, opened.master), || held.clone()).await
}

/// A held recovery-key save, sent again under the master key this device holds.
pub async fn finish_held_recovery(held: &HeldRecovery, master: [u8; 32]) -> Result<(Account, [u8; 32]), ServerFnError> {
    let account = still_held(me().await?, held.account, &master)?;
    send_recovery(held, &account, master).await
}

async fn send_recovery(held: &HeldRecovery, account: &Account, master: [u8; 32]) -> Result<(Account, [u8; 32]), ServerFnError> {
    let (rotation, amk_wrap, master) = if account.amk_epoch == 0 {
        let set = rotation_set().await?;
        let fresh = generate_key();
        let raw_ok = read_from_ls().raw_wraps_ok(account.id);
        let rotation = build(account, &master, &fresh, &set, raw_ok).ok_or_else(|| refused(errors::ACCOUNT_KEY_CHANGED, 409))?;
        let wrap = wrap_amk(&held.pw_key, account.id, 1, &fresh).ok_or_else(|| refused(errors::INVALID_PAYLOAD, 400))?;
        (Some(rotation), Some(wrap), fresh)
    } else {
        (None, None, master)
    };

    let moved = amk_wrap.is_some();
    let sent = set_recovery_key(Json(SetRecoveryKey {
        current_proof: held.current_proof.clone(),
        expected_amk_epoch: account.amk_epoch,
        setup: recovery_setup(&held.key, account.id, &master)?,
        rotation,
        amk_wrap,
        lang: crate::i18n::try_current_lang(),
    }))
    .await;
    let stored = if moved {
        stored_after(sent, me, |a| moved_to(a, &held.pw_key, &master), &CONFIRM_WAITS_MS).await?
    } else {
        sent?;
        me().await?.ok_or_else(|| refused(errors::UNAUTHENTICATED, 401))?
    };
    held_rpk::store(&stored, &master, &held.key, true);
    Ok((stored, master))
}

/// Whether the stored account is the one a save at epoch 0 wrote: at epoch 1, its wrap opening to
/// the master key this save drew. Another device's move draws another key.
fn moved_to(stored: &Account, pw_key: &[u8; 32], master: &[u8; 32]) -> bool {
    stored.amk_epoch == 1 && stored.amk_wrap.as_ref().and_then(|w| open_amk(pw_key, stored.id, 1, w)).as_ref() == Some(master)
}

/// Plan §6.1: the current recovery key cancels a pending replacement. Answers the account as stored
/// after, when it reads back.
pub async fn cancel_recovery_replacement(key_text: &str) -> Result<Option<Account>, ServerFnError> {
    let key = recovery_key::parse(key_text).ok_or_else(|| ServerFnError::new(errors::RECOVERY_KEY_INVALID))?;
    let account = me().await?.ok_or_else(|| ServerFnError::new(errors::UNAUTHENTICATED))?;
    let derived = recovery_key::derive(&key, account.id);
    cancel_replacement(Json(RecoveryAuth { recovery_auth: derived.auth.to_vec() })).await?;
    let fresh = me().await.ok().flatten();
    if let (Some(fresh), Some(master)) = (&fresh, held_rpk::held_master(&read_from_ls(), account.id)) {
        held_rpk::store(fresh, &master, &key, true);
    }
    Ok(fresh)
}

/// The "To check" row (SPEC 15.8.4): a recovery key saved before `rpk` existed, typed or pasted
/// once so this device computes it, checked by opening the recovery wrap `account` serves. Nothing
/// is sent.
pub fn check_recovery_key(account: &Account, key_text: &str) -> Result<(), ServerFnError> {
    let key = held_rpk::key_in(key_text).ok_or_else(|| ServerFnError::new(errors::RECOVERY_KEY_INVALID))?;
    let mut state = read_from_ls();
    held_rpk::check_typed(&mut state, account, &key).map_err(ServerFnError::new)?;
    write_to_ls(&state);
    Ok(())
}

/// The saved file opened on this device for the "To check" field: `None` when the picker is
/// dismissed, and nothing of the file is sent.
pub async fn open_recovery_file() -> Result<Option<String>, ServerFnError> {
    let invalid = || ServerFnError::new(errors::RECOVERY_KEY_INVALID);
    match pick_file(".txt,text/plain", 64 * 1024).await {
        Read::Cancelled => Ok(None),
        Read::Bytes(bytes) => held_rpk::key_text_in_file(&bytes).map(Some).ok_or_else(invalid),
        Read::Refused(_) => Err(invalid()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::{encrypt_json, encrypt_padded_json, open_wrap, wrap_key_untyped, Unwrapped};
    use uuid::Uuid;

    fn account(key: &[u8; 32], sk: &[u8; 32]) -> Account {
        Account {
            id: Uuid::from_u128(1),
            display_name: encrypt_padded_json(key, &"Marie".to_string()).unwrap(),
            preferences: Some(encrypt(key, r#"{"language":"fr","futureField":3}   "#).unwrap()),
            payment_methods: Some(encrypt_json(key, &"methods").unwrap()),
            public_key: Some(public_key_of(sk)),
            private_key: wrap_key(key, WrapUse::PrivateKey, sk),
            ..Default::default()
        }
    }

    /// Plan §5: blobs are resealed byte for byte, the private key re-wrapped as it is, so the
    /// keypair and the friend code never change on a routine password change.
    #[test]
    fn every_blob_moves_to_the_new_key_unchanged() {
        let (old, new, sk) = (generate_key(), generate_key(), generate_key());
        let a = account(&old, &sk);
        let rotation = build(&a, &old, &new, &RotationSet::default(), false).unwrap();

        assert_eq!(decrypt(&new, &rotation.display_name), decrypt(&old, &a.display_name));
        assert_eq!(decrypt(&new, rotation.preferences.as_ref().unwrap()).unwrap(), r#"{"language":"fr","futureField":3}   "#);
        assert_eq!(decrypt(&new, rotation.payment_methods.as_ref().unwrap()), decrypt(&old, a.payment_methods.as_ref().unwrap()));
        assert_eq!(open_wrap(&new, WrapUse::PrivateKey, rotation.private_key.as_ref().unwrap()), Some(Unwrapped { key: sk, typed: true }));
    }

    #[test]
    fn rows_that_do_not_open_are_marked_and_the_rest_rewrapped_typed() {
        let (old, new, sk) = (generate_key(), generate_key(), generate_key());
        let (good, untyped, junk, label) = (Uuid::from_u128(10), Uuid::from_u128(11), Uuid::from_u128(12), Uuid::from_u128(13));
        let (kg, ku) = (generate_key(), generate_key());
        let set = RotationSet {
            escrow: vec![
                RotatedWrap { id: good, wrap: wrap_key(&old, WrapUse::Escrow(good), &kg) },
                RotatedWrap { id: untyped, wrap: wrap_key_untyped(&old, WrapUse::Escrow(untyped), &ku) },
                RotatedWrap { id: junk, wrap: wrap_key(&generate_key(), WrapUse::Escrow(junk), &kg) },
                RotatedWrap { id: Uuid::from_u128(14), wrap: None },
            ],
            friend_labels: vec![RotatedWrap { id: label, wrap: Some(encrypt_padded_json(&old, &"Paul").unwrap()) }],
            friend_pins: None,
        };

        let rotation = build(&account(&old, &sk), &old, &new, &set, true).unwrap();
        let opened: Vec<Option<[u8; 32]>> = rotation
            .escrow
            .iter()
            .map(|r| r.wrap.as_ref().and_then(|w| open_wrap(&new, WrapUse::Escrow(r.id), w)).filter(|u| u.typed).map(|u| u.key))
            .collect();
        assert_eq!(opened, vec![Some(kg), Some(ku), None, None]);
        assert_eq!(rotation.escrow.iter().map(|r| r.id).collect::<Vec<_>>(), set.escrow.iter().map(|r| r.id).collect::<Vec<_>>());
        assert_eq!(decrypt(&new, rotation.friend_labels[0].wrap.as_ref().unwrap()), decrypt(&old, set.friend_labels[0].wrap.as_ref().unwrap()));

        let refused = build(&account(&old, &sk), &old, &new, &set, false).unwrap();
        assert!(refused.escrow[1].wrap.is_none(), "an untyped row once this device has seen typed ones");
    }

    #[test]
    fn a_key_that_is_not_the_accounts_builds_nothing() {
        let (old, sk) = (generate_key(), generate_key());
        assert!(build(&account(&old, &sk), &generate_key(), &generate_key(), &RotationSet::default(), true).is_none());
    }

    #[test]
    fn the_kem_seed_moves_with_the_rest_and_a_compromise_replaces_both_halves() {
        let (old, new, sk, seed) = (generate_key(), generate_key(), generate_key(), generate_kem_seed());
        let mut a = account(&old, &sk);
        a.kem_public_key = Some(kem_public_key(&seed));
        a.kem_private_key = wrap_kem_seed(&old, &seed);

        let mut rotation = build(&a, &old, &new, &RotationSet::default(), true).unwrap();
        assert_eq!(open_kem_seed(&new, rotation.kem_private_key.as_ref().unwrap()), Some(seed));
        assert!(rotation.new_keypair.is_none());

        new_keypair(&mut rotation, &new).unwrap();
        let keys = rotation.new_keypair.clone().unwrap();
        let new_sk = unwrap_key(&new, WrapUse::PrivateKey, rotation.private_key.as_ref().unwrap(), false).unwrap();
        let new_seed = open_kem_seed(&new, rotation.kem_private_key.as_ref().unwrap()).unwrap();
        assert_eq!(public_key_of(&new_sk), keys.public_key);
        assert_eq!(kem_public_key(&new_seed), keys.kem_public_key);
        assert_ne!(Some(keys.public_key), a.public_key, "a new X25519 key");
        assert_ne!(new_seed, seed, "a new ML-KEM key");
    }

    /// Backlog 33.2: a drained box's key takes the escrow's place under the new master key, every
    /// box is listed, and each project the account holds a key to gets an entry naming the new
    /// keypair under that key, which a later rotation boxes to.
    #[test]
    fn a_replacement_escrows_its_drained_boxes_and_carries_the_directory() {
        use crate::rotation::recipient_keys;
        let (old, fresh, sk) = (generate_key(), generate_key(), generate_key());
        let (boxed, held, kept, keyless) = (Uuid::from_u128(1), Uuid::from_u128(2), Uuid::from_u128(3), Uuid::from_u128(4));
        let (k1, k2, k3) = (generate_key(), generate_key(), generate_key());
        let me = Uuid::from_u128(9);
        let set = RotationSet {
            escrow: vec![
                RotatedWrap { id: boxed, wrap: wrap_key(&old, WrapUse::Escrow(boxed), &k1) },
                RotatedWrap { id: held, wrap: None },
                RotatedWrap { id: kept, wrap: wrap_key(&old, WrapUse::Escrow(kept), &k3) },
                RotatedWrap { id: keyless, wrap: None },
            ],
            friend_labels: vec![],
            friend_pins: None,
        };
        let mut state = LocalStorageState::default();
        state.projects.push(crate::common::local_storage::LocalStorageProject {
            project_id: held,
            encryption_key: Some(crate::crypto::key_to_fragment(&k3)),
            ..Default::default()
        });
        let keys = held_keys(&set, &old, false, &state);
        assert_eq!((keys.get(&boxed), keys.get(&held), keys.get(&kept), keys.get(&keyless)), (Some(&k1), Some(&k3), Some(&k3), None));

        let mut rotation = build(&account(&old, &sk), &old, &fresh, &set, false).unwrap();
        new_keypair(&mut rotation, &fresh).unwrap();
        let drained = vec![
            Drained { project_id: boxed, key_epoch: 2, key: Some(k2) },
            Drained { project_id: keyless, key_epoch: 1, key: None },
        ];
        carry_projects(&mut rotation, &fresh, me, &keys, &drained).unwrap();

        let escrowed = |id: Uuid| rotation.escrow.iter().find(|r| r.id == id).and_then(|r| r.wrap.as_ref()).and_then(|w| unwrap_key(&fresh, WrapUse::Escrow(id), w, false));
        assert_eq!(escrowed(boxed), Some(k2), "the box's key, under the new master key");
        assert_eq!(escrowed(kept), Some(k3));
        assert_eq!(escrowed(keyless), None);
        assert_eq!(rotation.drained, vec![DrainedBox { project_id: boxed, key_epoch: 2 }, DrainedBox { project_id: keyless, key_epoch: 1 }]);

        let new_keys = rotation.new_keypair.clone().unwrap();
        let entries = rotation.member_keys.clone().unwrap();
        assert_eq!(entries.iter().map(|e| e.project_id).collect::<Vec<_>>(), vec![boxed, held, kept], "no key, no entry");
        for (id, key) in [(boxed, k2), (held, k3), (kept, k3)] {
            let member = shared::RotationMember {
                claim_tag: None,
                claim_tag_by: None,
                account_id: me,
                user_id: None,
                public_key: Some(new_keys.public_key.clone()),
                kem_public_key: Some(new_keys.kem_public_key.clone()),
                member_key: entries.iter().find(|e| e.project_id == id).map(|e| e.member_key.clone()),
            };
            assert_eq!(recipient_keys(&key, &member), Some((new_keys.public_key.clone(), new_keys.kem_public_key.clone())), "{id}");
        }
    }

    fn status(message: &str, code: u16) -> ServerFnError {
        ServerFnError::ServerError { message: message.into(), code, details: None }
    }

    /// `stored_after` polled once: every read is ready and no wait is long, so it settles at once.
    fn settle(sent: Result<(), ServerFnError>, reads: Vec<Result<Option<Account>, ServerFnError>>, landed: impl Fn(&Account) -> bool) -> (Result<Account, ServerFnError>, usize) {
        use std::future::Future;
        use std::task::{Context, Poll, Waker};
        let reads = std::cell::RefCell::new(reads.into_iter());
        let count = std::cell::Cell::new(0);
        let read = || {
            count.set(count.get() + 1);
            std::future::ready(reads.borrow_mut().next().expect("a read past the stub"))
        };
        let mut settling = std::pin::pin!(stored_after(sent, read, landed, &[0, 0]));
        let Poll::Ready(settled) = settling.as_mut().poll(&mut Context::from_waker(Waker::noop())) else {
            panic!("waited");
        };
        (settled, count.get())
    }

    /// Backlog 33.31, 33.35: a 500 or no answer after the write landed. The account read back shows
    /// this change's salt at its epoch, so the change counts as done and its recovery key is shown.
    #[test]
    fn a_change_whose_answer_was_lost_counts_once_the_account_shows_it() {
        let salt = vec![3u8; 16];
        let stored = Account { amk_epoch: 2, kdf_salt: salt.clone(), ..Default::default() };
        let timeout = ServerFnError::Request(dioxus::fullstack::RequestError::Timeout("after 30s".into()));
        for lost in [status("x", 500), status("x", 503), timeout] {
            let (settled, _) = settle(Err(lost), vec![Ok(Some(stored.clone()))], |a| changed_to(a, 2, &salt));
            assert_eq!(settled.ok().map(|a| a.kdf_salt), Some(salt.clone()));
        }
        let (settled, reads) = settle(Err(status("x", 500)), vec![Err(status("x", 502)), Err(status("x", 503)), Ok(Some(stored.clone()))], |a| changed_to(a, 2, &salt));
        assert!(settled.is_ok(), "the account read again while it gets no answer");
        assert_eq!(reads, 3);
    }

    #[test]
    fn a_change_the_account_does_not_show_stays_failed() {
        let salt = vec![3u8; 16];
        let other_device = Account { amk_epoch: 2, kdf_salt: vec![4; 16], ..Default::default() };
        let unmoved = Account { amk_epoch: 1, kdf_salt: salt.clone(), ..Default::default() };
        for read in [Ok(Some(other_device)), Ok(Some(unmoved)), Ok(None), Err(status("x", 500))] {
            let (settled, _) = settle(Err(status("x", 500)), vec![read.clone(), read.clone(), read], |a| changed_to(a, 2, &salt));
            assert!(matches!(settled, Err(ServerFnError::ServerError { code: 500, .. })));
        }
        let (settled, reads) = settle(Err(status(errors::INVALID_CREDENTIALS, 401)), vec![], |_| true);
        assert!(matches!(settled, Err(ServerFnError::ServerError { code: 401, .. })), "a refusal is an answer");
        assert_eq!(reads, 0);
        let (settled, _) = settle(Ok(()), vec![Ok(Some(Account::default()))], |_| false);
        assert!(settled.is_ok(), "an answered change is read back as before");
    }

    /// Backlog 33.35: a recovery-key save at epoch 0 landed when the stored wrap opens to the master
    /// key it drew; another device's move to epoch 1 draws another.
    #[test]
    fn a_save_at_epoch_0_landed_when_the_stored_wrap_opens_to_its_key() {
        let (pw_key, master) = (generate_key(), generate_key());
        let stored = |epoch: i32, key: &[u8; 32]| Account { id: Uuid::from_u128(1), amk_epoch: epoch, amk_wrap: wrap_amk(&pw_key, Uuid::from_u128(1), epoch, key), ..Default::default() };
        assert!(moved_to(&stored(1, &master), &pw_key, &master));
        assert!(!moved_to(&stored(1, &generate_key()), &pw_key, &master), "another device's key");
        assert!(!moved_to(&stored(2, &master), &pw_key, &master));
        assert!(!moved_to(&Account { id: Uuid::from_u128(1), ..Default::default() }, &pw_key, &master), "still at epoch 0");
    }

    fn ready<T>(future: impl std::future::Future<Output = T>) -> T {
        use std::task::{Context, Poll, Waker};
        let mut future = std::pin::pin!(future);
        let Poll::Ready(out) = future.as_mut().poll(&mut Context::from_waker(Waker::noop())) else {
            panic!("waited");
        };
        out
    }

    /// SPEC 7.5, 15.10.7 A4 (backlog 0.36): a compromise rotation the server holds back with a 503
    /// `NOT_DURABLE` or a 409 `PINNED_WRITES_FROZEN` is followed at once by the routine password
    /// change, which lands, and the rotation is handed back as held.
    #[test]
    fn during_a_freeze_the_password_change_lands_and_the_rotation_is_held() {
        for hold in [status(errors::NOT_DURABLE, 503), status(errors::PINNED_WRITES_FROZEN, 409)] {
            let routine_ran = std::cell::Cell::new(false);
            let changed = ready(compromise_or_hold(
                false,
                || std::future::ready(Err::<u8, _>(hold.clone())),
                || {
                    routine_ran.set(true);
                    std::future::ready(Ok::<_, ServerFnError>("password changed"))
                },
                || "whole",
            ));
            assert!(matches!(changed, Ok(Changed::Held("password changed"))), "{hold:?}");
            assert!(routine_ran.get());
        }
    }

    #[test]
    fn a_rotation_that_lands_or_is_refused_runs_no_routine_change() {
        let routine_ran = std::cell::Cell::new(false);
        let routine = || {
            routine_ran.set(true);
            std::future::ready(Ok::<u8, ServerFnError>(0))
        };
        for at_epoch_0 in [false, true] {
            let done = ready(compromise_or_hold(at_epoch_0, || std::future::ready(Ok::<u8, ServerFnError>(1)), routine, || 0));
            assert!(matches!(done, Ok(Changed::Done(1))));
            for refused in [status(errors::INVALID_CREDENTIALS, 401), status("x", 503), status(errors::STALE_REV, 409)] {
                let failed = ready(compromise_or_hold(at_epoch_0, || std::future::ready(Err::<u8, _>(refused.clone())), routine, || 0));
                assert!(failed.is_err(), "{refused:?}");
            }
        }
        assert!(!routine_ran.get());
    }

    /// SPEC 7.5, 15.10.7 A4 (backlog 0.48, 0.60): at epoch 0 the routine change is a pinned fact
    /// too, so a held compromise rotation makes none and waits whole, with nothing changed.
    #[test]
    fn at_epoch_0_a_held_compromise_rotation_waits_whole_with_no_routine_change() {
        for hold in [status(errors::NOT_DURABLE, 503), status(errors::PINNED_WRITES_FROZEN, 409)] {
            let routine_ran = std::cell::Cell::new(false);
            let changed = ready(compromise_or_hold(
                true,
                || std::future::ready(Err::<u8, _>(hold.clone())),
                || {
                    routine_ran.set(true);
                    std::future::ready(Ok::<_, ServerFnError>("password changed"))
                },
                || "whole",
            ));
            assert!(matches!(changed, Ok(Changed::Held("whole"))), "{hold:?}");
            assert!(!routine_ran.get(), "{hold:?}");
        }
    }

    /// Backlog 0.60: a routine change the server holds back is handed back held, never as an error,
    /// to be sent again; any other answer is the change's own.
    #[test]
    fn a_routine_change_the_server_holds_back_is_handed_back_held() {
        for hold in [status(errors::NOT_DURABLE, 503), status(errors::PINNED_WRITES_FROZEN, 409)] {
            let held = ready(or_hold(std::future::ready(Err::<u8, _>(hold.clone())), || "held"));
            assert!(matches!(held, Ok(Changed::Held("held"))), "{hold:?}");
        }
        assert!(matches!(ready(or_hold(std::future::ready(Ok::<u8, ServerFnError>(1)), || "held")), Ok(Changed::Done(1))));
        for refused in [status(errors::INVALID_CREDENTIALS, 401), status("x", 503), status(errors::STALE_REV, 409)] {
            assert!(ready(or_hold(std::future::ready(Err::<u8, _>(refused.clone())), || "held")).is_err(), "{refused:?}");
        }
    }

    /// The held change signs in with the password in place, which keeps working until it lands.
    #[test]
    fn a_held_change_proves_the_password_in_place() {
        let derived = Derived {
            account: Account { id: Uuid::from_u128(7), ..Default::default() },
            amk: generate_key(),
            current_proof: vec![1; 32],
            new_proof: vec![2; 32],
            new_kdf_salt: vec![3; 16],
            new_pw_key: [4; 32],
        };
        let held = derived.held(false);
        assert_eq!((held.account, held.compromise), (Uuid::from_u128(7), false));
        assert_eq!((held.current_proof, held.new_proof, held.kdf_salt, held.pw_key), (vec![1; 32], vec![2; 32], vec![3; 16], [4; 32]));
        assert!(derived.held(true).compromise);
    }

    /// Backlog 0.75: a held change this device can no longer send, signed out or under a master key
    /// the account no longer opens to, is a refusal, never a lost answer sent again every minute.
    #[test]
    fn a_held_change_the_device_cannot_send_is_refused_not_unanswered() {
        let (master, sk) = (generate_key(), generate_key());
        let mine = account(&master, &sk);
        assert!(still_held(Some(mine.clone()), mine.id, &master).is_ok());
        for sent in [still_held(None, mine.id, &master), still_held(Some(mine.clone()), Uuid::from_u128(5), &master), still_held(Some(mine.clone()), mine.id, &generate_key())] {
            let e = sent.err().unwrap();
            assert!(answered(&e), "{e:?}");
        }
    }

    /// A private key whose public half is not the served one is not carried over (M2).
    #[test]
    fn a_substituted_private_key_is_not_rewrapped() {
        let (old, new, sk) = (generate_key(), generate_key(), generate_key());
        let mut a = account(&old, &sk);
        a.public_key = Some(public_key_of(&generate_key()));
        assert!(build(&a, &old, &new, &RotationSet::default(), true).unwrap().private_key.is_none());
    }

    fn at_epoch(epoch: i32, pw: &[u8; 32], amk: &[u8; 32]) -> Account {
        Account { amk_epoch: epoch, amk_wrap: wrap_amk(pw, Uuid::from_u128(1), epoch, amk), ..account(amk, &generate_key()) }
    }

    /// SPEC 15.10.7 A5 (backlog 0.116): a password change on a device pinned above the served
    /// `amk_epoch` is the account fault, whatever the password opens, and `open_with` hands no key
    /// to `derive`, so nothing is sent. A device with no pin cannot tell, and an epoch at or above
    /// the pin is checked as before.
    #[test]
    fn a_password_change_below_the_pinned_epoch_is_a_server_fault_and_sends_nothing() {
        let (pw, amk) = (generate_key(), generate_key());
        let served = at_epoch(1, &pw, &amk);
        for key in [pw, generate_key()] {
            let faulted = change_key(&served, &key, Some(2), false, None).unwrap_err();
            assert!(crate::server_fault::is_server_fault(&faulted), "{faulted:?}");
            assert_eq!(crate::common::error_key(&faulted), "fault-title");
        }

        assert_eq!(change_key(&served, &pw, None, false, None).ok(), Some(Some(amk)), "a fresh device cannot tell");
        assert_eq!(change_key(&served, &generate_key(), None, false, None).ok(), Some(None), "a wrong password on a fresh device stays INVALID_CREDENTIALS");
        assert_eq!(change_key(&served, &pw, Some(1), false, None).ok(), Some(Some(amk)));
        assert_eq!(change_key(&at_epoch(3, &pw, &amk), &pw, Some(1), false, None).ok(), Some(Some(amk)));
        assert_eq!(change_key(&served, &generate_key(), Some(1), false, None).ok(), Some(None));
    }
    /// Backlog 0.117: under a keypair fault (0.74) the amk wrap opens but no served private key
    /// does. The compromise rotation writes a fresh keypair and needs no old one, so it goes
    /// through; the routine change, which would carry the broken keypair over, answers the server
    /// fault and sends nothing. A wrong password stays INVALID_CREDENTIALS, a rewind stays a fault.
    #[test]
    fn under_a_keypair_fault_only_the_compromise_rotation_opens_the_master_key() {
        let (pw, amk) = (generate_key(), generate_key());
        let mut served = at_epoch(1, &pw, &amk);
        served.private_key = wrap_key(&generate_key(), WrapUse::PrivateKey, &generate_key());

        let routine = change_key(&served, &pw, Some(1), false, None).unwrap_err();
        assert!(crate::server_fault::is_server_fault(&routine), "{routine:?}");
        assert_eq!(change_key(&served, &pw, Some(1), true, None).ok(), Some(Some(amk)));
        assert_eq!(change_key(&served, &pw, None, true, None).ok(), Some(Some(amk)));
        for fresh_keypair in [false, true] {
            assert_eq!(change_key(&served, &generate_key(), Some(1), fresh_keypair, None).ok(), Some(None));
            assert!(change_key(&served, &pw, Some(2), fresh_keypair, None).is_err_and(|e| crate::server_fault::is_server_fault(&e)));
        }

        let mut rotation = build(&served, &amk, &generate_key(), &RotationSet::default(), false).unwrap();
        assert!(rotation.private_key.is_none(), "the broken keypair is not carried over");
        let fresh = generate_key();
        new_keypair(&mut rotation, &fresh).unwrap();
        let sk = unwrap_key(&fresh, WrapUse::PrivateKey, rotation.private_key.as_ref().unwrap(), false).unwrap();
        assert_eq!(public_key_of(&sk), rotation.new_keypair.unwrap().public_key);
    }

    /// Backlog 0.552 (b2), 37.135: the routine change a held compromise rotation falls back to wraps
    /// the old master key marked, so no device keeps it from the new password. A routine change, and
    /// every wrap of a fresh master key, stay unmarked.
    #[test]
    fn only_the_routine_change_of_a_held_compromise_rotation_marks_its_wrap() {
        let (pw, amk, id) = (generate_key(), generate_key(), Uuid::from_u128(1));
        let securing = new_wrap(Change::Securing, &pw, id, 3, &amk, false).unwrap();
        assert_eq!(open_amk(&pw, id, 3, &securing), None);
        assert_eq!(crate::crypto::open_amh(&pw, id, 3, &securing), Some(amk));
        for (change, moved) in [(Change::Routine, false), (Change::Routine, true), (Change::Compromise, true), (Change::Securing, true)] {
            let wrap = new_wrap(change, &pw, id, 3, &amk, moved).unwrap();
            assert_eq!(open_amk(&pw, id, 3, &wrap), Some(amk), "{change:?} {moved}");
        }
    }

    /// Backlog 0.552 (b2): on a marked wrap a routine change or a recovery-key save would wrap the
    /// old master key again unmarked, so it sends nothing; only the compromise rotation, which moves
    /// to a fresh key, goes through, and only on the device already holding that old key.
    #[test]
    fn on_a_marked_wrap_only_the_device_holding_its_key_rotates_away_from_it() {
        let (pw, amk) = (generate_key(), generate_key());
        let mut served = at_epoch(2, &pw, &amk);
        served.amk_wrap = crate::crypto::wrap_amh(&pw, served.id, 2, &amk);
        let securing = |r: Result<Option<[u8; 32]>, ServerFnError>| r.is_err_and(|e| crate::common::error_key(&e) == "security-securing");

        for held in [None, Some(amk), Some(generate_key())] {
            assert!(securing(change_key(&served, &pw, Some(2), false, held)), "{held:?}");
        }
        assert!(securing(change_key(&served, &pw, Some(2), true, None)));
        assert!(securing(change_key(&served, &pw, None, true, Some(generate_key()))));
        assert_eq!(change_key(&served, &pw, Some(2), true, Some(amk)).ok(), Some(Some(amk)));
        assert_eq!(change_key(&served, &generate_key(), Some(2), true, Some(amk)).ok(), Some(None), "another password");
        assert!(change_key(&served, &pw, Some(3), true, Some(amk)).is_err_and(|e| crate::server_fault::is_server_fault(&e)));
    }
}
