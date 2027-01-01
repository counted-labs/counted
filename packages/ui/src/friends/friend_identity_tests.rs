use super::*;
use crate::crypto::{generate_key, generate_keypair};

fn encryption_keys() -> (Vec<u8>, Vec<u8>) {
    (generate_keypair().0, crate::hybrid::kem_public_key(&crate::hybrid::generate_kem_seed()))
}

/// A friend served as an F2a build writes it: both encryption keys under `keys_sig` by a fresh
/// identity key.
fn signed(account_id: Uuid, x25519: &[u8], kem: &[u8]) -> Friend {
    let key = crate::auth::identity_key::fresh(account_id, &generate_key(), x25519, kem).unwrap();
    Friend {
        id: Uuid::new_v4(),
        account_id,
        email: "alice@x.io".into(),
        public_key: Some(x25519.to_vec()),
        kem_public_key: Some(kem.to_vec()),
        identity_public_key: Some(key.identity_public_key),
        keys_sig: Some(key.keys_sig),
        ..Default::default()
    }
}

fn alice() -> Friend {
    let (x25519, kem) = encryption_keys();
    signed(Uuid::new_v4(), &x25519, &kem)
}

fn served(state: &mut LocalStorageState, friend: &Friend) -> (Vec<Uuid>, Friend) {
    let mut friends = [friend.clone()];
    let changed = pin_keys(state, None, &mut friends);
    (changed, friends[0].clone())
}

fn identity_hash(friend: &Friend) -> String {
    friend_pins::key_hash(friend.identity_public_key.as_ref().unwrap())
}

#[test]
fn an_identity_key_is_pinned_on_first_sight_with_the_keys_it_signs() {
    let alice = alice();
    let mut state = LocalStorageState::default();
    let (changed, kept) = served(&mut state, &alice);
    assert!(changed.is_empty());
    assert_eq!(kept, alice, "both encryption keys taken");
    assert_eq!(state.friend_identity_keys.get(&alice.account_id), Some(&identity_hash(&alice)));
    assert!(served(&mut state, &alice).0.is_empty(), "and kept");
}

/// SPEC 9.2: a device takes the encryption keys only if `keys_sig` verifies under the identity key.
#[test]
fn keys_the_identity_key_did_not_sign_are_withheld() {
    let alice = alice();
    let (other_x, other_kem) = encryption_keys();
    for unsigned in [
        Friend { public_key: Some(other_x.clone()), ..alice.clone() },
        Friend { kem_public_key: Some(other_kem.clone()), ..alice.clone() },
        Friend { keys_sig: None, ..alice.clone() },
        Friend { keys_sig: Some(vec![0; 10]), ..alice.clone() },
        Friend { identity_public_key: signed(alice.account_id, &other_x, &other_kem).identity_public_key, ..alice.clone() },
        Friend { account_id: Uuid::new_v4(), ..alice.clone() },
    ] {
        let mut state = LocalStorageState::default();
        let (changed, kept) = served(&mut state, &unsigned);
        assert_eq!(changed, vec![unsigned.account_id]);
        assert_eq!((kept.public_key, kept.kem_public_key), (None, None), "nothing is boxed to them");
        assert!(state.friend_identity_keys.is_empty() && state.friend_keys.is_empty() && state.friend_kem_keys.is_empty(), "nor pinned");
        assert_eq!(keys_signed(&unsigned), Some(false));
    }
    assert_eq!(keys_signed(&alice), Some(true));
    assert_eq!(keys_signed(&Friend { identity_public_key: None, keys_sig: None, ..alice }), None);
}

