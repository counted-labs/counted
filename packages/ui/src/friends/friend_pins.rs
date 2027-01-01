//! The account's friend pins, synced (mirror/SPEC.md §9.2, backlog 37.32): one record sealed under
//! a key derived from the master key, so a code compared on one device protects every other one
//! and a new device adopts the pins before it trusts a key the server serves.
//!
//! Each entry carries a generation. A device remembers, per account, the entries it last merged
//! or wrote (`PinSync.seen`) and which friends it has to write (`PinSync.pending`): `true` for a
//! deliberate change (a compared code trusted, a removal, a Verified mark), which wins a
//! concurrent write, `false` for a pin made on first sight, which yields to any pin another device
//! wrote first. A device's own pin is never replaced by a synced one that differs from it.

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use hkdf::Hkdf;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use shared::{EncryptedPair, Unknown};
use std::collections::BTreeMap;
use uuid::Uuid;

use crate::common::LocalStorageState;
use crate::crypto::{decrypt_json, encrypt_padded_json_from};

const PINS_LABEL: &[u8] = b"counted-friend-pins-v1";
/// More than the fullest entry and its share of the frame, an F2a identity-key hash included, so the
/// sealed length follows the number of entries alone (backlog 37.36).
const ENTRY_PADDING: usize = 320;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct FriendPins {
    #[serde(default)]
    pub friends: BTreeMap<Uuid, FriendPin>,
    /// Each friend entry says whether the user chose them ([`FriendPin::mine`]). Absent from a record
    /// no build that marks them has written: everyone in it was a friend before.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub marked: bool,
    #[serde(flatten)]
    pub extra: Unknown,
}

/// The keys are SHA-256 hashes, base64url: the ML-KEM key alone is 1,184 bytes. `x25519: None` is
/// a removed friend, kept so the removal reaches every device.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct FriendPin {
    pub gen: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x25519: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kem: Option<String>,
    /// The account identity key (SPEC 9.2), from the F2a build.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub verified: bool,
    /// The user asked, accepted, compared or invited this friend, so the user's name may go to them
    /// (docs/plans/friend-names.md §3.5): a friend the server made up is pinned like any other.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mine: bool,
    #[serde(flatten)]
    pub extra: Unknown,
}

