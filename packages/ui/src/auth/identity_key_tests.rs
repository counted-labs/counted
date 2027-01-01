use super::*;
use crate::auth::account_key::{judge, reconcile, usable, Reconciled};
use crate::crypto::{generate_key, wrap_amk, wrap_kem_seed, wrap_key};
use crate::hybrid::generate_kem_seed;

const ID: Uuid = Uuid::from_u128(7);

fn keyed(master: &[u8; 32]) -> Account {
    let (sk, seed) = (generate_key(), generate_kem_seed());
    Account {
        id: ID,
        public_key: Some(public_key_of(&sk)),
        private_key: wrap_key(master, WrapUse::PrivateKey, &sk),
        kem_public_key: Some(kem_public_key(&seed)),
        kem_private_key: wrap_kem_seed(master, &seed),
        ..Default::default()
    }
}

fn with_key(master: &[u8; 32]) -> Account {
    let mut account = keyed(master);
    account.identity_key = mint(&account, master, false);
    account
}

/// A stolen session's write (backlog 0.763): `keys_sig` valid over the account's real keys, the
/// wrap under a key that is not its master key.
fn planted(account: &Account) -> Account {
    let mut planted = account.clone();
    planted.identity_key = fresh(ID, &generate_key(), account.public_key.as_ref().unwrap(), account.kem_public_key.as_ref().unwrap());
    planted
}

fn pin_of(account: &Account) -> IdentityPin {
    IdentityPin { epoch: account.amk_epoch, key: key_hash(&account.identity_key.as_ref().unwrap().identity_public_key) }
}

/// SPEC 15.8.1, 9.2: the first write signs the served encryption keys only when both private keys
/// open under the master key to them, and its wrap opens to its key.
#[test]
fn the_first_key_signs_only_keys_the_device_holds() {
    let master = generate_key();
    let account = keyed(&master);
    let key = mint(&account, &master, false).expect("a key");
    assert!(shared::account_keys::keys_sig_verifies(ID, account.public_key.as_ref().unwrap(), account.kem_public_key.as_ref().unwrap(), &key.identity_public_key, &key.keys_sig));
    assert!(open_identity_wrap(&master, ID, &key.identity_public_key, &key.identity_wrap).is_ok());
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    let body = STANDARD.decode(key.identity_wrap.ct.strip_prefix(shared::V2_MARKER).unwrap()).unwrap();
    assert_eq!(body.len(), shared::account_keys::IDENTITY_WRAP_BODY_LENGTH, "the length the server stores");

    let mut swapped = account.clone();
    swapped.public_key = Some(public_key_of(&generate_key()));
    assert_eq!(mint(&swapped, &master, false), None, "a served X25519 key the device does not hold");
    let mut swapped_kem = account.clone();
    swapped_kem.kem_public_key = Some(kem_public_key(&generate_kem_seed()));
    assert_eq!(mint(&swapped_kem, &master, false), None, "a served ML-KEM key the device does not hold");
    assert_eq!(mint(&account, &generate_key(), false), None, "another master key");
    let mut before_kem = account.clone();
    before_kem.kem_public_key = None;
    before_kem.kem_private_key = None;
    assert_eq!(mint(&before_kem, &master, false), None, "no ML-KEM key yet");
}

