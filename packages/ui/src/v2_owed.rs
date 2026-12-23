//! The closer's owed tombstones of SPEC §15.8.3 (backlog 0.250 (a), 0.295): signed once at the
//! closing entry's `prev`, kept per project in the device's store, sealed at rest as every store
//! is, and resealed at the epoch of each listed write that carries them while the closer's
//! instance runs. Reference code; nothing in the app calls it yet.

use crate::common::persist;
use crate::v2_json::Malformed;
use crate::v2_pair::{seal_slot, Field, Slot, Under};
use crate::v2_roster::{account_ref, Roster};
use crate::v2_shapes::{MEMBERSHIP_SLOTS, TOMBSTONE_JSON};
use crate::v2_sig::{read_sig_plain, seal, sig_plain_bytes, sign, Blob, Closer, Kind, ListedRow, Refused, SigPlain};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde::{Deserialize, Serialize};
use shared::EncryptedPair;
use std::collections::BTreeMap;
use uuid::Uuid;

const KEY: &str = "counted_owed_tombstones";
const LABEL: &str = "owed tombstones";

#[cfg(not(target_arch = "wasm32"))]
static ONE_STEP: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// One owed tombstone: the project and the epoch m of the entry that closed it, its row by slot,
/// `addr`, account and the stored `rev` below it, and its signed `sig_plain`, which no reseal
/// changes (M leaves the key epoch out, SPEC §15.4.1).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Owed {
    pub project: Uuid,
    pub closing_epoch: u32,
    pub slot: String,
    pub addr: [u8; 32],
    pub account: Uuid,
    pub stored_rev: u64,
    sig_plain: String,
}

impl Owed {
    pub fn row(&self) -> ListedRow<'_> {
        ListedRow { slot: &self.slot, addr: self.addr, account: self.account, stored_rev: self.stored_rev }
    }

    fn same_row(&self, row: &ListedRow) -> bool {
        self.slot == row.slot && self.addr == row.addr && self.account == row.account
    }

    fn answers(&self, rows: &[ListedRow]) -> bool {
        rows.iter().any(|row| self.same_row(row) && row.stored_rev == self.stored_rev)
    }

    fn plain(&self) -> Result<SigPlain, Refused> {
        let bytes = URL_SAFE_NO_PAD.decode(&self.sig_plain).map_err(|_| Refused::Malformed(Malformed::Form))?;
        Ok(read_sig_plain(&bytes)?)
    }

    fn by(&self, account: Uuid) -> bool {
        self.plain().is_ok_and(|plain| plain.author == account_ref(account))
    }

    /// Whether the closer's instance still runs and its tombstone still counts: the entry after
    /// the closing `prev` is the one [`Roster::latest_ender`] names for the row's account, signed
    /// by the tombstone's signer, and the instance live for its author at that `prev` is still live
    /// at the head of `roster`. `None` while `roster` does not hold the closing entry.
    pub fn runs(&self, roster: &Roster) -> Option<bool> {
        let plain = self.plain().ok()?;
        let at = roster.position(&plain.roster_head)?;
        if roster.head()?.0 <= at {
            return None;
        }
        let counts = roster.latest_ender(&account_ref(self.account)).is_some_and(|(s, rotation)| s == at + 1 && rotation.signer == plain.signer);
        Some(counts && roster.still_live(at, &plain.author))
    }
}

fn tombstone() -> Vec<u8> {
    shared::pad_json(TOMBSTONE_JSON.to_string()).into_bytes()
}

