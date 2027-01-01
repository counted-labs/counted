//! Format v2 manifest (SPEC §15.8.2): entries, their prefix tree, paths, lists and deltas, the pin
//! of (`e`, `mepoch`, `mac`); and the version hash of a version with no `sig` pair with its pin key
//! (§15.4.1, §15.4). Reference code for the §16 vectors; the app's read of a served manifest is
//! `manifest_read` (backlog 0.430).

use crate::v2_claims::{k_entry, manifest_secret, Claims};
use crate::v2_json::{effect, ext_bytes, read_ext_bytes, ExtEntry};
use crate::v2_pair::{push_field, push_ids_and_rev, Slot};
use crate::v2_rev::k_manifest;
use crate::v2_shapes::{History, MEMBERSHIP_SLOTS};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use hkdf::Hkdf;
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};
use shared::{EncryptedPair, V2_MARKER};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::sync::LazyLock;
use subtle::ConstantTimeEq;
use uuid::Uuid;

const MANIFEST_LABEL: &[u8] = b"counted/v2/manifest";
const BLOB_LABEL: &[u8] = b"counted/v2/blob";
const VERSION_HASH_LABEL: &[u8] = b"counted/v2/version-hash";
const CARRIED_LABEL: &[u8] = b"counted/v2/carried-entry";
const SEALED_LABEL: &[u8] = b"counted/v2/sealed-entry";
const PIN_INFO: &[u8] = b"counted/v2/version-pin";
const MAX_REV: u64 = i64::MAX as u64;
const MAX_EPOCH: u32 = i32::MAX as u32;
const MAX_DEPTH: usize = 256;
const V1_FMT: u16 = 1;

/// The slots a manifest lists (SPEC §15.8.2, "Which slots are listed", backlog 0.143 (d), 0.145 (b),
/// read from the F2a build on, 0.158 (a)).
pub const LISTED: [&str; 8] = ["project", "participant", "expense", "rule", "history", "claim-label", "payment-copy", "badge-copy"];

/// `Twice`: two entries with one `key`. `Way`: a path or absent that does not hash to the root.
/// `Present`: an absent for a key the tree holds. `Entries`: a write's entries are not one for each
/// listed row it writes. `Row`: a row that disagrees with its entry, or has none. `Newer`: a
/// manifest whose MAC and pin hold but whose `ext` a newer writer hid it with (backlog 37.48 (a)),
/// with the floor the device keeps beside its pin, that manifest's (`e`, `mepoch`, `mac`)
/// (backlog 37.62 (a)). `Secret`: a manifest whose s is neither the one the counted rotation
/// entry of its epoch binds nor its `e` (backlog 0.198 (a)). `Digest`: an anchor's copy that does
/// not hash to its pending element. `Tag`: a record whose tag fails, shown as "the server or the
/// confirmer". `Dropped`: a pinned element or record gone from a later manifest. `Mirror`: a
/// provisional set that does not mirror its anchor's list (backlog 0.222 (c)). `Unreadable`: a
/// carried row whose chain does not hold or names a secret the device lacks, shown as unreadable, not
/// as a server fault (backlog 0.223 (b)), but for a row a removal set aside and a device resealed,
/// which its reader reports as "the server or the resealer" (SPEC §15.10.6, backlog 0.231 (b)).
/// `Claims`: a provisional set restaged from a secret other than that of type 2's s, or to one other
/// than its own (backlog 0.228 (d), 0.273).
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Refused {
    Newer(Pin),
    Malformed,
    Twice,
    Count,
    Root,
    OtherKey,
    Present,
    Way,
    Project,
    Epoch,
    Mac,
    Rollback,
    Fork,
    Entries,
    Row,
    Secret,
    Digest,
    Tag,
    Dropped,
    Mirror,
    Unreadable,
    Claims,
}

/// The one id of an entry: the row's entity id, or `addr` in `claim-label`, `payment-copy` and
/// `badge-copy` (SPEC §15.8.2, backlog 0.152 (b) widened, 0.177 (a), 0.182 (b)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Id {
    Entity(Uuid),
    Addr([u8; 32]),
}

impl Id {
    pub fn bytes(&self) -> &[u8] {
        match self {
            Id::Entity(id) => id.as_bytes(),
            Id::Addr(addr) => addr,
        }
    }
}

impl From<Uuid> for Id {
    fn from(id: Uuid) -> Id {
        Id::Entity(id)
    }
}

/// An entry of a listed slot: every listed slot but `project` has one id, every one but `history`
/// a `rev`. `mac` is `HMAC-SHA256(k_entry, version_hash)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub slot: &'static str,
    pub id: Option<Id>,
    pub rev: Option<u64>,
    pub mac: [u8; 32],
    pub fmt: u16,
}

/// `s` is the epoch whose key derives the manifest secret, at most `epoch` (SPEC §15.8.2, backlog
/// 0.172 (e)).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    pub project: Uuid,
    pub epoch: u32,
    pub s: u32,
    pub mepoch: u64,
    pub count: u64,
    pub root: [u8; 32],
    pub ext: Vec<u8>,
}

/// The (`e`, `mepoch`, `mac`) of the highest manifest a device accepted, or of its floor, and that
/// manifest's `ext`, which tells whether it carried a provisional set's anchor copy (SPEC §15.8.2,
/// backlog 0.237, 0.247). Kept per project in the device's store (`manifest_read`, backlog 0.430).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Pin {
    pub epoch: u32,
    pub mepoch: u64,
    pub mac: [u8; 32],
    pub ext: Vec<u8>,
}

/// `Wait`: a manifest above the device's current epoch, checked once it follows the key change.
/// `Window`: the anchor of an open window after a self-heal that the device cannot check for want
/// of its epoch's key, neither accepted nor refused: the project shown as waiting for a member to
/// check the list again, never as a server fault (SPEC §15.8.2, backlog 0.200 (b), 0.212).
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Checked {
    Pin(Pin),
    Same,
    Wait,
    Window,
}

/// What a refused manifest, list or delta leaves: rows read as for a project without a manifest
/// (SPEC §15.7), or, once pinned, the server-fault state of §15.10.7. `UpdateApp`, for
/// [`Refused::Newer`] alone: nothing pinned, the rows as for a project without a manifest with no
/// pin and as in the server-fault state with one, shown as "update the app". `UpdateAppAndServerFault`:
/// any other refusal while the device keeps a floor (backlog 37.62 (a)), "update the app" still the
/// state shown, the server fault beside it and the rows as the update state left them (backlog
/// 37.64 (ii) (c)).
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum OnRefusal {
    AsWithoutManifest,
    ServerFault,
    UpdateApp,
    UpdateAppAndServerFault,
    /// SPEC §15.8.2, backlog 0.198 (a); with a floor kept, [`OnRefusal::UpdateAppAndServerFault`]
    /// instead, since the update state writes nothing (§15.8.2, backlog 37.64 (ii) (c)).
    Rebuild,
}

/// A row a write request carries, as the server stores it once applied.
#[derive(Clone, Copy)]
pub struct Row<'a> {
    pub slot: &'a str,
    pub id: Option<Id>,
    pub rev: Option<u64>,
    pub fmt: u16,
}

pub fn is_listed(slot: &str) -> bool {
    LISTED.contains(&slot)
}

fn listed(slot: &[u8]) -> Result<&'static str, Refused> {
    LISTED.into_iter().find(|listed| listed.as_bytes() == slot).ok_or(Refused::Malformed)
}

fn hmac(key: &[u8; 32], message: &[u8]) -> [u8; 32] {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC takes a key of any length");
    mac.update(message);
    mac.finalize().into_bytes().into()
}

pub fn key(slot: &str, id: Option<Id>) -> [u8; 32] {
    let mut out = Vec::new();
    push_field(&mut out, slot.as_bytes());
    if let Some(id) = id {
        push_field(&mut out, id.bytes());
    }
    sha256().chain_update(out).finalize().into()
}

pub fn entry_mac(k_entry: &[u8; 32], version_hash: &[u8; 32]) -> [u8; 32] {
    hmac(k_entry, version_hash)
}

fn take<'a>(bytes: &mut &'a [u8]) -> Result<&'a [u8], Refused> {
    let (len, rest) = bytes.split_first_chunk::<4>().ok_or(Refused::Malformed)?;
    let field = rest.get(..u32::from_be_bytes(*len) as usize).ok_or(Refused::Malformed)?;
    *bytes = &rest[field.len()..];
    Ok(field)
}

fn sized<const N: usize>(field: &[u8]) -> Result<[u8; N], Refused> {
    field.try_into().map_err(|_| Refused::Malformed)
}

impl Entry {
    pub fn new(k_entry: &[u8; 32], slot: &str, id: Option<Id>, rev: Option<u64>, version_hash: &[u8; 32], fmt: u16) -> Result<Entry, Refused> {
        Entry { slot: listed(slot.as_bytes())?, id, rev, mac: entry_mac(k_entry, version_hash), fmt }.checked()
    }

