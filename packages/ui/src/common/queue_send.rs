//! The sender of a 3.4.1 `write` or `remove` (SPEC 15.9.5): an edit or a remove goes through
//! `write_fresh`, a creation is one `add_expense`. Storage is read again before every request
//! ([`before_attempt`]), so a version is sent only while it is the live one, and one that carries
//! `ends` only while `ends` names every `l`, `x` or `s` key of its id. [`send`] writes nothing to
//! the queue: [`settle`] writes what its [`Step`] lands or parks.

use std::future::Future;

use serde_json::Value;
use shared::entity;
use shared::merge::Payload;
use shared::{
    CreatableExpense, EditableProject, EncryptedPair, ExpensePayload, ExpenseWithPayments, HistoryAction, HistoryContext, HistoryEntity,
    HistoryPayload, ProjectDto,
};
use uuid::Uuid;

use super::offline_queue::{ArriveOp, Build, Entry, Gone, MoveOf, Moving, OpKind, ProjectEdit, QueuedOp, RemoveOp, Slot, Status, WriteOp, NEEDS_CHOICE};
use super::queue_store::{land, leave, park_arrive, takes_version, write_version, CopyEnd, Committed, LeftBehind, Snapshot, Store};
use crate::crypto::{decrypt_json, encrypt_padded_json};
use super::write_fresh::{
    self, check_for, expense_check, look, refused_or_later, write_fresh, Address, Answer, Deletion, Landing, Later, Looked, Op, Outcome, Outgoing, Park,
    Read, Refusal, Rows, Sealer,
};