/// The closer's tombstone over a listed row, signed and not sealed (SPEC §15.8.3, backlog 0.234
/// (c)): `rev` the stored `rev` + 1, `parent` zero, the fixed tombstone, signed at the closing
/// entry's `prev`. `maps_to`: the account the closer's own claims map `addr` to, when it can compute
/// it; another account than the listed one is skipped as the server fault (`Address`).
pub fn owe(closer: &Closer, row: &ListedRow, maps_to: Option<Uuid>) -> Result<Owed, Refused> {
    if maps_to.is_some_and(|account| account != row.account) {
        return Err(Refused::Address);
    }
    if !MEMBERSHIP_SLOTS.contains(&row.slot) {
        return Err(Refused::Slot);
    }
    let payload = tombstone();
    let ids = [Field::Bytes(&row.addr), Field::Id(row.account)];
    let blob = Blob { project: closer.project, slot: row.slot, ids: &ids, rev: Some(row.stored_rev.saturating_add(1)), payload: &payload };
    let unsigned = SigPlain { kind: Kind::Row, author: closer.author, signer: [0; 32], seq: closer.seq, parent: [0; 32], roster_head: closer.closing_prev, ext: vec![], signature: vec![] };
    let plain = sign(&blob, unsigned, closer.key)?;
    let sig_plain = URL_SAFE_NO_PAD.encode(sig_plain_bytes(&plain)?);
    Ok(Owed { project: closer.project, closing_epoch: closer.epoch, slot: row.slot.to_string(), addr: row.addr, account: row.account, stored_rev: row.stored_rev, sig_plain })
}

/// The owed tombstone sealed under the key of the write that carries it, at that write's epoch,
/// never below the closing m nor in another project; returns the blob's pair, then its `sig` pair.
pub fn carry(owed: &Owed, project: Uuid, epoch: u32, key: &[u8; 32]) -> Result<(EncryptedPair, EncryptedPair), Refused> {
    if project != owed.project {
        return Err(Refused::Project);
    }
    if epoch < owed.closing_epoch {
        return Err(Refused::Pair(crate::v2_pair::Refused::Epoch));
    }
    if !MEMBERSHIP_SLOTS.contains(&owed.slot.as_str()) {
        return Err(Refused::Slot);
    }
    let payload = tombstone();
    let ids = [Field::Bytes(&owed.addr), Field::Id(owed.account)];
    let rev = Some(owed.stored_rev.saturating_add(1));
    let blob = Blob { project, slot: &owed.slot, ids: &ids, rev, payload: &payload };
    let plain = owed.plain()?;
    let pair = seal_slot(&Slot { name: &owed.slot, ids: &ids, rev }, Under::Project { project, epoch, key }, &payload).map_err(Refused::Pair)?;
    Ok((pair, seal(&blob, epoch, key, &plain)?))
}

/// A tombstone a write carries, at the `rev` above its row's stored one.
#[derive(Debug, Clone, PartialEq)]
pub struct Carried {
    pub slot: String,
    pub addr: [u8; 32],
    pub account: Uuid,
    pub rev: u64,
    pub pair: EncryptedPair,
    pub sig: EncryptedPair,
}

/// The write about to be sent: its project, the account whose session sends it, the key epoch and
/// key it is sealed at, and whether it writes listed rows (a rebuild, or any later write of a
/// listed row).
pub struct Write<'a> {
    pub project: Uuid,
    pub account: Uuid,
    pub epoch: u32,
    pub key: &'a [u8; 32],
    pub listed: bool,
}

/// What the server listed of a project's live rows in these slots: all of them, or some.
pub enum Listing<'a> {
    Full(&'a [ListedRow<'a>]),
    Part(&'a [ListedRow<'a>]),
}

/// The owed set of every project, as the device's store keeps it across a restart.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq)]
#[serde(default)]
pub struct OwedSet {
    projects: BTreeMap<Uuid, Vec<Owed>>,
}

impl OwedSet {
    pub fn load() -> Self {
        persist::read_json(KEY)
    }

    /// One step on the stored set: read again, changed by `step`, written, so no writer stores a
    /// set read before another's change. `None` while the store is locked or lost, nothing read or
    /// written then, or when the write failed.
    pub fn change<T>(step: impl FnOnce(&mut OwedSet) -> T) -> Option<T> {
        #[cfg(not(target_arch = "wasm32"))]
        let _one_step = ONE_STEP.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if !persist::writable() {
            return None;
        }
        let mut set = Self::load();
        let out = step(&mut set);
        persist::write_json(KEY, LABEL, &set).then_some(out)
    }

    /// Erase device: the set goes with every other store.
    pub fn erase() {
        persist::remove_store(KEY);
    }

    pub fn owed(&self, project: Uuid) -> &[Owed] {
        self.projects.get(&project).map_or(&[], Vec::as_slice)
    }

