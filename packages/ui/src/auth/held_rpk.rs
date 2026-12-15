//! The recovery signing key's public half `rpk_0` (SPEC 15.8.4, backlog 0.37), computed whenever a
//! recovery key is saved, or typed and opens the account's recovery wrap (0.70), and kept on this device sealed under the master key. The
//! account's synced copy waits for its slot (SPEC 15.2, backlog 0.29). Nothing here is sent, and no
//! revocation is ever checked against it (`shared::recovery_sign`).

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use hkdf::Hkdf;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use shared::{errors, Account, EncryptedPair};
use uuid::Uuid;

use crate::auth::recovery_key;
use crate::common::{read_from_ls, write_to_ls, LocalStorageState};
use crate::crypto::{decrypt_json, encrypt_json, key_from_fragment, open_recovery};

const SEAL_LABEL: &[u8] = b"counted-held-rpk-v1";
const USE: &str = "rpk";
const GENERATION: u32 = 0;

#[derive(Serialize, Deserialize)]
struct Sealed {
    #[serde(rename = "use")]
    use_: String,
    account: Uuid,
    generation: u32,
    rpk: String,
    checked: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Held {
    pub rpk: Vec<u8>,
    pub checked: bool,
}

fn seal_key(master: &[u8; 32], account: Uuid) -> [u8; 32] {
    let mut key = [0u8; 32];
    Hkdf::<Sha256>::new(Some(account.as_bytes()), master).expand(SEAL_LABEL, &mut key).expect("32 bytes is a valid HKDF-SHA256 length");
    key
}

pub fn seal(master: &[u8; 32], account: Uuid, rpk: &[u8], checked: bool) -> Option<EncryptedPair> {
    let sealed = Sealed { use_: USE.into(), account, generation: GENERATION, rpk: URL_SAFE_NO_PAD.encode(rpk), checked };
    encrypt_json(&seal_key(master, account), &sealed).ok()
}

pub fn open(master: &[u8; 32], account: Uuid, sealed: &EncryptedPair) -> Option<Held> {
    let opened: Sealed = decrypt_json(&seal_key(master, account), sealed).ok()?;
    if opened.use_ != USE || opened.account != account || opened.generation != GENERATION {
        return None;
    }
    let rpk = URL_SAFE_NO_PAD.decode(&opened.rpk).ok().filter(|k| k.len() == shared::composite_sig::PUBLIC_KEY_LENGTH)?;
    Some(Held { rpk, checked: opened.checked })
}

/// The `rpk` this device holds, checked only: one sealed unchecked before backlog 0.70 counts for nothing.
pub fn held(state: &LocalStorageState, account: Uuid, master: &[u8; 32]) -> Option<Held> {
    open(master, account, state.held_rpk.get(&account)?).filter(|h| h.checked)
}

/// The key the server holds is the one in effect: none waits to replace it.
pub fn in_effect(account: &Account) -> bool {
    account.has_recovery_key && account.recovery_pending_at.is_none()
}

/// `checked`: the key made the account's recovery wrap or opened it; nothing writes false since backlog 0.70.
pub fn keep_if_in_effect(state: &mut LocalStorageState, account: &Account, master: &[u8; 32], key: &[u8; 32], checked: bool) {
    if !in_effect(account) {
        return;
    }
    let rpk = shared::recovery_sign::rpk(key, account.id, GENERATION);
    if let Some(sealed) = seal(master, account.id, &rpk, checked) {
        state.held_rpk.insert(account.id, sealed);
    }
}

/// The same, straight into the device store: the caller's `remember` or refresh reads it back.
pub fn store(account: &Account, master: &[u8; 32], key: &[u8; 32], checked: bool) {
    let mut state = read_from_ls();
    keep_if_in_effect(&mut state, account, master, key, checked);
    write_to_ls(&state);
}

/// The master key this device holds for `account`.
pub fn held_master(state: &LocalStorageState, account: Uuid) -> Option<[u8; 32]> {
    (state.account_key_owner == Some(account)).then(|| key_from_fragment(state.account_key.as_deref()?).ok()).flatten()
}

/// The "To check" row (SPEC 15.8.4, backlog 0.99 (a)): a typed key counts only once it opens the
/// account's recovery wrap to the master key this device holds. A wrap that opens to another one
/// means this device's key is stale, not that the typed one is wrong.
pub fn check_typed(state: &mut LocalStorageState, account: &Account, key: &[u8; 32]) -> Result<(), &'static str> {
    let master = held_master(state, account.id).ok_or(errors::ACCOUNT_KEY_CHANGED)?;
    let rk_key = recovery_key::derive(key, account.id).rk_key;
    let opened = account.recovery_wrap.as_ref().and_then(|wrap| open_recovery(&rk_key, account.id, wrap)).ok_or(errors::RECOVERY_KEY_INVALID)?;
    if opened != master {
        return Err(errors::ACCOUNT_KEY_CHANGED);
    }
    keep_if_in_effect(state, account, &master, key, true);
    Ok(())
}

