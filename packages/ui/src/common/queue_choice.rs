//! The user's side of an entry parked for its choice (SPEC 15.9.5): what its sheet shows, the
//! version its picks write, its discard, the rows badged for it, its line in the unsent list and
//! when its toast is raised. Only an entry read as 3.4.1 is ever parked, so under 3.4.0 every
//! function here finds nothing.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use serde_json::Value;
use shared::entity::{EID, SLOT};
use shared::merge::{self, Conflict, Group, Payload, Side};
use shared::{EncryptedPair, ExpensePayload, ExpenseType, ProjectPayload};
use uuid::Uuid;

use super::haptics::Haptic;
use super::local_storage::{cached_project_row, key_of, previous_keys_of, LocalStorageState};
use super::offline_queue::{pending_rows, Build, Entry, Gone, OpKind, RemoveOp, Slot, WriteOp};
use super::queue_store::{discard_move, drop_arrived, leave, takes_version, write_change_as, write_chosen, MoveDiscard, Snapshot, Store};
use super::write_fresh::{adopt, Later, Looked, NextVersion, Outcome, Park, Pending, Read, Resolution, Sealer, Seen};

/// A pair as this build's typed payload reads it.
pub fn opened(sealer: &impl Sealer, slot: Slot, pair: &EncryptedPair) -> Option<Payload> {
    let plain = sealer.open(pair).ok()?;
    let value = match slot {
        Slot::Expense => serde_json::from_str::<ExpensePayload>(&plain).and_then(serde_json::to_value),
        Slot::Project => serde_json::from_str::<ProjectPayload>(&plain).and_then(serde_json::to_value),
    };
    match value.ok()? {
        Value::Object(payload) => Some(payload),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Edit,
    Delete,
    Add,
    Project,
}

pub fn kind_of(entry: &Entry) -> Option<Kind> {
    match &entry.op.as_ref()?.op {
        OpKind::Write(w) if w.slot == Slot::Project => Some(Kind::Project),
        OpKind::Write(_) if entry.creates() => Some(Kind::Add),
        OpKind::Write(_) => Some(Kind::Edit),
        OpKind::Remove(_) => Some(Kind::Delete),
        OpKind::Arrive(_) => Some(Kind::Add),
        _ => None,
    }
}

fn slot_of(entry: &Entry) -> Slot {
    match kind_of(entry) {
        Some(Kind::Project) => Slot::Project,
        _ => Slot::Expense,
    }
}

/// The status line of a parked entry in the unsent list. `gone` holds the keys of the versions
/// whose sheet found their row deleted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Waiting,
    DiscardOnly,
}

pub fn unsent_line(entry: &Entry, gone: &HashSet<String>) -> Option<Line> {
    if !entry.parked() {
        return None;
    }
    match kind_of(entry) {
        Some(Kind::Add) => Some(Line::DiscardOnly),
        _ if moving(entry) => Some(Line::DiscardOnly),
        _ if gone.contains(&entry.key) => Some(Line::DiscardOnly),
        _ => Some(Line::Waiting),
    }
}

pub fn unsent_lines(unsent: &[(Entry, String)], gone: &HashSet<String>) -> Vec<Option<Line>> {
    unsent.iter().map(|(entry, _)| unsent_line(entry, gone)).collect()
}

/// The name the entry's row has in this device's copy of the project, as its row shows it: `None`
/// for an entry with no row, a row not cached here, one that opens under no key held here, and
/// every entry read as 3.4.0, which reads no `write` or `remove`.
pub fn row_name(entry: &Entry, state: &LocalStorageState) -> Option<String> {
    let held = state.projects.iter().find(|p| Some(p.project_id) == entry.project)?;
    let keys: Vec<[u8; 32]> = key_of(held).into_iter().chain(previous_keys_of(held)).collect();
    let name = match kind_of(entry)? {
        Kind::Project => {
            let row = cached_project_row(state, held.project_id)?;
            keys.iter().find_map(|k| crate::decrypted::decrypt_project(k, row).ok())?.name
        }
        Kind::Edit | Kind::Delete => {
            let id = i32::try_from(entry.row()?).ok()?;
            let row = held.cached_expenses.as_ref()?.iter().find(|e| e.id == id)?;
            keys.iter().find_map(|k| crate::decrypted::decrypt_expense(k, &crate::ids::Directory::build(), row).ok())?.name
        }
        Kind::Add => return None,
    };
    Some(name).filter(|n| !n.is_empty())
}

