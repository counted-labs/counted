//! SPEC 15.8.2 "Rows against entries" and "The chain served with a carried row" (backlog 0.580 (a),
//! 0.272, 0.589 (a)): every served row of the `project`, `participant`, `expense` and `rule` slots
//! through `read_row` against the list the device accepted, the same on web and mobile. The
//! `history` rows come in pages (backlog 0.785), and the three membership slots ride on `User` until
//! backlog 0.153. The carries `read_row` reports are shown nowhere yet (backlog 0.820). The list is
//! kept in memory only; the store keeps the fact the cached rows were compared (backlog 0.822 (c)).

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use shared::{EncryptedPair, Expense, Payment, ProjectSync, ServedLink, V2_MARKER};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

use crate::common::LocalStorageProject;
use crate::crypto::decrypt;
use crate::v2_claims::{k_entry, manifest_secret};
use crate::v2_manifest::{key, m_u, read_row, version_hash, Entry, Id, Manifest, Pin, Refused, Row, RowRead, ServedRow, Stored};
use crate::v2_pair::{Field, Slot};

const COMPARED: [&str; 4] = ["project", "participant", "expense", "rule"];

struct Kept {
    manifest: Manifest,
    entries: Vec<Entry>,
}

thread_local! {
    static KEPT: RefCell<HashMap<Uuid, Kept>> = RefCell::new(HashMap::new());
    static CHECKED: RefCell<HashMap<Uuid, [Option<RowsChecked>; 2]>> = RefCell::new(HashMap::new());
}

/// The reader that took a project's rows: the page and the batch each keep the record of theirs, so
/// a batch landing between the page's take and its draw evicts nothing (backlog 0.1043).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    Page = 0,
    Batch = 1,
}

fn kept_records(project: Uuid) -> Vec<RowsChecked> {
    CHECKED.with(|checked| checked.borrow().get(&project).into_iter().flatten().flatten().cloned().collect())
}

/// The keys this device holds for the project: the one that opens its rows, at `epoch`, and the
/// previous ones it kept, by the epoch they served.
pub struct Keys {
    pub epoch: u32,
    pub key: [u8; 32],
    pub previous: Vec<(u32, [u8; 32])>,
}

impl Keys {
    fn k_entry(&self, s: u32) -> Option<[u8; 32]> {
        std::iter::once((self.epoch, self.key)).chain(self.previous.iter().copied()).find(|(epoch, _)| *epoch == s).map(|(_, key)| k_entry(&manifest_secret(&key)))
    }
}

/// What a sync's rows came to against an accepted list: the list, its pin and the `data_version` its
/// rows were checked at, kept once they are taken, the keys of the rows shown as unreadable, and for
/// an answer with no expense rows the record it was taken on.
#[derive(Clone, Debug, PartialEq)]
pub struct Rows {
    pub manifest: Manifest,
    pub at: Pin,
    pub data_version: i64,
    pub entries: Vec<Entry>,
    pub unreadable: Vec<[u8; 32]>,
    pub stood_on: Option<RowsChecked>,
}

struct Served<'a> {
    slot: &'static str,
    id: Option<Uuid>,
    rev: Option<i64>,
    payload: &'a EncryptedPair,
    chain: Option<&'a [ServedLink]>,
}

/// The expense rows are served, with their payments: every reader takes one without the other as
/// v1's "unchanged".
pub fn whole(sync: &ProjectSync) -> bool {
    sync.expenses.is_some() && sync.payments.is_some()
}

fn served(sync: &ProjectSync) -> Vec<Served<'_>> {
    let project = sync.project.iter().map(|p| Served { slot: "project", id: None, rev: p.rev, payload: &p.payload, chain: p.chain.as_deref() });
    let users = sync.users.iter().flatten().map(|u| Served { slot: "participant", id: u.eid, rev: u.rev, payload: &u.payload, chain: u.chain.as_deref() });
    let expenses = sync.expenses.iter().flatten().filter(|_| whole(sync)).map(|e| Served { slot: "expense", id: e.eid, rev: e.rev, payload: &e.payload, chain: e.chain.as_deref() });
    let rules = sync.recurring.iter().flatten().map(|r| Served { slot: "rule", id: Some(r.id), rev: Some(r.version), payload: &r.payload, chain: r.chain.as_deref() });
    project.chain(users).chain(expenses).chain(rules).collect()
}

/// The fact the cached expense rows and payments were compared with the list of the manifest `at`
/// names, at `data_version`, and their digest as cached: kept beside the pin, it stands for them
/// while the cache still holds exactly them (backlog 0.822 (c)).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RowsChecked {
    pub at: Pin,
    pub data_version: i64,
    pub rows: [u8; 32],
}