    fn checked(self) -> Result<Entry, Refused> {
        let rev = match self.rev {
            None => self.slot == "history",
            Some(0) => self.slot == "rule" && self.fmt == V1_FMT,
            Some(rev) => self.slot != "history" && rev <= MAX_REV,
        };
        let id = match self.id {
            None => self.slot == "project",
            Some(Id::Entity(id)) => self.slot != "project" && !MEMBERSHIP_SLOTS.contains(&self.slot) && !id.is_nil(),
            Some(Id::Addr(addr)) => MEMBERSHIP_SLOTS.contains(&self.slot) && addr != [0; 32],
        };
        if rev && id && self.fmt != 0 {
            Ok(self)
        } else {
            Err(Refused::Malformed)
        }
    }

    pub fn key(&self) -> [u8; 32] {
        key(self.slot, self.id)
    }

    pub fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        push_field(&mut out, self.slot.as_bytes());
        if let Some(id) = self.id {
            push_field(&mut out, id.bytes());
        }
        if let Some(rev) = self.rev {
            push_field(&mut out, &rev.to_be_bytes());
        }
        push_field(&mut out, &self.mac);
        push_field(&mut out, &self.fmt.to_be_bytes());
        out
    }

    pub fn parse(mut bytes: &[u8]) -> Result<Entry, Refused> {
        let slot = listed(take(&mut bytes)?)?;
        let id = match slot {
            "project" => None,
            slot if MEMBERSHIP_SLOTS.contains(&slot) => Some(Id::Addr(sized(take(&mut bytes)?)?)),
            _ => Some(Id::Entity(Uuid::from_bytes(sized(take(&mut bytes)?)?))),
        };
        let rev = if slot == "history" { None } else { Some(u64::from_be_bytes(sized(take(&mut bytes)?)?)) };
        let mac = sized(take(&mut bytes)?)?;
        let fmt = u16::from_be_bytes(sized(take(&mut bytes)?)?);
        if !bytes.is_empty() {
            return Err(Refused::Malformed);
        }
        Entry { slot, id, rev, mac, fmt }.checked()
    }

    /// SPEC §15.8.2 "A row it cannot open is carried", backlog 0.210 (xi): the entry a rebuild
    /// writes for a listed row it cannot open, from the stored entry as served. It keeps that
    /// entry's slot, ids, `rev` and `fmt`, and its MAC binds those bytes under the new `k_entry`, so
    /// a stored entry itself carried is bound as served, each carry binding the one before it.
    pub fn carried(k_entry: &[u8; 32], stored: &[u8]) -> Result<Entry, Refused> {
        let entry = Entry::parse(stored)?;
        Ok(Entry { mac: carried_mac(k_entry, stored), ..entry })
    }

    /// SPEC §15.8.2 "A sealed entry", backlog 0.331 (d): the entry a first manifest writes for a
    /// listed row its writer cannot open, its MAC over the row's slot, ids, `rev` and stored bytes.
    pub fn sealed(k_entry: &[u8; 32], slot: &str, id: Option<Id>, rev: Option<u64>, stored: &Stored, fmt: u16) -> Result<Entry, Refused> {
        Entry { slot: listed(slot.as_bytes())?, id, rev, mac: sealed_mac(k_entry, slot, id, rev, stored)?, fmt }.checked()
    }
}

pub fn carried_mac(k_entry: &[u8; 32], stored: &[u8]) -> [u8; 32] {
    let mut message = Vec::new();
    push_field(&mut message, CARRIED_LABEL);
    push_field(&mut message, stored);
    hmac(k_entry, &message)
}

/// A listed row's pairs as the server stores and serves them: its blob and, beside it, its `sig`
/// pair (SPEC §15.4.1).
#[derive(Clone, Copy, Debug)]
pub struct Stored<'a> {
    pub blob: &'a EncryptedPair,
    pub sig: Option<&'a EncryptedPair>,
}

impl Stored<'_> {
    /// SHA-256 of `stored` (SPEC §15.8.2 "A sealed entry", backlog 0.356 (b)): `field(ct_bytes) ||
    /// field(nonce)` of the blob's pair, decoded after the marker for a v2 pair and as 5.1 reads a v1
    /// one, then for a v2 blob, by its marker, the same two fields of its `sig` pair decoded as a v2
    /// pair, and for a v1 blob nothing. `Unreadable` for a v2 blob served without a v2 `sig` pair
    /// and for a pair whose halves disagree on the marker or do not decode.
    pub fn hash(&self) -> Result<[u8; 32], Refused> {
        let mut stored = Vec::new();
        if push_pair(&mut stored, self.blob)? && !push_pair(&mut stored, self.sig.ok_or(Refused::Unreadable)?)? {
            return Err(Refused::Unreadable);
        }
        Ok(Sha256::digest(stored).into())
    }
}

fn push_pair(out: &mut Vec<u8>, pair: &EncryptedPair) -> Result<bool, Refused> {
    let (ct, iv, v2) = match (pair.ct.strip_prefix(V2_MARKER), pair.iv.strip_prefix(V2_MARKER)) {
        (Some(ct), Some(iv)) => (ct, iv, true),
        (None, None) => (pair.ct.as_str(), pair.iv.as_str(), false),
        _ => return Err(Refused::Unreadable),
    };
    for text in [ct, iv] {
        push_field(out, &STANDARD.decode(text).map_err(|_| Refused::Unreadable)?);
    }
    Ok(v2)
}

pub fn sealed_mac(k_entry: &[u8; 32], slot: &str, id: Option<Id>, rev: Option<u64>, stored: &Stored) -> Result<[u8; 32], Refused> {
    let mut message = Vec::new();
    push_field(&mut message, SEALED_LABEL);
    push_field(&mut message, slot.as_bytes());
    if let Some(id) = id {
        push_field(&mut message, id.bytes());
    }
    if let Some(rev) = rev {
        push_field(&mut message, &rev.to_be_bytes());
    }
    push_field(&mut message, &stored.hash()?);
    Ok(hmac(k_entry, &message))
}