/// The rows of `project_id` an entry waits on its user for, each with that entry's id; a parked
/// `arrive` badges its pending row (M9).
pub fn badged_rows(queue: &[Entry], project_id: Uuid) -> HashMap<i32, Uuid> {
    let pending: HashMap<Uuid, i32> = pending_rows(queue, project_id).into_iter().collect();
    queue
        .iter()
        .filter(|e| e.parked() && e.project == Some(project_id))
        .filter_map(|e| match kind_of(e) {
            Some(Kind::Edit | Kind::Delete) => Some((i32::try_from(e.row()?).ok()?, e.id?)),
            Some(Kind::Add) => Some((*pending.get(&e.id?)?, e.id?)),
            _ => None,
        })
        .collect()
}

/// A park writes the next version of a ready one, and a ready version past the first is a choice:
/// so a parked version from generation 2 was chosen on and parked again.
pub fn asked_again(entry: &Entry) -> bool {
    entry.parked() && entry.gen >= 2
}

/// The entries the drain may still send: a parked one counts only once it is chosen on.
pub fn sendable(queue: &[Entry]) -> usize {
    queue.iter().filter(|e| !e.parked()).count()
}

/// What the retry trigger compares: the entries the drain may send, and the parked ones.
pub fn retry_mark(queue: &[Entry]) -> (usize, usize) {
    let sendable = sendable(queue);
    (sendable, queue.len() - sendable)
}

/// The retry trigger: true when more entries may be sent than at the last call, a choice included,
/// which leaves the queue as long as it was, or when fewer are parked: a discard sends nothing
/// itself and frees the entries stopped behind it (Q4).
pub fn may_send_more(last: &std::cell::Cell<(usize, usize)>, queue: &[Entry]) -> bool {
    let now = retry_mark(queue);
    let (sendable, parked) = last.replace(now);
    now.0 > sendable || now.1 < parked
}

/// The versions parked since the last call, by storage key; the first call only learns what is
/// already parked.
pub fn newly_parked<'a>(seen: &mut Option<BTreeSet<String>>, queue: &'a [Entry]) -> Vec<&'a Entry> {
    let now: BTreeSet<String> = queue.iter().filter(|e| e.parked()).map(|e| e.key.clone()).collect();
    let fresh = match seen.as_ref() {
        Some(before) => queue.iter().filter(|e| e.parked() && !before.contains(&e.key)).collect(),
        None => Vec::new(),
    };
    *seen = Some(now);
    fresh
}