impl FriendPin {
    pub fn is_live(&self) -> bool {
        self.x25519.is_some()
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct PinSync {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub seen: BTreeMap<Uuid, FriendPin>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub pending: BTreeMap<Uuid, bool>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub marked: bool,
}

pub fn pins_key(master: &[u8; 32], account: Uuid) -> [u8; 32] {
    let mut key = [0u8; 32];
    Hkdf::<Sha256>::new(Some(account.as_bytes()), master).expand(PINS_LABEL, &mut key).expect("32 bytes is a valid HKDF-SHA256 length");
    key
}

pub fn key_hash(key: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(key))
}

fn pinned_hash(encoded: &str) -> Option<String> {
    URL_SAFE_NO_PAD.decode(encoded).ok().map(|k| key_hash(&k))
}

/// The account this device holds the master key of, and that key.
pub fn held_master(state: &LocalStorageState) -> Option<(Uuid, [u8; 32])> {
    crate::auth::account_key::held_master(state)
}

/// `None` for a record that does not open, never trusted; its callers decide when it counts as absent (backlog 0.1048).
pub fn open(master: &[u8; 32], account: Uuid, pair: Option<&EncryptedPair>) -> Option<FriendPins> {
    match pair {
        None => Some(FriendPins::default()),
        Some(p) => decrypt_json(&pins_key(master, account), p).ok(),
    }
}

pub fn seal(master: &[u8; 32], account: Uuid, pins: &FriendPins) -> Result<EncryptedPair, String> {
    let floor = pins.friends.len().max(1) * ENTRY_PADDING;
    encrypt_padded_json_from(&pins_key(master, account), pins, floor, shared::MAX_FRIEND_PINS_LENGTH)
}

/// The same record under a new master key, for a rotation.
pub fn reseal(old: &[u8; 32], new: &[u8; 32], account: Uuid, pair: &EncryptedPair) -> Option<EncryptedPair> {
    let pins: FriendPins = decrypt_json(&pins_key(old, account), pair).ok()?;
    seal(new, account, &pins).ok()
}

/// The live synced pin for `friend`, as this device last merged or wrote it.
pub fn synced_pin(state: &LocalStorageState, account: Uuid, friend: Uuid) -> Option<&FriendPin> {
    state.friend_pins.get(&account)?.seen.get(&friend).filter(|p| p.is_live())
}

/// Whether the record, as this device last merged it, holds `friend` removed.
pub fn removed_in_sync(state: &LocalStorageState, account: Uuid, friend: Uuid) -> bool {
    state.friend_pins.get(&account).and_then(|s| s.seen.get(&friend)).is_some_and(|p| !p.is_live())
}

/// Takes in what other devices wrote since this one last merged. A pin is remembered, never copied
/// over a different local one, and a removal never takes off this device's pins: a server replaying
/// an older record could forge one (backlog 37.37), so the friends list flags the friend instead.
pub fn absorb(state: &mut LocalStorageState, account: Uuid, remote: &FriendPins) {
    let sync = state.friend_pins.entry(account).or_default();
    for (id, theirs) in &remote.friends {
        let mine = sync.seen.get(id).map_or(0, |p| p.gen);
        let news = match sync.pending.get(id) {
            Some(true) => false,
            Some(false) => theirs.gen >= mine,
            None => theirs.gen > mine,
        };
        if !news {
            continue;
        }
        sync.pending.remove(id);
        sync.seen.insert(*id, theirs.clone());
    }
}

/// Marks as the user's own every friend of a record written before the mark, once for the account,
/// then those `vouched` for since. Returns the ones marked: a friend with no pin yet waits.
pub fn mark_mine(state: &mut LocalStorageState, account: Uuid, remote: &FriendPins, vouched: &[Uuid]) -> Vec<Uuid> {
    let known = remote.marked || state.friend_pins.get(&account).is_some_and(|s| s.marked);
    let before = remote.friends.iter().filter(|(_, p)| !known && p.is_live()).map(|(id, _)| *id);
    let ids: Vec<Uuid> = before.chain(vouched.iter().copied()).filter(|id| synced_pin(state, account, *id).is_some()).collect();
    for id in &ids {
        if !is_mine(state, account, *id) {
            change(state, account, *id, |p| FriendPin { mine: true, ..p });
        }
    }
    state.friend_pins.entry(account).or_default().marked = true;
    ids
}

pub fn is_mine(state: &LocalStorageState, account: Uuid, friend: Uuid) -> bool {
    synced_pin(state, account, friend).is_some_and(|p| p.mine)
}

/// Queues, for each friend of `friends` this device has pinned, what the record lacks: a friend
/// it has never seen there, one it saw removed and was given again, or the ML-KEM key of a friend
/// whose X25519 key it holds as the record does, or its identity key.
pub fn reconcile(state: &mut LocalStorageState, account: Uuid, friends: &[Uuid]) {
    let sync = state.friend_pins.entry(account).or_default();
    for id in friends {
        let Some(x25519) = state.friend_keys.get(id).and_then(|k| pinned_hash(k)) else { continue };
        let kem = state.friend_kem_keys.get(id).and_then(|k| pinned_hash(k));
        let identity = state.friend_identity_keys.get(id).cloned();
        let next = match sync.seen.get(id) {
            Some(p) if p.is_live() && p.x25519.as_ref() != Some(&x25519) => continue,
            Some(p) if p.is_live() && (p.kem.is_some() || kem.is_none()) && (p.identity.is_some() || identity.is_none()) => continue,
            Some(p) if p.is_live() => FriendPin { gen: p.gen + 1, kem: p.kem.clone().or(kem), identity: p.identity.clone().or(identity), ..p.clone() },
            seen => FriendPin { gen: seen.map_or(0, |p| p.gen) + 1, x25519: Some(x25519), kem, identity, ..Default::default() },
        };
        sync.seen.insert(*id, next);
        sync.pending.entry(*id).or_insert(false);
    }
}

fn change(state: &mut LocalStorageState, account: Uuid, friend: Uuid, next: impl FnOnce(FriendPin) -> FriendPin) {
    let sync = state.friend_pins.entry(account).or_default();
    let current = sync.seen.get(&friend).cloned().unwrap_or_default();
    let gen = current.gen + 1;
    sync.seen.insert(friend, FriendPin { gen, ..next(current) });
    sync.pending.insert(friend, true);
}

/// "The code matches" on this device: its pins for the friend become the record's.
pub fn trusted(state: &mut LocalStorageState, account: Uuid, friend: Uuid) {
    let x25519 = state.friend_keys.get(&friend).and_then(|k| pinned_hash(k));
    let kem = state.friend_kem_keys.get(&friend).and_then(|k| pinned_hash(k));
    let identity = state.friend_identity_keys.get(&friend).cloned();
    change(state, account, friend, |p| FriendPin { x25519, kem, identity, ..p });
}

pub fn forgotten(state: &mut LocalStorageState, account: Uuid, friend: Uuid) {
    change(state, account, friend, |p| FriendPin { gen: p.gen, extra: p.extra, ..Default::default() });
}

/// The key whose code or QR the user compared: the 80-bit code is over the X25519 key, the 128-bit
/// code and the QR over the identity key. Each is the [`key_hash`] of that key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Compared {
    X25519(String),
    Identity(String),
}