/// SPEC 9.2: a new identity key, which only a compromise rotation or a reset makes, is taken off the
/// friend until "The code matches".
#[test]
fn a_new_identity_key_is_held_until_the_code_matches() {
    let alice = alice();
    let mut state = LocalStorageState::default();
    served(&mut state, &alice);

    let (x25519, kem) = encryption_keys();
    let rotated = signed(alice.account_id, &x25519, &kem);
    let (changed, kept) = served(&mut state, &rotated);
    assert_eq!(changed, vec![alice.account_id]);
    assert_eq!((kept.public_key, kept.kem_public_key), (None, None));
    assert_eq!(state.friend_identity_keys[&alice.account_id], identity_hash(&alice), "the pin stays");

    let same_keys = Friend { identity_public_key: rotated.identity_public_key.clone(), keys_sig: signed(alice.account_id, alice.public_key.as_ref().unwrap(), alice.kem_public_key.as_ref().unwrap()).keys_sig, ..alice.clone() };
    assert_eq!(served(&mut state, &same_keys).0.len(), 1, "a new identity key over the same encryption keys is held too");

    trust_key(&mut state, alice.account_id, &x25519, Some(&kem), rotated.identity_public_key.as_deref());
    let (changed, kept) = served(&mut state, &rotated);
    assert!(changed.is_empty());
    assert_eq!(kept, rotated);
    assert_eq!(state.friend_identity_keys[&alice.account_id], identity_hash(&rotated));
}

/// An identity key pinned and then served no more is a server's downgrade (review of
/// build.friendcode38, 1): held, and no comparison is offered, since the 80-bit code shown is the
/// one already compared; only removing the friend takes the pin off.
#[test]
fn an_identity_key_served_no_more_is_held_with_removal_only() {
    let alice = alice();
    let mut state = LocalStorageState::default();
    served(&mut state, &alice);
    let bare = Friend { identity_public_key: None, keys_sig: None, ..alice.clone() };
    let (changed, kept) = served(&mut state, &bare);
    assert_eq!(changed, vec![alice.account_id]);
    assert_eq!((kept.public_key.clone(), kept.kem_public_key.clone()), (None, None));

    let mut row = friend_row(&kept, &changed);
    held_row(&mut row, &bare, &state);
    assert!(row.unsigned && row.new_key.is_none(), "removal only");

    trust_key(&mut state, alice.account_id, alice.public_key.as_ref().unwrap(), alice.kem_public_key.as_deref(), None);
    assert_eq!(state.friend_identity_keys.get(&alice.account_id), Some(&identity_hash(&alice)), "nor does a trust without a key take the pin off");
    forget_pins(&mut state, alice.account_id);
    assert!(state.friend_identity_keys.is_empty() && state.friend_keys.is_empty() && state.friend_kem_keys.is_empty());
    assert!(served(&mut state, &bare).0.is_empty(), "removed and added again, pinned afresh");
}

/// Review of build.friendcode38, 2: a new identity key over the pinned X25519 key cannot be told
/// by the 80-bit code, so before the floor it offers removal only; from the floor the code shown
/// is the new identity key's, which a comparison can refute.
#[test]
fn a_new_identity_key_over_the_pinned_x25519_key_is_compared_only_by_the_128_bit_code() {
    let alice = alice();
    let planted = signed(alice.account_id, alice.public_key.as_ref().unwrap(), alice.kem_public_key.as_ref().unwrap());
    for floor in [false, true] {
        let mut state = LocalStorageState { f2a_floor: floor, ..Default::default() };
        served(&mut state, &alice);
        let (changed, _) = served(&mut state, &planted);
        let mut row = friend_row(&planted, &changed);
        held_row(&mut row, &planted, &state);
        assert_eq!(row.unsigned, !floor, "floor {floor}");
        assert_eq!(row.new_identity_key.is_some(), floor);
    }
}