/// SPEC 15.8.1 "The account's own pin": no key at first sight and no pin; the key the wrap gives,
/// at a higher epoch a new one; a fault for a wrap that does not open, another key at the pinned
/// epoch, a key below the pinned epoch, and no key once pinned.
#[test]
fn the_own_check_pins_the_key_the_wrap_gives_and_faults_the_rest() {
    let master = generate_key();
    let account = with_key(&master);
    assert_eq!(own_verdict(&keyed(&master), &master, None), Own::Nothing);
    assert_eq!(own_verdict(&account, &master, None), Own::Pin(pin_of(&account)));
    assert_eq!(own_verdict(&account, &master, Some(&pin_of(&account))), Own::Pin(pin_of(&account)));

    assert_eq!(own_verdict(&planted(&account), &master, None), Own::Fault, "a planted key, no pin yet");
    let mut other = account.clone();
    other.identity_key = mint(&account, &master, false);
    assert_eq!(own_verdict(&other, &master, None), Own::Pin(pin_of(&other)));
    assert_eq!(own_verdict(&other, &master, Some(&pin_of(&account))), Own::Fault, "another key at the pinned epoch");
    let mut unsigned = account.clone();
    unsigned.identity_key.as_mut().unwrap().keys_sig[0] ^= 1;
    assert_eq!(own_verdict(&unsigned, &master, None), Own::Fault, "a keys_sig that does not verify over the served keys");
    let mut swapped = account.clone();
    swapped.kem_public_key = Some(kem_public_key(&generate_kem_seed()));
    assert_eq!(own_verdict(&swapped, &master, Some(&pin_of(&account))), Own::Fault, "keys_sig over keys other than the served ones");

    let mut moved = with_key(&master);
    moved.amk_epoch = 1;
    assert_eq!(own_verdict(&moved, &master, Some(&pin_of(&account))), Own::Pin(pin_of(&moved)), "a new key at a higher epoch");
    assert_eq!(own_verdict(&account, &master, Some(&pin_of(&moved))), Own::Fault, "below the pinned epoch");
    assert_eq!(own_verdict(&keyed(&master), &master, Some(&pin_of(&account))), Own::Fault, "absent once pinned");
}

/// SPEC 15.8.1: a device holding an own pin never makes the first key, nor one for an account in
/// fault or being secured, nor a second one.
#[test]
fn the_first_key_is_made_only_with_no_key_no_pin_and_no_fault() {
    let master = generate_key();
    let fresh_account = keyed(&master);
    let state = LocalStorageState::default();
    assert!(may_mint(&fresh_account, &state));
    assert!(!may_mint(&with_key(&master), &state), "one is stored");
    assert!(!may_mint(&fresh_account, &LocalStorageState { identity_pins: [(ID, pin_of(&with_key(&master)))].into(), ..Default::default() }), "pinned");
    assert!(!may_mint(&fresh_account, &LocalStorageState { account_faults: [(ID, 1)].into(), ..Default::default() }), "in fault");
    assert!(!may_mint(&fresh_account, &LocalStorageState { securing: vec![ID], ..Default::default() }), "being secured");
    assert!(may_mint(&fresh_account, &LocalStorageState { identity_pins: [(Uuid::from_u128(8), pin_of(&with_key(&master)))].into(), ..Default::default() }), "another account's pin");
}

/// SPEC 15.8.1: a move off epoch 0 carries the stored key and `keys_sig` with the wrap resealed
/// under the new master key; none for an account without one; refused for a wrap, a private key or
/// a `keys_sig` that would not be taken.
#[test]
fn a_reseal_carries_the_stored_key_under_the_new_master_key() {
    let (old, new) = (generate_key(), generate_key());
    let account = with_key(&old);
    let stored = account.identity_key.clone().unwrap();
    let carried = reseal(&account, &old, &new, false).unwrap().whole().unwrap().unwrap();
    assert_eq!((&carried.identity_public_key, &carried.keys_sig), (&stored.identity_public_key, &stored.keys_sig));
    assert!(open_identity_wrap(&new, ID, &carried.identity_public_key, &carried.identity_wrap).is_ok());
    assert!(open_identity_wrap(&old, ID, &carried.identity_public_key, &carried.identity_wrap).is_err());

    assert_eq!(reseal(&keyed(&old), &old, &new, false), Some(IdentityKeyFields::default()));
    assert_eq!(reseal(&planted(&account), &old, &new, false), None, "a planted key");
    let mut cut = account.clone();
    cut.identity_key.as_mut().unwrap().keys_sig[0] ^= 1;
    assert_eq!(reseal(&cut, &old, &new, false), None, "a keys_sig that does not verify");
    let mut broken = account.clone();
    broken.kem_private_key = wrap_kem_seed(&generate_key(), &generate_kem_seed());
    assert_eq!(reseal(&broken, &old, &new, false), None, "an ML-KEM key that does not open (0.771)");
}

