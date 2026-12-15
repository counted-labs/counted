//! Format v2 manifest (SPEC §15.8.2): entries, their prefix tree, paths, lists and deltas, the pin
//! of (`e`, `mepoch`, `mac`); and the version hash of a version with no `sig` pair with its pin key
//! (§15.4.1, §15.4). Reference code for the §16 vectors; nothing in the app calls it yet.

use crate::v2_json::{effect, read_ext_bytes};
use crate::v2_pair::{push_field, push_ids_and_rev, Slot};
use crate::v2_rev::k_manifest;
use hkdf::Hkdf;
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::sync::LazyLock;
use subtle::ConstantTimeEq;
use uuid::Uuid;

const MANIFEST_LABEL: &[u8] = b"counted/v2/manifest";
const BLOB_LABEL: &[u8] = b"counted/v2/blob";
const VERSION_HASH_LABEL: &[u8] = b"counted/v2/version-hash";
const PIN_INFO: &[u8] = b"counted/v2/version-pin";
const MAX_REV: u64 = i64::MAX as u64;
const MAX_EPOCH: u32 = i32::MAX as u32;
const MAX_DEPTH: usize = 256;
const V1_FMT: u16 = 1;

/// The slots a manifest lists (SPEC §15.8.2, "Which slots are listed", backlog 0.143 (d)), less
/// `claim-label`, `payment-copy` and `badge-copy`, listed by 0.145 (b) once 0.152 fixes their ids.
pub const LISTED: [&str; 5] = ["project", "participant", "expense", "rule", "history"];

/// `Twice`: two entries with one `key`. `Way`: a path or absent that does not hash to the root.
/// `Present`: an absent for a key the tree holds. `Entries`: a write's entries are not one for each
/// listed row it writes. `Row`: a row that disagrees with its entry, or has none. `Newer`: a
/// manifest whose MAC and pin hold but whose `ext` a newer writer hid it with (backlog 37.48 (a)).
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Refused {
    Newer,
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
}

/// An entry of a listed slot: every listed slot but `project` has one id, every one but `history`
/// a `rev`. `mac` is `HMAC-SHA256(k_manifest, version_hash)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub slot: &'static str,
    pub id: Option<Uuid>,
    pub rev: Option<u64>,
    pub mac: [u8; 32],
    pub fmt: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    pub project: Uuid,
    pub epoch: u32,
    pub mepoch: u64,
    pub count: u64,
    pub root: [u8; 32],
    pub ext: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pin {
    pub epoch: u32,
    pub mepoch: u64,
    pub mac: [u8; 32],
}

/// `Wait`: a manifest above the device's current epoch, checked once it follows the key change.
#[derive(Debug, PartialEq, Eq)]
pub enum Checked {
    Pin(Pin),
    Same,
    Wait,
}

/// What a refused manifest, list or delta leaves: rows read as for a project without a manifest
/// (SPEC §15.7), or, once pinned, the server-fault state of §15.10.7. `UpdateApp`, for
/// [`Refused::Newer`] alone: nothing pinned, the rows as for a project without a manifest with no
/// pin and as in the server-fault state with one, shown as "update the app".
#[derive(Debug, PartialEq, Eq)]
pub enum OnRefusal {
    AsWithoutManifest,
    ServerFault,
    UpdateApp,
}

/// A row a write request carries, as the server stores it once applied.
pub struct Row<'a> {
    pub slot: &'a str,
    pub id: Option<Uuid>,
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

pub fn key(slot: &str, id: Option<Uuid>) -> [u8; 32] {
    let mut out = Vec::new();
    push_field(&mut out, slot.as_bytes());
    if let Some(id) = id {
        push_field(&mut out, id.as_bytes());
    }
    sha256().chain_update(out).finalize().into()
}