/// Review of build.friendcode38, 3: the Verified mark holds whether or not the served record opens.
#[test]
fn a_verified_friend_is_compared_again_when_the_record_does_not_open() {
    let (account, master) = (Uuid::new_v4(), generate_key());
    let alice = alice();
    let (x25519, kem) = encryption_keys();
    let seed = [6u8; 32];
    let signer = shared::composite_sig::SigningKey::from_seed(&seed);
    let sign = |x: &[u8], k: &[u8]| {
        let stmt = crate::v2_identity::keys_stmt(alice.account_id, x, k, &[]).unwrap();
        Friend { public_key: Some(x.to_vec()), kem_public_key: Some(k.to_vec()), identity_public_key: Some(signer.verifying_key().to_bytes()), keys_sig: Some(signer.sign(crate::v2_identity::ACCOUNT_KEYS_CONTEXT, &stmt).unwrap().to_bytes()), ..alice.clone() }
    };
    let mut fresh = LocalStorageState { f2a_floor: true, ..holding(account, &master) };
    let first = sign(alice.public_key.as_ref().unwrap(), alice.kem_public_key.as_ref().unwrap());
    let shown = friend_pins::Compared::Identity(identity_hash(&first));
    check_served(&mut fresh, Some((account, master)), &mut FriendsView { friends: vec![first], ..Default::default() });
    assert!(friend_pins::mark_verified(&mut fresh, account, alice.account_id, true, Some(&shown)));
    let foreign = friend_pins::seal(&generate_key(), account, &friend_pins::FriendPins::default()).unwrap();
    let mut view = FriendsView { friends: vec![sign(&x25519, &kem)], pins: Some(foreign), ..Default::default() };
    assert_eq!(check_served(&mut fresh, Some((account, master)), &mut view), vec![alice.account_id]);
    assert_eq!(view.friends[0].public_key, None);
}

/// SPEC 9.2 "A formula change is not a key change": a friend pinned before the F2a build whose
/// identity key appears over the same encryption keys is flagged nowhere, and the key is pinned.
#[test]
fn a_formula_change_flags_nobody_and_keeps_the_pins() {
    let alice = alice();
    let before = Friend { identity_public_key: None, keys_sig: None, ..alice.clone() };
    let mut state = LocalStorageState::default();
    served(&mut state, &before);
    let pinned = (state.friend_keys.clone(), state.friend_kem_keys.clone());

    let (changed, kept) = served(&mut state, &alice);
    assert!(changed.is_empty());
    assert_eq!(kept, alice);
    assert_eq!((state.friend_keys.clone(), state.friend_kem_keys.clone()), pinned, "no pin moved");
    assert_eq!(state.friend_identity_keys[&alice.account_id], identity_hash(&alice));
}

/// The keys pinned before stay pinned: an identity key first seen over other encryption keys is
/// the server's substitution until the code matches, and is not pinned.
#[test]
fn an_identity_key_first_seen_over_other_keys_is_held_and_not_pinned() {
    let alice = alice();
    let (old_x, old_kem) = encryption_keys();
    let mut state = LocalStorageState::default();
    served(&mut state, &Friend { public_key: Some(old_x), kem_public_key: Some(old_kem), identity_public_key: None, keys_sig: None, ..alice.clone() });

    let (changed, kept) = served(&mut state, &alice);
    assert_eq!(changed, vec![alice.account_id]);
    assert_eq!((kept.public_key, kept.kem_public_key), (None, None));
    assert!(state.friend_identity_keys.is_empty());
}