/// Backlog 0.763 (c), owner 2026-12-23: a planted key is the account fault, its 24 hours kept, and
/// never the keypair fault: the master key stays usable and the held key kept.
#[test]
fn a_planted_key_is_the_account_fault_and_keeps_the_held_key() {
    let (pw, amk) = (generate_key(), generate_key());
    let mut account = with_key(&amk);
    account.amk_epoch = 1;
    account.amk_wrap = wrap_amk(&pw, ID, 1, &amk);
    let planted = planted(&account);
    assert!(usable(&planted, &amk));
    assert_eq!(reconcile(&planted, &amk, 1), Reconciled::Unchanged);
    assert_eq!(crate::auth::credentials::sign_in_key(&planted, &pw, Some(1), &[]).ok(), Some(amk));

    let mut state = LocalStorageState::default();
    judge(&mut state, &planted, &Reconciled::Unchanged, &amk, 100);
    assert_eq!(state.account_faults.get(&ID), Some(&100));
    assert!(state.identity_pins.is_empty(), "nothing pinned");
    judge(&mut state, &planted, &Reconciled::Unchanged, &amk, 200);
    assert_eq!(state.account_faults.get(&ID), Some(&100), "the wait counts from the first sight");
    let at = |since| crate::server_fault::account_banner(since, false, 100 + crate::server_fault::ASK_AFTER_SECS);
    assert_eq!(at(100), crate::server_fault::Banner::ReplaceKeys);

    let mut replaced = with_key(&amk);
    replaced.amk_epoch = 2;
    judge(&mut state, &replaced, &Reconciled::Unchanged, &amk, 300);
    assert_eq!(state.account_faults.get(&ID), None, "a new key from the compromise rotation ends it");
    assert_eq!(state.identity_pins.get(&ID), Some(&pin_of(&replaced)));
}

/// SPEC 15.10.7 "When a pin is written": the pin is raised in the write that judges the account,
/// under the key caught up to, and a rewound account pins nothing.
#[test]
fn the_pin_is_written_with_the_judgement() {
    let (pw, amk) = (generate_key(), generate_key());
    let mut account = with_key(&amk);
    account.amk_epoch = 1;
    account.amk_wrap = wrap_amk(&pw, ID, 1, &amk);
    let mut state = LocalStorageState::default();
    judge(&mut state, &account, &Reconciled::CaughtUp(amk), &pw, 10);
    assert_eq!(state.identity_pins.get(&ID), Some(&pin_of(&account)));
    assert!(state.account_faults.is_empty());

    let mut rewound = LocalStorageState::default();
    judge(&mut rewound, &account, &Reconciled::Rewound, &amk, 10);
    assert!(rewound.identity_pins.is_empty());
    assert_eq!(rewound.account_faults.get(&ID), Some(&10));
}

/// Backlog 0.797, SPEC 15.8.1: the own identity pin rises in the same local write as the epoch pin
/// of 7.5, whichever write raises it: the judgement caught up at app start, over a pin at the
/// epoch before, and the first write's at sign-in, before the key is remembered.
#[test]
fn the_identity_pin_never_rises_above_the_epoch_pin() {
    let (pw, amk) = (generate_key(), generate_key());
    let above = |state: &LocalStorageState| state.identity_pins.get(&ID).is_some_and(|p| state.amk_epoch_pins.get(&ID).is_none_or(|e| p.epoch > *e));
    let before = with_key(&pw);
    let mut state = LocalStorageState::default();
    state.remember_account_key(ID, 0, crate::crypto::key_to_fragment(&pw));
    judge(&mut state, &before, &Reconciled::Unchanged, &pw, 10);
    assert_eq!(state.identity_pins.get(&ID), Some(&pin_of(&before)));

    let mut account = with_key(&amk);
    (account.amk_epoch, account.amk_wrap) = (1, wrap_amk(&pw, ID, 1, &amk));
    judge(&mut state, &account, &Reconciled::CaughtUp(amk), &pw, 20);
    assert!(!above(&state), "the judging write alone");
    assert_eq!((state.amk_epoch_pins.get(&ID), state.identity_pins.get(&ID)), (Some(&1), Some(&pin_of(&account))));
    assert!(state.account_faults.is_empty(), "a new key at a higher epoch is no fault");

    let mut signed_in = LocalStorageState::default();
    assert!(!note_own(&mut signed_in, &account, &amk));
    assert!(!above(&signed_in), "the first write's alone");
    assert_eq!(signed_in.amk_epoch_pins.get(&ID), Some(&1));

    let mut planted_state = LocalStorageState::default();
    assert!(note_own(&mut planted_state, &planted(&account), &amk));
    assert!(planted_state.amk_epoch_pins.is_empty() && planted_state.identity_pins.is_empty(), "a fault pins nothing");
}