impl FriendPin {
    fn holds(&self, compared: &Compared) -> bool {
        match compared {
            Compared::X25519(hash) => self.x25519.as_ref() == Some(hash),
            Compared::Identity(hash) => self.identity.as_ref() == Some(hash),
        }
    }
}

/// The opt-in Verified mark (SPEC §9.2), carried in the record so it holds on every device. Only
/// for a friend this device holds a synced pin for, and set only on the pin holding the key the
/// user compared: a pin that moved since the code was shown is not marked.
pub fn mark_verified(state: &mut LocalStorageState, account: Uuid, friend: Uuid, verified: bool, compared: Option<&Compared>) -> bool {
    let Some(pin) = synced_pin(state, account, friend) else { return false };
    if verified && !compared.is_some_and(|c| pin.holds(c)) {
        return false;
    }
    change(state, account, friend, |p| FriendPin { verified, ..p });
    true
}

pub fn is_verified(state: &LocalStorageState, account: Uuid, friend: Uuid) -> bool {
    synced_pin(state, account, friend).is_some_and(|p| p.verified)
}

/// The record to write over `remote`: this device's queued changes, and any entry it saw that
/// `remote` lost or holds older, put back. Equal to `remote` when there is nothing to write.
pub fn compose(state: &LocalStorageState, account: Uuid, remote: &FriendPins) -> FriendPins {
    let mut out = remote.clone();
    let Some(sync) = state.friend_pins.get(&account) else { return out };
    out.marked |= sync.marked;
    for (id, mine) in &sync.seen {
        let theirs = remote.friends.get(id).map(|p| p.gen);
        let entry = match (sync.pending.get(id), theirs) {
            (Some(true), Some(gen)) if gen >= mine.gen => FriendPin { gen: gen + 1, ..mine.clone() },
            (Some(false), Some(gen)) if gen >= mine.gen => continue,
            (_, Some(gen)) if gen >= mine.gen => continue,
            _ => mine.clone(),
        };
        out.friends.insert(*id, entry);
    }
    out
}