pub fn entry_mac(k_manifest: &[u8; 32], version_hash: &[u8; 32]) -> [u8; 32] {
    hmac(k_manifest, version_hash)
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
    pub fn new(k_manifest: &[u8; 32], slot: &str, id: Option<Uuid>, rev: Option<u64>, version_hash: &[u8; 32], fmt: u16) -> Result<Entry, Refused> {
        Entry { slot: listed(slot.as_bytes())?, id, rev, mac: entry_mac(k_manifest, version_hash), fmt }.checked()
    }

    fn checked(self) -> Result<Entry, Refused> {
        let rev = match self.rev {
            None => self.slot == "history",
            Some(0) => self.slot == "rule" && self.fmt == V1_FMT,
            Some(rev) => self.slot != "history" && rev <= MAX_REV,
        };
        let id = match self.id {
            None => self.slot == "project",
            Some(id) => self.slot != "project" && !id.is_nil(),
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
            push_field(&mut out, id.as_bytes());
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
        let id = if slot == "project" { None } else { Some(Uuid::from_bytes(sized(take(&mut bytes)?)?)) };
        let rev = if slot == "history" { None } else { Some(u64::from_be_bytes(sized(take(&mut bytes)?)?)) };
        let mac = sized(take(&mut bytes)?)?;
        let fmt = u16::from_be_bytes(sized(take(&mut bytes)?)?);
        if !bytes.is_empty() {
            return Err(Refused::Malformed);
        }
        Entry { slot, id, rev, mac, fmt }.checked()
    }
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

/// The delta since the `mepoch` of `kept` applied to it, against the manifest the device accepted.
pub fn apply_delta(kept: &[Entry], delta: &[Vec<u8>], manifest: &Manifest) -> Result<Vec<Entry>, Refused> {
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

    /// A refused delta leaves the tree as it was.
    pub fn apply_delta(&mut self, delta: &[Vec<u8>], manifest: &Manifest) -> Result<(), Refused> {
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
        let fields: [&[u8]; 7] = [MANIFEST_LABEL, self.project.as_bytes(), &self.epoch.to_be_bytes(), &self.mepoch.to_be_bytes(), &self.count.to_be_bytes(), &self.root, &self.ext];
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
/// no manifest extension type.
pub fn check_manifest(pinned: Option<Pin>, project: Uuid, current_epoch: u32, current_key: &[u8; 32], manifest: &Manifest, mac: &[u8; 32]) -> Result<Checked, Refused> {
    if manifest.epoch > MAX_EPOCH || !(1..=MAX_REV).contains(&manifest.mepoch) || read_ext_bytes(&manifest.ext).is_err() {
        return Err(Refused::Malformed);
    }
    if manifest.project != project {
        return Err(Refused::Project);
    }
    match manifest.epoch.cmp(&current_epoch) {
        Ordering::Greater => return Ok(Checked::Wait),
        Ordering::Less => return Err(Refused::Epoch),
        Ordering::Equal => {}
    }
    if !bool::from(manifest.mac(current_key).ct_eq(mac)) {
        return Err(Refused::Mac);
    }
    let served = Pin { epoch: manifest.epoch, mepoch: manifest.mepoch, mac: *mac };
    let checked = match pinned.map(|pinned| ((served.epoch, served.mepoch).cmp(&(pinned.epoch, pinned.mepoch)), served.mac == pinned.mac)) {
        None | Some((Ordering::Greater, _)) => Checked::Pin(served),
        Some((Ordering::Less, _)) => return Err(Refused::Rollback),
        Some((Ordering::Equal, true)) => Checked::Same,
        Some((Ordering::Equal, false)) => return Err(Refused::Fork),
    };
    let ext = read_ext_bytes(&manifest.ext).map_err(|_| Refused::Malformed)?;
    if effect(&ext, |_| false).hidden {
        return Err(Refused::Newer);
    }
    Ok(checked)
}

pub fn on_refusal(pinned: Option<Pin>, refused: Refused) -> OnRefusal {
    match (pinned, refused) {
        (_, Refused::Newer) => OnRefusal::UpdateApp,
        (None, _) => OnRefusal::AsWithoutManifest,
        (Some(_), _) => OnRefusal::ServerFault,
    }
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

/// A row of a listed slot against the entry under its `key` (SPEC §15.8.2, "Rows against entries").
pub fn check_row(k_manifest: &[u8; 32], entry: Option<&Entry>, rev: Option<u64>, version_hash: &[u8; 32], fmt: u16) -> Result<(), Refused> {
    match entry {
        Some(entry) if entry.rev == rev && entry.fmt == fmt && bool::from(entry.mac.ct_eq(&entry_mac(k_manifest, version_hash))) => Ok(()),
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