#[cfg(test)]
thread_local! {
    static HASHES: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

fn sha256() -> Sha256 {
    #[cfg(test)]
    HASHES.with(|hashes| hashes.set(hashes.get() + 1));
    Sha256::new()
}

pub fn empty() -> [u8; 32] {
    sha256().finalize().into()
}

fn leaf(entry: &[u8]) -> [u8; 32] {
    sha256().chain_update([0]).chain_update(entry).finalize().into()
}

fn node(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
    sha256().chain_update([1]).chain_update(left).chain_update(right).finalize().into()
}

fn bit(key: &[u8; 32], depth: usize) -> u8 {
    (key[depth / 8] >> (7 - depth % 8)) & 1
}

type Leaf = ([u8; 32], [u8; 32]);

fn ascending(keys: impl Iterator<Item = [u8; 32]>) -> Result<(), Refused> {
    let mut last: Option<[u8; 32]> = None;
    for key in keys {
        match last.map(|last| last.cmp(&key)) {
            Some(Ordering::Equal) => return Err(Refused::Twice),
            Some(Ordering::Greater) => return Err(Refused::Malformed),
            _ => last = Some(key),
        }
    }
    Ok(())
}

fn leaves(entries: &[Entry]) -> Result<Vec<Leaf>, Refused> {
    let leaves: Vec<Leaf> = entries.iter().map(|entry| (entry.key(), leaf(&entry.bytes()))).collect();
    ascending(leaves.iter().map(|(key, _)| *key))?;
    Ok(leaves)
}

fn subtree(leaves: &[Leaf], depth: usize) -> [u8; 32] {
    match leaves {
        [] => empty(),
        [(_, hash)] => *hash,
        _ => {
            let split = leaves.partition_point(|(key, _)| bit(key, depth) == 0);
            node(&subtree(&leaves[..split], depth + 1), &subtree(&leaves[split..], depth + 1))
        }
    }
}

/// The root of the entries, which must come strictly ascending by `key`, as a whole list does.
pub fn root(entries: &[Entry]) -> Result<[u8; 32], Refused> {
    Ok(subtree(&leaves(entries)?, 0))
}

/// The server's `path` to `key` when an entry has it, its `absent` otherwise.
pub fn way(entries: &[Entry], key: &[u8; 32]) -> Result<Vec<u8>, Refused> {
    let leaves = leaves(entries)?;
    let (mut low, mut high, mut depth) = (0, leaves.len(), 0);
    let mut siblings = Vec::new();
    while high - low > 1 {
        let split = low + leaves[low..high].partition_point(|(key, _)| bit(key, depth) == 0);
        if bit(key, depth) == 0 {
            siblings.extend(subtree(&leaves[split..high], depth + 1));
            high = split;
        } else {
            siblings.extend(subtree(&leaves[low..split], depth + 1));
            low = split;
        }
        depth += 1;
    }
    let z = if high - low == 1 { entries[low].bytes() } else { Vec::new() };
    let mut out = Vec::new();
    push_field(&mut out, &z);
    push_field(&mut out, &siblings);
    Ok(out)
}

type Way = (Option<(Entry, [u8; 32])>, Vec<[u8; 32]>);

fn read_way(mut bytes: &[u8]) -> Result<Way, Refused> {
    let z = take(&mut bytes)?;
    let siblings = take(&mut bytes)?;
    if !bytes.is_empty() || siblings.len() % 32 != 0 || siblings.len() / 32 > MAX_DEPTH {
        return Err(Refused::Malformed);
    }
    let z = if z.is_empty() { None } else { Some((Entry::parse(z)?, leaf(z))) };
    Ok((z, siblings.as_chunks::<32>().0.to_vec()))
}

fn holds(root: &[u8; 32], key: &[u8; 32], start: [u8; 32], siblings: &[[u8; 32]]) -> Result<(), Refused> {
    let top = siblings.iter().enumerate().rev().fold(start, |h, (depth, sibling)| if bit(key, depth) == 0 { node(&h, sibling) } else { node(sibling, &h) });
    if top == *root {
        Ok(())
    } else {
        Err(Refused::Way)
    }
}

pub fn check_path(root: &[u8; 32], key: &[u8; 32], way: &[u8]) -> Result<Entry, Refused> {
    let (z, siblings) = read_way(way)?;
    let (entry, start) = z.ok_or(Refused::Way)?;
    if entry.key() != *key {
        return Err(Refused::OtherKey);
    }
    holds(root, key, start, &siblings)?;
    Ok(entry)
}

pub fn check_absent(root: &[u8; 32], key: &[u8; 32], way: &[u8]) -> Result<(), Refused> {
    let (z, siblings) = read_way(way)?;
    let start = match z {
        None => empty(),
        Some((entry, start)) => {
            let alone = entry.key();
            if alone == *key {
                return Err(Refused::Present);
            }
            if (0..siblings.len()).any(|depth| bit(&alone, depth) != bit(key, depth)) {
                return Err(Refused::Way);
            }
            start
        }
    };
    holds(root, key, start, &siblings)
}

fn against(manifest: &Manifest, entries: Vec<Entry>) -> Result<Vec<Entry>, Refused> {
    let leaves = leaves(&entries)?;
    if leaves.len() as u64 != manifest.count {
        return Err(Refused::Count);
    }
    if subtree(&leaves, 0) != manifest.root {
        return Err(Refused::Root);
    }
    Ok(entries)
}

fn parsed(list: &[Vec<u8>]) -> Result<Vec<Entry>, Refused> {
    list.iter().map(|bytes| Entry::parse(bytes)).collect()
}

/// A whole list against the manifest the device accepted.
pub fn read_list(manifest: &Manifest, list: &[Vec<u8>]) -> Result<Vec<Entry>, Refused> {
    against(manifest, parsed(list)?)
}

/// The answer to a delta asked since the kept list's `mepoch` p: the delta, or, when a rebuild above
/// p came between, the whole list marked so, which replaces the kept list and is never merged into
/// it (SPEC §15.8.2 "A delta across a rebuild", backlog 0.173 (d), 0.358).
#[derive(Clone, Copy, Debug)]
pub enum Answer<'a> {
    Delta(&'a [Vec<u8>]),
    Whole(&'a [Vec<u8>]),
}

/// The `mepoch` to ask the delta since, for a device keeping the list of `kept` that accepted
/// `accepted`; `None` asks for the whole list, which a device keeping none, or seeing s change, does
/// (SPEC §15.8.2 "A delta across a rebuild", backlog 0.358).
pub fn delta_since(kept: Option<&Manifest>, accepted: &Manifest) -> Option<u64> {
    kept.filter(|kept| kept.s == accepted.s).map(|kept| kept.mepoch)
}

/// The answer applied to `kept`, against the manifest the device accepted.
pub fn apply_delta(kept: &[Entry], answer: Answer, manifest: &Manifest) -> Result<Vec<Entry>, Refused> {
    let delta = match answer {
        Answer::Whole(list) => return read_list(manifest, list),
        Answer::Delta(delta) => delta,
    };
    let changed = parsed(delta)?;
    ascending(changed.iter().map(Entry::key))?;
    let mut next: BTreeMap<[u8; 32], Entry> = kept.iter().map(|entry| (entry.key(), entry.clone())).collect();
    next.extend(changed.into_iter().map(|entry| (entry.key(), entry)));
    against(manifest, next.into_values().collect())
}

/// The entry list a device keeps (F2a plan 2g, backlog 0.171), with the hash of every subtree, so
/// that a delta or a local write rehashes only the ways it changes: O((missed + k) log count), the
/// root and the refusals of [`root`], [`read_list`] and [`apply_delta`], which stay the reference.
pub struct Tree {
    top: Node,
    count: u64,
}

static EMPTY: LazyLock<[u8; 32]> = LazyLock::new(empty);

enum Node {
    Empty,
    Leaf { key: [u8; 32], entry: Entry, hash: [u8; 32] },
    Inner { hash: [u8; 32], left: Box<Node>, right: Box<Node> },
}

impl Node {
    fn hash(&self) -> [u8; 32] {
        match self {
            Node::Empty => *EMPTY,
            Node::Leaf { hash, .. } | Node::Inner { hash, .. } => *hash,
        }
    }

    fn leaf(key: [u8; 32], entry: Entry) -> Node {
        Node::Leaf { key, hash: leaf(&entry.bytes()), entry }
    }

    fn inner(left: Node, right: Node) -> Node {
        Node::Inner { hash: node(&left.hash(), &right.hash()), left: Box::new(left), right: Box::new(right) }
    }

    fn built(items: &[([u8; 32], Entry)], depth: usize) -> Node {
        match items {
            [] => Node::Empty,
            [(key, entry)] => Node::leaf(*key, entry.clone()),
            _ => {
                let split = items.partition_point(|(key, _)| bit(key, depth) == 0);
                Node::inner(Node::built(&items[..split], depth + 1), Node::built(&items[split..], depth + 1))
            }
        }
    }

    fn split(held: Node, held_key: &[u8; 32], new: Node, new_key: &[u8; 32], depth: usize) -> Node {
        match (bit(held_key, depth), bit(new_key, depth)) {
            (0, 1) => Node::inner(held, new),
            (1, 0) => Node::inner(new, held),
            (0, _) => Node::inner(Node::split(held, held_key, new, new_key, depth + 1), Node::Empty),
            _ => Node::inner(Node::Empty, Node::split(held, held_key, new, new_key, depth + 1)),
        }
    }

    fn put(&mut self, key: [u8; 32], entry: Entry, depth: usize) -> Option<Entry> {
        match self {
            Node::Empty => {
                *self = Node::leaf(key, entry);
                None
            }
            Node::Leaf { key: held, entry: old, hash } if *held == key => {
                *hash = leaf(&entry.bytes());
                Some(std::mem::replace(old, entry))
            }
            Node::Leaf { key: held, .. } => {
                let held_key = *held;
                let held = std::mem::replace(self, Node::Empty);
                *self = Node::split(held, &held_key, Node::leaf(key, entry), &key, depth);
                None
            }
            Node::Inner { hash, left, right } => {
                let old = if bit(&key, depth) == 0 { left.put(key, entry, depth + 1) } else { right.put(key, entry, depth + 1) };
                *hash = node(&left.hash(), &right.hash());
                old
            }
        }
    }

    fn remove(&mut self, key: &[u8; 32], depth: usize) -> Option<Entry> {
        match self {
            Node::Leaf { key: held, .. } if held == key => match std::mem::replace(self, Node::Empty) {
                Node::Leaf { entry, .. } => Some(entry),
                _ => None,
            },
            Node::Empty | Node::Leaf { .. } => None,
            Node::Inner { hash, left, right } => {
                let removed = if bit(key, depth) == 0 { left.remove(key, depth + 1) } else { right.remove(key, depth + 1) };
                if removed.is_some() {
                    match (&mut **left, &mut **right) {
                        (alone @ Node::Leaf { .. }, Node::Empty) | (Node::Empty, alone @ Node::Leaf { .. }) => {
                            let alone = std::mem::replace(alone, Node::Empty);
                            *self = alone;
                        }
                        _ => *hash = node(&left.hash(), &right.hash()),
                    }
                }
                removed
            }
        }
    }

    fn walk(&self, out: &mut Vec<Entry>) {
        match self {
            Node::Empty => {}
            Node::Leaf { entry, .. } => out.push(entry.clone()),
            Node::Inner { left, right, .. } => {
                left.walk(out);
                right.walk(out);
            }
        }
    }
}

impl Tree {
    /// As [`root`], the entries strictly ascending by `key`.
    pub fn new(entries: &[Entry]) -> Result<Tree, Refused> {
        let items: Vec<([u8; 32], Entry)> = entries.iter().map(|entry| (entry.key(), entry.clone())).collect();
        ascending(items.iter().map(|(key, _)| *key))?;
        Ok(Tree { top: Node::built(&items, 0), count: items.len() as u64 })
    }

    pub fn read_list(manifest: &Manifest, list: &[Vec<u8>]) -> Result<Tree, Refused> {
        let tree = Tree::new(&parsed(list)?)?;
        tree.against(manifest)?;
        Ok(tree)
    }

    fn against(&self, manifest: &Manifest) -> Result<(), Refused> {
        if self.count != manifest.count {
            return Err(Refused::Count);
        }
        if self.root() != manifest.root {
            return Err(Refused::Root);
        }
        Ok(())
    }

    pub fn root(&self) -> [u8; 32] {
        self.top.hash()
    }

    pub fn count(&self) -> u64 {
        self.count
    }

    pub fn entries(&self) -> Vec<Entry> {
        let mut out = Vec::new();
        self.top.walk(&mut out);
        out
    }

    fn put_at(&mut self, key: [u8; 32], entry: Entry) -> Option<Entry> {
        let old = self.top.put(key, entry, 0);
        self.count += u64::from(old.is_none());
        old
    }

    pub fn put(&mut self, entry: Entry) -> Option<Entry> {
        self.put_at(entry.key(), entry)
    }

    pub fn remove(&mut self, key: &[u8; 32]) -> Option<Entry> {
        let old = self.top.remove(key, 0);
        self.count -= u64::from(old.is_some());
        old
    }

    /// A refused answer leaves the tree as it was.
    pub fn apply_delta(&mut self, answer: Answer, manifest: &Manifest) -> Result<(), Refused> {
        let delta = match answer {
            Answer::Whole(list) => {
                *self = Tree::read_list(manifest, list)?;
                return Ok(());
            }
            Answer::Delta(delta) => delta,
        };
        let changed = parsed(delta)?;
        let keys: Vec<[u8; 32]> = changed.iter().map(Entry::key).collect();
        ascending(keys.iter().copied())?;
        let undo: Vec<([u8; 32], Option<Entry>)> = keys.into_iter().zip(changed).map(|(key, entry)| (key, self.put_at(key, entry))).collect();
        let checked = self.against(manifest);
        if checked.is_err() {
            for (key, old) in undo.into_iter().rev() {
                match old {
                    Some(old) => self.put_at(key, old),
                    None => self.remove(&key),
                };
            }
        }
        checked
    }
}

impl Manifest {
    pub fn bytes(&self) -> Vec<u8> {
        let fields: [&[u8]; 8] = [MANIFEST_LABEL, self.project.as_bytes(), &self.epoch.to_be_bytes(), &self.s.to_be_bytes(), &self.mepoch.to_be_bytes(), &self.count.to_be_bytes(), &self.root, &self.ext];
        let mut out = Vec::new();
        for field in fields {
            push_field(&mut out, field);
        }
        out
    }

    pub fn mac(&self, epoch_key: &[u8; 32]) -> [u8; 32] {
        hmac(&k_manifest(epoch_key), &self.bytes())
    }
}

/// SPEC §15.8.2. The `ext` flags are read only after the MAC and the pin hold, so that only a key
/// holder's map turns a refusal into "update the app" (backlog 37.48 (a)); this build understands
/// types 1 to 3 (backlog 0.222 (c)), whose form it checks with the rest. `floor` is the one [`Refused::Newer`] gave: a served manifest is
/// checked against the higher of it and `pinned`, and an accepted one ends the update state
/// (backlog 37.62 (a)).
pub fn check_manifest(pinned: Option<Pin>, floor: Option<Pin>, project: Uuid, current_epoch: u32, current_key: &[u8; 32], manifest: &Manifest, mac: &[u8; 32]) -> Result<Checked, Refused> {
    well_formed(project, manifest)?;
    match manifest.epoch.cmp(&current_epoch) {
        Ordering::Greater => return Ok(Checked::Wait),
        Ordering::Less => return Err(Refused::Epoch),
        Ordering::Equal => {}
    }
    accepted(pinned, floor, current_key, manifest, mac)
}

/// SPEC §15.8.2 "The window after a self-heal", backlog 0.210 (viii), 0.212: a manifest
/// [`check_manifest`] refused as below the device's current epoch is the anchor while `open`,
/// `Roster::anchors` for its epoch and its s, below the F2b floor `Roster::anchors_uncounted`
/// (backlog 0.253 (b)), holds. Checked then under `key`, the key of its
/// epoch, as [`check_manifest`] checks one at the current epoch, or, when the device lacks that
/// key, [`Checked::Window`] unless its pair is below the higher of the pin and the floor, or at it
/// with another `mac`: a rebuild writes no rotation entry, so only the pin bounds the anchor once
/// one landed. Any other stays refused. Accepted under `key` by a device holding the current key,
/// it is a bridge's acceptance, which asks for no listed row's key: a rebuild carries the rows it
/// cannot open (backlog 0.229 (b)). Below `live`, the keyring head's (the current epoch without
/// a keyring), it is refused too: an uncounted switch over it may be a withheld removal (SPEC
/// §15.8.2 "Switch, then rebuild", backlog 0.296 (c), 0.317).
#[allow(clippy::too_many_arguments)]
pub fn check_anchor(pinned: Option<Pin>, floor: Option<Pin>, project: Uuid, current_epoch: u32, live: Option<u32>, key: Option<&[u8; 32]>, manifest: &Manifest, mac: &[u8; 32], open: bool) -> Result<Checked, Refused> {
    well_formed(project, manifest)?;
    if manifest.epoch >= current_epoch || manifest.epoch < live.unwrap_or(current_epoch) || !open {
        return Err(Refused::Epoch);
    }
    match key {
        Some(key) => accepted(pinned, floor, key, manifest, mac),
        None => against_pin(pinned, floor, Pin { epoch: manifest.epoch, mepoch: manifest.mepoch, mac: *mac, ext: manifest.ext.clone() }).map(|_| Checked::Window),
    }
}

/// SPEC §15.8.2: a manifest served with rows the device's current key does not open, checked
/// without a key against the higher of the pin and the floor: below it, or at it with another
/// `mac`, refused, since no key change brings a pair below the pin back; else [`Checked::Wait`]
/// until the device follows the key change.
pub fn check_unopened(pinned: Option<Pin>, floor: Option<Pin>, project: Uuid, manifest: &Manifest, mac: &[u8; 32]) -> Result<Checked, Refused> {
    well_formed(project, manifest)?;
    against_pin(pinned, floor, Pin { epoch: manifest.epoch, mepoch: manifest.mepoch, mac: *mac, ext: manifest.ext.clone() }).map(|_| Checked::Wait)
}

fn well_formed(project: Uuid, manifest: &Manifest) -> Result<(), Refused> {
    if manifest.epoch > MAX_EPOCH || manifest.s > manifest.epoch || !(1..=MAX_REV).contains(&manifest.mepoch) || Provisional::read(&manifest.ext, manifest.epoch, manifest.s).is_err() {
        return Err(Refused::Malformed);
    }
    if manifest.project != project {
        return Err(Refused::Project);
    }
    Ok(())
}

/// The served pair against the higher of the pin and the floor, which needs no key.
fn against_pin(pinned: Option<Pin>, floor: Option<Pin>, served: Pin) -> Result<Checked, Refused> {
    let held = pinned.into_iter().chain(floor).max_by_key(|pin| (pin.epoch, pin.mepoch));
    match held.map(|pinned| ((served.epoch, served.mepoch).cmp(&(pinned.epoch, pinned.mepoch)), served.mac == pinned.mac)) {
        None | Some((Ordering::Greater, _)) => Ok(Checked::Pin(served)),
        Some((Ordering::Less, _)) => Err(Refused::Rollback),
        Some((Ordering::Equal, true)) => Ok(Checked::Same),
        Some((Ordering::Equal, false)) => Err(Refused::Fork),
    }
}

fn accepted(pinned: Option<Pin>, floor: Option<Pin>, key: &[u8; 32], manifest: &Manifest, mac: &[u8; 32]) -> Result<Checked, Refused> {
    if !bool::from(manifest.mac(key).ct_eq(mac)) {
        return Err(Refused::Mac);
    }
    let served = Pin { epoch: manifest.epoch, mepoch: manifest.mepoch, mac: *mac, ext: manifest.ext.clone() };
    let checked = against_pin(pinned, floor, served.clone())?;
    let ext = read_ext_bytes(&manifest.ext).map_err(|_| Refused::Malformed)?;
    if effect(&ext, |ty| (PROVISIONAL..=CONFIRMED).contains(&ty)).hidden {
        return Err(Refused::Newer(served));
    }
    Ok(checked)
}

/// SPEC §15.8.2 "When the secret moves", backlog 0.172 (e), 0.198 (a): `checked` is what
/// [`check_manifest`] gave `manifest`, and `bound` the s that the counted rotation entry whose m
/// is its `e` binds (`Rotation::binds`). `Wait` passes unchecked: without K_e
/// the device neither derives S nor rebuilds (§15.10.3). `Window` passes once s is not above `e`,
/// which needs no key.
pub fn check_secret(checked: Checked, manifest: &Manifest, bound: Option<u32>) -> Result<Checked, Refused> {
    let (s, e) = (manifest.s, manifest.epoch);
    if checked == Checked::Wait {
        return Ok(checked);
    }
    if s > e {
        return Err(Refused::Malformed);
    }
    if checked == Checked::Window {
        return Ok(checked);
    }
    if bound.is_some_and(|bound| s != bound && s != e) {
        return Err(Refused::Secret);
    }
    Ok(checked)
}

pub fn on_refusal(pinned: Option<Pin>, floor: Option<Pin>, refused: Refused) -> OnRefusal {
    match (pinned, floor, refused) {
        (_, _, Refused::Newer(_)) => OnRefusal::UpdateApp,
        (_, Some(_), _) => OnRefusal::UpdateAppAndServerFault,
        (_, None, Refused::Secret) => OnRefusal::Rebuild,
        (Some(_), None, _) => OnRefusal::ServerFault,
        (None, None, _) => OnRefusal::AsWithoutManifest,
    }
}

const ANCHOR_COPY_LABEL: &[u8] = b"counted/v2/anchor-copy";
const PROVISIONAL_LABEL: &[u8] = b"counted/v2/provisional-confirm";
const CHAIN_LABEL: &[u8] = b"counted/v2/confirmed-chain";
const PROVISIONAL: u16 = 1;
const CLAIMS_AT: u16 = 2;
const CONFIRMED: u16 = 3;
const HISTORY_ANCHOR_COPY: u16 = 1;
const HISTORY_ANCHOR_CONFIRMED: u16 = 2;

pub type Record = [u8; 80];

/// A pending element of type 1 (SPEC §15.8.2 "The manifest's extension types", backlog 0.222 (c)):
/// the anchor's epoch e_A and digest, P's `e` and `mepoch`, and eid_H.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pending {
    pub anchor_epoch: u32,
    pub digest: [u8; 32],
    pub epoch: u32,
    pub mepoch: u64,
    pub history: Uuid,
}

/// Types 1 to 3 of a manifest's `ext`: the pending elements, type 2's s_claim and type 3's
/// (n, chain_n).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Provisional {
    pub pending: Vec<Pending>,
    pub claims_at: Option<u32>,
    pub confirmed: Option<(u64, [u8; 32])>,
}