/// After `out` was stored over a record this device composed from `before`: what it wrote is now
/// what it has seen, and a change made since stays queued.
pub fn written(state: &mut LocalStorageState, account: Uuid, before: &PinSync, out: &FriendPins) {
    let sync = state.friend_pins.entry(account).or_default();
    for (id, entry) in &out.friends {
        if sync.seen.get(id) != before.seen.get(id) {
            continue;
        }
        sync.seen.insert(*id, entry.clone());
        sync.pending.remove(id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::{generate_key, generate_keypair};

    fn pinned(state: &mut LocalStorageState, friend: Uuid, key: &[u8]) {
        state.friend_keys.insert(friend, URL_SAFE_NO_PAD.encode(key));
    }

    /// One device's whole round: merge what is stored, queue what it holds, write if anything
    /// changed. `None` from the store means another device wrote first.
    fn sync_once(state: &mut LocalStorageState, account: Uuid, stored: &FriendPins, friends: &[Uuid]) -> FriendPins {
        absorb(state, account, stored);
        reconcile(state, account, friends);
        let before = state.friend_pins.get(&account).cloned().unwrap_or_default();
        let out = compose(state, account, stored);
        written(state, account, &before, &out);
        out
    }

    #[test]
    fn the_record_opens_only_under_its_own_key_and_account() {
        let (master, account) = (generate_key(), Uuid::new_v4());
        let mut pins = FriendPins::default();
        pins.friends.insert(Uuid::new_v4(), FriendPin { gen: 1, x25519: Some(key_hash(&[1; 32])), ..Default::default() });
        let sealed = seal(&master, account, &pins).unwrap();

        assert_eq!(open(&master, account, Some(&sealed)), Some(pins.clone()));
        assert_eq!(open(&master, account, None), Some(FriendPins::default()));
        assert_eq!(open(&master, Uuid::new_v4(), Some(&sealed)), None);
        assert_eq!(open(&generate_key(), account, Some(&sealed)), None);
        assert!(decrypt_json::<FriendPins>(&master, &sealed).is_err(), "the master key itself does not open it");
        let new = generate_key();
        assert_eq!(open(&new, account, reseal(&master, &new, account, &sealed).as_ref()), Some(pins));
    }

    #[test]
    fn a_field_a_newer_build_wrote_survives_a_merge() {
        let (account, alice) = (Uuid::new_v4(), Uuid::new_v4());
        let stored: FriendPins = serde_json::from_str(&format!(
            r#"{{"friends":{{"{alice}":{{"gen":3,"x25519":"{}","identity":"abc"}}}},"later":1}}"#,
            key_hash(&[1; 32])
        ))
        .unwrap();
        let mut device = LocalStorageState::default();
        pinned(&mut device, alice, &[1; 32]);
        device.friend_kem_keys.insert(alice, URL_SAFE_NO_PAD.encode([2; 32]));

        let out = sync_once(&mut device, account, &stored, &[alice]);
        let json = serde_json::to_string(&out).unwrap();
        assert!(json.contains(r#""identity":"abc""#) && json.contains(r#""later":1"#), "{json}");
        assert_eq!(out.friends[&alice].kem, Some(key_hash(&[2; 32])), "the ML-KEM pin filled in");
        assert_eq!(out.friends[&alice].gen, 4);
    }

    /// The union: each device adds the friends only it had pinned, and neither loses the other's.
    #[test]
    fn two_devices_pins_are_a_union() {
        let (account, alice, bob) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let (mut a, mut b) = (LocalStorageState::default(), LocalStorageState::default());
        pinned(&mut a, alice, &[1; 32]);
        pinned(&mut b, bob, &[2; 32]);

        let first = sync_once(&mut a, account, &FriendPins::default(), &[alice, bob]);
        let second = sync_once(&mut b, account, &first, &[alice, bob]);

        assert_eq!(second.friends.keys().copied().collect::<Vec<_>>().len(), 2);
        assert_eq!(synced_pin(&b, account, alice).and_then(|p| p.x25519.clone()), Some(key_hash(&[1; 32])), "adopted");
        assert!(!b.friend_keys.contains_key(&alice), "adopted as a synced pin, not copied into the local one");
        assert_eq!(sync_once(&mut a, account, &second, &[alice, bob]), second, "nothing left to write");
        assert_eq!(synced_pin(&a, account, bob).and_then(|p| p.x25519.clone()), Some(key_hash(&[2; 32])));
    }

    /// A device's own pin wins: a synced pin that differs is remembered, never copied over it, and
    /// the device does not write its own over the record either.
    #[test]
    fn a_local_pin_is_never_replaced_by_a_different_synced_one() {
        let (account, alice) = (Uuid::new_v4(), Uuid::new_v4());
        let (mut a, mut b) = (LocalStorageState::default(), LocalStorageState::default());
        pinned(&mut a, alice, &[1; 32]);
        pinned(&mut b, alice, &[9; 32]);

        let first = sync_once(&mut a, account, &FriendPins::default(), &[alice]);
        let second = sync_once(&mut b, account, &first, &[alice]);

        assert_eq!(second, first, "B's first-sight pin yields to the one already stored");
        assert_eq!(b.friend_keys[&alice], URL_SAFE_NO_PAD.encode([9; 32]), "B keeps its own pin");
        assert_eq!(synced_pin(&b, account, alice).and_then(|p| p.x25519.clone()), Some(key_hash(&[1; 32])));
    }

    /// Two devices write at once: the second write is refused (its `expected_iv` is stale), it
    /// merges what landed and writes again, and no pin is lost.
    #[test]
    fn concurrent_writes_lose_no_pin() {
        let (account, alice, bob) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let (mut a, mut b) = (LocalStorageState::default(), LocalStorageState::default());
        pinned(&mut a, alice, &[1; 32]);
        pinned(&mut b, bob, &[2; 32]);
        let stored = FriendPins::default();

        absorb(&mut a, account, &stored);
        reconcile(&mut a, account, &[alice]);
        absorb(&mut b, account, &stored);
        reconcile(&mut b, account, &[bob]);
        let (a_before, b_before) = (a.friend_pins[&account].clone(), b.friend_pins[&account].clone());
        let a_out = compose(&a, account, &stored);
        let b_out = compose(&b, account, &stored);

        written(&mut a, account, &a_before, &a_out);
        let stored = a_out;
        let _refused = b_out;
        assert_eq!(b.friend_pins[&account], b_before, "nothing is cleared on a refused write");

        absorb(&mut b, account, &stored);
        let b_before = b.friend_pins[&account].clone();
        let b_out = compose(&b, account, &stored);
        written(&mut b, account, &b_before, &b_out);

        assert!(b_out.friends[&alice].is_live() && b_out.friends[&bob].is_live());
        assert!(b.friend_pins[&account].pending.is_empty());
    }

    /// A trust on one device and a first-sight pin of the same friend on another, written at once:
    /// the trust wins whichever lands first.
    #[test]
    fn a_trusted_key_wins_over_a_concurrent_first_sight_pin() {
        let (account, alice) = (Uuid::new_v4(), Uuid::new_v4());
        let (mut a, mut b) = (LocalStorageState::default(), LocalStorageState::default());
        pinned(&mut a, alice, &[1; 32]);
        let stored = sync_once(&mut a, account, &FriendPins::default(), &[alice]);
        absorb(&mut b, account, &stored);

        pinned(&mut a, alice, &[2; 32]);
        trusted(&mut a, account, alice);
        let a_before = a.friend_pins[&account].clone();
        let b_landed = {
            let mut c = LocalStorageState::default();
            pinned(&mut c, alice, &[3; 32]);
            sync_once(&mut c, account, &FriendPins::default(), &[alice])
        };
        let landed = FriendPins { friends: [(alice, FriendPin { gen: 2, ..b_landed.friends[&alice].clone() })].into(), ..Default::default() };

        absorb(&mut a, account, &landed);
        let out = compose(&a, account, &landed);
        written(&mut a, account, &a_before, &out);
        assert_eq!(out.friends[&alice].x25519, Some(key_hash(&[2; 32])));
        assert_eq!(out.friends[&alice].gen, 3);

        absorb(&mut b, account, &out);
        assert_eq!(synced_pin(&b, account, alice).and_then(|p| p.x25519.clone()), Some(key_hash(&[2; 32])));
    }

    /// Removing a friend on one device reaches the record every device merges, but takes off only
    /// that device's pins (backlog 37.37), and a friend given again afterwards is pinned afresh.
    #[test]
    fn a_removal_reaches_every_device_and_a_new_friendship_pins_afresh() {
        let (account, alice) = (Uuid::new_v4(), Uuid::new_v4());
        let (mut a, mut b) = (LocalStorageState::default(), LocalStorageState::default());
        pinned(&mut a, alice, &[1; 32]);
        pinned(&mut b, alice, &[1; 32]);
        let stored = sync_once(&mut a, account, &FriendPins::default(), &[alice]);
        let stored = sync_once(&mut b, account, &stored, &[alice]);

        a.friend_keys.remove(&alice);
        forgotten(&mut a, account, alice);
        let stored = sync_once(&mut a, account, &stored, &[]);
        assert!(!stored.friends[&alice].is_live());

        let stored_after_b = sync_once(&mut b, account, &stored, &[]);
        assert!(removed_in_sync(&b, account, alice), "B merged the removal");
        assert!(b.friend_keys.contains_key(&alice), "but kept its own pin");
        assert_eq!(stored_after_b, stored, "and did not write it back");

        pinned(&mut b, alice, &[5; 32]);
        let readded = sync_once(&mut b, account, &stored_after_b, &[alice]);
        assert_eq!(readded.friends[&alice].x25519, Some(key_hash(&[5; 32])));
        sync_once(&mut a, account, &readded, &[alice]);
        assert_eq!(synced_pin(&a, account, alice).and_then(|p| p.x25519.clone()), Some(key_hash(&[5; 32])));
    }

    /// Backlog 37.37: a server replaying an older sealed record whose entry for Alice is a removal,
    /// with a generation above what this device last merged, never takes off the keys it pinned.
    #[test]
    fn a_replayed_removal_never_drops_a_local_pin() {
        let (account, alice) = (Uuid::new_v4(), Uuid::new_v4());
        let mut a = LocalStorageState::default();
        pinned(&mut a, alice, &[1; 32]);
        a.friend_kem_keys.insert(alice, URL_SAFE_NO_PAD.encode([2; 32]));
        let stored = sync_once(&mut a, account, &FriendPins::default(), &[alice]);
        let seen = stored.friends[&alice].gen;

        let replayed = FriendPins { friends: [(alice, FriendPin { gen: seen + 5, ..Default::default() })].into(), ..Default::default() };
        absorb(&mut a, account, &replayed);

        assert_eq!(a.friend_keys[&alice], URL_SAFE_NO_PAD.encode([1; 32]), "the X25519 pin stays");
        assert_eq!(a.friend_kem_keys[&alice], URL_SAFE_NO_PAD.encode([2; 32]), "and the ML-KEM one");
        assert!(removed_in_sync(&a, account, alice), "the friends list flags the friend");
        assert_eq!(synced_pin(&a, account, alice), None);
    }

    /// A record the server rolled back or lost (a rotation that raced a write, a reset) gets back
    /// what this device saw; one older than what a device saw never undoes it.
    #[test]
    fn a_rolled_back_record_is_put_back_and_never_undoes_a_newer_entry() {
        let (account, alice) = (Uuid::new_v4(), Uuid::new_v4());
        let mut a = LocalStorageState::default();
        pinned(&mut a, alice, &[1; 32]);
        let old = sync_once(&mut a, account, &FriendPins::default(), &[alice]);
        pinned(&mut a, alice, &[2; 32]);
        trusted(&mut a, account, alice);
        let new = sync_once(&mut a, account, &old, &[alice]);

        let mut b = LocalStorageState::default();
        sync_once(&mut b, account, &new, &[alice]);
        assert_eq!(sync_once(&mut b, account, &old, &[alice]), new, "B puts the newer entry back");
        assert_eq!(sync_once(&mut a, account, &FriendPins::default(), &[alice]), new);
    }

    /// Backlog 37.36: the sealed length follows how many friends the record holds, never what
    /// their entries say, so a compared code, a Verified mark or a removal reseals to the length
    /// of a routine rewrite. The fullest entry carries an identity-key hash (SPEC 9.2).
    #[test]
    fn a_change_to_an_entry_never_moves_the_sealed_length() {
        let (master, account) = (generate_key(), Uuid::new_v4());
        let fullest = FriendPin {
            gen: u64::MAX,
            x25519: Some(key_hash(&[1; 32])),
            kem: Some(key_hash(&[2; 32])),
            identity: Some(key_hash(&[3; 32])),
            verified: true,
            mine: true,
            extra: Default::default(),
        };
        for n in 1..=200 {
            let ids: Vec<Uuid> = (0..n).map(|_| Uuid::new_v4()).collect();
            let record = |entry: &FriendPin| FriendPins { friends: ids.iter().map(|id| (*id, entry.clone())).collect(), ..Default::default() };
            let removed = seal(&master, account, &record(&FriendPin { gen: 1, ..Default::default() })).unwrap();
            let full = seal(&master, account, &record(&fullest)).unwrap();
            assert_eq!(removed.ct.len(), full.ct.len(), "{n} friends");
        }
    }

    #[test]
    fn the_verified_mark_travels_with_the_pin() {
        let (account, alice) = (Uuid::new_v4(), Uuid::new_v4());
        let (mut a, mut b) = (LocalStorageState::default(), LocalStorageState::default());
        let (public, _) = generate_keypair();
        let shown = Compared::X25519(key_hash(&public));
        assert!(!mark_verified(&mut a, account, alice, true, Some(&shown)), "nothing to mark before a pin");
        pinned(&mut a, alice, &public);
        let stored = sync_once(&mut a, account, &FriendPins::default(), &[alice]);

        assert!(mark_verified(&mut a, account, alice, true, Some(&shown)));
        let stored = sync_once(&mut a, account, &stored, &[alice]);
        sync_once(&mut b, account, &stored, &[alice]);
        assert!(is_verified(&b, account, alice));
    }
}