/// Before the F2a floor the code shown covers the X25519 key alone, so new encryption keys under the
/// pinned identity key keep today's hold; from the floor the code covers the identity key, and they
/// are taken with no prompt, but for a friend marked Verified (SPEC 9.2).
#[test]
fn new_keys_under_the_pinned_identity_key_are_taken_from_the_floor_but_for_a_verified_friend() {
    let (account, master) = (Uuid::new_v4(), generate_key());
    let alice = alice();
    let signing_seed = [5u8; 32];
    let identity = shared::composite_sig::SigningKey::from_seed(&signing_seed);
    let sign = |x: &[u8], kem: &[u8]| {
        let stmt = crate::v2_identity::keys_stmt(alice.account_id, x, kem, &[]).unwrap();
        Friend {
            public_key: Some(x.to_vec()),
            kem_public_key: Some(kem.to_vec()),
            identity_public_key: Some(identity.verifying_key().to_bytes()),
            keys_sig: Some(identity.sign(crate::v2_identity::ACCOUNT_KEYS_CONTEXT, &stmt).unwrap().to_bytes()),
            ..alice.clone()
        }
    };
    let first = sign(alice.public_key.as_ref().unwrap(), alice.kem_public_key.as_ref().unwrap());
    let (x25519, kem) = encryption_keys();
    let moved = sign(&x25519, &kem);
    let load = |state: &mut LocalStorageState, friend: &Friend| {
        let mut view = FriendsView { friends: vec![friend.clone()], ..Default::default() };
        (check_served(state, Some((account, master)), &mut view), view.friends[0].clone())
    };

    let mut before_floor = holding(account, &master);
    load(&mut before_floor, &first);
    assert_eq!(load(&mut before_floor, &moved).0, vec![alice.account_id], "held before the floor");

    let mut device = LocalStorageState { f2a_floor: true, ..holding(account, &master) };
    load(&mut device, &first);
    let (changed, kept) = load(&mut device, &moved);
    assert!(changed.is_empty());
    assert_eq!(kept, moved, "taken with no prompt");
    assert_eq!(device.friend_keys[&alice.account_id], URL_SAFE_NO_PAD.encode(&x25519));
    assert_eq!(friend_pins::synced_pin(&device, account, alice.account_id).and_then(|p| p.x25519.clone()), Some(friend_pins::key_hash(&x25519)), "and the record follows");

    let mut verified = LocalStorageState { f2a_floor: true, ..holding(account, &master) };
    load(&mut verified, &first);
    assert!(friend_pins::mark_verified(&mut verified, account, alice.account_id, true, Some(&friend_pins::Compared::Identity(identity_hash(&first)))));
    let (changed, kept) = load(&mut verified, &moved);
    assert_eq!(changed, vec![alice.account_id], "compare again");
    assert_eq!((kept.public_key, kept.kem_public_key), (None, None));
}

/// Backlog 0.1048: new keys under the pinned identity key, served with a record that does not open,
/// are taken on this device but queue nothing for the record, the list possibly another account's
/// (0.1047); the next list whose record opens queues them.
#[test]
fn new_keys_served_with_a_record_that_does_not_open_queue_nothing() {
    let (account, master) = (Uuid::new_v4(), generate_key());
    let alice = alice();
    let identity = shared::composite_sig::SigningKey::from_seed(&[7u8; 32]);
    let sign = |x: &[u8], kem: &[u8]| {
        let stmt = crate::v2_identity::keys_stmt(alice.account_id, x, kem, &[]).unwrap();
        Friend {
            public_key: Some(x.to_vec()),
            kem_public_key: Some(kem.to_vec()),
            identity_public_key: Some(identity.verifying_key().to_bytes()),
            keys_sig: Some(identity.sign(crate::v2_identity::ACCOUNT_KEYS_CONTEXT, &stmt).unwrap().to_bytes()),
            ..alice.clone()
        }
    };
    let (x25519, kem) = encryption_keys();
    let moved = sign(&x25519, &kem);
    let mut device = LocalStorageState { f2a_floor: true, ..holding(account, &master) };
    check_served(&mut device, Some((account, master)), &mut FriendsView { friends: vec![sign(alice.public_key.as_ref().unwrap(), alice.kem_public_key.as_ref().unwrap())], ..Default::default() });
    let queued = device.friend_pins.clone();

    let foreign = friend_pins::seal(&generate_key(), account, &friend_pins::FriendPins::default()).unwrap();
    let mut view = FriendsView { friends: vec![moved.clone()], pins: Some(foreign), ..Default::default() };
    assert!(check_served(&mut device, Some((account, master)), &mut view).is_empty());
    assert_eq!(device.friend_keys[&alice.account_id], URL_SAFE_NO_PAD.encode(&x25519), "taken on this device");
    assert_eq!(device.friend_pins, queued, "nothing queued for the record");

    check_served(&mut device, Some((account, master)), &mut FriendsView { friends: vec![moved], ..Default::default() });
    assert_eq!(friend_pins::synced_pin(&device, account, alice.account_id).and_then(|p| p.x25519.clone()), Some(friend_pins::key_hash(&x25519)), "queued once a record opens");
}