fn fields(parts: &[&[u8]]) -> Vec<u8> {
    let mut out = Vec::new();
    for part in parts {
        push_field(&mut out, part);
    }
    out
}

/// The digest of an anchor's copy, its MACed bytes and its `mac`.
pub fn anchor_digest(project: Uuid, anchor: &Manifest, mac: &[u8; 32]) -> [u8; 32] {
    Sha256::digest(fields(&[ANCHOR_COPY_LABEL, project.as_bytes(), &anchor.bytes(), mac])).into()
}

pub fn k_provisional(anchor_key: &[u8; 32]) -> [u8; 32] {
    let mut key = [0u8; 32];
    Hkdf::<Sha256>::new(None, anchor_key).expand(PROVISIONAL_LABEL, &mut key).expect("32 bytes is a valid HKDF-SHA256 length");
    key
}

/// chain_n from chain_(i-1) = `from` over the records after it, in order.
pub fn chain(from: [u8; 32], records: &[Record]) -> [u8; 32] {
    records.iter().fold(from, |previous, record| Sha256::digest(fields(&[CHAIN_LABEL, &previous, record])).into())
}

fn tag(anchor_key: &[u8; 32], project: Uuid, head: &[u8], mac_p: &[u8; 32]) -> [u8; 32] {
    hmac(&k_provisional(anchor_key), &fields(&[PROVISIONAL_LABEL, project.as_bytes(), &head[4..36], &head[36..40], &head[40..48], mac_p]))
}