#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    /// `sent` is false when nothing needed sending. `created` is the row a creation landed as, the
    /// stored one when an earlier send had landed: its `l` key names that row.
    Landed { sent: bool, created: Option<ExpenseWithPayments> },
    /// A creation the server stored once and whose row was deleted since (SPEC 15.9.1): it ends as
    /// landed, its `l` key naming no row, and says nothing.
    DeletedSince,
    Parked(Parked),
    Later(Later),
    /// Storage, read again before a request, no longer holds this version as the live one ready to
    /// send: nothing was sent by that attempt, and there is nothing to write.
    Moot,
    Refused(Refusal),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Parked {
    Fresh(Park),
    /// A creation whose project is gone: deleted wins, its one choice is its discard.
    CreationGone,
    /// The latest choice wins: a key of its id reached storage that its `ends` does not name, so
    /// its user chooses once more.
    Overtaken,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recheck {
    Send,
    Overtaken,
    Moot,
}

/// Storage read now, as `build` reads it: `entry` is sent only while it is still the live version
/// of its id, under the same key, ready, and not overtaken (SPEC 15.9.5, "The latest choice wins").
/// A version without `ends` follows the Q rules alone.
pub fn before_attempt(store: &mut dyn Store, build: Build, entry: &Entry) -> Recheck {
    if build < Build::V341 || entry.id.is_none() {
        return Recheck::Moot;
    }
    let now = Snapshot::read_as(build, store);
    let Some(live) = now.entries().into_iter().find(|e| e.id == entry.id) else { return Recheck::Moot };
    if live.key != entry.key || live.gen != entry.gen {
        return Recheck::Moot;
    }
    if now.overtaken(&live) {
        return Recheck::Overtaken;
    }
    match live.status {
        Status::Ready => Recheck::Send,
        _ => Recheck::Moot,
    }
}

/// M4, from 3.5.0: the read in the same step as the request of an `arrive`. It goes out only while
/// storage holds `copy` live at the version drained, ready, committed, and the `remove` it names in
/// `of` live. Ready depends on that `remove` (M1).
pub fn before_arrive(store: &mut dyn Store, build: Build, copy: &Entry) -> Recheck {
    if build < Build::V350 || copy.id.is_none() {
        return Recheck::Moot;
    }
    let now = Snapshot::read_as(build, store);
    let Some(live) = now.entries().into_iter().find(|e| e.id == copy.id) else { return Recheck::Moot };
    match (live.key == copy.key && live.gen == copy.gen && live.status == Status::Ready, live.moving) {
        (true, Some(Moving { remove: MoveOf::Live, committed: true, .. })) => Recheck::Send,
        _ => Recheck::Moot,
    }
}

/// M3: a move's `remove` that waits on its `arrive` alone, parked for its user from storage read
/// now. `park` refuses it, since it is not ready. Moot unless storage still holds `remove` live at
/// that version, waiting, and the `arrive` it names in `after` live and not committed.
pub fn park_move(store: &mut dyn Store, build: Build, remove: &Entry, rid: Uuid) -> Settled {
    let Some(own) = remove.op.as_ref().map(|queued| queued.op.clone()) else { return Settled::Storage };
    let now = Snapshot::read_as(build, store);
    let entries = now.entries();
    let Some(live) = entries.iter().find(|e| e.id == remove.id && e.key == remove.key && e.gen == remove.gen && e.status == Status::Waits) else {
        return Settled::Moot;
    };
    let copy = entries.iter().find(|c| c.id.is_some() && c.id == live.after && c.of() == remove.id);
    if !copy.is_some_and(|c| c.moving.is_some_and(|m| !m.committed)) {
        return Settled::Moot;
    }
    if !takes_version(&now, live, &own, Some(NEEDS_CHOICE)) {
        return Settled::Rejected;
    }
    match write_version(store, &now, live, &own, Some(NEEDS_CHOICE), rid) {
        true => Settled::Parked,
        false => Settled::Storage,
    }
}

/// SPEC 15.9.5, a version parked again once a key its `ends` does not name is read: a move's
/// `remove` that waits on its live `arrive`, not committed, is never picked, and M2 skips that
/// `arrive` while the `remove` is overtaken, so the drain finds it here, from its own read, and
/// parks it again through [`park_move`]. `skip` names the entries this replay set aside.
pub fn overtaken_move(queue: &[Entry], skip: impl Fn(&Entry) -> bool) -> Option<&Entry> {
    let copy_of = |r: &Entry| queue.iter().any(|c| c.id.is_some() && c.id == r.after && c.of() == r.id && c.moving.is_some_and(|m| !m.committed));
    queue.iter().find(|r| r.status == Status::Waits && r.overtaken && !skip(r) && copy_of(r))
}

/// M3, M5, F1: an `arrive` parked as gone, its reason stored, while storage holds it live and ready
/// at the version drained.
pub fn park_copy(store: &mut dyn Store, build: Build, copy: &Entry, gone: Gone, rid: Uuid) -> Settled {
    if before_attempt(store, build, copy) != Recheck::Send {
        return Settled::Moot;
    }
    let now = Snapshot::read_as(build, store);
    match park_arrive(store, &now, copy, gone, rid) {
        true => Settled::Parked,
        false => Settled::Storage,
    }
}

/// M5 after the `remove` ended: the copy is in no row of its project, so the `arrive` leaves, while
/// storage holds it live at the version drained. False only when its `x` key could not be written.
pub fn leave_unsent(store: &mut dyn Store, build: Build, copy: &Entry) -> bool {
    let now = Snapshot::read_as(build, store);
    match now.entries().into_iter().find(|e| e.id == copy.id && e.key == copy.key && e.gen == copy.gen) {
        Some(live) => leave(store, &now, &live),
        None => true,
    }
}

/// What the list of a project's expenses answered (M5). `Gone` is a 404 `PROJECT_NOT_FOUND`.
#[derive(Clone, Debug, PartialEq)]
pub enum Listed {
    Rows(Vec<shared::Expense>),
    Gone,
    Rotating,
    Unreachable,
    Refused { status: u16, code: String },
}

/// The server, as the look in a move's target project needs it: the list of its expenses, never a
/// read by the copy's id (M5).
pub trait Listing {
    fn list(&mut self, project_id: Uuid) -> impl Future<Output = Listed>;
}

/// M5, the look in B for the copy `id`.
#[derive(Clone, Debug, PartialEq)]
pub enum InTarget {
    /// One row's clear id is the copy's id.
    Found(shared::Expense),
    /// Every row was served with a `rev` and none has the copy's id, or the project is gone.
    NotFound,
    Wait(Later),
    /// A row was served without a `rev`: this server may serve no clear id, so nothing is known.
    Unknown,
    Refused(Refusal),
}

/// M5: a row created before 3.4.0 has no clear id, so "not found" is judged on `rev`, which a server
/// that serves clear ids serves on every row; a row with no clear id is never the copy.
pub fn look_in(listed: Listed, id: Uuid) -> InTarget {
    match listed {
        Listed::Rows(rows) => match rows.iter().find(|row| row.eid == Some(id)) {
            Some(row) => InTarget::Found(row.clone()),
            None if rows.iter().all(|row| row.rev.is_some()) => InTarget::NotFound,
            None => InTarget::Unknown,
        },
        Listed::Gone => InTarget::NotFound,
        Listed::Rotating => InTarget::Wait(Later::Rotating),
        Listed::Unreachable => InTarget::Wait(Later::Unreachable),
        Listed::Refused { status, code } => match refused_or_later(status, code) {
            Outcome::RetryLater(later) => InTarget::Wait(later),
            Outcome::Refused(refusal) => InTarget::Refused(refusal),
            _ => InTarget::Wait(Later::Unreachable),
        },
    }
}

/// What the look at a copy left behind found (U3).
#[derive(Clone, Debug, PartialEq)]
pub enum UndoLook {
    /// The original is served in its project and the copy is listed at `rev` 1: remove the copy.
    Undo(shared::Expense),
    /// Nothing to undo, now or later: the original is gone, the copy was changed or is gone, or a
    /// request in flight has had the time to land. Its `a` key goes.
    Drop,
    /// Nothing written: looked at again by a later replay, or the key leaves with `tidy`.
    Keep,
}

/// U3: the read of the original, row `row` of `from`, whatever its content, then the list of the
/// copy's project, judged as M5 judges it. "Not found" after the copy ended by its `x` is believed
/// only once that `x` is `settled_after_ms` old at `now_ms`: a request in flight can land until
/// then. An `x` with no `seq` is past it.
pub async fn look_left_behind<A: Rows, T: Listing>(origin: &mut A, target: &mut T, left: &LeftBehind, now_ms: i64, settled_after_ms: i64) -> UndoLook {
    let Ok(row) = i32::try_from(left.row) else { return UndoLook::Keep };
    match origin.read(Address::Expense { project_id: left.from, row }).await {
        Read::Row(_) => {}
        Read::Gone => return UndoLook::Drop,
        Read::Refused { status, code } => return refused_here(status, code),
        Read::Rotating | Read::Unreachable => return UndoLook::Keep,
    }
    match look_in(target.list(left.into).await, left.copy) {
        InTarget::Found(copy) if copy.rev == Some(1) => UndoLook::Undo(copy),
        InTarget::Found(_) => UndoLook::Drop,
        InTarget::NotFound => match left.copy_end {
            CopyEnd::Left { at: Some(at) } if now_ms.saturating_sub(at) < settled_after_ms => UndoLook::Keep,
            CopyEnd::Landed | CopyEnd::Left { .. } => UndoLook::Drop,
        },
        InTarget::Refused(_) => UndoLook::Drop,
        InTarget::Unknown | InTarget::Wait(_) => UndoLook::Keep,
    }
}

/// A refusal for good of the read of the original, or of the list of the copy's project (403 after
/// a key change, removed from the project): this device cannot undo there, and the design leaves
/// it so ("No access"). Its `a` key goes, so no replay asks again; a refusal that is not for good
/// is tried again later.
fn refused_here(status: u16, code: String) -> UndoLook {
    match refused_or_later(status, code) {
        Outcome::RetryLater(_) => UndoLook::Keep,
        _ => UndoLook::Drop,
    }
}

/// What an attempt of an `arrive` comes to (M3, M5); the drain writes it.
#[derive(Clone, Debug, PartialEq)]
pub enum Arrival {
    /// The copy's request went out, or the look in B found it (a landing as that row): settled as
    /// any creation.
    Sent(Step),
    /// The move's `remove` is parked for its user ([`park_move`]).
    ParkMove,
    /// The `arrive` is parked as gone ([`park_copy`]).
    ParkCopy(Gone),
    /// Its `remove` ended and the copy is not in B: the `arrive` leaves ([`leave_unsent`]).
    NotFound,
    /// The look on the `remove` was refused: that `remove` is refused here and listed.
    RemoveRefused(Refusal),
    CopyRefused(Refusal),
    /// The look in B could not tell: tried again later, nothing listed.
    Unknown,
    Later(Later),
    Moot,
    /// The commit could not be written (Q2c).
    Storage,
}

enum Check {
    Send,
    Changed,
    Gone,
    NoBase,
    Refused(Refusal),
    Later(Later),
}

fn check_of(looked: Looked) -> Check {
    match looked {
        Looked::WouldSend => Check::Send,
        Looked::Now(Outcome::Parked(Park::ChangedSinceRemoved(_))) => Check::Changed,
        Looked::Now(Outcome::Landed { sent: false, .. }) => Check::Gone,
        Looked::Now(Outcome::Parked(Park::NoBase { .. })) => Check::NoBase,
        Looked::Now(Outcome::Refused(refusal)) => Check::Refused(refusal),
        Looked::Now(Outcome::RetryLater(later)) => Check::Later(later),
        Looked::Now(_) => Check::Refused(Refusal::EntryUnreadable),
    }
}

/// One attempt of the `arrive` `copy`, from 3.5.0: `sent` is its op resealed under its project's
/// current key, which `sealer` seals under and `target` sends with. While its `remove` is live, the
/// check runs first (M3): `look` on that `remove`, `look_on` holding its project's rows and sealer and
/// the `remove` as `write_fresh` takes it, `None` when it cannot be prepared (refused). Not committed,
/// a would-send look commits (`commit`, M4) and only then is the request built; changed or `NoBase`
/// parks the `remove`, gone parks the copy, refused refuses the `remove`. Committed, every look but
/// gone or later sends the copy, and gone looks in B (M5). Once its `remove` has ended, a committed
/// copy is only looked for in B. `recheck` runs before the request ([`before_arrive`]).
#[allow(clippy::too_many_arguments)]
pub async fn send_arrive<A: Rows, SA: Sealer, T: Creations + Listing, ST: Sealer>(
    look_on: Option<(&mut A, &SA, &write_fresh::Entry)>,
    target: &mut T,
    sealer: &ST,
    build: Build,
    copy: &Entry,
    sent: &QueuedOp,
    history: &History,
    commit: impl FnOnce() -> Committed,
    recheck: impl FnMut() -> Recheck,
) -> Arrival {
    let (true, Some(moving), OpKind::Arrive(arrive)) = (build >= Build::V350 && copy.id == Some(sent.id), copy.moving, &sent.op) else {
        return Arrival::CopyRefused(Refusal::EntryUnreadable);
    };
    match (moving.remove, moving.committed) {
        (MoveOf::Live, _) => {}
        (MoveOf::Ended, true) => return in_target(target, arrive, sent.id, Arrival::NotFound).await,
        _ => return Arrival::Moot,
    }
    let check = match look_on {
        Some((rows, sealer_on, fresh)) => check_of(look(rows, sealer_on, fresh, expense_check).await),
        None => Check::Refused(Refusal::EntryDoesNotOpen),
    };
    match (moving.committed, check) {
        (_, Check::Later(later)) => Arrival::Later(later),
        (false, Check::Send) => match commit() {
            Committed::Done => send_copy(target, sealer, sent.id, arrive, history, recheck).await,
            Committed::Moot => Arrival::Moot,
            Committed::Storage => Arrival::Storage,
        },
        (false, Check::Changed | Check::NoBase) => Arrival::ParkMove,
        (false, Check::Gone) => Arrival::ParkCopy(Gone::Row),
        (false, Check::Refused(refusal)) => Arrival::RemoveRefused(refusal),
        (true, Check::Gone) => in_target(target, arrive, sent.id, Arrival::ParkCopy(Gone::Row)).await,
        (true, _) => send_copy(target, sealer, sent.id, arrive, history, recheck).await,
    }
}

async fn in_target<T: Listing>(target: &mut T, arrive: &ArriveOp, id: Uuid, not_found: Arrival) -> Arrival {
    match look_in(target.list(arrive.project_id).await, id) {
        InTarget::Found(row) => Arrival::Sent(Step::Landed { sent: true, created: Some(ExpenseWithPayments { expense: row, payments: Vec::new() }) }),
        InTarget::NotFound => not_found,
        InTarget::Wait(later) => Arrival::Later(later),
        InTarget::Unknown => Arrival::Unknown,
        InTarget::Refused(refusal) => Arrival::CopyRefused(refusal),
    }
}

/// The copy's `add_expense`, as a creation's: its id in clear once, its history built now.
async fn send_copy<T: Creations, F: FnMut() -> Recheck>(target: &mut T, sealer: &impl Sealer, id: Uuid, arrive: &ArriveOp, history: &History, recheck: F) -> Arrival {
    let write = WriteOp { project_id: arrive.project_id, slot: Slot::Expense, eid: Some(id), row: None, base_rev: None, base: None, intent: arrive.intent.clone() };
    let mut guarded = Guarded { server: target, recheck, stopped: None };
    let step = create(&mut guarded, sealer, id, &write, history).await;
    Arrival::Sent(match guarded.stopped {
        Some(Recheck::Overtaken) => Step::Parked(Parked::Overtaken),
        Some(_) => Step::Moot,
        None => step,
    })
}

/// Sends generation `entry.gen` of `sent`, the entry as `queue_replay::prepare` resealed it under
/// the project's current key, which `sealer` opens and seals under, and whose token `server`
/// sends with. `recheck` is called before each request; anything but [`Recheck::Send`] sends
/// nothing more. Only a build of 3.4.1 sends.
pub async fn send<R: Rows + Creations, S: Sealer>(
    server: &mut R,
    sealer: &S,
    build: Build,
    entry: &Entry,
    sent: &QueuedOp,
    history: &History,
    recheck: impl FnMut() -> Recheck,
) -> Step {
    if build < Build::V341 || entry.id != Some(sent.id) {
        return Step::Refused(Refusal::EntryUnreadable);
    }
    let mut guarded = Guarded { server, recheck, stopped: None };
    let step = match &sent.op {
        OpKind::Write(w) if creates(sent.id, w) => create(&mut guarded, sealer, sent.id, w, history).await,
        op => {
            let fresh = match fresh_entry(sent.id, entry.gen, op) {
                Ok(fresh) => fresh,
                Err(refusal) => return Step::Refused(refusal),
            };
            let moved = sent.after.is_some() && matches!(op, OpKind::Remove(_));
            let outcome = write_fresh(&mut guarded, sealer, &fresh, check_for(fresh.slot), |landing| replay_history(&landing, moved, history)).await;
            step_of(outcome)
        }
    };
    match guarded.stopped {
        Some(Recheck::Overtaken) => Step::Parked(Parked::Overtaken),
        Some(_) => Step::Moot,
        None => step,
    }
}

async fn create<R: Creations, F: FnMut() -> Recheck>(guarded: &mut Guarded<'_, R, F>, sealer: &impl Sealer, id: Uuid, write: &WriteOp, history: &History) -> Step {
    let request = match creation_request(id, write, sealer, history) {
        Ok(request) => request,
        Err(refusal) => return Step::Refused(refusal),
    };
    if !guarded.may_send() {
        return Step::Moot;
    }
    match guarded.server.create(request).await {
        Created::Landed(created) => Step::Landed { sent: true, created: Some(created) },
        Created::Gone => Step::Parked(Parked::CreationGone),
        Created::DeletedSince => Step::DeletedSince,
        Created::Rotating => Step::Later(Later::Rotating),
        Created::Unreachable => Step::Later(Later::Unreachable),
        Created::Refused { status, code } => step_of(refused_or_later(status, code)),
    }
}

fn step_of(outcome: Outcome) -> Step {
    match outcome {
        Outcome::Landed { sent, .. } => Step::Landed { sent, created: None },
        Outcome::Parked(park) => Step::Parked(Parked::Fresh(park)),
        Outcome::RetryLater(later) => Step::Later(later),
        Outcome::Refused(refusal) => Step::Refused(refusal),
    }
}

/// The server, asked through `recheck` before each request; once it answers anything but
/// [`Recheck::Send`], no request goes out and a send is answered as unreachable, which ends
/// `write_fresh` at once.
struct Guarded<'a, R, F> {
    server: &'a mut R,
    recheck: F,
    stopped: Option<Recheck>,
}