/// Backlog 37.32 with the identity key: the record carries it, so a new device refuses an identity
/// key of the server's own for a friend another device pinned, whatever it signs.
#[test]
fn an_identity_key_pinned_on_one_device_protects_a_new_device() {
    let (account, master) = (Uuid::new_v4(), generate_key());
    let held = Some((account, master));
    let alice = alice();
    let mut phone = holding(account, &master);
    check_served(&mut phone, held, &mut FriendsView { friends: vec![alice.clone()], ..Default::default() });
    let record = friend_pins::compose(&phone, account, &friend_pins::FriendPins::default());
    assert_eq!(record.friends[&alice.account_id].identity, Some(identity_hash(&alice)));
    let stored = Some(friend_pins::seal(&master, account, &record).unwrap());

    let planted = signed(alice.account_id, alice.public_key.as_ref().unwrap(), alice.kem_public_key.as_ref().unwrap());
    let mut laptop = holding(account, &master);
    let mut view = FriendsView { friends: vec![planted], pins: stored.clone(), ..Default::default() };
    assert_eq!(check_served(&mut laptop, held, &mut view), vec![alice.account_id]);
    assert_eq!(view.friends[0].public_key, None);
    assert!(laptop.friend_identity_keys.is_empty());

    let mut view = FriendsView { friends: vec![alice.clone()], pins: stored, ..Default::default() };
    assert!(check_served(&mut laptop, held, &mut view).is_empty());
    assert_eq!(laptop.friend_identity_keys[&alice.account_id], identity_hash(&alice));
}

/// A friend whose account has no identity key yet (the server's switch is off until every store
/// serves 3.9.0, backlog 0.791) keeps today's pins and code.
#[test]
fn a_friend_without_an_identity_key_keeps_the_80_bit_code() {
    let alice = Friend { identity_public_key: None, keys_sig: None, ..alice() };
    let mut state = LocalStorageState { f2a_floor: true, ..Default::default() };
    assert!(served(&mut state, &alice).0.is_empty());
    let view = FriendsView { friends: vec![alice.clone()], ..Default::default() };
    let row = &to_lists(&view, &[], None, None, true).friends[0];
    assert_eq!(row.fingerprint, Some(key_fingerprint(alice.public_key.as_ref().unwrap())));
}

fn holding(account: Uuid, master: &[u8; 32]) -> LocalStorageState {
    LocalStorageState {
        account_key_owner: Some(account),
        account_key: Some(crate::crypto::key_to_fragment(master)),
        ..Default::default()
    }
}

/// "The code matches" pins only what a comparison can vouch for: a held row carries the served
/// identity key when it signs the served keys, and nothing at all when it does not.
#[test]
fn a_held_row_offers_the_identity_key_only_over_the_keys_it_signs() {
    let alice = alice();
    let mut row = friend_row(&alice, &[alice.account_id]);
    held_row(&mut row, &alice, &LocalStorageState::default());
    assert_eq!((row.new_key.clone(), row.new_identity_key.clone(), row.unsigned), (alice.public_key.clone(), alice.identity_public_key.clone(), false));

    let unsigned = Friend { kem_public_key: Some(encryption_keys().1), ..alice.clone() };
    let mut row = friend_row(&unsigned, &[alice.account_id]);
    held_row(&mut row, &unsigned, &LocalStorageState::default());
    assert!(row.unsigned);
    assert_eq!((row.new_key, row.new_kem_key, row.new_identity_key), (None, None, None));

    let bare = Friend { identity_public_key: None, keys_sig: None, ..alice };
    let mut row = friend_row(&bare, &[bare.account_id]);
    held_row(&mut row, &bare, &LocalStorageState::default());
    assert_eq!((row.new_key, row.new_identity_key, row.unsigned), (bare.public_key, None, false));
}

