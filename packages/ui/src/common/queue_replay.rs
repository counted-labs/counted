use api::expenses::expenses_controller::{add_expense, delete_expense, edit_expense};
use shared::time::DateTime;
use api::projects::projects_controller::{get_project, update_project_by_id};
use dioxus::fullstack::{Json, RequestError};
use dioxus::prelude::*;
use shared::{ExpenseWithPayments, ProjectDto};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashSet};
use uuid::Uuid;

use super::error_utils::{
    error_message, is_project_stale_error, is_rate_limited, refusal_message, is_rev_required_error, is_stale_rev_error, RATE_LIMIT_RETRY_MS, REQUEST_PACE_MS,
};
use super::sleep;
use super::local_storage::{cached_project_row, key_of, previous_keys_of, read_from_ls, reads_newer_format, LocalStorageState};
use super::offline_queue::{outgoing, read_queue, read_queue_as, Build, Entry, MoveOf, Moving, OpKind, Queue, QueuedOp, Slot, Status, BUILD};
use super::project_token::scope_key;
use super::project_write::replay_project_edit;
use super::queue_send::{
    before_arrive, before_attempt, fresh_entry, leave_unsent, look_left_behind, overtaken_move, park, park_copy, park_move, parked_conversion, send, send_arrive, settle, summary,
    Arrival, Creations, History, Listing, Recheck, Settled, Step, UndoLook,
};
use super::queue_store::{drop_arrived, in_one_step, land, leave, move_old, next_to_send, tidy, undo_copy, Committed, LeftBehind, Moved, Snapshot, Store, Undone, OLD_KEY};
use super::write_fresh::{self, KeySealer, Later, Refusal, Rows, Seen};
use super::write_fresh_rows::ServerRows;

/// A `write` or a `remove` reads its row, then writes it: two requests, under nginx's drain rate
/// with room for what the page itself sends, so a category given to 500 expenses is not refused.
const FRESH_WRITE_PACE_MS: u32 = 240;

/// Why a replay could not finish, as data rather than a sentence.
///
/// `replay_queue` runs inside a spawned task, where `tid!` would have to reach the i18n context
/// through `consume_context`. Handing the variant back and translating in `AppLayout` keeps the
/// lookup on the render path, and keeps every key a literal the `i18n` scanner can check.
#[derive(Clone, PartialEq, Debug)]
pub enum SyncFailure {
    /// The queued edit/other targets something the server no longer has. Carries the label.
    ConflictEdit(String),
    ConflictOther(String),
    /// A sealed pair of the entry opens under no key this device holds for its project: sent, it
    /// would be a row nobody can read, so it stays and holds its project's entries behind it.
    /// Carries the label, empty when it does not open either.
    Held(String),
    /// Refused, or not sent: the entry is kept. Carries the server's message.
    Error(String),
    /// A marker could not be written (SPEC §15.9.5 Q2c): the entry stays and is sent again later.
    Storage,
}

/// What the server wrote for an expense op, handed to `on_landed` before the op leaves the queue,
/// so the row listed under a pending id is replaced in the same render instead of vanishing until
/// a refetch.
#[derive(Clone, PartialEq)]
pub enum Landed {
    Added(ExpenseWithPayments),
    Edited(ExpenseWithPayments),
    Deleted(i32),
}

#[derive(Clone, PartialEq, Debug)]
pub struct ReplayEnd {
    /// The keys held when the drain stopped with entries still queued, `None` once it is empty.
    pub blocked: Option<HeldKeys>,
    /// A project op landed or an op was dropped: only a refetch settles what the page shows.
    pub refetch: bool,
    /// Stopped on a failure that is not a refusal (Q4): the web sees no connectivity change to
    /// retry on, so the caller tries again after a while.
    pub transient: bool,
}

/// The entries the server refused for good (Q4) in this tab, with its message: listed as unsent
/// (Q9) and tried again by the next drain.
pub static REFUSED: GlobalSignal<BTreeMap<Uuid, String>> = Signal::global(BTreeMap::new);