impl<R, F: FnMut() -> Recheck> Guarded<'_, R, F> {
    fn may_send(&mut self) -> bool {
        if self.stopped.is_none() {
            let now = (self.recheck)();
            if now != Recheck::Send {
                self.stopped = Some(now);
            }
        }
        self.stopped.is_none()
    }
}

impl<R: Rows, F: FnMut() -> Recheck> Rows for Guarded<'_, R, F> {
    async fn read(&mut self, at: Address) -> Read {
        self.server.read(at).await
    }

    async fn write(&mut self, at: Address, out: Outgoing) -> Answer {
        match self.may_send() {
            true => self.server.write(at, out).await,
            false => Answer::Unreachable,
        }
    }

    async fn delete(&mut self, at: Address, out: Deletion) -> Answer {
        match self.may_send() {
            true => self.server.delete(at, out).await,
            false => Answer::Unreachable,
        }
    }
}

/// One part of a history summary, as the forms word them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    Added(String),
    Edited(String),
    Deleted(String),
    /// The `remove` of a move, which names its creation in `after`.
    Moved(String),
    ProjectEdited(String),
    NameChanged { from: String, to: String },
    DescriptionAdded(String),
    DescriptionRemoved(String),
    DescriptionChanged { from: String, to: String },
}

/// Whom this device acts as in the project, read at replay, and how a line is worded: [`summary`]
/// in the app.
pub struct History {
    pub actor: Option<i32>,
    pub summary: fn(Line) -> String,
}