fn lists_for(state: &mut LocalStorageState, friend: &Friend, account: &Account) -> FriendsLists {
    let mut view = FriendsView { friends: vec![friend.clone()], ..Default::default() };
    let changed = pin_keys(state, None, &mut view.friends);
    let mut lists = to_lists(&view, &changed, None, None, true);
    lists.my_fingerprint = Some("MZUH VLPY MK6X O3EP".into());
    for row in lists.friends.iter_mut().filter(|r| r.key_changed) {
        held_row(row, friend, state);
    }
    show_v2_codes(&mut lists, &[(friend.account_id, friend.clone())].into(), account, state);
    lists
}

fn own_account(state: &mut LocalStorageState) -> Account {
    let (x25519, kem) = encryption_keys();
    let id = Uuid::new_v4();
    let key = crate::auth::identity_key::fresh(id, &generate_key(), &x25519, &kem).unwrap();
    state.identity_pins.insert(id, crate::auth::identity_key::IdentityPin { epoch: 2, key: crate::auth::identity_key::key_hash(&key.identity_public_key) });
    Account { id, amk_epoch: 2, identity_key: Some(key), ..Default::default() }
}

/// SPEC 9.2 "When the shape changes": the 128-bit code, the account's own included, only once the
/// device has pinned the F2a floor, and for a friend only once it pinned that friend's identity key.
#[test]
fn the_128_bit_code_shows_once_the_floor_and_the_identity_key_are_pinned() {
    let alice = alice();
    let mut state = LocalStorageState::default();
    let account = own_account(&mut state);
    let lists = lists_for(&mut state, &alice, &account);
    assert_eq!(lists.friends[0].fingerprint, Some(key_fingerprint(alice.public_key.as_ref().unwrap())), "before the floor");
    assert_eq!(lists.my_fingerprint.as_deref(), Some("MZUH VLPY MK6X O3EP"));

    state.f2a_floor = true;
    let lists = lists_for(&mut state, &alice, &account);
    let code = crate::v2_identity::friend_code(alice.identity_public_key.as_ref().unwrap());
    assert_eq!(lists.friends[0].fingerprint.as_deref(), Some(code.as_str()));
    assert_eq!(code.len(), 30, "26 characters in groups of 5, 5, 5, 5 and 6");
    let own = account.identity_key.as_ref().unwrap();
    assert_eq!(lists.my_fingerprint, Some(crate::v2_identity::friend_code(&own.identity_public_key)));

    let bare = Friend { identity_public_key: None, keys_sig: None, account_id: Uuid::new_v4(), ..alice.clone() };
    let lists = lists_for(&mut state, &bare, &Account { identity_key: None, ..account.clone() });
    assert_eq!(lists.friends[0].fingerprint, Some(key_fingerprint(bare.public_key.as_ref().unwrap())), "a friend with no identity key");
    assert_eq!(lists.my_fingerprint.as_deref(), Some("MZUH VLPY MK6X O3EP"), "an account with none");

    state.identity_pins.clear();
    assert_eq!(lists_for(&mut state, &alice, &account).my_fingerprint.as_deref(), Some("MZUH VLPY MK6X O3EP"), "an own key not pinned");
}