thread_local! {
    static FLASHED: std::cell::RefCell<HashSet<Uuid>> = std::cell::RefCell::new(HashSet::new());
    static LANDED_HERE: std::cell::RefCell<HashSet<Uuid>> = std::cell::RefCell::new(HashSet::new());
    static UNDO_TRIED: std::cell::RefCell<HashSet<Uuid>> = std::cell::RefCell::new(HashSet::new());
    static X_SEEN_AHEAD: std::cell::RefCell<std::collections::HashMap<Uuid, i64>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

/// Whether a copy left behind (U2) waits for a replay this process has not given it yet: a replay
/// then starts with no entry queued. Each such copy starts one replay at most; the replays of queued
/// entries look at it again, once each (U3).
pub fn undo_waiting() -> bool {
    undo_waiting_as(BUILD)
}

fn undo_waiting_as(build: Build) -> bool {
    if build < Build::V350 {
        return false;
    }
    let snap = Snapshot::read_as(build, &mut super::queue_store::device_store());
    snap.left_behind().iter().any(|left| !UNDO_TRIED.with_borrow(|tried| tried.contains(&left.copy)))
}

/// Whether this tab's replay landed `id`: a pending row another tab landed is brought by a refetch.
pub fn landed_here(id: Uuid) -> bool {
    LANDED_HERE.with_borrow(|l| l.contains(&id))
}

/// Who may send (Q2e): on the web the tab that holds the Web Lock `counted-drain`, or where there
/// is none, a visible tab; the demo alone in its sessionStorage; the one replay of a native process.
#[cfg(target_arch = "wasm32")]
enum DrainLock {
    /// The lock, and the epoch it was taken under: a `pagehide` lets it go and moves the epoch on.
    Held(#[allow(dead_code)] super::web_dom::LockRelease, u64),
    WhileVisible,
    Alone,
}

#[cfg(target_arch = "wasm32")]
impl DrainLock {
    async fn take() -> Option<Self> {
        use super::web_dom::{acquire_lock, lock_epoch, page_gone, page_visible, release_on_page_hide};
        if super::persist::is_demo() {
            return Some(DrainLock::Alone);
        }
        if page_gone() {
            return None;
        }
        let epoch = lock_epoch();
        match acquire_lock(DRAIN_LOCK).await {
            Some(release) if epoch == lock_epoch() && !page_gone() => {
                release_on_page_hide(&release);
                Some(DrainLock::Held(release, epoch))
            }
            Some(_) => None,
            None => page_visible().then_some(DrainLock::WhileVisible),
        }
    }

    /// False once the lock was let go on `pagehide`, even after a `pageshow`: that session ends, and
    /// the next replay takes the lock again.
    fn may_send(&self) -> bool {
        use super::web_dom::{lock_epoch, page_gone, page_visible};
        match self {
            DrainLock::Held(_, epoch) => *epoch == lock_epoch() && !page_gone(),
            DrainLock::WhileVisible => !page_gone() && page_visible(),
            DrainLock::Alone => true,
        }
    }

    /// A hidden tab lets the lock go after each entry and asks for it again, so that a visible tab
    /// waiting for it, queued first by the Web Locks, takes its turn.
    fn yields(&self) -> bool {
        matches!(self, DrainLock::Held(..)) && !super::web_dom::page_visible()
    }
}

#[cfg(target_arch = "wasm32")]
const DRAIN_LOCK: &str = "counted-drain";

#[cfg(not(target_arch = "wasm32"))]
struct DrainLock;

#[cfg(not(target_arch = "wasm32"))]
impl DrainLock {
    async fn take() -> Option<Self> {
        Some(DrainLock)
    }

    fn may_send(&self) -> bool {
        true
    }

    fn yields(&self) -> bool {
        false
    }
}

/// How a session under the lock ended.
enum Session {
    /// The keys held when it stopped with entries still queued, `None` once the queue is empty.
    Done(Option<HeldKeys>),
    /// Rate limited: waited out with the lock let go.
    RateLimited(String),
    /// A hidden tab let the lock go after an entry, to take it again.
    Yielded,
    /// Stopped on a failure that is not a refusal: sent again later.
    Failed(HeldKeys),
}

/// Drains the queue one entry at a time (SPEC §15.9.5 Q2e), each read from storage: an entry held,
/// waiting or refused for good stops its project's entries behind it and the others go on (Q4); a
/// 404 drops the entry with a notice, or lands it for a delete (Q3); a failure to reach the server
/// stops the drain.
/// Q0: the old key moves at start and on a `storage` event for it, online or not and under no lock,
/// so that an entry an older build queued sorts before any change made since. Handlers and the drain
/// move it too.
pub fn move_old_key(mut pending: Signal<Queue>) {
    let moved = in_one_step(|store| {
        let snap = Snapshot::read(store);
        move_old(store, &snap)
    });
    if moved.is_some_and(|m| m != Moved::Nothing) {
        pending.set(read_queue());
    }
}

pub async fn replay_queue(
    pending: Signal<Queue>,
    mut conflict_msg: Signal<Option<SyncFailure>>,
    on_landed: Callback<Landed>,
) -> ReplayEnd {
    let mut refetch = false;
    let mut refused_now = HashSet::new();
    let mut undone_now = HashSet::new();
    let mut waited = false;
    let mut retried = false;
    loop {
        let end = {
            let Some(lock) = DrainLock::take().await else {
                return ReplayEnd { blocked: Some(held_keys(&read_from_ls())), refetch, transient: false };
            };
            sleep(0).await;
            drain(BUILD, pending, conflict_msg, on_landed, &lock, &mut refetch, &mut refused_now, &mut undone_now, &mut waited, &|key| ServerRows { key }).await
        };
        match end {
            Session::Done(blocked) => return done(blocked, refetch, waited),
            Session::Failed(blocked) => return ReplayEnd { blocked: Some(blocked), refetch, transient: true },
            Session::Yielded => {}
            Session::RateLimited(_) if !retried => {
                retried = true;
                sleep(RATE_LIMIT_RETRY_MS).await;
            }
            Session::RateLimited(message) => {
                conflict_msg.set(Some(SyncFailure::Error(message)));
                return ReplayEnd { blocked: Some(held_keys(&read_from_ls())), refetch, transient: true };
            }
        }
    }
}

/// One session under the lock, storage read as `build` reads it. Each step reads storage, moves the
/// old key (Q0) and tidies as one step, which on the phone is one write of the file. Under 3.4.1 an
/// entry answered `STALE_REV` on every attempt waits with its project's entries behind it for the
/// rest of the replay, unlisted, and `waited` asks for the replay to be tried again later.
#[allow(clippy::too_many_arguments)]
async fn drain<S: Rows + Creations + Listing>(
    build: Build,
    mut pending: Signal<Queue>,
    mut conflict_msg: Signal<Option<SyncFailure>>,
    on_landed: Callback<Landed>,
    lock: &DrainLock,
    refetch: &mut bool,
    refused_now: &mut HashSet<Uuid>,
    undone_now: &mut HashSet<Uuid>,
    waited: &mut bool,
    server: &impl Fn([u8; 32]) -> S,
) -> Session {
    let mut pace = None;
    loop {
        if let Some(pace) = pace {
            sleep(pace).await;
        }
        pace = Some(REQUEST_PACE_MS);
        let state = read_from_ls();
        if !lock.may_send() {
            return Session::Done(Some(held_keys(&state)));
        }
        let read = in_one_step(|store| {
            let mut snap = Snapshot::read_as(build, store);
            if move_old(store, &snap) != Moved::Nothing {
                snap = Snapshot::read_as(build, store);
            }
            tidy(store, &snap);
            let left = snap.left_behind_after_tidy(store);
            let mut shown = snap.queue();
            shown.extend(snap.not_moved(store.get(OLD_KEY), store.now_ms()));
            (snap, shown, left)
        });
        let Some((snap, shown, left)) = read else {
            conflict_msg.set(Some(SyncFailure::Storage));
            return Session::Done(Some(held_keys(&state)));
        };
        let queue = snap.queue();
        if *pending.peek() != shown {
            pending.set(shown.clone());
        }
        match undo_next(build, left, &state, server, DateTime::now_utc().unix_millis(), undone_now).await {
            None => {
                conflict_msg.set(Some(SyncFailure::Storage));
                return Session::Done(Some(held_keys(&state)));
            }
            Some(Some(_)) => continue,
            Some(None) => {}
        }
        if let Some((remove, id)) = overtaken_move(&queue, |e| e.id.is_some_and(|id| refused_now.contains(&id))).and_then(|r| Some((r, r.id?))) {
            let settled = in_one_step(|store| park_move(store, build, remove, Uuid::new_v4())).unwrap_or(Settled::Storage);
            if !settled_park(settled, id, refetch, refused_now) {
                conflict_msg.set(Some(SyncFailure::Storage));
                return Session::Done(Some(held_keys(&state)));
            }
            continue;
        }
        let mut held: Vec<(Uuid, String)> = Vec::new();
        let next = next_to_send(&queue, |entry| match (entry.id, prepare(entry, &state)) {
            (Some(id), _) if refused_now.contains(&id) => true,
            (Some(id), Err(SyncFailure::Held(name))) => {
                held.push((id, name));
                true
            }
            (_, result) => result.is_err(),
        });
        if let Some((_, name)) = held.into_iter().find(|(id, _)| FLASHED.with_borrow_mut(|f| f.insert(*id))) {
            conflict_msg.set(Some(SyncFailure::Held(name)));
        }
        let Some((entry, id, (sealed, key))) =
            next.and_then(|i| Some((&queue[i], queue[i].id?, prepare(&queue[i], &state).ok()?)))
        else {
            return Session::Done((!shown.is_empty()).then(|| held_keys(&state)));
        };
        let marked = |mark: &dyn Fn(&mut dyn Store) -> bool| in_one_step(|store| mark(store)) == Some(true);
        let parked = |op: Option<OpKind>| match op {
            Some(op) => in_one_step(|store| park(store, build, entry, &op, Uuid::new_v4())).unwrap_or(Settled::Storage),
            None => Settled::Kept,
        };
        let step = match (&sealed.op, entry.moving) {
            (OpKind::Arrive(_), Some(moving)) if build >= Build::V350 => {
                let tried = arrive_step(build, &snap, &state, entry, id, &sealed, key, moving, server, refetch, refused_now, waited, conflict_msg).await;
                let Some(step) = tried else {
                    conflict_msg.set(Some(SyncFailure::Storage));
                    return Session::Done(Some(held_keys(&state)));
                };
                Some(step)
            }
            _ if build >= Build::V341 && matches!(sealed.op, OpKind::Write(_) | OpKind::Remove(_)) => {
                pace = Some(FRESH_WRITE_PACE_MS);
                let history = History { actor: acting_as(&state, entry.project), summary };
                let recheck = || in_one_step(|store| before_attempt(store, build, entry)).unwrap_or(Recheck::Moot);
                Some(send(&mut server(key), &KeySealer(&key), build, entry, &sealed, &history, recheck).await)
            }
            _ => None,
        };
        if let Some(step) = step {
            if step == Step::DeletedSince {
                if !end_deleted_since(build, entry, id, refetch) {
                    conflict_msg.set(Some(SyncFailure::Storage));
                    return Session::Done(Some(held_keys(&state)));
                }
            } else {
                match in_one_step(|store| settle(store, build, entry, &step, Uuid::new_v4())).unwrap_or(Settled::Storage) {
                    Settled::Landed => {
                        award_if_waited(&sealed);
                        REFUSED.write().remove(&id);
                        LANDED_HERE.with_borrow_mut(|l| l.insert(id));
                        let removed = matches!(sealed.op, OpKind::Remove(_)).then(|| entry.row().and_then(|row| i32::try_from(row).ok())).flatten();
                        match (step, removed) {
                            (Step::Landed { created: Some(created), .. }, _) => on_landed.call(Landed::Added(created)),
                            (_, Some(row)) => on_landed.call(Landed::Deleted(row)),
                            _ => *refetch = true,
                        }
                    }
                    settled @ (Settled::Parked | Settled::Moot | Settled::Storage | Settled::Rejected) => {
                        if !settled_park(settled, id, refetch, refused_now) {
                            conflict_msg.set(Some(SyncFailure::Storage));
                            return Session::Done(Some(held_keys(&state)));
                        }
                    }
                    Settled::Kept => match step {
                        Step::Later(Later::Stale) => {
                            refused_now.insert(id);
                            *waited = true;
                        }
                        Step::Later(later) => {
                            let e = later_error(later);
                            if is_rate_limited(&e) {
                                return Session::RateLimited(error_message(&e));
                            }
                            conflict_msg.set(Some(SyncFailure::Error(error_message(&e))));
                            return Session::Failed(held_keys(&state));
                        }
                        Step::Refused(refusal) => refused_for(id, refusal, newer_here(&state, entry.project), refused_now, conflict_msg),
                        _ => {}
                    },
                }
            }
            let shown = read_queue_as(build);
            if *pending.peek() != shown {
                pending.set(shown);
            }
            if lock.yields() {
                return Session::Yielded;
            }
            continue;
        }
        if is_legacy_overwrite(&sealed.op) {
            if build >= Build::V341 {
                if !settled_park(parked(parked_conversion(entry, &sealed, None, &key)), id, refetch, refused_now) {
                    conflict_msg.set(Some(SyncFailure::Storage));
                    return Session::Done(Some(held_keys(&state)));
                }
                continue;
            }
            conflict_msg.set(Some(SyncFailure::ConflictOther(sealed.label())));
            if !marked(&|store| leave(store, &snap, entry)) {
                conflict_msg.set(Some(SyncFailure::Storage));
                return Session::Done(Some(held_keys(&state)));
            }
            *refetch = true;
            continue;
        }
        let seen = RefCell::new(None);
        let result = replay(&named(sealed.op.clone(), id, entry.gen), key, build, &seen).await;
        match answer(&sealed, result, build) {
            Answer::Landed(landed) => {
                award_if_waited(&sealed);
                let row = match &landed {
                    Some(Landed::Added(c)) => Some(i64::from(c.expense.id)),
                    _ => None,
                };
                if !marked(&|store| land(store, &snap, entry, row)) {
                    conflict_msg.set(Some(SyncFailure::Storage));
                    return Session::Done(Some(held_keys(&state)));
                }
                REFUSED.write().remove(&id);
                LANDED_HERE.with_borrow_mut(|l| l.insert(id));
                match landed {
                    Some(landed) => on_landed.call(landed),
                    None => *refetch = true,
                }
            }
            Answer::Dropped(notice) => {
                conflict_msg.set(Some(notice));
                REFUSED.write().remove(&id);
                if !marked(&|store| leave(store, &snap, entry)) {
                    conflict_msg.set(Some(SyncFailure::Storage));
                    return Session::Done(Some(held_keys(&state)));
                }
                *refetch = true;
            }
            Answer::Retry(e) if is_rate_limited(&e) => return Session::RateLimited(error_message(&e)),
            Answer::Retry(e) => {
                conflict_msg.set(Some(SyncFailure::Error(error_message(&e))));
                return Session::Failed(held_keys(&state));
            }
            Answer::Refused(e) => {
                let message = held_message(&e, &state, entry.project);
                conflict_msg.set(Some(SyncFailure::Error(message.clone())));
                refused_now.insert(id);
                REFUSED.write().insert(id, message);
            }
            Answer::Parked { gone } => {
                let cached = entry.project.and_then(|p| cached_project_row(&state, p));
                let read = seen.borrow().clone();
                let on = match park_on(&sealed.op, gone, read, cached) {
                    ParkRow::Known(row) => ParkOn::Row(row),
                    ParkRow::Read => {
                        scope_key(Some(&key));
                        after_read(get_project(sealed.op.project_id()).await, cached)
                    }
                };
                match on {
                    ParkOn::Row(row) => {
                        if !settled_park(parked(parked_conversion(entry, &sealed, row.as_ref(), &key)), id, refetch, refused_now) {
                            conflict_msg.set(Some(SyncFailure::Storage));
                            return Session::Done(Some(held_keys(&state)));
                        }
                    }
                    ParkOn::Later(e) if is_rate_limited(&e) => return Session::RateLimited(error_message(&e)),
                    ParkOn::Later(e) => {
                        conflict_msg.set(Some(SyncFailure::Error(error_message(&e))));
                        return Session::Failed(held_keys(&state));
                    }
                    ParkOn::Refused(e) => {
                        let message = held_message(&e, &state, entry.project);
                        conflict_msg.set(Some(SyncFailure::Error(message.clone())));
                        refused_now.insert(id);
                        REFUSED.write().insert(id, message);
                    }
                }
            }
            Answer::Waits => {
                refused_now.insert(id);
                *waited = true;
            }
            Answer::DeletedSince => {
                if !end_deleted_since(build, entry, id, refetch) {
                    conflict_msg.set(Some(SyncFailure::Storage));
                    return Session::Done(Some(held_keys(&state)));
                }
            }
        }
        let shown = read_queue_as(build);
        if *pending.peek() != shown {
            pending.set(shown);
        }
        if lock.yields() {
            return Session::Yielded;
        }
    }
}

/// A replay that ended with entries still queued is tried again after a while when one of them
/// waits on `STALE_REV` (`waited`), as after a failure to reach the server.
fn done(blocked: Option<HeldKeys>, refetch: bool, waited: bool) -> ReplayEnd {
    ReplayEnd { transient: waited && blocked.is_some(), blocked, refetch }
}

fn award_if_waited(sent: &QueuedOp) {
    if sent.queued_at.is_some_and(|at| DateTime::now_utc().unix_secs().saturating_sub(at) >= super::offline_queue::WAITED_SECS) {
        crate::badges::award(crate::badges::HORS_LIGNE);
    }
}

/// Whom this device acts as in the entry's project, for the history line built at send.
fn acting_as(state: &LocalStorageState, project: Option<Uuid>) -> Option<i32> {
    state.projects.iter().find(|p| Some(p.project_id) == project).and_then(|p| p.user_id)
}

/// The drain's undo block: the first copy left behind (`left`, U2 read after `tidy`) not yet looked
/// at in this replay is looked at once (`undo_step`), and marked for this process so that it starts
/// no replay of its own again (`undo_waiting`). The copy looked at, `None` inside when there was
/// none, `None` when storage could not take what the look wrote.
async fn undo_next<S: Rows + Listing>(build: Build, left: Vec<LeftBehind>, state: &LocalStorageState, server: impl Fn([u8; 32]) -> S, now_ms: i64, undone_now: &mut HashSet<Uuid>) -> Option<Option<Uuid>> {
    let Some(left) = left.into_iter().find(|left| !undone_now.contains(&left.copy)) else { return Some(None) };
    undone_now.insert(left.copy);
    UNDO_TRIED.with_borrow_mut(|tried| tried.insert(left.copy));
    undo_step(build, &left, state, server, now_ms).await.map(|()| Some(left.copy))
}

/// A copy's `x` with a `seq` ahead of this clock ages from when this process first saw it so, as a
/// project creation's send time ahead of the clock is reset to the time of the read
/// (`project_create`): the marker itself is never written again (Q2), so the time is kept here.
fn aged_from_now(left: &LeftBehind, now_ms: i64) -> LeftBehind {
    match left.copy_end {
        super::queue_store::CopyEnd::Left { at: Some(at) } if at > now_ms => {
            let seen = X_SEEN_AHEAD.with_borrow_mut(|seen| *seen.entry(left.copy).or_insert(now_ms));
            LeftBehind { copy_end: super::queue_store::CopyEnd::Left { at: Some(seen) }, ..*left }
        }
        _ => *left,
    }
}

/// U3, the drain's step for a copy left behind, once per replay, with both projects' keys held: the
/// look (`look_left_behind`), then R' written and the `a` key removed in one storage step, or the
/// key alone removed. `None` only when storage could not take it (Q2c).
async fn undo_step<S: Rows + Listing>(build: Build, left: &LeftBehind, state: &LocalStorageState, server: impl Fn([u8; 32]) -> S, now_ms: i64) -> Option<()> {
    let held = |project: Uuid| state.projects.iter().find(|p| p.project_id == project).and_then(key_of);
    let (Some(from_key), Some(into_key)) = (held(left.from), held(left.into)) else { return Some(()) };
    let left = &aged_from_now(left, now_ms);
    match look_left_behind(&mut server(from_key), &mut server(into_key), left, now_ms, super::project_create::SETTLED_AFTER_MS).await {
        UndoLook::Undo(copy) => {
            let Some(raw) = copy_remove(left, &copy, &into_key) else { return Some(()) };
            match in_one_step(|store| undo_copy(store, build, left.copy, &raw))? {
                Undone::Storage => None,
                Undone::Queued | Undone::Moot => Some(()),
            }
        }
        UndoLook::Drop => in_one_step(|store| drop_arrived(store, left.copy)),
        UndoLook::Keep => Some(()),
    }
}

/// R' of a copy left behind: the `remove` sheet 14's cancel writes (`copy_removal`), on the copy as
/// listed, its label the copy's name as listed, sealed under the copy's project key as sheet 14's is.
fn copy_remove(left: &LeftBehind, copy: &shared::Expense, key: &[u8; 32]) -> Option<serde_json::Value> {
    let payload = super::queue_choice::opened(&KeySealer(key), Slot::Expense, &copy.payload)?;
    let name = payload.get("name").and_then(serde_json::Value::as_str).unwrap_or_default().to_string();
    let seen = Seen { pair: copy.payload.clone(), payload, rev: copy.rev, eid: copy.eid };
    let op = super::queue_choice::copy_removal(left.into, i64::from(copy.id), &seen);
    let queued = QueuedOp { id: Uuid::new_v4(), label: String::new(), sealed_label: crate::crypto::encrypt_json(key, &name).ok(), op, after: None, queued_at: Some(DateTime::now_utc().unix_secs()) };
    serde_json::to_value(queued).ok()
}

/// What the drain does with one attempt of a move's `arrive`, `server` giving the server under a
/// project key: the step to settle as any entry's (`Step::Moot` once the attempt wrote its own
/// outcome here), or `None` when storage could not take that outcome (Q2c).
#[allow(clippy::too_many_arguments)]
async fn arrive_step<S: Rows + Creations + Listing>(
    build: Build,
    snap: &Snapshot,
    state: &LocalStorageState,
    entry: &Entry,
    id: Uuid,
    sealed: &QueuedOp,
    key: [u8; 32],
    moving: Moving,
    server: impl Fn([u8; 32]) -> S,
    refetch: &mut bool,
    refused_now: &mut HashSet<Uuid>,
    waited: &mut bool,
    conflict_msg: Signal<Option<SyncFailure>>,
) -> Option<Step> {
    let (arrival, remove) = attempt_arrival(build, snap, state, entry, sealed, key, moving, server).await;
    Some(match arrival {
        Arrival::Sent(step) => step,
        Arrival::Later(later) => Step::Later(later),
        Arrival::CopyRefused(refusal) => Step::Refused(refusal),
        Arrival::Moot => Step::Moot,
        other => {
            if !settled_arrival(build, state, entry, id, other, remove.as_ref(), refetch, refused_now, waited, conflict_msg) {
                return None;
            }
            Step::Moot
        }
    })
}

/// One attempt of a move's `arrive` (M3, M5), from 3.5.0, with the live `remove` it names in `of`:
/// that `remove` is looked at under its own project's key, and the copy sent under its own.
#[allow(clippy::too_many_arguments)]
async fn attempt_arrival<S: Rows + Creations + Listing>(
    build: Build,
    snap: &Snapshot,
    state: &LocalStorageState,
    entry: &Entry,
    sealed: &QueuedOp,
    key: [u8; 32],
    moving: Moving,
    server: impl Fn([u8; 32]) -> S,
) -> (Arrival, Option<Entry>) {
    let remove = snap.entries().into_iter().find(|e| e.id == Some(moving.of) && moving.remove == MoveOf::Live);
    let prepared = remove.as_ref().and_then(|r| {
        let (sealed_remove, remove_key) = prepare(r, state).ok()?;
        Some((fresh_entry(moving.of, r.gen, &sealed_remove.op).ok()?, remove_key))
    });
    let history = History { actor: acting_as(state, entry.project), summary };
    let commit = || remove.as_ref().map_or(Committed::Moot, |r| in_one_step(|store| super::queue_store::commit(store, build, entry, r)).unwrap_or(Committed::Storage));
    let recheck = || in_one_step(|store| before_arrive(store, build, entry)).unwrap_or(Recheck::Moot);
    let mut target = server(key);
    let arrival = match &prepared {
        Some((fresh, remove_key)) => {
            let mut rows = server(*remove_key);
            send_arrive(Some((&mut rows, &KeySealer(remove_key), fresh)), &mut target, &KeySealer(&key), build, entry, sealed, &history, commit, recheck).await
        }
        None => send_arrive(None::<(&mut S, &KeySealer, &write_fresh::Entry)>, &mut target, &KeySealer(&key), build, entry, sealed, &history, commit, recheck).await,
    };
    (arrival, remove)
}

/// What the drain writes for an attempt of an `arrive` that sent nothing and found nothing to land:
/// false only when storage could not take it (Q2c).
#[allow(clippy::too_many_arguments)]
fn settled_arrival(
    build: Build,
    state: &LocalStorageState,
    copy: &Entry,
    id: Uuid,
    arrival: Arrival,
    remove: Option<&Entry>,
    refetch: &mut bool,
    refused_now: &mut HashSet<Uuid>,
    waited: &mut bool,
    conflict_msg: Signal<Option<SyncFailure>>,
) -> bool {
    match arrival {
        Arrival::ParkMove => match remove.and_then(|r| Some((r, r.id?))) {
            Some((r, remove_id)) => settled_park(in_one_step(|store| park_move(store, build, r, Uuid::new_v4())).unwrap_or(Settled::Storage), remove_id, refetch, refused_now),
            None => true,
        },
        Arrival::ParkCopy(gone) => settled_park(in_one_step(|store| park_copy(store, build, copy, gone, Uuid::new_v4())).unwrap_or(Settled::Storage), id, refetch, refused_now),
        Arrival::NotFound => {
            let left = in_one_step(|store| leave_unsent(store, build, copy)) == Some(true);
            *refetch |= left;
            left
        }
        Arrival::RemoveRefused(refusal) => {
            if let Some((remove, remove_id)) = remove.and_then(|r| Some((r, r.id?))) {
                refused_for(remove_id, refusal, newer_here(state, remove.project), refused_now, conflict_msg);
            }
            true
        }
        Arrival::Unknown => {
            refused_now.insert(id);
            *waited = true;
            true
        }
        Arrival::Storage => false,
        Arrival::Sent(_) | Arrival::Later(_) | Arrival::CopyRefused(_) | Arrival::Moot => true,
    }
}

/// Refused for good (Q4): a server's refusal raises its message, any other is kept silently; both
/// are listed (Q9) and not picked again in this replay.
fn refused_for(id: Uuid, refusal: Refusal, reads_newer: bool, refused_now: &mut HashSet<Uuid>, mut conflict_msg: Signal<Option<SyncFailure>>) {
    match refusal {
        Refusal::Server { status, code } => {
            let message = refusal_message(&ServerFnError::ServerError { message: code, code: status, details: None }, reads_newer);
            conflict_msg.set(Some(SyncFailure::Error(message.clone())));
            refused_now.insert(id);
            REFUSED.write().insert(id, message);
        }
        refusal => refuse_here(id, &refusal, refused_now),
    }
}

fn newer_here(state: &LocalStorageState, project: Option<Uuid>) -> bool {
    project.is_some_and(|p| reads_newer_format(state, p))
}

fn held_message(e: &ServerFnError, state: &LocalStorageState, project: Option<Uuid>) -> String {
    refusal_message(e, newer_here(state, project))
}

/// Refused here, before anything was sent: listed (Q9), never sent, and no message is raised. The
/// text kept is shown nowhere.
fn refuse_here(id: Uuid, refusal: &Refusal, refused_now: &mut HashSet<Uuid>) {
    refused_now.insert(id);
    REFUSED.write().insert(id, format!("{refusal:?}"));
}

/// What the drain does with a park, of a 3.4.1 entry or of a type up to 3.4.0: false only when
/// storage could not take it (Q2c). A conversion that could not be built, or a version that
/// `write_version` never takes, is refused here: listed, and not picked again in this replay, so
/// the drain does not send its request again and again; the next replay tries it once more.
fn settled_park(settled: Settled, id: Uuid, refetch: &mut bool, refused_now: &mut HashSet<Uuid>) -> bool {
    match settled {
        Settled::Storage => return false,
        Settled::Parked => {
            REFUSED.write().remove(&id);
            *refetch = true;
        }
        Settled::Kept | Settled::Rejected => refuse_here(id, &Refusal::EntryUnreadable, refused_now),
        Settled::Landed | Settled::Moot => {}
    }
    true
}

/// What both arms of the drain do with a creation the server stored once and whose row was deleted
/// since, a 3.4.1 `write` or a type up to 3.4.0: settled in storage, then ended quietly.
fn end_deleted_since(build: Build, entry: &Entry, id: Uuid, refetch: &mut bool) -> bool {
    let settled = in_one_step(|store| settle(store, build, entry, &Step::DeletedSince, Uuid::new_v4())).unwrap_or(Settled::Storage);
    ended_quietly(settled, id, refetch)
}

/// A creation the server stored once and whose row was deleted since, once settled (owner's
/// decision, 2026-11-26): landed here, no message, no badge and no row handed on, the project read
/// again. False only when storage could not take it (Q2c).
fn ended_quietly(settled: Settled, id: Uuid, refetch: &mut bool) -> bool {
    match settled {
        Settled::Storage => return false,
        Settled::Landed => {
            REFUSED.write().remove(&id);
            LANDED_HERE.with_borrow_mut(|l| l.insert(id));
            *refetch = true;
        }
        Settled::Parked | Settled::Moot | Settled::Rejected | Settled::Kept => {}
    }
    true
}

/// The project row a park of a type up to 3.4.0 is built on (SPEC 15.9.5), as far as the
/// answer tells.
#[derive(Debug)]
enum ParkRow {
    /// `None` for an expense, which keeps its own payload, or a project gone of which this device
    /// keeps no copy, which then holds only the fields its entry edits.
    Known(Option<ProjectDto>),
    /// Refused with `REV_REQUIRED` before any row was read: read the project row now.
    Read,
}

/// The project row a park is built on once [`ParkRow::Read`] has read it, or why it is not parked.
#[derive(Debug)]
enum ParkOn {
    Row(Option<ProjectDto>),
    /// That read failed on what Q4 does not refuse for good: kept for a later replay, not parked.
    Later(ServerFnError),
    /// That read was refused for good (Q4): the entry is refused and listed.
    Refused(ServerFnError),
}

/// A project row gone (404) is parked on the copy this device keeps, never on a row read before
/// the 404 (owner's decision, 2026-11-25); one refused with `REV_REQUIRED` on the row read at the
/// refusal, read now when none was.
fn park_on(op: &OpKind, gone: bool, read: Option<ProjectDto>, cached: Option<&ProjectDto>) -> ParkRow {
    if !matches!(op, OpKind::UpdateProject(_) | OpKind::EditProject(_)) {
        return ParkRow::Known(None);
    }
    match (gone, read) {
        (true, _) => ParkRow::Known(cached.cloned()),
        (false, Some(read)) => ParkRow::Known(Some(read)),
        (false, None) => ParkRow::Read,
    }
}

/// The row read for a park: a 404 parks it as gone; any other failure is classified as an answer
/// to the entry's own request is (Q4).
fn after_read(result: Result<ProjectDto, ServerFnError>, cached: Option<&ProjectDto>) -> ParkOn {
    match result {
        Ok(row) => ParkOn::Row(Some(row)),
        Err(e) if is_conflict(&e) => ParkOn::Row(cached.cloned()),
        Err(e) if refused_for_good(&e) => ParkOn::Refused(e),
        Err(e) => ParkOn::Later(e),
    }
}

/// The error a 3.4.0 replay would have met for the same answer, for its message. The one 426 the
/// server sends carries `CLIENT_OUTDATED` (`api::app_version`).
fn later_error(later: Later) -> ServerFnError {
    let refused = |code: u16, message: &str| ServerFnError::ServerError { message: message.into(), code, details: None };
    match later {
        Later::Unreachable => ServerFnError::Request(RequestError::Request(String::new())),
        Later::Rotating => refused(409, shared::errors::PROJECT_ROTATING),
        Later::RevRequired => refused(409, shared::errors::REV_REQUIRED),
        Later::Stale => refused(409, shared::errors::STALE_REV),
        Later::Server(426) => refused(426, shared::errors::CLIENT_OUTDATED),
        Later::Server(status) => refused(status, ""),
    }
}

pub type HeldKeys = Vec<(uuid::Uuid, Option<String>)>;

pub fn held_keys(state: &LocalStorageState) -> HeldKeys {
    state.projects.iter().map(|p| (p.project_id, p.encryption_key.clone())).collect()
}

/// A replay blocked under these keys tries again once any of them changes: a switch is what lets a
/// refused or held op through, and the web never sees a connectivity change to retry on.
pub fn still_blocked(blocked_at: Option<&HeldKeys>, state: &LocalStorageState) -> bool {
    blocked_at.is_some_and(|at| *at == held_keys(state))
}

/// The op as it may be sent, every pair under the project's current key, and that key, whose
/// token goes with it. Held when no key is held or a pair opens under none of them (Q5).
pub fn prepare(entry: &Entry, state: &LocalStorageState) -> Result<(QueuedOp, [u8; 32]), SyncFailure> {
    let held = state.projects.iter().find(|p| Some(p.project_id) == entry.project);
    let current = held.and_then(key_of);
    let previous = held.map(previous_keys_of).unwrap_or_default();
    current
        .and_then(|key| Some((outgoing(entry, &key, &previous)?, key)))
        .ok_or_else(|| SyncFailure::Held(entry.name_under(current.iter().chain(&previous))))
}

/// Q9, exactly: held ones, those no key held here opens, those that wait on an id with no `e`, `v`,
/// `l`, `x`, `s` or `i` key or in a cycle (`Stuck`), those the server or the sender refused for good,
/// and, read as 3.4.1, those parked for their user, which a read as 3.4.0 holds instead; each with
/// its name, what its user may discard: from 3.4.1 the one its row has on the project, as the row
/// and the sheet show it, else the entry's own.
pub fn unsent(queue: &[Entry], state: &LocalStorageState, refused: &BTreeMap<Uuid, String>) -> Vec<(Entry, String)> {
    queue
        .iter()
        .filter(|entry| listed(entry, state, refused))
        .map(|entry| {
            let held = state.projects.iter().find(|p| Some(p.project_id) == entry.project);
            let keys: Vec<[u8; 32]> = held.and_then(key_of).into_iter().chain(held.map(previous_keys_of).unwrap_or_default()).collect();
            (entry.clone(), super::queue_choice::row_name(entry, state).unwrap_or_else(|| entry.name_under(keys.iter())))
        })
        .collect()
}

/// The unsent list of a queue read as 3.4.1, whose hint says a change can also be seen.
pub fn lists_choices(build: Build) -> bool {
    build >= Build::V341
}

/// How many entries [`unsent`] lists, none of them named.
pub fn unsent_count(queue: &[Entry], state: &LocalStorageState, refused: &BTreeMap<Uuid, String>) -> usize {
    queue.iter().filter(|entry| listed(entry, state, refused)).count()
}

fn listed(entry: &Entry, state: &LocalStorageState, refused: &BTreeMap<Uuid, String>) -> bool {
    matches!(entry.status, Status::Held | Status::Stuck) || entry.parked() || entry.id.is_some_and(|id| refused.contains_key(&id)) || prepare(entry, state).is_err()
}

/// A type up to 3.4.0 sent as its build sent it, but for an `edit_project` replayed by 3.4.1, which
/// names the `rev` of the row it is built on (owner's decision, 2026-11-25) and keeps that row in
/// `seen`, the one a park applies it to.
async fn replay(op: &OpKind, key: [u8; 32], build: Build, seen: &RefCell<Option<ProjectDto>>) -> Result<Option<Landed>, ServerFnError> {
    match op.clone() {
        OpKind::AddExpense(p) => {
            scope_key(Some(&key));
            add_expense(Json(p)).await.map(|c| Some(Landed::Added(c)))
        }
        OpKind::EditExpense(p) => {
            scope_key(Some(&key));
            edit_expense(Json(p)).await.map(|c| Some(Landed::Edited(c)))
        }
        OpKind::DeleteExpense(p) => {
            scope_key(Some(&key));
            let id = p.id;
            delete_expense(Json(p)).await.map(|_| Some(Landed::Deleted(id)))
        }
        OpKind::UpdateProject(p) => {
            scope_key(Some(&key));
            update_project_by_id(Json(p)).await.map(|_| None)
        }
        // Rebuilt on the payload the server holds now, so a field written meanwhile - by
        // another device or a newer build - survives the replay.
        OpKind::EditProject(edit) => replay_project_edit(build, edit.project_id, key, seen, |stored| edit.apply(&key, stored)).await.map(|_| None),
        // 3.4.0 holds them (Q1) and 3.4.1 sends them through `queue_send`, so the drain never
        // reaches here; if it did, the entry would stay and be sent again later.
        OpKind::Write(_) | OpKind::Remove(_) | OpKind::Arrive(_) => Err(ServerFnError::new("a write, a remove or an arrive is sent through queue_send")),
    }
}

/// A type up to 3.4.0 queued by a build before it names no entity id (SPEC 15.9.1): sent from 3.6.0
/// with the entry's `id` as the creation's, its history entry under an id drawn at each send for a
/// creation and derived from `id` and `gen` for any other type, whose `id` is never sent.
fn named(mut op: OpKind, id: Uuid, gen: i64) -> OpKind {
    let derived = || write_fresh::replayed_history_id(id, u64::try_from(gen).unwrap_or_default());
    let (history, drawn) = match &mut op {
        OpKind::AddExpense(c) => {
            c.client_op_id.get_or_insert(id);
            (&mut c.history, Uuid::new_v4())
        }
        OpKind::EditExpense(e) => (&mut e.history, derived()),
        OpKind::DeleteExpense(d) => (&mut d.history, derived()),
        OpKind::UpdateProject(p) => (&mut p.history, derived()),
        OpKind::EditProject(e) => (&mut e.history, derived()),
        OpKind::Write(_) | OpKind::Remove(_) | OpKind::Arrive(_) => return op,
    };
    if let Some(history) = history {
        history.eid.get_or_insert(drawn);
    }
    op
}

/// A whole payload queued by a build before 3.2.5, the last to write `UpdateProject`. It carries no
/// `expected_iv`, which the server refuses with a payload, and was built on a payload long replaced.
fn is_legacy_overwrite(op: &OpKind) -> bool {
    matches!(op, OpKind::UpdateProject(p) if p.payload.is_some())
}

enum Answer {
    Landed(Option<Landed>),
    /// A 404 for any type but a delete: dropped with a notice, as builds before 3.4.1 do.
    Dropped(SyncFailure),
    /// Not refused: kept, and the drain stops.
    Retry(ServerFnError),
    /// Refused for good (Q4): kept, listed, and its project stops.
    Refused(ServerFnError),
    /// From 3.4.1, a 404 (`gone`) for any type but a delete or a creation of a row deleted since,
    /// or `REV_REQUIRED` for any type but a creation: parked for its user as SPEC 15.9.5 names it.
    Parked { gone: bool },
    /// From 3.4.1, a project edit answered stale on every attempt: it waits, unlisted, with its
    /// project's entries behind it, and is sent again by a later replay.
    Waits,
    /// From 3.4.1, an `add_expense` answered 404 `EXPENSE_NOT_FOUND`: stored once, its row deleted
    /// since (SPEC 15.9.1). It ends as landed and says nothing.
    DeletedSince,
}

/// Q3, Q4 for the types up to 3.4.0. Refused for good is any refusal but a 404, a failure to reach
/// the server, 5xx, 429 and 409 `PROJECT_ROTATING`; 426 is kept out of it too, since the update it
/// asks for sends the entry. 3.4.1 parks what 3.4.0 drops on a 404 or refuses on `REV_REQUIRED`, but
/// a creation, parked only for a 404 of its project and ended as landed for one of its own row,
/// and keeps a stale project edit for a later replay.
fn answer(queued: &QueuedOp, result: Result<Option<Landed>, ServerFnError>, build: Build) -> Answer {
    let err = match result {
        Ok(landed) => return Answer::Landed(landed),
        Err(err) => err,
    };
    let v341 = build >= Build::V341;
    match &err {
        _ if is_conflict(&err) => match &queued.op {
            OpKind::DeleteExpense(delete) => Answer::Landed(Some(Landed::Deleted(delete.id))),
            OpKind::AddExpense(_) if v341 && is_deleted_since(&err) => Answer::DeletedSince,
            _ if v341 => Answer::Parked { gone: true },
            OpKind::EditExpense(_) => Answer::Dropped(SyncFailure::ConflictEdit(queued.label())),
            _ => Answer::Dropped(SyncFailure::ConflictOther(queued.label())),
        },
        _ if v341 && is_rev_required_error(&err) && !matches!(queued.op, OpKind::AddExpense(_)) => Answer::Parked { gone: false },
        _ if v341 && (is_stale_rev_error(&err) || is_project_stale_error(&err)) => Answer::Waits,
        _ if refused_for_good(&err) => Answer::Refused(err),
        _ => Answer::Retry(err),
    }
}

/// Q4: any refusal but a failure to reach the server, 5xx, 429, 426 and 409 `PROJECT_ROTATING`;
/// the caller sorts out a 404 first.
fn refused_for_good(err: &ServerFnError) -> bool {
    match err {
        ServerFnError::ServerError { code, message, .. } => {
            !(*code >= 500 || *code == 429 || *code == 426 || (*code == 409 && message == shared::errors::PROJECT_ROTATING))
        }
        _ => false,
    }
}

/// The 404 `add_expense` answers only for an id its project stored and deleted since (SPEC 15.9.1).
fn is_deleted_since(err: &ServerFnError) -> bool {
    matches!(err, ServerFnError::ServerError { message, code: 404, .. } if message == shared::errors::EXPENSE_NOT_FOUND)
}

/// Matched on the variant, never the text: `error_message` returns translated copy, which no
/// substring check can recognise in every locale.
fn is_conflict(err: &ServerFnError) -> bool {
    matches!(
        err,
        ServerFnError::ServerError { message, code: 404, .. }
            if message == shared::errors::EXPENSE_NOT_FOUND || message == shared::PROJECT_NOT_FOUND
    )
}

#[cfg(test)]
mod tests {
    use super::{is_conflict, is_legacy_overwrite, named, OpKind};
    use crate::common::offline_queue::ProjectEdit;
    use crate::common::write_fresh::replayed_history_id;
    use dioxus::prelude::ServerFnError;
    use shared::{CreatableExpense, DeleteExpenseRequest, EditableExpense, EditableProject, EncryptedPair, HistoryContext, ProjectStatus};
    use uuid::Uuid;

    fn update_project(payload: Option<EncryptedPair>) -> OpKind {
        OpKind::UpdateProject(EditableProject {
            claim_secret_hash: None,
            id: Uuid::nil(),
            payload,
            status: Some(ProjectStatus::Closed),
            history: None,
            expected_iv: None,
            notify_closed: false,
            expected_rev: None,
        })
    }

    #[test]
    fn a_legacy_whole_payload_is_dropped() {
        assert!(is_legacy_overwrite(&update_project(Some(EncryptedPair { ct: "ct".into(), iv: "iv".into() }))));
    }

    #[test]
    fn a_legacy_status_alone_still_replays() {
        assert!(!is_legacy_overwrite(&update_project(None)));
    }

    fn old_history() -> Option<HistoryContext> {
        Some(HistoryContext { actor_user_id: Some(1), payload: EncryptedPair { ct: "h".into(), iv: "i".into() }, eid: None })
    }

    fn history_eid(op: &OpKind) -> Option<Uuid> {
        let history = match op {
            OpKind::AddExpense(c) => &c.history,
            OpKind::EditExpense(e) => &e.history,
            OpKind::DeleteExpense(d) => &d.history,
            OpKind::UpdateProject(p) => &p.history,
            OpKind::EditProject(e) => &e.history,
            _ => &None,
        };
        history.as_ref().and_then(|h| h.eid)
    }

    /// SPEC 15.9.1 for an entry a build before 3.4.0 queued: its creation is sent under the entry's
    /// id, its history entry under an id drawn at each send for a creation and derived from the
    /// entry and its generation for any other type, and what already names an id is sent as it is.
    #[test]
    fn an_entry_queued_before_3_4_0_is_sent_with_every_entity_id() {
        let (id, gen) = (Uuid::from_u128(0x5eed), 0);
        let pair = EncryptedPair { ct: "c".into(), iv: "i".into() };
        let add = OpKind::AddExpense(CreatableExpense { project_id: Uuid::nil(), author_id: Some(1), payload: pair.clone(), payers: vec![], debtors: vec![], history: old_history(), client_op_id: None });
        let edit = OpKind::EditExpense(EditableExpense { id: 4, project_id: Uuid::nil(), author_id: Some(1), payload: pair.clone(), payers: vec![], debtors: vec![], history: old_history(), expected_rev: None, eid: None });
        let delete = OpKind::DeleteExpense(DeleteExpenseRequest { id: 4, project_id: Uuid::nil(), history: old_history(), expected_rev: None, eid: None });
        let status = OpKind::UpdateProject(EditableProject { history: old_history(), ..match update_project(None) { OpKind::UpdateProject(p) => p, _ => unreachable!() } });
        let fields = OpKind::EditProject(ProjectEdit { project_id: Uuid::nil(), name_description: Some(pair.clone()), status: None, history: old_history(), emoji: None });
        let derived = Some(replayed_history_id(id, 0));

        let sent = named(add.clone(), id, gen);
        let OpKind::AddExpense(creation) = &sent else { panic!("{sent:?}") };
        assert_eq!(creation.client_op_id, Some(id));
        let drawn = history_eid(&sent);
        assert!(drawn.is_some_and(|eid| Some(eid) != derived && eid != id), "{drawn:?}");
        assert_ne!(history_eid(&named(add, id, gen)), drawn, "drawn again at each send");

        for op in [edit, delete, status, fields] {
            assert_eq!(history_eid(&named(op.clone(), id, gen)), derived, "{op:?}");
            assert_eq!(history_eid(&named(op.clone(), id, gen)), derived, "every attempt names one entry: {op:?}");
            assert_ne!(history_eid(&named(op.clone(), id, 1)), derived, "another generation, another entry: {op:?}");
        }

        let named_already = OpKind::AddExpense(CreatableExpense {
            project_id: Uuid::nil(),
            author_id: None,
            payload: pair,
            payers: vec![],
            debtors: vec![],
            history: Some(HistoryContext { eid: Some(Uuid::from_u128(7)), ..old_history().unwrap() }),
            client_op_id: Some(Uuid::from_u128(8)),
        });
        let sent = named(named_already, id, gen);
        let OpKind::AddExpense(creation) = &sent else { panic!("{sent:?}") };
        assert_eq!((creation.client_op_id, history_eid(&sent)), (Some(Uuid::from_u128(8)), Some(Uuid::from_u128(7))));
        assert_eq!(history_eid(&named(update_project(None), id, gen)), None, "no history entry, none drawn");
    }

    fn server_error(message: &str, code: u16) -> ServerFnError {
        ServerFnError::ServerError { message: message.into(), code, details: None }
    }

    #[test]
    fn test_conflict_on_expense_not_found() {
        assert!(is_conflict(&server_error(shared::errors::EXPENSE_NOT_FOUND, 404)));
    }

    #[test]
    fn test_conflict_on_project_not_found() {
        assert!(is_conflict(&server_error(shared::PROJECT_NOT_FOUND, 404)));
    }

    #[test]
    fn test_no_conflict_on_not_found_text_without_404() {
        assert!(!is_conflict(&server_error(shared::errors::EXPENSE_NOT_FOUND, 500)));
    }

    #[test]
    fn test_no_conflict_on_unrelated_404() {
        assert!(!is_conflict(&server_error(shared::errors::USER_NOT_FOUND, 404)));
    }

    #[test]
    fn test_no_conflict_on_other_server_error() {
        assert!(!is_conflict(&ServerFnError::new("boom")));
    }

    #[test]
    fn test_no_conflict_on_stream_error() {
        assert!(!is_conflict(&ServerFnError::StreamError("reset".into())));
    }
}

#[cfg(test)]
#[path = "queue_replay_tests.rs"]
mod prepare_tests;
