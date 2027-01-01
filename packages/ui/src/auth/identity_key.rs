//! The account identity key on the account's own devices (SPEC 15.8.1, backlog 0.564 (d), 0.763
//! (c), 0.771): its first write, the key every request that moves the master key carries, and the
//! own pin each device keeps of it.

use api::auth::auth_controller::{me, set_identity_key};
use dioxus::fullstack::Json;
use dioxus::prelude::ServerFnError;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use shared::composite_sig::{generate_seed, SigningKey};
use shared::{errors, Account, IdentityKey, IdentityKeyFields, SetIdentityKey};
use uuid::Uuid;

use crate::common::local_storage::{write_or_refuse, LocalStorageState};
use crate::common::read_from_ls;
use crate::crypto::{key_to_fragment, open_kem_seed, public_key_of, unwrap_key, WrapUse};
use crate::hybrid::kem_public_key;
use crate::v2_identity::{keys_stmt, open_identity_wrap, seal_identity_wrap, ACCOUNT_KEYS_CONTEXT};

/// The pair a device pins for its own account (SPEC 15.8.1 "The account's own pin"): the
/// `amk_epoch` and the identity key the wrap of that epoch gave, as base64url SHA-256 of its public
/// key.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IdentityPin {
    pub epoch: i32,
    pub key: String,
}

pub fn key_hash(public_key: &[u8]) -> String {
    key_to_fragment(&Sha256::digest(public_key).into())
}

/// The account's X25519 and ML-KEM public keys, only when both private keys open under `master`
/// to them: `keys_sig` signs public keys alone, so a key the device does not hold would be signed
/// for a server that substituted it.
pub fn held_public_keys(account: &Account, master: &[u8; 32], raw_ok: bool) -> Option<(Vec<u8>, Vec<u8>)> {
    let x25519 = account.public_key.clone()?;
    let kem = account.kem_public_key.clone()?;
    let private = unwrap_key(master, WrapUse::PrivateKey, account.private_key.as_ref()?, raw_ok)?;
    let kem_seed = open_kem_seed(master, account.kem_private_key.as_ref()?)?;
    (public_key_of(&private) == x25519 && kem_public_key(&kem_seed) == kem).then_some((x25519, kem))
}

/// A new identity key, its seed sealed under `master`, `keys_sig` over `x25519` and `kem`.
pub fn fresh(account: Uuid, master: &[u8; 32], x25519: &[u8], kem: &[u8]) -> Option<IdentityKey> {
    let seed = generate_seed();
    let signing = SigningKey::from_seed(&seed);
    let stmt = keys_stmt(account, x25519, kem, &[]).ok()?;
    Some(IdentityKey {
        identity_wrap: seal_identity_wrap(master, account, &seed).ok()?,
        identity_public_key: signing.verifying_key().to_bytes(),
        keys_sig: signing.sign(ACCOUNT_KEYS_CONTEXT, &stmt)?.to_bytes(),
    })
}

/// The first write's key, over the served encryption keys this device holds both halves of.
pub fn mint(account: &Account, master: &[u8; 32], raw_ok: bool) -> Option<IdentityKey> {
    let (x25519, kem) = held_public_keys(account, master, raw_ok)?;
    fresh(account.id, master, &x25519, &kem)
}

/// What a move off epoch 0 carries (SPEC 15.8.1): the stored key and `keys_sig`, its wrap resealed
/// from `old` to `new`; nothing for an account with none. `None` when the wrap does not open to the
/// served key, a private key does not open to its served public key, or `keys_sig` does not verify
/// over them: the server would refuse the move, and the account is in fault (backlog 0.771).
pub fn reseal(account: &Account, old: &[u8; 32], new: &[u8; 32], raw_ok: bool) -> Option<IdentityKeyFields> {
    let Some(stored) = &account.identity_key else { return Some(IdentityKeyFields::default()) };
    let seed = open_identity_wrap(old, account.id, &stored.identity_public_key, &stored.identity_wrap).ok()?;
    let (x25519, kem) = held_public_keys(account, old, raw_ok)?;
    if !shared::account_keys::keys_sig_verifies(account.id, &x25519, &kem, &stored.identity_public_key, &stored.keys_sig) {
        return None;
    }
    let identity_wrap = seal_identity_wrap(new, account.id, &seed).ok()?;
    Some(IdentityKey { identity_wrap, ..stored.clone() }.into())
}

#[derive(Debug, PartialEq)]
pub enum Own {
    Nothing,
    Pin(IdentityPin),
    /// SPEC 15.8.1, 15.10.7 A5: a served key whose wrap does not open under the master key or whose
    /// `keys_sig` does not verify over the served encryption keys, a key other than the pinned one at
    /// its epoch, a key below the pinned epoch, or none once pinned.
    Fault,
}