pub fn summary(line: Line) -> String {
    match line {
        Line::Added(name) => crate::tid!("history-expense-added", name: name),
        Line::Edited(name) => crate::tid!("history-expense-edited", name: name),
        Line::Deleted(name) => crate::tid!("history-expense-deleted", name: name),
        Line::Moved(name) => crate::tid!("history-expense-moved", name: name),
        Line::ProjectEdited(name) => crate::tid!("history-project-edited", name: name),
        Line::NameChanged { from, to } => crate::tid!("history-name-changed", from: from, to: to),
        Line::DescriptionAdded(value) => crate::tid!("history-description-added", value: value),
        Line::DescriptionRemoved(value) => crate::tid!("history-description-removed", value: value),
        Line::DescriptionChanged { from, to } => crate::tid!("history-description-changed", from: from, to: to),
    }
}

/// The history entry of an edit or a remove, built when it is sent, on the row it merged onto
/// (SPEC 15.9.5), as the forms build theirs. `moved` for a move's `remove`. A device that acts as
/// no participant records what 3.4.0 records: an edit credited to the author the row read names,
/// or nothing when it names none (`edit_expense_modal`); a remove as actor 0
/// (`delete_expense_request`); a project edit with no actor (`edit_project_modal`).
pub fn replay_history(landing: &Landing<'_>, moved: bool, history: &History) -> Option<HistoryPayload> {
    let named = |p: &Payload| text_of(p, "name");
    let author = landing.before.get("authorId").and_then(Value::as_i64).and_then(|id| i32::try_from(id).ok());
    let (action, entity, row, lines, actor) = match (landing.at, landing.after) {
        (Address::Project(_), after) => {
            (HistoryAction::Updated, HistoryEntity::Project, None, project_lines(landing.before, after.unwrap_or(landing.before)), Some(history.actor))
        }
        (Address::Expense { row, .. }, Some(after)) => {
            (HistoryAction::Updated, HistoryEntity::Expense, Some(row), vec![Line::Edited(named(after))], history.actor.or(author).map(Some))
        }
        (Address::Expense { row, .. }, None) if moved => {
            (HistoryAction::Deleted, HistoryEntity::Expense, Some(row), vec![Line::Moved(named(landing.before))], Some(Some(history.actor.unwrap_or(0))))
        }
        (Address::Expense { row, .. }, None) => {
            (HistoryAction::Deleted, HistoryEntity::Expense, Some(row), vec![Line::Deleted(named(landing.before))], Some(Some(history.actor.unwrap_or(0))))
        }
    };
    Some(recorded(action, entity, row, lines, actor?, history.summary))
}