impl Pending {
    pub fn bytes(&self) -> [u8; 64] {
        let bytes = [&self.anchor_epoch.to_be_bytes()[..], &self.digest, &self.epoch.to_be_bytes(), &self.mepoch.to_be_bytes(), self.history.as_bytes()].concat();
        bytes.try_into().expect("64 bytes")
    }

    fn read(bytes: &[u8], e: u32) -> Result<Pending, Refused> {
        let pending = Pending {
            anchor_epoch: u32::from_be_bytes(sized(&bytes[..4])?),
            digest: sized(&bytes[4..36])?,
            epoch: u32::from_be_bytes(sized(&bytes[36..40])?),
            mepoch: u64::from_be_bytes(sized(&bytes[40..48])?),
            history: Uuid::from_bytes(sized(&bytes[48..])?),
        };
        if pending.anchor_epoch < pending.epoch && pending.epoch <= e.min(MAX_EPOCH) && (1..=MAX_REV).contains(&pending.mepoch) && !pending.history.is_nil() {
            Ok(pending)
        } else {
            Err(Refused::Malformed)
        }
    }

    /// Under `k_provisional` from K_{e_A}, binding P's `mac` and so the set the confirmer checked.
    pub fn tag(&self, anchor_key: &[u8; 32], project: Uuid, mac_p: &[u8; 32]) -> [u8; 32] {
        tag(anchor_key, project, &self.bytes(), mac_p)
    }

    pub fn record(&self, anchor_key: &[u8; 32], project: Uuid, mac_p: &[u8; 32]) -> Record {
        [&self.bytes()[..48], &self.tag(anchor_key, project, mac_p)].concat().try_into().expect("80 bytes")
    }
}

impl Provisional {
    /// Types 1 to 3 of `ext` at `e` and s, any other type left to [`effect`]; [`check_manifest`]
    /// reads them at the manifest's own e and s.
    pub fn read(ext: &[u8], e: u32, s: u32) -> Result<Provisional, Refused> {
        let mut out = Provisional::default();
        for entry in read_ext_bytes(ext).map_err(|_| Refused::Malformed)? {
            let value = &entry.value;
            match (entry.ty, entry.flags) {
                (PROVISIONAL, 2) if !value.is_empty() && value.len() % 64 == 0 => {
                    out.pending = value.as_chunks::<64>().0.iter().map(|bytes| Pending::read(bytes, e)).collect::<Result<_, _>>()?;
                    if out.pending.windows(2).any(|pair| pair[0].anchor_epoch >= pair[1].anchor_epoch) {
                        return Err(Refused::Malformed);
                    }
                }
                (CLAIMS_AT, 2) if value.len() == 4 => {
                    let s_claim = u32::from_be_bytes(sized(value)?);
                    if s_claim > s.min(MAX_EPOCH) {
                        return Err(Refused::Malformed);
                    }
                    out.claims_at = Some(s_claim);
                }
                (CONFIRMED, 0) if value.len() == 40 => {
                    let n = u64::from_be_bytes(sized(&value[..8])?);
                    if !(1..=MAX_REV).contains(&n) {
                        return Err(Refused::Malformed);
                    }
                    out.confirmed = Some((n, sized(&value[8..])?));
                }
                (PROVISIONAL..=CONFIRMED, _) => return Err(Refused::Malformed),
                _ => {}
            }
        }
        Ok(out)
    }

    pub fn entries(&self) -> Vec<ExtEntry> {
        let mut out = Vec::new();
        if !self.pending.is_empty() {
            out.push(ExtEntry { ty: PROVISIONAL, flags: 2, value: self.pending.iter().flat_map(Pending::bytes).collect() });
        }
        if let Some(s_claim) = self.claims_at {
            out.push(ExtEntry { ty: CLAIMS_AT, flags: 2, value: s_claim.to_be_bytes().to_vec() });
        }
        if let Some((n, chain_n)) = self.confirmed {
            out.push(ExtEntry { ty: CONFIRMED, flags: 0, value: [&n.to_be_bytes()[..], &chain_n].concat() });
        }
        out
    }