/// The toast's name: the entry's own when one entry is new, none for several.
pub fn toast_name(fresh: &[&Entry], name: impl Fn(&Entry) -> String) -> Option<String> {
    match fresh {
        [] => None,
        [one] => Some(name(one)),
        _ => Some(String::new()),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Discarded {
    Done,
    /// Nothing of the entry is live any more: sent or discarded elsewhere.
    NothingLeft,
    /// Storage holds another version than the one shown, or it is no longer parked: nothing is
    /// discarded.
    Moved,
    Failed,
}

/// The `x` key of `shown`, written only while `shown` is still the live version and parked.
pub fn discard_choice(store: &mut dyn Store, build: Build, shown: &Entry) -> Discarded {
    let snap = Snapshot::read_as(build, store);
    let Some(live) = snap.entries().into_iter().find(|e| e.id.is_some() && e.id == shown.id) else { return Discarded::NothingLeft };
    if live.key != shown.key || !live.parked() {
        return Discarded::Moved;
    }
    match leave(store, &snap, &live) {
        true => Discarded::Done,
        false => Discarded::Failed,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Written {
    Done,
    /// Nothing of the entry is live any more.
    Gone,
    /// Storage holds another version than the one shown, or it is no longer parked.
    Moved,
    Rejected,
    Failed,
}

/// A failure the open sheet shows itself: a toast would sit under it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    NotSaved,
    NotDiscarded,
}

/// What the sheet does once storage answered. `Reload` keeps it open on the entry's current
/// version, which the host mounts anew, or closes when that version is no longer parked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Then {
    Close,
    CloseNothingLeft,
    Reload,
    Fail(Failure),
}

/// `None` is a step storage could not run.
pub fn after_write(written: Option<Written>) -> Then {
    match written {
        Some(Written::Done | Written::Gone) => Then::Close,
        Some(Written::Moved) => Then::Reload,
        Some(Written::Rejected | Written::Failed) | None => Then::Fail(Failure::NotSaved),
    }
}

pub fn after_discard(discarded: Option<Discarded>) -> Then {
    match discarded {
        Some(Discarded::Done) => Then::Close,
        Some(Discarded::NothingLeft) => Then::CloseNothingLeft,
        Some(Discarded::Moved) => Then::Reload,
        Some(Discarded::Failed) | None => Then::Fail(Failure::NotDiscarded),
    }
}

/// Played once storage answered: success only for a choice this sheet wrote, an error for a
/// failure the sheet shows, nothing for a change gone or moved elsewhere.
pub fn haptic_after_write(written: Option<Written>) -> Option<Haptic> {
    match written {
        Some(Written::Done) => Some(Haptic::Success),
        Some(Written::Gone | Written::Moved) => None,
        Some(Written::Rejected | Written::Failed) | None => Some(Haptic::Error),
    }
}

pub fn haptic_after_discard(discarded: Option<Discarded>) -> Option<Haptic> {
    match after_discard(discarded) {
        Then::Fail(_) => Some(Haptic::Error),
        _ => None,
    }
}

/// What a sheet keeps of the read it opens on, in one storage step: the `l`, `x` and `s` keys of
/// `shown` storage holds, as `ends` names them, while `shown` is the live version and parked.
pub fn opened_on(store: &mut dyn Store, build: Build, shown: &Entry) -> Option<BTreeSet<String>> {
    let snap = Snapshot::read_as(build, store);
    let id = shown.id?;
    let live = snap.entries().into_iter().find(|e| e.id == Some(id))?;
    (live.key == shown.key && live.parked()).then(|| snap.ends_of(id))
}

/// The choice `op`, written as the next version of `shown` only while `shown` is still the live
/// version and parked, its `ends` the keys `read` holds (`opened_on`, when its sheet opened): a key
/// that reached storage since parks it again (SPEC 15.9.5).
pub fn write_choice(store: &mut dyn Store, build: Build, shown: &Entry, op: &OpKind, read: Option<&BTreeSet<String>>, rid: Uuid) -> Written {
    let snap = Snapshot::read_as(build, store);
    let Some(live) = snap.entries().into_iter().find(|e| e.id.is_some() && e.id == shown.id) else { return Written::Gone };
    if live.key != shown.key || !live.parked() {
        return Written::Moved;
    }
    if !takes_version(&snap, &live, op, None) {
        return Written::Rejected;
    }
    let Some(read) = read else { return Written::Moved };
    match write_chosen(store, &snap, &live, op, read, rid) {
        true => Written::Done,
        false => Written::Failed,
    }
}

/// The entry's own `op` with what its user chose: its target and type kept.
pub fn chosen_op(own: &OpKind, next: &NextVersion) -> Option<OpKind> {
    match (own, &next.intent) {
        (OpKind::Write(w), Some(intent)) => {
            Some(OpKind::Write(WriteOp { base: Some(next.base.clone()), base_rev: next.base_rev, intent: intent.clone(), ..w.clone() }))
        }
        (OpKind::Remove(r), None) => Some(OpKind::Remove(RemoveOp { base: Some(next.base.clone()), base_rev: next.base_rev, ..r.clone() })),
        _ => None,
    }
}

/// What the sheet was given to decide on.
#[derive(Clone, Debug, PartialEq)]
pub enum Material {
    Looked(Looked),
    /// A creation's own values, its project gone; `None` when they do not open.
    Creation(Option<Payload>),
    /// The entry opens under no key held here.
    Unopened,
}

#[derive(Clone, Debug)]
pub enum Basis {
    Pick(Pending),
    /// Nothing left to pick: this version is written as it stands.
    Ready(OpKind),
}

impl PartialEq for Basis {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Basis::Pick(a), Basis::Pick(b)) => a == b,
            (Basis::Ready(a), Basis::Ready(b)) => serde_json::to_value(a).ok() == serde_json::to_value(b).ok(),
            _ => false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Asked {
    pub basis: Basis,
    pub slot: Slot,
    /// The expense or project as it is on the project now.
    pub name: String,
    pub again: bool,
    /// The user's side is what this device holds, not a change: an entry with no `base`.
    pub on_device: bool,
}

/// A remove its user confirms: the row as it is now, and `op`, the remove of that row. `changed`
/// only when the row is known to have changed since the user deleted it.
#[derive(Clone, Debug)]
pub struct Removal {
    pub row: Payload,
    pub op: OpKind,
    pub changed: bool,
    pub again: bool,
}

impl PartialEq for Removal {
    fn eq(&self, other: &Self) -> bool {
        self.row == other.row && self.changed == other.changed && self.again == other.again && serde_json::to_value(&self.op).ok() == serde_json::to_value(&other.op).ok()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum View {
    Conflict(Box<Asked>),
    Remove(Box<Removal>),
    GoneExpense(Payload),
    NotAdded(Payload),
    GoneProject(Payload),
    RemovedGone,
    DiscardOnly,
    Unreachable(super::write_fresh::Later),
    /// M8, sheet 13: the original changed, or not, before the copy was committed.
    Move(Box<Removal>),
    /// M8, sheet 14: the copy landed in another project, then the original changed here.
    Moved(Box<Moved>),
    /// M8: the copy is parked, and its own sheet opens instead.
    Redirect(Uuid),
}

/// Sheet 14: the move's `remove` the user may confirm (`removal`), the project and row the copy
/// landed as, and `cancel`, the `remove` of that copy on the row read there now.
#[derive(Clone, Debug)]
pub struct Moved {
    pub removal: Removal,
    pub project: String,
    pub into: Uuid,
    pub row: i64,
    pub cancel: OpKind,
}

impl PartialEq for Moved {
    fn eq(&self, other: &Self) -> bool {
        self.removal == other.removal
            && (self.project.as_str(), self.into, self.row) == (other.project.as_str(), other.into, other.row)
            && serde_json::to_value(&self.cancel).ok() == serde_json::to_value(&other.cancel).ok()
    }
}

impl View {
    pub fn discard_only(&self) -> bool {
        matches!(self, View::GoneExpense(_) | View::NotAdded(_) | View::GoneProject(_) | View::RemovedGone | View::DiscardOnly)
    }
}

/// Deleted wins: a creation is only discarded, and so is a row gone or an entry this build cannot
/// write on. A remove is confirmed on the row shown, or discarded; a move's only discarded.
pub fn view_of(entry: &Entry, material: Material, label: &str, check: impl Fn(&Payload) -> Vec<Group>, sealer: &impl Sealer) -> View {
    let Some(own) = entry.op.as_ref().map(|q| q.op.clone()) else { return View::DiscardOnly };
    let slot = slot_of(entry);
    let asked = |basis: Basis, name: String, on_device: bool| {
        View::Conflict(Box::new(Asked { basis, slot, name: if name.is_empty() { label.to_string() } else { name }, again: asked_again(entry), on_device }))
    };
    match (kind_of(entry), material) {
        (Some(Kind::Add), Material::Creation(Some(mine))) if entry.gone() == Some(Gone::Row) => View::GoneExpense(mine),
        (Some(Kind::Add), Material::Creation(Some(mine))) => View::NotAdded(mine),
        (Some(Kind::Add) | None, _) => View::DiscardOnly,
        (Some(Kind::Delete), _) if moving(entry) => View::DiscardOnly,
        (_, Material::Creation(_) | Material::Unopened) => View::DiscardOnly,
        (Some(Kind::Delete), Material::Looked(looked)) => removal(entry, &own, looked, sealer).unwrap_or(View::DiscardOnly),
        (_, Material::Looked(Looked::WouldSend) | Material::Looked(Looked::Now(Outcome::Landed { .. }))) if has_base(&own) => {
            asked(Basis::Ready(own), String::new(), false)
        }
        (_, Material::Looked(Looked::Now(outcome))) => match outcome {
            Outcome::Parked(Park::Conflict(pending)) => {
                let name = name_of(&pending.seen.payload);
                asked(Basis::Pick(*pending), name, false)
            }
            Outcome::Parked(Park::NoBase { seen, mine: Some(mine) }) => {
                let name = name_of(&seen.payload);
                match unbased(slot, seen, &mine, &own, check, sealer) {
                    Some(basis) => asked(basis, name, true),
                    None => View::DiscardOnly,
                }
            }
            Outcome::Parked(Park::Gone { mine }) if slot == Slot::Project => View::GoneProject(mine),
            Outcome::Parked(Park::Gone { mine }) => View::GoneExpense(mine),
            Outcome::RetryLater(later) => View::Unreachable(later),
            _ => View::DiscardOnly,
        },
        _ => View::DiscardOnly,
    }
}

fn removal(entry: &Entry, own: &OpKind, looked: Looked, sealer: &impl Sealer) -> Option<View> {
    let (row, base, base_rev, changed) = match looked {
        Looked::Now(Outcome::Parked(Park::ChangedSinceRemoved(seen))) => (seen.payload, seen.pair, seen.rev, true),
        Looked::Now(Outcome::Parked(Park::NoBase { seen, mine: None })) => (seen.payload, seen.pair, seen.rev, false),
        Looked::WouldSend => match own {
            OpKind::Remove(RemoveOp { base: Some(base), base_rev, .. }) => (opened(sealer, Slot::Expense, base)?, base.clone(), *base_rev, false),
            _ => return None,
        },
        Looked::Now(Outcome::Landed { sent: false, .. }) => return Some(View::RemovedGone),
        Looked::Now(Outcome::RetryLater(later)) => return Some(View::Unreachable(later)),
        _ => return None,
    };
    let op = chosen_op(own, &NextVersion { base, base_rev, intent: None })?;
    Some(View::Remove(Box::new(Removal { row, op, changed, again: changed && asked_again(entry) })))
}

/// A move's remove read before 3.5.0, which names its creation in `after`: only discarded.
fn moving(entry: &Entry) -> bool {
    kind_of(entry) == Some(Kind::Delete) && entry.after.is_some() && !entry.whole_move()
}

/// M8: what storage holds of the copy a parked move's `remove` names, read when its sheet opens and
/// again in the step that acts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveCopy {
    Live { committed: bool },
    Parked(Uuid),
    /// Landed as `row`, `None` when stored once and deleted since; `into` the project its `a` key
    /// names, `None` without one (F4).
    Landed { row: Option<i64>, into: Option<Uuid> },
    Ended,
}

/// `None` for an entry that is no move read from 3.5.0, and for a move queued before it, whose copy
/// is an `add_expense` (F4): those keep 3.4.1's sheet, discard only.
pub fn move_copy(snap: &Snapshot, remove: &Entry) -> Option<MoveCopy> {
    let (true, Some(copy)) = (remove.whole_move(), remove.after) else { return None };
    if let Some(live) = snap.entries().into_iter().find(|e| e.id == Some(copy)) {
        if live.of() != remove.id {
            return None;
        }
        return Some(match live.parked() {
            true => MoveCopy::Parked(copy),
            false => MoveCopy::Live { committed: snap.committed(copy) },
        });
    }
    Some(match snap.landing(copy) {
        Some(row) => MoveCopy::Landed { row, into: snap.arrived_in(copy) },
        None => MoveCopy::Ended,
    })
}

/// The copy as read in its project for sheet 14.
#[derive(Clone, Debug, PartialEq)]
pub enum CopyRead {
    Exists(Seen),
    Gone,
    /// Refused, or it does not open: nothing to cancel it on.
    Unreadable,
    Later(Later),
}

pub fn copy_read(read: Read, sealer: &impl Sealer) -> CopyRead {
    match read {
        Read::Row(served) => match opened(sealer, Slot::Expense, &served.payload) {
            Some(payload) => CopyRead::Exists(Seen { pair: served.payload, payload, rev: served.rev, eid: served.eid }),
            None => CopyRead::Unreadable,
        },
        Read::Gone => CopyRead::Gone,
        Read::Rotating => CopyRead::Later(Later::Rotating),
        Read::Unreachable => CopyRead::Later(Later::Unreachable),
        Read::Refused { .. } => CopyRead::Unreadable,
    }
}

/// R': the `remove` of the copy, row `row` of `into`, on the copy as read there now.
pub fn copy_removal(into: Uuid, row: i64, seen: &Seen) -> OpKind {
    OpKind::Remove(RemoveOp { project_id: into, slot: Slot::Expense, eid: seen.eid, row: Some(row), base_rev: seen.rev, base: Some(seen.pair.clone()) })
}

/// Sheets 13 and 14 ask only on a look that found the original changed, or not: the row read is
/// what a "Move anyway" removes, as a choice on the `remove`.
fn changed_or_unchanged(entry: &Entry, own: &OpKind, looked: &Looked, sealer: &impl Sealer) -> Option<Removal> {
    match looked {
        Looked::Now(Outcome::Parked(Park::ChangedSinceRemoved(_))) | Looked::WouldSend => match removal(entry, own, looked.clone(), sealer)? {
            View::Remove(removal) => Some(*removal),
            _ => None,
        },
        _ => None,
    }
}

/// M8, row by row, for a parked move's `remove` read from 3.5.0: `copy` from storage, `looked` the
/// look on the original, `read` the copy read in its project when it landed there, `project` that
/// project's name.
pub fn move_view(entry: &Entry, copy: MoveCopy, looked: Looked, read: Option<CopyRead>, project: &str, sealer: &impl Sealer) -> View {
    let Some(own) = entry.op.as_ref().map(|q| q.op.clone()) else { return View::DiscardOnly };
    if let MoveCopy::Parked(id) = copy {
        return View::Redirect(id);
    }
    if let Looked::Now(Outcome::RetryLater(later)) = looked {
        return View::Unreachable(later);
    }
    match copy {
        MoveCopy::Live { committed: true } => View::Unreachable(Later::Unreachable),
        MoveCopy::Live { committed: false } => changed_or_unchanged(entry, &own, &looked, sealer).map_or(View::DiscardOnly, |r| View::Move(Box::new(r))),
        MoveCopy::Landed { row: Some(row), into: Some(into) } => match (changed_or_unchanged(entry, &own, &looked, sealer), read) {
            (Some(removal), Some(CopyRead::Exists(seen))) => {
                View::Moved(Box::new(Moved { removal, project: project.to_string(), into, row, cancel: copy_removal(into, row, &seen) }))
            }
            (Some(_), Some(CopyRead::Later(later))) => View::Unreachable(later),
            (Some(_), _) => View::DiscardOnly,
            (None, _) => match looked {
                Looked::Now(Outcome::Landed { sent: false, .. }) => View::RemovedGone,
                _ => View::DiscardOnly,
            },
        },
        MoveCopy::Landed { row: Some(_), into: None } => View::DiscardOnly,
        MoveCopy::Landed { row: None, .. } => removal(entry, &own, looked, sealer).unwrap_or(View::DiscardOnly),
        MoveCopy::Ended | MoveCopy::Parked(_) => View::DiscardOnly,
    }
}

fn shown_live(snap: &Snapshot, shown: &Entry) -> Result<Entry, Discarded> {
    let live = snap.entries().into_iter().find(|e| e.id.is_some() && e.id == shown.id).ok_or(Discarded::NothingLeft)?;
    match live.key == shown.key && live.parked() {
        true => Ok(live),
        false => Err(Discarded::Moved),
    }
}

/// M6 from a sheet, one storage step: the discard of a parked move's `remove` whose copy the sheet
/// showed live is the copy's `x`. If the copy is committed or no longer live, nothing is written
/// and the sheet derives its state again.
pub fn discard_move_choice(store: &mut dyn Store, build: Build, shown: &Entry) -> Discarded {
    let snap = Snapshot::read_as(build, store);
    let live = match shown_live(&snap, shown) {
        Ok(live) => live,
        Err(discarded) => return discarded,
    };
    match live.id.map(|id| discard_move(store, build, id)) {
        Some(MoveDiscard::CopyLeft) => Discarded::Done,
        Some(MoveDiscard::Failed) => Discarded::Failed,
        _ => Discarded::Moved,
    }
}

/// M8, sheet 14 "Cancel the move", one storage step: the `remove`'s `x` first, then `copy_remove`
/// (R') written as `build` writes an entry. A step cut between the two leaves the expense in both
/// projects, never in neither; R' failing once the `x` is written is no failed discard: the
/// `remove` has left, the sheet is derived again, and the copy is left behind for the undo (U2).
/// With R' written, the copy's `a` key is removed too (U4), so no undo queues a second R'.
pub fn cancel_after_copy(store: &mut dyn Store, build: Build, shown: &Entry, copy_remove: &Value) -> Discarded {
    let snap = Snapshot::read_as(build, store);
    let live = match shown_live(&snap, shown) {
        Ok(live) => live,
        Err(discarded) => return discarded,
    };
    if !leave(store, &snap, &live) {
        return Discarded::Failed;
    }
    if !write_change_as(build, store, std::slice::from_ref(copy_remove)) {
        return Discarded::Moved;
    }
    if let Some(copy) = live.after {
        drop_arrived(store, copy);
    }
    Discarded::Done
}

/// M6: a sheet of a move read from 3.5.0 that storage moved under it is derived again from storage,
/// as M8 gives it now; any other reload keeps the sheet as it is.
pub fn rederives(entry: &Entry, then: Then) -> bool {
    then == Then::Reload && entry.whole_move()
}

/// M8, sheet 14 "Move anyway": the choice `op` on the `remove`, refused while a removal of the copy,
/// row `row` of `into`, is live; its `ends` as [`write_choice`] takes them.
#[allow(clippy::too_many_arguments)]
pub fn write_move_anyway(store: &mut dyn Store, build: Build, shown: &Entry, op: &OpKind, into: Uuid, row: i64, read: Option<&BTreeSet<String>>, rid: Uuid) -> Written {
    let snap = Snapshot::read_as(build, store);
    let removing = snap.entries().into_iter().any(|e| e.project == Some(into) && e.row() == Some(row) && (kind_of(&e) == Some(Kind::Delete) || e.raw()["op"]["type"] == "delete_expense"));
    if removing {
        return Written::Rejected;
    }
    write_choice(store, build, shown, op, read, rid)
}

/// Whether the sheet reads the row as it is now.
pub fn reads_row(entry: &Entry) -> bool {
    matches!(kind_of(entry), Some(Kind::Edit | Kind::Project | Kind::Delete)) && !moving(entry)
}

/// The sheet found the row deleted: the entry's line says it can only be discarded.
pub fn found_gone(view: &View) -> bool {
    matches!(view, View::GoneExpense(_) | View::GoneProject(_) | View::RemovedGone)
}

fn has_base(op: &OpKind) -> bool {
    matches!(op, OpKind::Write(w) if w.base.is_some())
}

fn name_of(payload: &Payload) -> String {
    payload.get("name").and_then(Value::as_str).unwrap_or_default().to_string()
}

const NO_BASE: &str = "\u{0}counted.no-base";

/// The groups a form of this build lets its user change: the only ones an entry with no `base` can
/// have changed. Any other differs because the row moved, and keeps what the row holds.
fn editable(slot: Slot, group: &str) -> bool {
    match slot {
        Slot::Expense => matches!(group, "money" | "name" | "date" | "description" | "category"),
        Slot::Project => matches!(group, "name" | "emoji" | "status"),
    }
}

fn merge_kind(slot: Slot) -> merge::Kind {
    match slot {
        Slot::Expense => merge::Kind::Expense,
        Slot::Project => merge::Kind::Project,
    }
}

/// An entry with no `base` (a 3.4.0 entry parked by 3.4.1): every editable group in which the row
/// and the user's values differ is asked, as both sides changed it. So is an entry with no
/// `base_rev`, or whose row is served at it, whose `base` or row is of the old format and not as its
/// user saw it: the version its
/// picks make has the row read as `base`, its pair, which the replay writes while that pair is served.
pub fn unbased(slot: Slot, seen: Seen, mine: &Payload, own: &OpKind, check: impl Fn(&Payload) -> Vec<Group>, sealer: &impl Sealer) -> Option<Basis> {
    let mut mine = mine.clone();
    for key in [EID, SLOT] {
        if let (false, Some(value)) = (mine.contains_key(key), seen.payload.get(key)) {
            mine.insert(key.to_string(), value.clone());
        }
    }
    let mut base = mine.clone();
    for (group, keys) in merge::groups(merge_kind(slot)) {
        if editable(slot, group) && keys.iter().any(|k| seen.payload.get(*k) != mine.get(*k)) {
            for key in keys.iter() {
                base.insert(key.to_string(), Value::String(NO_BASE.into()));
            }
        }
    }
    match merge::merge(merge_kind(slot), &base, &seen.payload, &mine, check) {
        merge::Outcome::Choose(choice) if !choice.conflicts.iter().any(|c| c.group == Group::Known("entity")) => {
            Some(Basis::Pick(Pending { choice, seen }))
        }
        merge::Outcome::Merged { payload, .. } => chosen_op(own, &adopt(&seen, Some(&payload), sealer).ok()?).map(Basis::Ready),
        _ => None,
    }
}

/// How one pair of cards is drawn. `Newer` is a part this build cannot show, which it cannot let
/// its user pick either.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartKind {
    Money,
    Name,
    Date,
    Description,
    Category,
    ProjectName,
    Emoji,
    Status,
    /// A participant's default share count (backlog 16.23), by row.
    DefaultShares(i32),
    Newer,
}

pub fn part_kind(slot: Slot, group: &Group) -> PartKind {
    match (slot, group) {
        (Slot::Expense, Group::Known("money")) => PartKind::Money,
        (Slot::Expense, Group::Known("name")) => PartKind::Name,
        (Slot::Expense, Group::Known("date")) => PartKind::Date,
        (Slot::Expense, Group::Known("description")) => PartKind::Description,
        (Slot::Expense, Group::Known("category")) => PartKind::Category,
        (Slot::Project, Group::Known("name")) => PartKind::ProjectName,
        (Slot::Project, Group::Known("emoji")) => PartKind::Emoji,
        (Slot::Project, Group::Known("status")) => PartKind::Status,
        (Slot::Project, Group::Unknown(key)) => shared::default_shares_row(key).map_or(PartKind::Newer, PartKind::DefaultShares),
        _ => PartKind::Newer,
    }
}

pub type Picks = BTreeMap<Group, Side>;

/// The confirm is on once every part is picked; a part this build cannot show never is.
pub fn all_picked(asked: &Asked, picks: &Picks) -> bool {
    match &asked.basis {
        Basis::Ready(_) => true,
        Basis::Pick(pending) => pending.choice.conflicts.iter().all(|c| part_kind(asked.slot, &c.group) != PartKind::Newer && picks.contains_key(&c.group)),
    }
}

#[derive(Clone, Debug)]
pub enum Applied {
    Write(OpKind),
    /// The form refuses the picks: asked again over these parts.
    Again(Pending),
    Refused,
}

/// The version the picks make of `own`, as `write_fresh::resolve` computes it on the row shown.
pub fn apply_picks(asked: &Asked, picks: &Picks, own: &OpKind, check: impl Fn(&Payload) -> Vec<Group>, sealer: &impl Sealer) -> Applied {
    let pending = match &asked.basis {
        Basis::Ready(op) => return Applied::Write(op.clone()),
        Basis::Pick(pending) => pending,
    };
    if !all_picked(asked, picks) {
        return Applied::Refused;
    }
    let pick = |g: &Group| picks.get(g).copied().unwrap_or(Side::Theirs);
    match super::write_fresh::resolve(pending, pick, check, sealer) {
        Resolution::Version(next) => chosen_op(own, &next).map_or(Applied::Refused, Applied::Write),
        Resolution::Again(pending) => Applied::Again(*pending),
        Resolution::Refused(_) => Applied::Refused,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Money {
    pub amount: Option<f64>,
    pub expense_type: Option<ExpenseType>,
    pub payers: Vec<i32>,
    pub debts: Vec<(i32, f64)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Card {
    Money(Money),
    Text(Option<String>),
    Date(Option<String>),
    /// The category, or `None` for the one the name gives, and that name.
    Category(Option<String>, String),
    Project { name: String, description: Option<String> },
    Emoji(Option<String>),
    /// `None` when the project's column holds it.
    Status(Option<shared::ProjectStatus>),
    /// A participant row and its count.
    Shares(i32, u32),
    Newer,
}

fn text(p: &Payload, key: &str) -> Option<String> {
    p.get(key).and_then(Value::as_str).map(str::to_string)
}

fn money_of(p: &Payload) -> Money {
    let shares: Vec<(i32, f64, bool)> = p
        .get("shares")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|s| {
            let user = i32::try_from(s.get("userId")?.as_i64()?).ok()?;
            Some((user, s.get("amount")?.as_f64()?, s.get("isDebt")?.as_bool()?))
        })
        .collect();
    Money {
        amount: p.get("amount").and_then(Value::as_f64),
        expense_type: p.get("expenseType").and_then(Value::as_str).and_then(ExpenseType::parse),
        payers: shares.iter().filter(|s| !s.2 && s.1 > 0.0).map(|s| s.0).collect(),
        debts: shares.iter().filter(|s| s.2 && s.1 > 0.0).map(|s| (s.0, s.1)).collect(),
    }
}

pub fn card(kind: PartKind, side: &Payload) -> Card {
    match kind {
        PartKind::Money => Card::Money(money_of(side)),
        PartKind::Name | PartKind::Description => Card::Text(text(side, if kind == PartKind::Name { "name" } else { "description" })),
        PartKind::Date => Card::Date(text(side, "date")),
        PartKind::Category => Card::Category(text(side, "category"), text(side, "name").unwrap_or_default()),
        PartKind::ProjectName => Card::Project { name: text(side, "name").unwrap_or_default(), description: text(side, "description") },
        PartKind::Emoji => Card::Emoji(text(side, "emoji")),
        PartKind::Status => Card::Status(side.get("status").and_then(|s| serde_json::from_value(s.clone()).ok())),
        PartKind::DefaultShares(row) => Card::Shares(row, shared::default_shares_count(side.get(&shared::default_shares_key(row)))),
        PartKind::Newer => Card::Newer,
    }
}

/// One side's card. A category is shown as its row shows it, with the name that side would leave
/// on the row: its own when the name is asked too, else the row's.
pub fn side_card(asked: &Asked, conflict: &Conflict, side: Side) -> Card {
    let kind = part_kind(asked.slot, &conflict.group);
    let part = match side {
        Side::Theirs => &conflict.theirs,
        Side::Mine => &conflict.mine,
    };
    if kind != PartKind::Category {
        return card(kind, part);
    }
    let asked_name = match &asked.basis {
        Basis::Pick(pending) => pending.choice.conflicts.iter().find(|c| c.group == Group::Known("name")),
        Basis::Ready(_) => None,
    };
    let name = match (asked_name, side) {
        (Some(c), Side::Theirs) => text(&c.theirs, "name"),
        (Some(c), Side::Mine) => text(&c.mine, "name"),
        (None, _) => None,
    };
    Card::Category(text(part, "category"), name.unwrap_or_else(|| asked.name.clone()))
}

/// One value the user had entered, in the order the deleted sheets list them; empty ones left out.
#[derive(Clone, Debug, PartialEq)]
pub enum Field {
    Name(String),
    Amount(f64),
    Date(String),
    PaidBy(Vec<i32>),
    For(Vec<i32>),
    /// The category, or `None` for the one the name gives, and that name.
    Category(Option<String>, String),
    Description(String),
    ProjectName(String),
    Emoji(String),
}

pub fn entered(slot: Slot, p: &Payload) -> Vec<Field> {
    let filled = |key: &str| text(p, key).filter(|t| !t.trim().is_empty());
    let mut fields = Vec::new();
    match slot {
        Slot::Expense => {
            let money = money_of(p);
            fields.extend(filled("name").map(Field::Name));
            fields.extend(money.amount.map(Field::Amount));
            fields.extend(filled("date").map(Field::Date));
            if !money.payers.is_empty() {
                fields.push(Field::PaidBy(money.payers));
            }
            if !money.debts.is_empty() {
                fields.push(Field::For(money.debts.into_iter().map(|d| d.0).collect()));
            }
            fields.push(Field::Category(text(p, "category"), text(p, "name").unwrap_or_default()));
            fields.extend(filled("description").map(Field::Description));
        }
        Slot::Project => {
            fields.extend(filled("name").map(Field::ProjectName));
            fields.extend(filled("description").map(Field::Description));
            fields.extend(filled("emoji").map(Field::Emoji));
        }
    }
    fields
}

#[cfg(test)]
#[path = "queue_choice_tests.rs"]
mod tests;