/// `edit_project_modal`'s line: each of the name and the description that differs from the row
/// merged onto, joined, or the project's name when neither does.
fn project_lines(before: &Payload, after: &Payload) -> Vec<Line> {
    let mut lines = Vec::new();
    let (from, to) = (text_of(before, "name"), text_of(after, "name"));
    if to != from {
        lines.push(Line::NameChanged { from, to: to.clone() });
    }
    let (was, now) = (text_of(before, "description"), text_of(after, "description"));
    if now != was {
        lines.push(match (was.is_empty(), now.is_empty()) {
            (true, _) => Line::DescriptionAdded(now),
            (_, true) => Line::DescriptionRemoved(was),
            _ => Line::DescriptionChanged { from: was, to: now },
        });
    }
    if lines.is_empty() {
        lines.push(Line::ProjectEdited(to));
    }
    lines
}

fn recorded(action: HistoryAction, entity: HistoryEntity, row: Option<i32>, lines: Vec<Line>, actor: Option<i32>, summary: fn(Line) -> String) -> HistoryPayload {
    HistoryPayload {
        summary: lines.into_iter().map(summary).collect::<Vec<_>>().join(" • "),
        actor_user_id: actor,
        action: Some(action),
        entity: Some(entity),
        entity_id: row,
        extra: Default::default(),
    }
}