    /// A bridge's confirmation: the elements the records name dropped from type 1, the records in
    /// their type-1 order extending type 3's chain. Type 2 is the caller's, dropped when it
    /// restages every claim.
    pub fn confirm(&self, records: &[Record]) -> Result<Provisional, Refused> {
        let mut pending = self.pending.iter();
        let mut kept = Vec::new();
        for record in records {
            loop {
                match pending.next() {
                    Some(element) if element.bytes()[..48] == record[..48] => break,
                    Some(element) => kept.push(*element),
                    None => return Err(Refused::Malformed),
                }
            }
        }
        kept.extend(pending);
        let (n, from) = self.confirmed.unwrap_or((0, [0; 32]));
        let n = n + records.len() as u64;
        if records.is_empty() || n > MAX_REV {
            return Err(Refused::Malformed);
        }
        Ok(Provisional { pending: kept, claims_at: self.claims_at, confirmed: Some((n, chain(from, records))) })
    }
}

/// A reader holding K_{e_A} checks each record's tag at its first sight; a failure is "the server
/// or the confirmer".
pub fn check_record(anchor_key: &[u8; 32], project: Uuid, record: &Record, mac_p: &[u8; 32]) -> Result<(), Refused> {
    if bool::from(tag(anchor_key, project, record, mac_p).ct_eq(&record[48..])) {
        Ok(())
    } else {
        Err(Refused::Tag)
    }
}

/// A served manifest against the one `pinned`: every pinned element kept byte for byte or its
/// record among those after the pinned type 3's n-th, which must reach the served chain_n from the
/// pinned one; `records` is every record served from the first, as for [`check_copy`]. A server
/// fault otherwise.
pub fn check_kept(pinned: &Pin, served: &Manifest, records: &[Record]) -> Result<(), Refused> {
    let kept = Provisional::read(&pinned.ext, pinned.epoch, pinned.epoch)?;
    let now = Provisional::read(&served.ext, served.epoch, served.epoch)?;
    let (n, from) = kept.confirmed.unwrap_or((0, [0; 32]));
    let Some(after) = usize::try_from(n).ok().and_then(|n| records.get(n..)) else { return Err(Refused::Dropped) };
    let reached = match now.confirmed {
        Some((n_now, chain_now)) => n_now == records.len() as u64 && chain(from, after) == chain_now,
        None => kept.confirmed.is_none() && records.is_empty(),
    };
    let held = kept.pending.iter().all(|element| now.pending.contains(element) || after.iter().any(|record| record[..48] == element.bytes()[..48]));
    if reached && held {
        Ok(())
    } else {
        Err(Refused::Dropped)
    }
}

/// A device that keeps an entry list takes no provisional set below it: no entry left out, none
/// below its kept `rev`.
pub fn check_not_below(kept: &[Entry], served: &[Entry]) -> Result<(), Refused> {
    let served: BTreeMap<[u8; 32], &Entry> = served.iter().map(|entry| (entry.key(), entry)).collect();
    if kept.iter().all(|entry| served.get(&entry.key()).is_some_and(|now| now.rev >= entry.rev)) {
        Ok(())
    } else {
        Err(Refused::Rollback)
    }
}

fn carried(held: &Pin, digest: &[u8; 32], records: &[Record]) -> bool {
    let Ok(kept) = Provisional::read(&held.ext, held.epoch, held.epoch) else { return false };
    let chained = |(n, chain_n): (u64, [u8; 32])| {
        usize::try_from(n).ok().and_then(|n| records.get(..n)).is_some_and(|records| chain([0; 32], records) == chain_n && records.iter().any(|record| record[4..36] == digest[..]))
    };
    kept.pending.iter().any(|element| element.digest == *digest) || kept.confirmed.is_some_and(chained)
}

/// SPEC §15.8.2 "The check of the anchor's copy" (backlog 0.237, 0.247): the copy hashes to the
/// element's digest, its `mac` verifies under K_{e_A}, and its pair stands against the pin and the
/// floor, each compared only at e_A: one below bounds nothing, one above is a rollback unless the
/// manifest it came from carried this copy, in its type 1 or in a record its type 3 chains, from
/// `records`, every record served from the first.
#[allow(clippy::too_many_arguments)]
pub fn check_copy(project: Uuid, anchor_key: &[u8; 32], pending: &Pending, copy: &Manifest, copy_mac: &[u8; 32], pinned: Option<&Pin>, floor: Option<&Pin>, records: &[Record]) -> Result<(), Refused> {
    well_formed(project, copy)?;
    if copy.epoch != pending.anchor_epoch || anchor_digest(project, copy, copy_mac) != pending.digest {
        return Err(Refused::Digest);
    }
    if !bool::from(copy.mac(anchor_key).ct_eq(copy_mac)) {
        return Err(Refused::Mac);
    }
    let served = Pin { epoch: copy.epoch, mepoch: copy.mepoch, mac: *copy_mac, ext: copy.ext.clone() };
    for held in pinned.into_iter().chain(floor) {
        match held.epoch.cmp(&copy.epoch) {
            Ordering::Less => {}
            Ordering::Equal => {
                against_pin(Some(held.clone()), None, served.clone())?;
            }
            Ordering::Greater if carried(held, &pending.digest, records) => {}
            Ordering::Greater => return Err(Refused::Rollback),
        }
    }
    Ok(())
}

/// What a bridge read for a row of the anchor's list: `Row`, the version hash it opened, checked
/// here against the anchor's entry; `Verified`, one the carried-chain check (backlog 0.223 (b))
/// already verified against the anchor's carried entry, checked against P's alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Served {
    Row([u8; 32]),
    Verified([u8; 32]),
}

/// A bridge's check of the kept lists: each against its manifest's `count` and `root`, and P's
/// mirroring the anchor's key for key and `rev` for `rev`, each entry carried under P's `k_entry`
/// or MACed again over the version hash `served` gives for its row under both secrets; but for
/// `written`, the rows P's request writes, its history row included, each present in P at a `rev`
/// not below the anchor's, and `readdressed`, the old and new keys of the rows it re-addressed
/// when its writer restaged every claim.
pub fn check_mirror(anchor: (&Manifest, &[Vec<u8>]), set: (&Manifest, &[Vec<u8>]), written: &[[u8; 32]], readdressed: &[[u8; 32]], k_entries: (&[u8; 32], &[u8; 32]), served: impl Fn(&Entry) -> Option<Served>) -> Result<(), Refused> {
    let kept: BTreeMap<[u8; 32], Entry> = read_list(anchor.0, anchor.1)?.into_iter().map(|entry| (entry.key(), entry)).collect();
    let mirrored: BTreeMap<[u8; 32], Entry> = read_list(set.0, set.1)?.into_iter().map(|entry| (entry.key(), entry)).collect();
    let (k_anchor, k_set) = k_entries;
    let maced = |entry: &Entry, now: &Entry| {
        now.mac == carried_mac(k_set, &entry.bytes())
            || match served(entry) {
                Some(Served::Row(hash)) => entry.mac == entry_mac(k_anchor, &hash) && now.mac == entry_mac(k_set, &hash),
                Some(Served::Verified(hash)) => now.mac == entry_mac(k_set, &hash),
                None => false,
            }
    };
    let held = kept.iter().all(|(key, entry)| match mirrored.get(key) {
        None => readdressed.contains(key),
        Some(now) if written.contains(key) => now.rev >= entry.rev,
        Some(now) => now.rev == entry.rev && now.fmt == entry.fmt && maced(entry, now),
    });
    let added = mirrored.keys().all(|key| kept.contains_key(key) || written.contains(key) || readdressed.contains(key));
    if held && added {
        Ok(())
    } else {
        Err(Refused::Mirror)
    }
}

/// A provisional set as its writer builds it: P, its `mac` under K_c, its list and the element it
/// appends to type 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Set {
    pub manifest: Manifest,
    pub mac: [u8; 32],
    pub list: Vec<Entry>,
    pub pending: Pending,
}