#[cfg(test)]
thread_local! {
    pub(crate) static DIGESTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub fn digest(expenses: &[Expense], payments: &[Payment]) -> Option<[u8; 32]> {
    #[cfg(test)]
    DIGESTS.with(|d| d.set(d.get() + 1));
    Some(Sha256::digest(serde_json::to_vec(&(expenses, payments)).ok()?).into())
}

fn cached_digest(entry: &LocalStorageProject) -> Option<[u8; 32]> {
    digest(entry.cached_expenses.as_ref()?, entry.cached_payments.as_ref()?)
}

/// What an answer with no expense rows would stand on: the cache, and the `data_version` the page's
/// own rows are complete at with their [`digest`], if it holds any.
#[derive(Clone, Copy, Debug, Default)]
pub struct Held<'a> {
    pub cache: Option<&'a LocalStorageProject>,
    pub live: Option<(i64, [u8; 32])>,
}

/// Whether the device may take an answer with no expense rows at `data_version`: the rows it would
/// then show, the page's own at that version first, else a cache claiming it, as `decide` picks them,
/// hash to rows a record names as compared there with the list of the manifest `at` names, the
/// record stored beside the pin or kept since the app started.
pub fn rows_held_at(project: Uuid, at: &Pin, data_version: i64, held: Held) -> bool {
    record_held_at(project, at, data_version, held).is_some()
}

/// The record [`rows_held_at`] finds.
pub fn record_held_at(project: Uuid, at: &Pin, data_version: i64, held: Held) -> Option<RowsChecked> {
    let shown = match held.live.filter(|(version, _)| *version == data_version) {
        Some((_, rows)) => Some(rows),
        None => held.cache.filter(|e| e.cached_data_version == Some(data_version)).and_then(cached_digest),
    }?;
    let names = |c: &RowsChecked| c.at == *at && c.data_version == data_version && c.rows == shown;
    held.cache.and_then(|e| e.rows_checked.clone()).into_iter().chain(kept_records(project)).find(names)
}

/// Every served row against `entries`, the expense slot only when `whole`: the keys of
/// the rows unreadable, or [`Refused::Row`], the server fault, for a row with no entry, twice, with
/// no id or `rev`, at another `rev` or `fmt`, and for an entry with no row.
pub fn check(manifest: &Manifest, entries: &[Entry], sync: &ProjectSync, keys: &Keys) -> Result<Vec<[u8; 32]>, Refused> {
    let listed: HashMap<[u8; 32], &Entry> = entries.iter().filter(|e| COMPARED.contains(&e.slot) && (e.slot != "expense" || whole(sync))).map(|e| (e.key(), e)).collect();
    let mut seen = HashSet::new();
    let mut unreadable = vec![];
    for row in served(sync) {
        let Some(rev) = row.rev.and_then(|rev| u64::try_from(rev).ok()).filter(|_| row.slot == "project" || row.id.is_some()) else {
            return Err(Refused::Row);
        };
        let id = row.id.map(Id::from);
        let at = key(row.slot, id);
        if !seen.insert(at) {
            return Err(Refused::Row);
        }
        let fmt = if row.payload.ct.starts_with(V2_MARKER) { 2 } else { 1 };
        let ids: Vec<Field> = row.id.into_iter().map(Field::Id).collect();
        let opened = decrypt(&keys.key, row.payload).ok().filter(|_| fmt == 1).map(|plain| version_hash(&m_u(manifest.project, &Slot { name: row.slot, ids: &ids, rev: Some(rev) }, plain.as_bytes())));
        let served = ServedRow { row: Row { slot: row.slot, id, rev: Some(rev), fmt }, epoch: keys.epoch, opened, stored: Stored { blob: row.payload, sig: None } };
        match read_row(listed.get(&at).copied(), manifest.s, &served, row.chain, |s| keys.k_entry(s), None, |_, _| None) {
            RowRead::Fault => return Err(Refused::Row),
            RowRead::Unreadable | RowRead::Resealer => unreadable.push(at),
            RowRead::Read { .. } => {}
        }
    }
    if listed.keys().any(|at| !seen.contains(at)) {
        return Err(Refused::Row);
    }
    Ok(unreadable)
}