    /// Kept once the closing commit landed without it. Over a row already owed, the later one stays:
    /// the higher stored `rev`, then the later closing entry in `roster`, whose tombstone counts
    /// (`Roster::latest_ender`).
    pub fn add(&mut self, owed: Owed, roster: &Roster) {
        let later = |one: &Owed| (one.stored_rev, one.plain().ok().and_then(|plain| roster.position(&plain.roster_head)));
        let owed_here = self.projects.entry(owed.project).or_default();
        match owed_here.iter_mut().find(|kept| kept.same_row(&owed.row())) {
            Some(kept) if later(&owed) > later(kept) => *kept = owed,
            Some(_) => {}
            None => owed_here.push(owed),
        }
    }

    /// What `write` carries: nothing unless it writes listed rows, else every tombstone its
    /// account owes in its project whose closer's instance runs, resealed at its epoch. The server
    /// takes them only from a session of that account (SPEC §15.8.3).
    pub fn carried(&self, write: &Write, roster: &Roster) -> Result<Vec<Carried>, Refused> {
        if !write.listed {
            return Ok(vec![]);
        }
        let running = self.owed(write.project).iter().filter(|owed| owed.by(write.account) && owed.runs(roster) == Some(true));
        running
            .map(|owed| {
                let (pair, sig) = carry(owed, write.project, write.epoch, write.key)?;
                Ok(Carried { slot: owed.slot.clone(), addr: owed.addr, account: owed.account, rev: owed.stored_rev + 1, pair, sig })
            })
            .collect()
    }

    /// The rows whose tombstone, sent from `account`'s session, landed.
    pub fn landed(&mut self, project: Uuid, account: Uuid, rows: &[ListedRow]) {
        self.drop_where(project, |owed| owed.by(account) && owed.answers(rows));
    }

    /// The rows whose tombstone, sent from `account`'s session, the server dropped. It drops one
    /// only over a row a re-joined account wrote again, so the device takes the drop only while the
    /// row's account is live in its verified roster; any other keeps the tombstone owed and is the
    /// server fault of SPEC §15.10.7 (`Dropped`).
    pub fn dropped(&mut self, project: Uuid, account: Uuid, rows: &[ListedRow], roster: &Roster) -> Result<(), Refused> {
        let answered = |owed: &Owed| owed.by(account) && owed.answers(rows);
        let rejoined = |owed: &Owed| roster.live(&account_ref(owed.account));
        let fault = self.owed(project).iter().any(|owed| answered(owed) && !rejoined(owed));
        self.drop_where(project, |owed| answered(owed) && rejoined(owed));
        match fault {
            true => Err(Refused::Dropped),
            false => Ok(()),
        }
    }

    /// The server's listing of the project's live rows: a tombstone whose row it lists at another
    /// stored `rev` leaves, and, from a full listing, one whose row it no longer lists live.
    pub fn listed(&mut self, project: Uuid, listing: Listing) {
        match listing {
            Listing::Full(rows) => self.drop_where(project, |owed| !owed.answers(rows)),
            Listing::Part(rows) => self.drop_where(project, |owed| rows.iter().any(|row| owed.same_row(row) && row.stored_rev != owed.stored_rev)),
        }
    }

    /// The project's verified roster: a tombstone whose closer's instance ended, or whose closing
    /// entry no longer counts, leaves, its resealing ended with it.
    pub fn ended(&mut self, project: Uuid, roster: &Roster) {
        self.drop_where(project, |owed| owed.runs(roster) == Some(false));
    }

    /// A project that leaves the device (a leave, a removal or a deletion) takes its set with it.
    pub fn forget(&mut self, project: Uuid) {
        self.projects.remove(&project);
    }

    fn drop_where(&mut self, project: Uuid, gone: impl Fn(&Owed) -> bool) {
        if let Some(owed_here) = self.projects.get_mut(&project) {
            owed_here.retain(|owed| !gone(owed));
            if owed_here.is_empty() {
                self.projects.remove(&project);
            }
        }
    }
}

#[cfg(test)]
#[path = "v2_owed_tests.rs"]
mod tests;