/// SPEC 9.2: the QR carries both parties' digests, so it shows only where both 128-bit codes do:
/// the friend's identity key pinned and this account's own pinned at its epoch.
#[test]
fn the_friend_qr_shows_only_beside_both_128_bit_codes() {
    let alice = alice();
    let mut state = LocalStorageState::default();
    let account = own_account(&mut state);
    assert_eq!(lists_for(&mut state, &alice, &account).friends[0].qr, None, "before the floor");

    state.f2a_floor = true;
    let own = account.identity_key.as_ref().unwrap();
    let qr = crate::v2_identity::friend_qr(&own.identity_public_key, alice.identity_public_key.as_ref().unwrap());
    assert_eq!(lists_for(&mut state, &alice, &account).friends[0].qr, Some(qr));

    let (x25519, kem) = encryption_keys();
    let rotated = signed(alice.account_id, &x25519, &kem);
    assert_eq!(lists_for(&mut state, &rotated, &account).friends[0].qr, None, "a friend held on a new identity key");

    let stale = Account { amk_epoch: 3, ..account.clone() };
    assert_eq!(lists_for(&mut state, &alice, &stale).friends[0].qr, None, "an own pin of another epoch");

    let mut view = FriendsView { friends: vec![alice.clone()], ..Default::default() };
    let changed = pin_keys(&mut state, None, &mut view.friends);
    let mut lists = to_lists(&view, &changed, None, None, true);
    show_v2_codes(&mut lists, &[(alice.account_id, alice.clone())].into(), &account, &state);
    assert_eq!(lists.friends[0].qr, None, "no own private key opened");

    state.identity_pins.clear();
    let lists = lists_for(&mut state, &alice, &account);
    assert_eq!(lists.friends[0].fingerprint, Some(crate::v2_identity::friend_code(alice.identity_public_key.as_ref().unwrap())), "the friend's side still holds");
    assert_eq!(lists.friends[0].qr, None, "an own key not pinned");
}

/// A held friend's new code, from the floor, is the code of the identity key served over the keys
/// "The code matches" pins.
#[test]
fn a_held_friend_shows_the_new_identity_keys_code_from_the_floor() {
    let alice = alice();
    let mut state = LocalStorageState { f2a_floor: true, ..Default::default() };
    let account = own_account(&mut state);
    lists_for(&mut state, &alice, &account);
    let (x25519, kem) = encryption_keys();
    let rotated = signed(alice.account_id, &x25519, &kem);
    let row = lists_for(&mut state, &rotated, &account).friends[0].clone();
    assert!(row.key_changed);
    assert_eq!(row.new_fingerprint(), Some(crate::v2_identity::friend_code(rotated.identity_public_key.as_ref().unwrap())));
    assert!(!row.kem_only_change());
}

#[test]
fn the_floor_is_pinned_once_reported_and_never_unset() {
    let mut state = LocalStorageState::default();
    crate::auth::identity_key::pin_floor(&mut state, &Account::default());
    assert!(!state.f2a_floor);
    crate::auth::identity_key::pin_floor(&mut state, &Account { f2a_floor: true, ..Default::default() });
    assert!(state.f2a_floor);
    crate::auth::identity_key::pin_floor(&mut state, &Account::default());
    assert!(state.f2a_floor);
}

#[test]
fn a_row_carries_the_synced_verified_mark() {
    let (account, master) = (Uuid::new_v4(), generate_key());
    let alice = alice();
    let mut state = holding(account, &master);
    let mut view = FriendsView { friends: vec![alice.clone()], ..Default::default() };
    check_served(&mut state, Some((account, master)), &mut view);
    let mut lists = to_lists(&view, &[], None, None, true);
    show_marks(&mut lists, &state);
    assert_eq!((lists.friends[0].verifiable, lists.friends[0].verified), (true, false));
    assert!(friend_pins::mark_verified(&mut state, account, alice.account_id, true, Some(&friend_pins::Compared::Identity(identity_hash(&alice)))));
    show_marks(&mut lists, &state);
    assert!(lists.friends[0].verified);
}

fn shown_row(state: &mut LocalStorageState, account: (Uuid, [u8; 32]), own: &Account, friend: &Friend) -> FriendRow {
    let mut view = FriendsView { friends: vec![friend.clone()], ..Default::default() };
    let changed = check_served(state, Some(account), &mut view);
    let mut lists = to_lists(&view, &changed, None, None, true);
    lists.my_fingerprint = Some("MZUH VLPY MK6X O3EP".into());
    show_v2_codes(&mut lists, &[(friend.account_id, friend.clone())].into(), own, state);
    show_marks(&mut lists, state);
    lists.friends[0].clone()
}