/// Each unreadable row left with a payload that opens under no key, as a row that does not decrypt,
/// a participant without the claim label, payment copy and badge copy riding on it.
pub fn blank(rows: &Rows, sync: &mut ProjectSync) {
    let gone = |slot: &str, id: Option<Uuid>| rows.unreadable.contains(&key(slot, id.map(Id::from)));
    let blank = |payload: &mut EncryptedPair| *payload = EncryptedPair::default();
    if let Some(p) = sync.project.as_mut().filter(|_| gone("project", None)) {
        blank(&mut p.payload);
    }
    sync.users.iter_mut().flatten().filter(|u| gone("participant", u.eid)).for_each(|u| {
        blank(&mut u.payload);
        (u.claim_label, u.payment_methods, u.distinctions) = (None, None, None);
    });
    sync.expenses.iter_mut().flatten().filter(|e| gone("expense", e.eid)).for_each(|e| blank(&mut e.payload));
    sync.recurring.iter_mut().flatten().filter(|r| gone("rule", Some(r.id))).for_each(|r| blank(&mut r.payload));
}

impl Rows {
    /// The record of `sync`'s expense rows and payments, as taken, when it served them.
    pub fn checked(&self, sync: &ProjectSync) -> Option<RowsChecked> {
        let (expenses, payments) = (sync.expenses.as_ref()?, sync.payments.as_ref()?);
        Some(RowsChecked { at: self.at.clone(), data_version: self.data_version, rows: digest(expenses, payments)? })
    }

    /// [`Rows::checked`], stamped as [`stamp`] does on `entry`, just cached from `sync`: a cache
    /// equal to the rows hashed holds rows of that digest, so it is compared with them, not hashed
    /// again (backlog 0.863).
    pub fn checked_and_stamped(&self, sync: &ProjectSync, entry: Option<&mut LocalStorageProject>) -> Option<RowsChecked> {
        let checked = self.checked(sync)?;
        if let Some(entry) = entry.filter(|e| e.cached_data_version == Some(checked.data_version) && e.cached_expenses == sync.expenses && e.cached_payments == sync.payments) {
            entry.rows_checked = Some(checked.clone());
        }
        Some(checked)
    }
}

/// `checked` written beside the pin once the cache holds exactly its rows, in the write that stores
/// them, so a write that fails stores neither (backlog 0.821).
pub fn stamp(entry: &mut LocalStorageProject, checked: &RowsChecked) {
    if entry.rows_checked.as_ref() != Some(checked) && entry.cached_data_version == Some(checked.data_version) && cached_digest(entry) == Some(checked.rows) {
        entry.rows_checked = Some(checked.clone());
    }
}

/// [`stamp`] with the newest record of the rows this session took for the entry's project that
/// names the cache, hashed once.
pub fn stamp_kept(entry: &mut LocalStorageProject) {
    let mut kept: Vec<RowsChecked> = kept_records(entry.project_id).into_iter().filter(|c| entry.rows_checked.as_ref() != Some(c) && entry.cached_data_version == Some(c.data_version)).collect();
    if kept.is_empty() {
        return;
    }
    kept.sort_by_key(|c| std::cmp::Reverse((c.at.epoch, c.at.mepoch)));
    let cached = cached_digest(entry);
    if let Some(checked) = kept.into_iter().find(|c| Some(c.rows) == cached) {
        entry.rows_checked = Some(checked);
    }
}

/// The list kept in memory once the rows checked against it are taken and stored, and in the
/// reader's place the record of the expense rows when they were served, the one the answer was
/// taken on otherwise.
pub fn keep(rows: &Rows, checked: Option<RowsChecked>, by: By) {
    let project = rows.manifest.project;
    KEPT.with(|kept| kept.borrow_mut().insert(project, Kept { manifest: rows.manifest.clone(), entries: rows.entries.clone() }));
    CHECKED.with(|kept| {
        let mut kept = kept.borrow_mut();
        let records = kept.entry(project).or_default();
        records[by as usize] = checked.or_else(|| rows.stood_on.clone());
        if records.iter().all(Option::is_none) {
            kept.remove(&project);
        }
    });
}

/// The list kept for `project`, for the web writer's root (backlog 0.588 (b)).
pub fn kept(project: Uuid) -> Option<(Manifest, Vec<Entry>)> {
    KEPT.with(|kept| kept.borrow().get(&project).map(|k| (k.manifest.clone(), k.entries.clone())))
}

/// The lists, gone with what the device decrypted at a sign-out; the records of the rows compared,
/// digests with no plaintext, stay with the rows the page keeps (backlog 0.861).
pub fn forget_lists() {
    KEPT.with(|kept| kept.borrow_mut().clear());
}

/// Everything kept, as at a restart or an erase.
pub fn forget() {
    forget_lists();
    CHECKED.with(|checked| checked.borrow_mut().clear());
}

#[cfg(test)]
#[path = "manifest_rows_tests.rs"]
mod tests;