/// SPEC §15.8.2 "A provisional re-anchor after T" (backlog 0.210 (ii'), 0.222 (c)): the set a device
/// that holds K_c and is no bridge writes at `epoch` c over the anchor as served, its bytes, `mac`
/// and list, after T or in its self-heal's commit, there at once when its
/// notice names the signer of the anchor's key change (backlog 0.252 (b), `Roster::heal_commit`).
/// The anchor must be `project`'s, not below the higher of the pin and the floor in `held`, and
/// carry no type outside 1 to 3 that would make a reader write nothing (backlog 0.293, 0.313).
/// `mepoch` is one above the anchor's; `ext` keeps the stored types and appends to type 1 the element
/// naming the anchor, c, that `mepoch` and eid_H `history`, type 2 the stored one or else the anchor's s,
/// none when `restaged` names the secrets its request restaged every claim from and to
/// (`v2_claims::restage`, backlog 0.228 (d)): from S of the key of that s, which `epoch_keys` gives by
/// epoch, to S of K_c, else `Claims`.
/// The list mirrors the anchor's key for key and `rev` for `rev`: a row `opened` gives with its
/// version hash, checked by the caller (§15.4.1) and not below its pinned list, MACed again under
/// P's `k_entry`, from K_c as P's s is c, once its slot, ids, `rev` and `fmt` are its entry's, any
/// other carried; `written`, the rows the request writes, the history row eid_H among them, in place
/// of the anchor's, none below the anchor's `rev`. `epoch_key` is K_c.
#[allow(clippy::too_many_arguments)]
pub fn provisional_set(project: Uuid, held: (Option<Pin>, Option<Pin>), anchor: (&Manifest, &[u8; 32], &[Vec<u8>]), restaged: Option<(&Claims, &Claims)>, epoch_keys: impl Fn(u32) -> Option<[u8; 32]>, epoch: u32, epoch_key: &[u8; 32], history: Uuid, written: &[Entry], opened: impl Fn(&Entry) -> Option<(Row<'static>, [u8; 32])>) -> Result<Set, Refused> {
    let (anchor, anchor_mac, served) = anchor;
    let k_entry = k_entry(&manifest_secret(epoch_key));
    well_formed(project, anchor)?;
    let (pinned, floor) = held;
    against_pin(pinned, floor, Pin { epoch: anchor.epoch, mepoch: anchor.mepoch, mac: *anchor_mac, ext: anchor.ext.clone() })?;
    let stored_ext = read_ext_bytes(&anchor.ext).map_err(|_| Refused::Malformed)?;
    let unknown = effect(&stored_ext, |ty| (PROVISIONAL..=CONFIRMED).contains(&ty));
    if unknown.read_only || unknown.hidden {
        return Err(Refused::Malformed);
    }
    let stored = Provisional::read(&anchor.ext, anchor.epoch, anchor.s)?;
    if !written.iter().any(|entry| entry.slot == "history" && entry.id == Some(Id::Entity(history))) {
        return Err(Refused::Entries);
    }
    let mepoch = anchor.mepoch.checked_add(1).ok_or(Refused::Malformed)?;
    let pending = Pending { anchor_epoch: anchor.epoch, digest: anchor_digest(anchor.project, anchor, anchor_mac), epoch, mepoch, history };
    let claims_s = stored.claims_at.unwrap_or(anchor.s);
    if let Some((from, to)) = restaged {
        if epoch_keys(claims_s).map(|k_s| manifest_secret(&k_s)) != Some(from.secret) || to.secret != manifest_secret(epoch_key) {
            return Err(Refused::Claims);
        }
    }
    let claims_at = if restaged.is_some() { None } else { Some(claims_s) };
    let mut types = Provisional { claims_at, ..stored };
    types.pending.push(pending);
    let mut ext: Vec<ExtEntry> = stored_ext.into_iter().filter(|entry| !(PROVISIONAL..=CONFIRMED).contains(&entry.ty)).collect();
    ext.extend(types.entries());
    ext.sort_by_key(|entry| entry.ty);
    let ext = ext_bytes(&ext).map_err(|_| Refused::Malformed)?;
    Provisional::read(&ext, epoch, epoch)?;
    let mut list = BTreeMap::new();
    for entry in read_list(anchor, served)? {
        let mirrored = match opened(&entry) {
            Some((row, hash)) if key(row.slot, row.id) == entry.key() && row.rev == entry.rev && row.fmt == entry.fmt => Entry { mac: entry_mac(&k_entry, &hash), ..entry },
            Some(_) => return Err(Refused::Row),
            None => Entry::carried(&k_entry, &entry.bytes())?,
        };
        list.insert(mirrored.key(), mirrored);
    }
    for entry in written {
        if list.get(&entry.key()).is_some_and(|mirrored: &Entry| entry.rev < mirrored.rev) {
            return Err(Refused::Mirror);
        }
        list.insert(entry.key(), entry.clone());
    }
    let list: Vec<Entry> = list.into_values().collect();
    let manifest = Manifest { project: anchor.project, epoch, s: epoch, mepoch, count: list.len() as u64, root: root(&list)?, ext };
    Ok(Set { mac: manifest.mac(epoch_key), manifest, list, pending })
}

/// An entry a carried one binds, as the server stores and serves it with the row, and the s of the
/// secret whose `k_entry` MACed it (SPEC §15.8.2 "A row it cannot open is carried").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub s: u32,
    pub entry: Vec<u8>,
}

/// The (E, A) of a membership row the reader opened, and the S of each epoch it holds (SPEC
/// §15.8.2 "The reader's check", backlog 0.307 (a'), 0.330 (b)).
#[derive(Clone, Copy, Debug)]
pub struct Owner<'a> {
    pub project: Uuid,
    pub participant: Uuid,
    pub account: Uuid,
    pub held: &'a [(u32, [u8; 32])],
}

/// What [`check_carried`] verified: the row's version hash as [`Served::Verified`], the epochs of
/// its carries, each once, the s under which each carried link's MAC held, and how the entry the
/// chain ends at held.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Carried {
    pub served: Served,
    pub carries: Vec<u32>,
    pub held: Held,
}

/// How an opened row's entry held (SPEC §15.8.2): `Version`, its MAC over the row's version hash;
/// `Sealed`, as a sealed entry over the bytes served (backlog 0.331 (d)), which is no manifest
/// anchor (§15.4.1), its writer never having opened the row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    Version,
    Sealed,
}

/// The reader's check of a carried row it opened (SPEC §15.8.2, backlog 0.223 (b)): `listed`, the
/// entry the manifest at secret `s` lists, binds the chain's first link as served, each link the next
/// with its slot, ids, `rev` and `fmt`, and the last is the entry `row` was written under, its MAC
/// over `version_hash` or, a sealed entry, over the bytes `stored` ([`check_opened`], backlog 0.331
/// (d)). In the three membership slots two adjacent links may differ in `addr`, each
/// then the address of `owner`'s (E, A) under the S of an epoch it holds at or below that link's s
/// (backlog 0.307 (a'), 0.330 (b)). An empty chain is no carry: `listed` then holds only as a sealed entry. A failure is [`Refused::Unreadable`], which for
/// a resealed set-aside row the caller reports as "the server or the resealer" (§15.10.6).
#[allow(clippy::too_many_arguments)]
pub fn check_carried(listed: &Entry, s: u32, chain: &[Link], k_entry: impl Fn(u32) -> Option<[u8; 32]>, owner: Option<&Owner>, row: &Row, version_hash: &[u8; 32], stored: &Stored) -> Result<Carried, Refused> {
    let Some((_, carrying)) = chain.split_last() else {
        let k = k_entry(s).ok_or(Refused::Unreadable)?;
        return match check_opened(&k, Some(listed), row, version_hash, stored) {
            Ok(Held::Sealed) => Ok(Carried { served: Served::Verified(*version_hash), carries: vec![], held: Held::Sealed }),
            _ => Err(Refused::Unreadable),
        };
    };
    let (written, written_s) = chain
        .iter()
        .try_fold((listed.clone(), s), |(entry, s), link| {
            let k = k_entry(s).ok_or(Refused::Unreadable)?;
            let next = Entry::parse(&link.entry)?;
            let readdressed = || MEMBERSHIP_SLOTS.contains(&entry.slot) && Entry { mac: entry.mac, id: entry.id, ..next.clone() } == entry && addressed(owner, &entry, s) && addressed(owner, &next, link.s);
            let binds = bool::from(entry.mac.ct_eq(&carried_mac(&k, &link.entry))) && (Entry { mac: entry.mac, ..next.clone() } == entry || readdressed());
            if binds {
                Ok((next, link.s))
            } else {
                Err(Refused::Unreadable)
            }
        })
        .map_err(|_| Refused::Unreadable)?;
    let k = k_entry(written_s).ok_or(Refused::Unreadable)?;
    if written.key() != key(row.slot, row.id) {
        return Err(Refused::Unreadable);
    }
    let held = check_opened(&k, Some(&written), row, version_hash, stored).map_err(|_| Refused::Unreadable)?;
    let mut carries = vec![];
    for c in std::iter::once(s).chain(carrying.iter().map(|link| link.s)) {
        if !carries.contains(&c) {
            carries.push(c);
        }
    }
    Ok(Carried { served: Served::Verified(*version_hash), carries, held })
}

fn addressed(owner: Option<&Owner>, entry: &Entry, s: u32) -> bool {
    let (Some(owner), Some(Id::Addr(addr))) = (owner, entry.id) else { return false };
    owner.held.iter().any(|(epoch, secret)| *epoch <= s && Claims { secret: *secret }.addr(owner.project, owner.participant, owner.account) == addr)
}

/// The carries a reader that opened a carried row at `epoch` reports as "the server or the
/// rebuilder" (SPEC §15.8.2 "The report", backlog 0.223 (b)): those of `carried` whose head, by
/// `lists_key` (`Keyring::lists_key`, through the keyring's own heads), lists `epoch` as a key.
pub fn reported_carries(carried: &Carried, epoch: u32, lists_key: impl Fn(u32, u32) -> Option<bool>) -> Vec<u32> {
    carried.carries.iter().copied().filter(|c| lists_key(*c, epoch) == Some(true)).collect()
}