/// The served identity key against `master` and this device's own pin.
pub fn own_verdict(account: &Account, master: &[u8; 32], pin: Option<&IdentityPin>) -> Own {
    let Some(stored) = &account.identity_key else {
        return if pin.is_some() { Own::Fault } else { Own::Nothing };
    };
    let below = pin.is_some_and(|p| account.amk_epoch < p.epoch);
    let (x25519, kem) = (account.public_key.as_deref().unwrap_or_default(), account.kem_public_key.as_deref().unwrap_or_default());
    let signed = shared::account_keys::keys_sig_verifies(account.id, x25519, kem, &stored.identity_public_key, &stored.keys_sig);
    if below || !signed || open_identity_wrap(master, account.id, &stored.identity_public_key, &stored.identity_wrap).is_err() {
        return Own::Fault;
    }
    let served = IdentityPin { epoch: account.amk_epoch, key: key_hash(&stored.identity_public_key) };
    match pin {
        Some(p) if p.epoch == served.epoch && p.key != served.key => Own::Fault,
        _ => Own::Pin(served),
    }
}

/// The verdict applied to `state`: the pin raised, `true` for the fault. Every caller has opened
/// the served epoch with `master`, so the epoch pin of 7.5 rises with it, in the same write (SPEC
/// 15.8.1, backlog 0.797).
pub fn note_own(state: &mut LocalStorageState, account: &Account, master: &[u8; 32]) -> bool {
    match own_verdict(account, master, state.identity_pins.get(&account.id)) {
        Own::Fault => true,
        Own::Pin(pin) => {
            let epoch_pin = state.amk_epoch_pins.entry(account.id).or_insert(pin.epoch);
            *epoch_pin = (*epoch_pin).max(pin.epoch);
            state.identity_pins.insert(account.id, pin);
            false
        }
        Own::Nothing => false,
    }
}

/// A device pins the F2a floor once the server reports it, and keeps it (SPEC 15.10 "Floors").
pub fn pin_floor(state: &mut LocalStorageState, account: &Account) {
    state.f2a_floor |= account.f2a_floor;
}

/// SPEC 15.8.1: the first identity key only while none is stored, from a device that holds no own
/// pin, for an account in no fault and not being secured.
pub fn may_mint(account: &Account, state: &LocalStorageState) -> bool {
    account.identity_key.is_none()
        && !state.identity_pins.contains_key(&account.id)
        && !state.account_faults.contains_key(&account.id)
        && !state.securing.contains(&account.id)
}

fn is(e: &ServerFnError, code: &str) -> bool {
    matches!(e, ServerFnError::ServerError { message, .. } if message == code)
}

/// The first write, once per sign-in or start and after `ensure_kem_key`, since `keys_sig` is
/// checked over the stored ML-KEM key. The key is pinned only as the server serves it back, a lost
/// race's (409 `IDENTITY_KEY_STORED`) included; any other answer writes nothing and leaves it to the
/// next sign-in or start, 403 `IDENTITY_KEY_NOT_YET` while the server's switch is off (backlog
/// 0.790). Then the own check, which here only adds the fault: `account_key::judge` lifts it.
pub async fn ensure_identity_key(account: Account, master: &[u8; 32]) -> Account {
    let state = read_from_ls();
    let minted = may_mint(&account, &state).then(|| mint(&account, master, state.raw_wraps_ok(account.id))).flatten();
    let account = match minted {
        Some(key) => first_write(account, key).await,
        None => account,
    };
    let now = shared::time::DateTime::now_utc().unix_secs();
    let (_, landed) = write_or_refuse(|state| {
        pin_floor(state, &account);
        if note_own(state, &account, master) {
            crate::server_fault::mark_account(state, account.id, true, now);
        }
    });
    if !landed {
        crate::common::local_storage::report_unsaved();
    }
    account
}

async fn first_write(account: Account, key: IdentityKey) -> Account {
    let sent = set_identity_key(Json(SetIdentityKey { key, amk_epoch: account.amk_epoch, amk_account: Some(account.id) })).await;
    crate::auth::account_key::note(&sent);
    match &sent {
        Ok(()) => {}
        Err(e) if is(e, errors::IDENTITY_KEY_STORED) => {}
        Err(e) => {
            if [errors::SIGNATURE_INVALID, errors::INVALID_PUBLIC_KEY, errors::INVALID_PAYLOAD].iter().any(|code| is(e, code)) {
                dioxus::logger::tracing::error!("counted: identity key refused: {e}");
            }
            return account;
        }
    }
    match me().await {
        Ok(Some(stored)) if stored.id == account.id && stored.amk_epoch == account.amk_epoch => stored,
        _ => account,
    }
}

#[cfg(test)]
#[path = "identity_key_tests.rs"]
mod tests;