fn text_of(payload: &Payload, key: &str) -> String {
    payload.get(key).and_then(Value::as_str).unwrap_or_default().to_string()
}

/// What `add_expense` answers, as [`write_fresh::Answer`] reads a write: `Gone` is a 404 with
/// `PROJECT_NOT_FOUND`, `DeletedSince` one with `EXPENSE_NOT_FOUND`, which the server answers only
/// for an id it stored in that project and deleted since (SPEC 15.9.1), `Unreachable` a request
/// that got no answer.
#[derive(Clone, Debug, PartialEq)]
pub enum Created {
    Landed(ExpenseWithPayments),
    Gone,
    DeletedSince,
    Rotating,
    Unreachable,
    Refused { status: u16, code: String },
}

/// The server, as a creation needs it.
pub trait Creations {
    fn create(&mut self, request: CreatableExpense) -> impl Future<Output = Created>;
}

/// The `add_expense` of the creation `id`, as `entity_ids::new_expense` builds one: the sealed
/// `intent` sent as it is, `id` in clear as `client_op_id` and nothing else in clear. `sealer`
/// opens under the project's current key only, so an intent under any other is refused rather than
/// sent. Its history entry, its `entity_id` left to the server, is sealed under an id drawn at
/// random here, at each send (SPEC 15.9.1).
pub fn creation_request(id: Uuid, write: &WriteOp, sealer: &impl Sealer, history: &History) -> Result<CreatableExpense, Refusal> {
    let plain = sealer.open(&write.intent).map_err(|_| Refusal::EntryDoesNotOpen)?;
    if entity::read(&plain, entity::Slot::Expense) != Ok(Some(id)) {
        return Err(Refusal::EntryUnreadable);
    }
    let Ok(Value::Object(payload)) = serde_json::from_str::<ExpensePayload>(&plain).and_then(serde_json::to_value) else {
        return Err(Refusal::EntryUnreadable);
    };
    let refused = expense_check(&payload);
    if !refused.is_empty() {
        return Err(Refusal::Unfixable(refused));
    }
    let history = history.actor.map(|actor| recorded(HistoryAction::Created, HistoryEntity::Expense, None, vec![Line::Added(text_of(&payload, "name"))], Some(actor), history.summary));
    let history = history.map(|h| sealed_under_a_fresh_id(sealer, h)).transpose().map_err(Refusal::Seal)?;
    Ok(CreatableExpense {
        project_id: write.project_id,
        author_id: None,
        payload: write.intent.clone(),
        payers: Vec::new(),
        debtors: Vec::new(),
        history,
        client_op_id: Some(id),
    })
}