/// A listed row a reader holds, as served: `opened`, the version hash when it opens the row; `epoch`,
/// the epoch the row is at, which each carry is judged at.
pub struct ServedRow<'a> {
    pub row: Row<'a>,
    pub epoch: u32,
    pub opened: Option<[u8; 32]>,
    pub stored: Stored<'a>,
}

/// What a reader does with a listed row: `Read`, with the carries it reports as "the server or the
/// rebuilder"; `Unreadable`, shown as such and no fault; `Resealer`, a resealed row whose chain does not
/// hold, reported as "the server or the resealer" and read only through its kept copy (SPEC §15.10.6);
/// `Fault`, the server fault of "Rows against entries".
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RowRead {
    Read { held: Held, reported: Vec<u32> },
    Resealer,
    Unreadable,
    Fault,
}

/// The served chain as `Link`s, `None` when malformed: empty, a `b64` that is not canonical or an
/// s out of range (SPEC §15.8.2 "The chain served with a carried row").
pub fn served_chain(links: &[shared::ServedLink]) -> Option<Vec<Link>> {
    if links.is_empty() {
        return None;
    }
    links
        .iter()
        .map(|link| {
            let entry = STANDARD.decode(&link.entry).ok().filter(|bytes| STANDARD.encode(bytes) == link.entry)?;
            let s = u32::try_from(link.s).ok().filter(|s| *s <= MAX_EPOCH)?;
            Some(Link { s, entry })
        })
        .collect()
}

/// The reader's check of one listed row (SPEC §15.8.2 "Rows against entries", "The chain served with
/// a carried row", backlog 0.272, 0.589 (a)) against `listed`, the entry the accepted list at secret
/// `s` holds under the row's `key`. A row above its chain's last s was resealed: with no kept copy
/// served, each carry at or below its epoch is reported (the copy's judgment is backlog 0.312's).
#[allow(clippy::too_many_arguments)]
pub fn read_row(listed: Option<&Entry>, s: u32, served: &ServedRow, chain: Option<&[shared::ServedLink]>, k_entry: impl Fn(u32) -> Option<[u8; 32]>, owner: Option<&Owner>, lists_key: impl Fn(u32, u32) -> Option<bool>) -> RowRead {
    let ServedRow { row, epoch, opened, stored } = served;
    let Some(listed) = listed.filter(|entry| entry.key() == key(row.slot, row.id) && entry.rev == row.rev && entry.fmt == row.fmt) else {
        return RowRead::Fault;
    };
    let (Some(hash), Some(k)) = (opened, k_entry(s)) else {
        return RowRead::Unreadable;
    };
    if let Ok(held) = check_opened(&k, Some(listed), row, hash, stored) {
        return RowRead::Read { held, reported: vec![] };
    }
    let Some(links) = chain.and_then(served_chain) else {
        return RowRead::Unreadable;
    };
    let resealed = links.last().is_some_and(|last| *epoch > last.s);
    match check_carried(listed, s, &links, k_entry, owner, row, hash, stored) {
        Ok(carried) if resealed => RowRead::Read { held: carried.held, reported: carried.carries.iter().copied().filter(|c| *c <= *epoch || lists_key(*c, *epoch) == Some(true)).collect() },
        Ok(carried) => RowRead::Read { held: carried.held, reported: reported_carries(&carried, *epoch, lists_key) },
        Err(_) if resealed => RowRead::Resealer,
        Err(_) => RowRead::Unreadable,
    }
}

/// The history entry's type 1 (SPEC §15.2.1), in the entry a provisional set's request creates.
pub fn anchor_copy(pending: &Pending) -> ExtEntry {
    ExtEntry { ty: HISTORY_ANCHOR_COPY, flags: 0, value: pending.bytes()[..36].to_vec() }
}

/// The history entry's type 2, in the entry of the rebuild that confirms the records' elements.
pub fn anchor_confirmed(records: &[Record]) -> ExtEntry {
    ExtEntry { ty: HISTORY_ANCHOR_CONFIRMED, flags: 0, value: records.iter().flat_map(|record| record[..36].to_vec()).collect() }
}

fn carries(history: &History, wanted: ExtEntry) -> bool {
    history.action.is_none() && history.ext.contains(&wanted)
}

/// Whether eid_H is a `history` entry in P's list whose type 1 names the element; its `sig`
/// (§15.4.1) is the caller's, from the F2b floor.
pub fn names_writer(set: &[Entry], history: &History, pending: &Pending) -> bool {
    set.iter().any(|entry| entry.slot == "history" && entry.id == Some(Id::Entity(pending.history))) && carries(history, anchor_copy(pending))
}

pub fn names_confirmer(history: &History, records: &[Record]) -> bool {
    !records.is_empty() && carries(history, anchor_confirmed(records))
}

/// The server's check that a write carries exactly one entry for each row of a listed slot it
/// writes, with that row's slot, ids, `rev` and `fmt`, and none for any other row.
pub fn check_write_entries(rows: &[Row], entries: &[Entry]) -> Result<(), Refused> {
    let listed: Vec<&Row> = rows.iter().filter(|row| is_listed(row.slot)).collect();
    let one_each = |row: &&Row| {
        let mut same = entries.iter().filter(|entry| entry.slot == row.slot && entry.id == row.id);
        matches!((same.next(), same.next()), (Some(entry), None) if entry.rev == row.rev && entry.fmt == row.fmt)
    };
    if listed.len() == entries.len() && listed.iter().all(one_each) {
        Ok(())
    } else {
        Err(Refused::Entries)
    }
}

/// A row the reader opened against the entry under its `key` (SPEC §15.8.2 "Rows against entries"):
/// the entry's MAC over `version_hash`, else as a sealed entry over the bytes `stored` (backlog
/// 0.331 (d)), `rev` and `fmt` equal either way; `Row`, a server fault, when neither holds.
pub fn check_opened(k_entry: &[u8; 32], entry: Option<&Entry>, row: &Row, version_hash: &[u8; 32], stored: &Stored) -> Result<Held, Refused> {
    if check_row(k_entry, entry, row.rev, version_hash, row.fmt).is_ok() {
        return Ok(Held::Version);
    }
    let entry = entry.ok_or(Refused::Row)?;
    let same = entry.key() == key(row.slot, row.id) && entry.rev == row.rev && entry.fmt == row.fmt;
    if same && bool::from(entry.mac.ct_eq(&sealed_mac(k_entry, row.slot, row.id, row.rev, stored)?)) {
        Ok(Held::Sealed)
    } else {
        Err(Refused::Row)
    }
}

/// A row of a listed slot against the entry under its `key` (SPEC §15.8.2, "Rows against entries").
pub fn check_row(k_entry: &[u8; 32], entry: Option<&Entry>, rev: Option<u64>, version_hash: &[u8; 32], fmt: u16) -> Result<(), Refused> {
    match entry {
        Some(entry) if entry.rev == rev && entry.fmt == fmt && bool::from(entry.mac.ct_eq(&entry_mac(k_entry, version_hash))) => Ok(()),
        _ => Err(Refused::Row),
    }
}

/// The unsigned message of a version with no `sig` pair; `scope` is the project id under a project
/// key, the account id otherwise. A v1 version takes its v2 slot and ids and its stored `rev`.
pub fn m_u(scope: Uuid, slot: &Slot, payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    push_field(&mut out, BLOB_LABEL);
    push_field(&mut out, scope.as_bytes());
    push_field(&mut out, slot.name.as_bytes());
    push_ids_and_rev(&mut out, slot);
    push_field(&mut out, payload);
    out
}

/// Over M (SPEC §15.4.1) or M_u alike.
pub fn version_hash(message: &[u8]) -> [u8; 32] {
    let mut out = VERSION_HASH_LABEL.to_vec();
    push_field(&mut out, message);
    Sha256::digest(out).into()
}

pub fn k_pin(master_key: &[u8; 32]) -> [u8; 32] {
    let mut key = [0u8; 32];
    Hkdf::<Sha256>::new(None, master_key).expand(PIN_INFO, &mut key).expect("32 bytes is a valid HKDF-SHA256 length");
    key
}

pub fn version_pin(k_pin: &[u8; 32], version_hash: &[u8; 32]) -> [u8; 32] {
    hmac(k_pin, version_hash)
}

#[cfg(test)]
#[path = "v2_manifest_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "v2_manifest_cas.rs"]
mod cas;

#[cfg(test)]
#[path = "v2_manifest_provisional.rs"]
mod provisional;

#[cfg(test)]
#[path = "v2_manifest_carried.rs"]
mod carried;