pub fn needs_check(account: &Account, state: &LocalStorageState, master: Option<&[u8; 32]>) -> bool {
    in_effect(account) && master.is_some_and(|m| held(state, account.id, m).is_none())
}

/// The key typed or pasted alone, or the whole text of the file it was saved to.
pub fn key_in(text: &str) -> Option<[u8; 32]> {
    recovery_key::parse(text).or_else(|| text.lines().rev().find_map(recovery_key::parse))
}

/// The saved file's key alone, as the field shows a typed one: the address in the file stays out.
pub fn key_text_in_file(bytes: &[u8]) -> Option<String> {
    key_in(&String::from_utf8_lossy(bytes)).map(|key| recovery_key::encode(&key))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::recovery_key;
    use crate::crypto::{encrypt_json, generate_key};
    use shared::recovery_sign::rpk;
    use shared::time::DateTime;

    const ACCOUNT: Uuid = Uuid::from_u128(0xc);

    fn account(has_recovery_key: bool) -> Account {
        Account { id: ACCOUNT, has_recovery_key, ..Default::default() }
    }

    fn pending(mut account: Account) -> Account {
        account.recovery_pending_at = Some(DateTime::default());
        account
    }

    #[test]
    fn a_sealed_rpk_opens_only_under_its_master_key_and_account() {
        let (master, key) = (generate_key(), [0x1a; 32]);
        let rpk_0 = rpk(&key, ACCOUNT, 0);
        let sealed = seal(&master, ACCOUNT, &rpk_0, true).unwrap();
        assert_eq!(open(&master, ACCOUNT, &sealed), Some(Held { rpk: rpk_0.clone(), checked: true }));
        assert_eq!(open(&generate_key(), ACCOUNT, &sealed), None, "another master key");
        assert_eq!(open(&master, Uuid::from_u128(0xd), &sealed), None, "another account");
        assert_eq!(open(&master, ACCOUNT, &encrypt_json(&master, &"rpk").unwrap()), None, "not a sealed rpk");
        let unchecked = seal(&master, ACCOUNT, &rpk_0, false).unwrap();
        assert_eq!(open(&master, ACCOUNT, &unchecked).map(|h| h.checked), Some(false));
    }

    #[test]
    fn a_key_in_effect_is_kept_as_its_rpk_of_generation_zero() {
        let (master, key) = (generate_key(), [0x1a; 32]);
        let mut state = LocalStorageState::default();
        keep_if_in_effect(&mut state, &account(true), &master, &key, true);
        assert_eq!(held(&state, ACCOUNT, &master), Some(Held { rpk: rpk(&key, ACCOUNT, 0), checked: true }));
    }

    #[test]
    fn a_key_waiting_to_replace_another_is_not_kept() {
        let (master, old, new) = (generate_key(), [0x1a; 32], [0x1b; 32]);
        let mut state = LocalStorageState::default();
        keep_if_in_effect(&mut state, &account(true), &master, &old, true);
        keep_if_in_effect(&mut state, &pending(account(true)), &master, &new, true);
        assert_eq!(held(&state, ACCOUNT, &master).map(|h| h.rpk), Some(rpk(&old, ACCOUNT, 0)));
    }

    #[test]
    fn to_check_shows_for_a_key_in_effect_with_no_rpk_under_the_current_master_key() {
        let (master, key) = (generate_key(), [0x1a; 32]);
        let mut state = LocalStorageState::default();
        assert!(needs_check(&account(true), &state, Some(&master)), "a key saved before rpk existed");
        keep_if_in_effect(&mut state, &account(true), &master, &key, true);
        assert!(!needs_check(&account(true), &state, Some(&master)));
        assert!(needs_check(&account(true), &state, Some(&generate_key())), "sealed under a master key a rotation replaced");
        assert!(!needs_check(&pending(account(true)), &LocalStorageState::default(), Some(&master)), "a replacement waiting");
        assert!(!needs_check(&account(true), &LocalStorageState::default(), None), "no master key held");
    }

    /// Review F2 (backlog 0.89): an `rpk` sealed unchecked, as a typed key was before backlog 0.70,
    /// keeps "To check" showing and is never handed out until a checked one replaces it.
    #[test]
    fn a_typed_key_keeps_to_check_and_is_held_only_once_checked() {
        let (master, key) = (generate_key(), [0x1a; 32]);
        let mut state = LocalStorageState::default();
        keep_if_in_effect(&mut state, &account(true), &master, &key, false);
        assert!(needs_check(&account(true), &state, Some(&master)));
        assert_eq!(held(&state, ACCOUNT, &master), None);
        keep_if_in_effect(&mut state, &account(true), &master, &key, true);
        assert!(!needs_check(&account(true), &state, Some(&master)));
        assert_eq!(held(&state, ACCOUNT, &master), Some(Held { rpk: rpk(&key, ACCOUNT, 0), checked: true }));
    }

    fn signed_in(master: &[u8; 32]) -> LocalStorageState {
        LocalStorageState { account_key: Some(crate::crypto::key_to_fragment(master)), account_key_owner: Some(ACCOUNT), ..Default::default() }
    }

    fn wrapped_by(key: &[u8; 32], master: &[u8; 32]) -> Account {
        let rk_key = recovery_key::derive(key, ACCOUNT).rk_key;
        Account { recovery_wrap: crate::crypto::wrap_recovery(&rk_key, ACCOUNT, master), ..account(true) }
    }

    /// Backlog 0.70, 0.99 (a): a typed key counts only once it opens the recovery wrap the account
    /// serves to the master key this device holds; one that does not is never written.
    #[test]
    fn a_typed_key_is_checked_against_the_accounts_recovery_wrap() {
        let (master, key, typo) = (generate_key(), [0x1a; 32], [0x1b; 32]);
        let served = wrapped_by(&key, &master);

        let mut state = signed_in(&master);
        assert_eq!(check_typed(&mut state, &served, &typo), Err(shared::errors::RECOVERY_KEY_INVALID));
        assert!(state.held_rpk.is_empty(), "a typo is never written");
        assert!(needs_check(&served, &state, Some(&master)));

        let mut stale = signed_in(&generate_key());
        assert_eq!(check_typed(&mut stale, &served, &key), Err(shared::errors::ACCOUNT_KEY_CHANGED), "opens to another master key");
        assert!(stale.held_rpk.is_empty());

        let mut unserved = signed_in(&master);
        assert_eq!(check_typed(&mut unserved, &account(true), &key), Err(shared::errors::RECOVERY_KEY_INVALID), "no wrap served");
        assert!(unserved.held_rpk.is_empty());

        assert_eq!(check_typed(&mut LocalStorageState::default(), &served, &key), Err(shared::errors::ACCOUNT_KEY_CHANGED), "no master key held");

        assert_eq!(check_typed(&mut state, &served, &key), Ok(()));
        assert_eq!(held(&state, ACCOUNT, &master), Some(Held { rpk: rpk(&key, ACCOUNT, 0), checked: true }));
        assert!(!needs_check(&served, &state, Some(&master)));
    }

    #[test]
    fn nothing_changes_without_a_recovery_key() {
        let master = generate_key();
        let mut state = LocalStorageState::default();
        assert!(!in_effect(&account(false)));
        assert!(!needs_check(&account(false), &state, Some(&master)));
        assert!(!needs_check(&pending(account(false)), &state, Some(&master)));
        keep_if_in_effect(&mut state, &account(false), &master, &[0x1a; 32], true);
        assert_eq!(state, LocalStorageState::default());
    }

    #[test]
    fn the_key_is_read_typed_alone_or_from_its_saved_file() {
        let key = [0x1a; 32];
        let text = recovery_key::encode(&key);
        assert_eq!(key_in(&text), Some(key));
        assert_eq!(key_in(&text.to_lowercase().replace(' ', "-")), Some(key));
        let file = format!("Counted recovery key\nme@example.com\n\n{text}\n");
        assert_eq!(key_in(&file), Some(key));
        assert_eq!(key_in("me@example.com"), None);
        assert_eq!(key_in(""), None);
    }

    #[test]
    fn an_opened_file_fills_the_field_with_its_key_alone() {
        let key = [0x1a; 32];
        let text = recovery_key::encode(&key);
        let file = format!("\u{feff}Counted recovery key\r\nme@example.com\r\n\r\n{text}\r\n");
        assert_eq!(key_text_in_file(file.as_bytes()), Some(text.clone()));
        let mut odd = vec![0xff, 0xfe];
        odd.extend_from_slice(format!("\n{text}\n").as_bytes());
        assert_eq!(key_text_in_file(&odd), Some(text));
        assert_eq!(key_text_in_file(b"me@example.com\n"), None);
        assert_eq!(key_text_in_file(&[]), None);
    }
}