fn sealed_under_a_fresh_id(sealer: &impl Sealer, mut payload: HistoryPayload) -> Result<HistoryContext, String> {
    let eid = Uuid::new_v4();
    entity::bind(&mut payload.extra, entity::Slot::History, eid);
    let Value::Object(sealed) = serde_json::to_value(&payload).map_err(|e| e.to_string())? else {
        return Err("a history payload that is not an object".into());
    };
    Ok(HistoryContext { actor_user_id: None, payload: sealer.seal(&sealed)?, eid: Some(eid) })
}

/// The entry `write_fresh` takes for generation `gen` of the entry `id`, field for field. A row
/// that does not fit the server's `i32` is refused, never wrapped onto another row, and so is an
/// expense entry with no row that is no creation: one naming a queued creation in `after` is never
/// resolved through it (owner's decision, 2026-11-25).
pub fn fresh_entry(id: Uuid, gen: i64, op: &OpKind) -> Result<write_fresh::Entry, Refusal> {
    let gen = u64::try_from(gen).map_err(|_| Refusal::EntryUnreadable)?;
    let (project_id, slot, eid, row, base_rev, base, op) = match op {
        OpKind::Write(w) if creates(id, w) => return Err(Refusal::Creation),
        OpKind::Write(w) => (w.project_id, w.slot, w.eid, w.row, w.base_rev, w.base.clone(), Op::Write { intent: w.intent.clone() }),
        OpKind::Remove(r) => (r.project_id, r.slot, r.eid, r.row, r.base_rev, r.base.clone(), Op::Remove),
        _ => return Err(Refusal::EntryUnreadable),
    };
    if slot == Slot::Expense && row.is_none() {
        return Err(Refusal::Unaddressed);
    }
    let row = row.map(i32::try_from).transpose().map_err(|_| Refusal::Unaddressed)?;
    let slot = match slot {
        Slot::Expense => write_fresh::Slot::Expense,
        Slot::Project => write_fresh::Slot::Project,
    };
    Ok(write_fresh::Entry { id, gen, project_id, slot, eid, row, base_rev, base, op })
}

/// A creation names no row and has its entry's id as `eid` (SPEC 15.9.5).
fn creates(id: Uuid, write: &WriteOp) -> bool {
    write.slot == Slot::Expense && write.row.is_none() && write.eid == Some(id)
}

/// What settling a step wrote to the queue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settled {
    Landed,
    Parked,
    /// Storage no longer holds this version as the live one ready to send: nothing is written, and
    /// the drain reads storage again.
    Moot,
    /// A marker or a version could not be written (Q2c): the entry stays.
    Storage,
    /// A version `write_version` never takes: nothing is written, and the entry is refused here.
    Rejected,
    /// Nothing to write: the entry stays as it is.
    Kept,
}

/// Q2b and the parks of SPEC 15.9.5 for `step`, storage read again in the same step. A request the
/// server took lands whatever storage holds now. A creation whose row was deleted since landed too,
/// unless its generation left meanwhile (a discard, a forget, an erase): that choice stands. A
/// landing with nothing sent and a park are written only while `entry` is still the live version
/// and ready, since `land` checks nothing, and a park
/// is written from this read, so that a version overtaken since carries the keys that overtook it.
/// A park keeps the entry's own `op`, never the one resealed for the request (Q5).
pub fn settle(store: &mut dyn Store, build: Build, entry: &Entry, step: &Step, rid: Uuid) -> Settled {
    let own = entry.op.as_ref().map(|queued| queued.op.clone());
    let parked = |store: &mut dyn Store| match (&own, step) {
        (Some(OpKind::Arrive(_)), Step::Parked(Parked::CreationGone)) => park_copy(store, build, entry, Gone::Project, rid),
        (Some(op), _) => park(store, build, entry, op, rid),
        (None, _) => Settled::Storage,
    };
    match step {
        Step::Landed { sent: true, created } => landed(store, build, entry, created.as_ref().map(|c| i64::from(c.expense.id))),
        Step::Landed { sent: false, .. } => match before_attempt(store, build, entry) {
            Recheck::Send => landed(store, build, entry, None),
            Recheck::Overtaken => parked(store),
            Recheck::Moot => Settled::Moot,
        },
        Step::DeletedSince => {
            let now = Snapshot::read_as(build, store);
            match now.is_live(entry) {
                true => match land(store, &now, entry, None) {
                    true => Settled::Landed,
                    false => Settled::Storage,
                },
                false => Settled::Moot,
            }
        }
        Step::Parked(_) => parked(store),
        Step::Moot => Settled::Moot,
        Step::Later(_) | Step::Refused(_) => Settled::Kept,
    }
}