/// Backlog 0.875: Verified means the user compared this exact key. A sheet's row is a snapshot, so
/// a pin that moved after the code or the QR was shown (another device's "The code matches" taken
/// in at a sync) is not marked from it, by the toggle or by Mark verified; a row of the new key is.
#[test]
fn verified_marks_only_the_key_the_row_showed() {
    let (account, master) = (Uuid::new_v4(), generate_key());
    let alice = alice();
    let mut state = LocalStorageState { f2a_floor: true, ..holding(account, &master) };
    let own = own_account(&mut state);
    let shown = shown_row(&mut state, (account, master), &own, &alice);
    assert!(shown.qr.is_some() && shown.verifiable, "{shown:?}");

    let (x25519, kem) = encryption_keys();
    let rotated = signed(alice.account_id, &x25519, &kem);
    let mut elsewhere = friend_pins::synced_pin(&state, account, alice.account_id).cloned().unwrap();
    elsewhere.gen += 1;
    elsewhere.x25519 = Some(friend_pins::key_hash(&x25519));
    elsewhere.kem = Some(friend_pins::key_hash(&kem));
    elsewhere.identity = Some(identity_hash(&rotated));
    friend_pins::absorb(&mut state, account, &friend_pins::FriendPins { friends: [(alice.account_id, elsewhere)].into(), ..Default::default() });

    assert!(!mark_row(&mut state, &shown, true), "the pin moved off the key the sheet showed");
    assert!(!friend_pins::is_verified(&state, account, alice.account_id));

    trust_key(&mut state, alice.account_id, &x25519, Some(&kem), rotated.identity_public_key.as_deref());
    let current = shown_row(&mut state, (account, master), &own, &rotated);
    assert!(current.qr.is_some() && current.verifiable, "{current:?}");
    assert!(mark_row(&mut state, &current, true));
    assert!(friend_pins::is_verified(&state, account, alice.account_id));
    assert!(mark_row(&mut state, &shown, false), "clearing the mark is never refused");
    assert!(!friend_pins::is_verified(&state, account, alice.account_id));
}

/// The same with the 80-bit code, before the floor: the mark follows the X25519 key it is over.
#[test]
fn verified_before_the_floor_marks_only_the_x25519_key_the_row_showed() {
    let (account, master) = (Uuid::new_v4(), generate_key());
    let alice = Friend { identity_public_key: None, keys_sig: None, ..alice() };
    let mut state = holding(account, &master);
    let own = own_account(&mut state);
    let shown = shown_row(&mut state, (account, master), &own, &alice);
    assert_eq!(shown.compared, Some(friend_pins::Compared::X25519(friend_pins::key_hash(alice.public_key.as_ref().unwrap()))));
    assert!(!mark_row(&mut state, &FriendRow { compared: None, ..shown.clone() }, true), "nothing compared, nothing marked");
    assert!(!mark_row(&mut state, &FriendRow { compared: Some(friend_pins::Compared::Identity(friend_pins::key_hash(alice.public_key.as_ref().unwrap()))), ..shown.clone() }, true), "a hash checked against its own key only");
    let mut unmoved = state.clone();
    assert!(mark_row(&mut unmoved, &shown, true), "the key the row showed is marked");
    assert!(friend_pins::is_verified(&unmoved, account, alice.account_id));

    let mut elsewhere = friend_pins::synced_pin(&state, account, alice.account_id).cloned().unwrap();
    elsewhere.gen += 1;
    elsewhere.x25519 = Some(friend_pins::key_hash(&generate_keypair().0));
    friend_pins::absorb(&mut state, account, &friend_pins::FriendPins { friends: [(alice.account_id, elsewhere)].into(), ..Default::default() });
    assert!(!mark_row(&mut state, &shown, true), "the pin moved off the key the sheet showed");
    assert!(!friend_pins::is_verified(&state, account, alice.account_id));
}