fn landed(store: &mut dyn Store, build: Build, entry: &Entry, row: Option<i64>) -> Settled {
    let now = Snapshot::read_as(build, store);
    match land(store, &now, entry, row) {
        true => Settled::Landed,
        false => Settled::Storage,
    }
}

/// The next version of `entry`, holding `op`, parked for its user, from storage read now. Moot when
/// storage no longer holds `entry` live and ready, before the write or after a write that failed;
/// rejected when `write_version` never takes that version.
pub fn park(store: &mut dyn Store, build: Build, entry: &Entry, op: &OpKind, rid: Uuid) -> Settled {
    if before_attempt(store, build, entry) == Recheck::Moot {
        return Settled::Moot;
    }
    let now = Snapshot::read_as(build, store);
    if !takes_version(&now, entry, op, Some(NEEDS_CHOICE)) {
        return Settled::Rejected;
    }
    if write_version(store, &now, entry, op, Some(NEEDS_CHOICE), rid) {
        return Settled::Parked;
    }
    match before_attempt(store, build, entry) {
        Recheck::Moot => Settled::Moot,
        _ => Settled::Storage,
    }
}

/// SPEC 15.9.5: the `write` or `remove` a type up to 3.4.0 is parked as when the server refuses it
/// with `REV_REQUIRED` or a 404, its `id`, project and row kept, no `base`. An expense keeps its
/// stored payload as `intent`, as `write_version` requires. The project row's `intent` is `sent`,
/// the entry as `prepare` resealed it under `key`, applied to `row`, sealed under `key`; a whole
/// payload a build before 3.2.5 queued is its own `intent`. With no `row`, or one that does not
/// open under `key`, it holds only the fields the entry edits (owner's decision, 2026-11-25).
pub fn parked_conversion(entry: &Entry, sent: &QueuedOp, row: Option<&ProjectDto>, key: &[u8; 32]) -> Option<OpKind> {
    let unbased = |project_id, slot, eid, row, intent| OpKind::Write(WriteOp { project_id, slot, eid, row, base_rev: None, base: None, intent });
    Some(match (&entry.op.as_ref()?.op, &sent.op) {
        (OpKind::AddExpense(c), _) => unbased(c.project_id, Slot::Expense, entry.id, None, c.payload.clone()),
        (OpKind::EditExpense(e), _) => unbased(e.project_id, Slot::Expense, None, Some(e.id.into()), e.payload.clone()),
        (OpKind::DeleteExpense(d), _) => {
            OpKind::Remove(RemoveOp { project_id: d.project_id, slot: Slot::Expense, eid: None, row: Some(d.id.into()), base_rev: None, base: None })
        }
        (OpKind::UpdateProject(_), OpKind::UpdateProject(p)) => {
            let intent = match &p.payload {
                Some(whole) => whole.clone(),
                None => {
                    let status = ProjectEdit { project_id: p.id, name_description: None, status: p.status.clone(), history: None, emoji: None };
                    project_intent(&status, row, key)?
                }
            };
            unbased(p.id, Slot::Project, None, None, intent)
        }
        (OpKind::EditProject(_), OpKind::EditProject(edit)) => unbased(edit.project_id, Slot::Project, None, None, project_intent(edit, row, key)?),
        _ => return None,
    })
}

fn project_intent(edit: &ProjectEdit, row: Option<&ProjectDto>, key: &[u8; 32]) -> Option<EncryptedPair> {
    match row.map(|row| (row, edit.apply(key, row))) {
        Some((_, Ok(EditableProject { payload: Some(applied), .. }))) => Some(applied),
        Some((row, Ok(_))) => Some(row.payload.clone()),
        _ => encrypt_padded_json(key, &edited_fields(edit, key)?).ok(),
    }
}

/// The project payload's fields `edit` sets, as `ProjectPayload` writes them: a description or an
/// emoji set back to none is left out.
fn edited_fields(edit: &ProjectEdit, key: &[u8; 32]) -> Option<Payload> {
    let mut fields = Payload::new();
    if let Some(sealed) = &edit.name_description {
        let (name, description): (String, Option<String>) = decrypt_json(key, sealed).ok()?;
        fields.insert("name".into(), Value::String(name));
        if let Some(description) = description {
            fields.insert("description".into(), Value::String(description));
        }
    }
    if let Some(status) = &edit.status {
        fields.insert("status".into(), serde_json::to_value(status).ok()?);
    }
    if let Some(sealed) = &edit.emoji {
        if let Some(emoji) = decrypt_json::<Option<String>>(key, sealed).ok()?.filter(|e| shared::emoji::is_allowed_emoji(e)) {
            fields.insert("emoji".into(), Value::String(emoji));
        }
    }
    Some(fields)
}

#[cfg(test)]
#[path = "queue_send_tests.rs"]
mod tests;
