//! I7: the model check of the write queue (SPEC §15.9.5), native, with no browser. Tabs each keep
//! their own view of storage; a write reaches storage in its tab's order and every other view after
//! a random delay, in any order across keys; a tab can die between any two storage calls, run
//! another tab's whole action between two of its own, or find its write refused. Clocks tie and step
//! back. A tab can die with its request at the server, which applies it later, after other sends. A
//! tab of a build before 3.4.0 keeps its queue in memory and writes it back whole under the old key;
//! each write of that key reaches every other living tab of 3.4.0 as a `storage` event carrying the
//! text written, in the order written, once that tab's view holds that write or a later one. The tab
//! keeps the entries of each text until they have their `o` key, and moves on each event, its view
//! of the key at that event's text or at storage's. A tab of 3.4.0 moves where the app does: at
//! start, on those events, in a handler before it writes, and in the drain. A page opened at an
//! index after another closed reads what that page wrote. The server keeps rows, and which expense
//! each row is. Every schedule is seeded; a failure prints its seed.
//!
//! The properties, each failure tagged with its letter:
//! - (a) every change made is landed, discarded, dropped with its project, erased, or still queued
//!   and explained; explained is judged here from storage and the server, not by the code's own
//!   statuses: listed by Q9's list, or behind a listed entry by Q4, or waiting on an explained one.
//!   The code's own list must be exactly the one judged here. One loss is excused, the one Q0 names:
//!   a change of the 3.3.x tab whose last write was replaced by a `[ ]`, or by an erase's removal
//!   of the old key, whose writer had not read it, no 3.4.0 tab receiving that write's event or
//!   every one that did dying still keeping the change before a move of its own wrote it, and the
//!   3.3.x tab closing before it wrote again.
//! - (b) no entry leaves storage without a marker.
//! - (c) no tab sends a version after an `l`, `x` or `s` key of its entry that the version's
//!   writer had not read reached it. What the writer read is taken from its view, not from `ends`:
//!   for a choice, when its sheet opened, other tabs' steps coming between that read and the write;
//!   for a version a drain writes, at the write; nothing for an `e` key.
//! - (d) every applied entry is marked landed, left for a logged reason, or ended by a `p` or `z`
//!   key as (a) accepts; every `l` marker matches
//!   a landing the server saw.
//! - (e) a move's delete never runs before its add landed.
//! - (f) the changes to one row first reach the server in the order they were made.
//! - (g) a moved expense ends in exactly one project.
//!
//! Tabs of 3.4.1 (`Config::new_tabs`, the first ones) read the queue as 3.4.1 does and write its
//! vocabulary: a `write` or a `remove` for each change. They obey R0: no entry of theirs names
//! another in `after` but a move's `remove` its creation, which the store refuses otherwise
//! (`write_change_as`); now and then they try anyway, and the store must refuse it. Their sends
//! can come back refused in a way that parks the entry (a 404, or a conflict the replay cannot
//! decide), never applied. The server's 404 for a creation sticks to its project, as a project
//! once gone never comes back; a creation parked for it is only discarded. Deleted wins: no build
//! adds a deleted row back. Test-only actions then choose on a parked entry that names a row: keep
//! theirs, the next version without `state`, carrying `ends`, its row kept, which a 404 may park
//! again. The server keeps a creation's row under its own id and hands back the row it holds under
//! that id (`ON CONFLICT DO NOTHING`). A discard of 3.4.1 ends the generation its tab's storage
//! holds live; the drain parks again a version with `ends` that an unread marker reached. While a
//! tab of 3.4.1 sends a creation, a user of 3.4.0 may discard it in another tab. Every `x` key is
//! recorded with who wrote it: a user's choice, or a rule. A parked entry counts as still queued
//! in (a) only when a real server answer, a 404 or a conflict, was recorded for that park at that
//! generation. A discard counts as its user's choice only when the sheet offered another, or the
//! creation's project is gone, and a discard or a drop of an entry with versions counts only once
//! an `x` key at its greatest generation stored is in storage. Once the schedule is over, each tab
//! of 3.4.1 decides on every parked entry a fresh read shows before each round of the last drains,
//! confirming a sheet it left open first, until none is left: "keep mine", or its discard once it
//! has been chosen on three times and a 404 parked its live generation, so that a park the drains
//! themselves make is decided too; a choice parked again three times with no 404 is never sent,
//! which fails (a). (e) follows replacements. A tab of 3.4.1 sends a `write` or a `remove` through
//! the real sender, `queue_send::send` over `ModelServer`, storage read again before each request
//! by the real `before_attempt`, and writes what it lands or parks through the real `settle`; a
//! type up to 3.4.0 goes through `World::send`. An entry with no row that names a creation in
//! `after` is refused by that sender and listed, never addressed through it (owner's decision of
//! 2026-11-25, SPEC 15.9.5). So no request is addressed through `after` any more: (k) no longer
//! checks the row such an entry was sent to, and (g) no longer labels a move undone by a `remove`
//! through `after`, the case review 1 named, since neither can arise. The server answers a creation whose row was deleted since with a 404,
//! storing nothing again (SPEC 15.9.1).
//!
//! A writer under the queue's prefix that is no build here, as the adversary of `Config::foreign_s`
//! is, can end or replace a queued change: no build can tell its keys from a build's, so none can
//! prevent it, and that is outside what the properties claim. (a) reports such a change lost, and
//! stays strict about it (owner's decision of 2026-11-29): as built, in 10 of the 300 schedules of
//! ADVERSARY from 0x5eed0000 (0x5eed0033, 0x41, 0x51, 0x8b, 0x94, 0x96, 0xa1, 0xc3, 0xe2, 0xe5),
//! each one a change whose entry the adversary replaced, and nothing else fails there.
//! From other seeds that does not hold, and the test asserting it is pinned to that window (owner's
//! decision of 2026-11-30) until both findings are analysed. (1) (a) also reports a change naming
//! in `after` a creation the adversary replaced (0x4b00133, 0x4b100af; the first failing schedule
//! of five of eight seeds tried). (2) At 0x5dd0149 the adversary replaces one parked creation twice
//! at one generation, from two tabs, and (k) and (e) fail on the move's delete, sent after the
//! first replacement landed and before the second did.
//!
//! Two more findings from other seeds, both in OLD_ROW (tabs of 3.4.0 and 3.3.x only), neither
//! brought to a decision: (f) reports them in about 1 schedule in 4000 (10 of the 40000 from
//! 0x2070000, 0x3000000, 0x4000000 and 0x5000000; 19 of those 40000 in the model of v1.24.14,
//! where 0x207003d fails with the same message), which is why the CI job `model-check` replays one
//! window and `model-explore` tries the others (owner's decision of 2026-12-01). (3) The later
//! edit is a moved entry of the 3.3.x tab, stamped at or below the earlier edit's `seq` by a tab
//! whose view did not hold that edit; its sender's view held its `e` key, which carries that stamp
//! as `seq` (`move_old`), and not the stamp key, where (f) excuses this only for a view that held
//! the stamp key (0x207003d, 0x3000965, 0x3000aa3, 0x3001087, 0x3001dc0, 0x3001ede, 0x40010d7,
//! 0x5000768, and 0x2071b5e through a request applied late). (4) At 0x2071fe5 the earlier edit is
//! the moved entry and the later one has a `seq`; not traced.
//!
//! More properties:
//! - (i) no tab sends generation g of an entry after a key of that entry with a higher generation
//!   reached it.
//! - (j) a tab of 3.4.0 never sends a `write`, a `remove`, an entry with a `state` or the content
//!   of a `v` key, and never writes a `v` or an `s` key; no tab of any build writes an `s` key
//!   (SPEC 15.9.5: no build writes one), only the adversary of `Config::foreign_s` does.
//! - (k) an entry naming a replaced entry follows its `by`: it is sent only once the last creation
//!   of the chain landed. Only
//!   the adversary of `Config::foreign_s` writes such an `s` key.
//! - (n) on the wire: no request carries the id of an entry but a creation's own at generation 0,
//!   or, as the `eid` of the row it addresses, the clear id the server holds for that row, which
//!   for a row the queue created is its creation's id: the server refuses an edit or a remove that
//!   does not name that id beside `expected_rev` (`revisions::check`, owner's decision of
//!   2026-11-29); nor the history id `history_id` derives, at any generation, from an id a request
//!   carried in clear, the row's clear id included. An edit's or a remove's history id is the real `history_id`; a creation's is drawn at
//!   random at each send, since its id is sent.
//! - (o) no entry another entry names in `after` ever has a version above generation 0 that can be
//!   sent or chosen on: for every such version that reaches storage, the real `write_version`
//!   refuses every choice on it, tried on a copy of storage, and no drain sends it or lands it.
//! - (p) every entry naming in `after` a creation that landed, other than a move's add, landed, is
//!   still queued, or was ended by its own user, a `p` or `z` key or an erase: never by a rule.
//! - (q) deleted wins: no server row is ever created by an entry that named a row, or a creation's
//!   row through `after`, at any generation that reached storage; and the real `write_version`
//!   refuses each forbidden choice tabs of 3.4.1 try now and then on a parked entry: a creation of
//!   its id, another row, another project, the other type, another `eid`, the project slot, and a
//!   park that rewrites its `base`.

use super::offline_queue::{Build, Entry, OpKind, QueuedOp, RemoveOp, Slot, Status, WriteOp, NEEDS_CHOICE};
use super::queue_send::{before_attempt, send, settle as settle_step, Created, Creations, History, Line, Parked, Recheck, Settled, Step};
use super::queue_store::tests::MemStore;
use super::queue_store::{
    discard_live, erase, forget, land, leave, move_old, next_to_send, receive_old_text, tidy, version_key, write_change, write_change_as, write_entries, write_version, Moved, Snapshot, Store, EMPTIED,
    OLD_KEY, PREFIX,
};
use super::write_fresh::{Address, Answer, Deletion as Removal, KeySealer, Outgoing, Park, Read, Rows, Served};
use serde_json::{json, Value};
use shared::{CreatableExpense, EncryptedPair, ExpenseWithPayments};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::future::Future;
use uuid::Uuid;

const DEV: &str = "dev";
/// The key that seals every `intent` here.
const MODEL_KEY: [u8; 32] = [0x07; 32];
const PROJECTS: [Uuid; 3] = [Uuid::from_u128(0xa1), Uuid::from_u128(0xa2), Uuid::from_u128(0xa3)];

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }

    fn chance(&mut self, per_mille: u64) -> bool {
        self.next() % 1000 < per_mille
    }
}

/// A rule broken on purpose, to show the check catches what it is for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Broken {
    None,
    /// (b): a landing removes the entry's keys without its `l` key.
    LandWithoutMarker,
    /// (e): the drain sends whatever is first, waiting on nothing named in `after`.
    IgnoreAfter,
    /// (a): Q4 as it stood before Option B, an add stopped behind a waiting delete and every
    /// stopped entry stopping the ones behind it.
    NoOptionB,
    /// (f): the drain sends the last entry it may send, not the first.
    Reverse,
    /// (g): a landed add takes the entries that wait on it with it.
    LandingTakesDependents,
    /// (f): the old key moves only inside the drain, which runs only online: an entry an older build
    /// queued offline is stamped after a change made since.
    MoveOnlyInDrain,
    /// (f): no reader sees a stamp, so an entry takes the `seq` of its `e` key, which a tab that
    /// missed the first move writes later.
    StampsUnread,
    /// (a): a `storage` event for the old key moves what the key holds, never the event's new value.
    MoveFromKeyOnly,
    /// (f): a tab stamps an old entry below every entry whose `e` key it has read.
    StampBelowRead,
    /// (b): once a move writes an entry's `o` key, it removes the entry's `e` key with no marker when
    /// no `p` or `z` key its view holds is at or above the smallest stamp of the entry it holds.
    MoveRemovesUncovered,
    /// (a): a move that reads `[ ]` in the old key drops the entries the tab kept, as if the emptied
    /// key meant they had moved.
    EmptiedKeyDropsKept,
    /// (i): no reader sees a `v` key, so an entry is read at the generation of its `e` key.
    VersionsUnread,
    /// (j): the tabs of 3.4.0 read the queue as 3.4.1 does.
    OldReadsNew,
    /// (k): every reader takes an `s` key for an `l` key, so what names a replaced entry is sent as
    /// if that entry had landed.
    ReplacedReadAsLanded,
    /// (c): the drain of 3.4.1 sends a version carrying `ends` whatever marker of its entry reached
    /// it since, rather than parking it again.
    IgnoreEnds,
    /// (a): the drain of 3.4.1 parks an entry it could send, with no answer and no key that calls
    /// for it.
    ParkWithoutReason,
    /// (c): a choice takes `ends` from a read made when it is confirmed, not from the one its sheet
    /// opened on.
    EndsFromFreshRead,
    /// (n): a creation's history id is derived from its own id, which the request carries in clear,
    /// as `history_id` derives an edit's, rather than drawn at random. Put on the request the real
    /// sender built, as it reaches `ModelServer`.
    CreationHistoryDerived,
    /// (c): the real sender sends with no read of storage before each request, so a version
    /// discarded, landed, replaced or overtaken since the drain read it is sent all the same.
    SendDiscarded,
    /// (p): R0 off: the store writes what tabs of 3.4.1 try, edits and removes of rows whose
    /// creation is still queued, naming it in `after`.
    DependentOnCreation,
    /// (o): "send again" on a creation parked for a 404, written past the store's refusal as its
    /// next version without `state`.
    ResendGoneCreation,
    /// (q): `write_version` keeps no target, so the forbidden choices tabs of 3.4.1 try are written.
    AnyVersionAccepted,
    /// (a): the drain of 3.4.1 parks every chosen version again instead of sending it, so no choice
    /// is ever sent.
    ChoicesParkedAgain,
    /// (f): the first tab reads no `p` key, so it still sends the edits a forget its view holds
    /// ended.
    ForgetsUnread,
    /// (j): the adversary's `s` key is written as a tab of 3.4.1 writes its keys, which is what a
    /// build writing an `s` key looks like.
    SKeyByABuild,
}

/// The `seq` of the `p` and `z` keys covering a request's project as it was sent: those its tab's
/// view held, and those in storage.
#[derive(Clone)]
struct Sent {
    seen: Vec<i64>,
    stored: Vec<i64>,
}

/// Who wrote an `x` key.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Cause {
    Rule,
    User,
}

#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub tabs: usize,
    pub steps: usize,
    /// The Web Lock `counted-drain`; without it every tab sends.
    pub locks: bool,
    /// The phone: one process, one view, every change one step.
    pub one_view: bool,
    pub old_tab: bool,
    /// One project the server refuses for good.
    pub refusing: bool,
    /// Mostly moves between two projects, made inside one another's handlers.
    pub crossing: bool,
    /// Every change an edit of one row, so that edits of the row made in different tabs cross.
    pub one_row: bool,
    /// The 3.3.x tab closes often, and a page of 3.3.x opens in its place, reading the old key.
    pub old_reopens: bool,
    /// How many tabs, the first ones, are of 3.4.1; the others of 3.4.0, but the 3.3.x tab.
    pub new_tabs: usize,
    /// An adversary: a writer of no build here writes an `s` key over a parked creation that an
    /// entry names in `after`, replacing it by a creation of its own. Only for (k), which nothing
    /// else reaches since no build writes an `s` key.
    pub foreign_s: bool,
    pub broken: Broken,
}

struct Tab {
    view: BTreeMap<String, String>,
    alive: bool,
    seen: i64,
    read_present: HashSet<String>,
    in_task: bool,
    old: Option<Vec<Value>>,
    refused: HashSet<Uuid>,
    clock_offset: i64,
    /// `storage` events for the old key that reached the page and wait for its next task: the
    /// 3.3.x tab's write each comes from, and the text written.
    inbox: Vec<(Option<usize>, Option<String>)>,
    kept: Option<String>,
    /// The page made its move at start (Q0).
    started: bool,
    /// This page among every page the schedule opened.
    life: usize,
    /// The entries whose `e` key this page wrote.
    wrote: HashSet<Uuid>,
    /// The build it reads as: 3.4.1 or 3.4.0, for a tab that is not of 3.3.x.
    build: Build,
    /// The choice sheet open on a parked entry, from the read it was opened on to the confirm.
    sheet: Option<Sheet>,
    /// Who the `x` keys this tab writes now are written by.
    cause: Cause,
}

/// What the user decided on: the read the sheet opened on, the entry in it, the choice, and the
/// `l`, `x` and `s` keys of that entry in the tab's view at that read.
struct Sheet {
    snap: Snapshot,
    entry: Entry,
    rid: Uuid,
    read: BTreeSet<String>,
}

impl Tab {
    fn fresh(view: BTreeMap<String, String>, old: bool, life: usize, build: Build) -> Tab {
        let memory = old.then(|| view.get(OLD_KEY).and_then(|t| serde_json::from_str::<Vec<Value>>(t).ok()).unwrap_or_default());
        Tab {
            view,
            alive: true,
            seen: 0,
            read_present: HashSet::new(),
            in_task: false,
            old: memory,
            refused: HashSet::new(),
            clock_offset: 0,
            inbox: Vec::new(),
            kept: None,
            started: false,
            life,
            wrote: HashSet::new(),
            build,
            sheet: None,
            cause: Cause::Rule,
        }
    }

    fn new_build(&self) -> bool {
        self.build == Build::V341 && self.old.is_none()
    }
}

fn build_of(cfg: &Config, t: usize) -> Build {
    if t < cfg.new_tabs {
        Build::V341
    } else {
        Build::V340
    }
}

/// Who deleted a row, as `World::row_deleters` keeps it: the entry and what it names in `after`.
type Deletion = (Uuid, Option<Uuid>);

struct Row {
    project: Uuid,
    client: Option<Uuid>,
    alive: bool,
    expense: u64,
}

struct Made {
    id: Uuid,
    step: usize,
    project: Uuid,
    after: Option<Uuid>,
}

struct Edit {
    row: i32,
    order: usize,
    /// `None` for an edit of the 3.3.x tab, stamped only when moved.
    seq: Option<i64>,
}

struct Move {
    delete: Uuid,
    add: Uuid,
    expense: u64,
    source: Uuid,
    to: Uuid,
    step: usize,
}

/// A write on its way to storage. For the old key: the text the writing tab of 3.4.0 held there, or
/// the number of the 3.3.x tab's write.
struct Commit {
    tab: usize,
    key: String,
    value: Option<String>,
    read: Option<String>,
    old_write: Option<usize>,
}

/// A request as it reached the server: the ids it carries in clear beside the row it addresses.
struct Wire {
    entry: Uuid,
    gen: i64,
    creation: bool,
    ids: Vec<Uuid>,
    /// The clear id the row was served with, when the request names it as that row's `eid`.
    served: Option<Uuid>,
}

enum Outcome {
    Landed(Option<i64>),
    Dropped,
    /// A creation the server stored once, whose row was deleted since: 404 `EXPENSE_NOT_FOUND`,
    /// never stored again (SPEC 15.9.1).
    DeletedSince,
    Retry,
    Refused,
    /// Refused, not applied, in a way only its user can settle: a tab of 3.4.1 parks it.
    Park,
}

struct World {
    rng: Rng,
    cfg: Config,
    quiet: bool,
    now: i64,
    step: usize,
    depth: usize,
    truth: BTreeMap<String, String>,
    commits: Vec<Commit>,
    deliveries: Vec<(usize, String)>,
    events: Vec<(usize, Option<usize>, Option<String>)>,
    tabs: Vec<Tab>,
    lock: Option<usize>,
    rows: BTreeMap<i32, Row>,
    applied: HashMap<Uuid, usize>,
    sent_by_new: HashMap<Uuid, usize>,
    sent_by_old: HashSet<Uuid>,
    made: Vec<Made>,
    left: HashMap<Uuid, usize>,
    forgets: Vec<(Uuid, usize)>,
    erases: Vec<usize>,
    stored: HashMap<Uuid, (i64, Option<Uuid>, usize)>,
    rolled_back: HashSet<Uuid>,
    in_flight: Vec<(Entry, Option<Sent>)>,
    late: HashSet<Uuid>,
    edits: HashMap<Uuid, Edit>,
    made_order: usize,
    row_log: HashMap<i32, Vec<Uuid>>,
    stale_pairs: HashSet<(Uuid, Uuid)>,
    late_pairs: HashSet<(Uuid, Uuid)>,
    stamp_pairs: HashSet<(Uuid, Uuid)>,
    unseen_at_send: HashMap<Uuid, (Vec<Uuid>, Vec<Uuid>)>,
    /// The smallest stamp any tab has written of each entry, reached storage or not.
    first_stamp: HashMap<Uuid, i64>,
    /// The `p` and `z` keys in the views of the tabs that wrote each stamp, at that write.
    stamp_covers: HashMap<(Uuid, i64), BTreeMap<String, String>>,
    /// Every entry whose `e` key a tab has written, reached storage or not.
    e_written: HashSet<Uuid>,
    /// `(entry, other, seq)`: a stamp of `entry` at `seq`, written after `other`'s `e` key by a tab
    /// whose view did not hold that key.
    unread_stamps: HashSet<(Uuid, Uuid, i64)>,
    /// The smallest stamp of an entry its sender's view held when it sent the request that first
    /// reached the server; for a request applied late, taken when it was sent.
    sender_stamp: HashMap<Uuid, i64>,
    stamp_at_send: HashMap<Uuid, i64>,
    /// The `seq` of every `p` key of its project and `z` key in the view of the tab that sent an
    /// edit, when it sent the request that first reached the server; for a request applied late,
    /// taken when it was sent.
    send_covers: HashMap<Uuid, Sent>,
    /// Which excuses this schedule used: a stale sender, a stale sender of a request applied late,
    /// a sender without the first stamp, a stamp by a tab that had not read the other edit, the
    /// loss Q0 names, that loss in (g), and in (f) an older edit ended by a key its sender had not.
    uses: [bool; 7],
    /// How often this schedule reached each case of `COVERAGE`.
    reached: [usize; COVERAGE.len()],
    moves: Vec<Move>,
    copies: HashMap<Uuid, u64>,
    deleted_expenses: HashSet<u64>,
    refused_ever: HashSet<Uuid>,
    online: bool,
    old_writes: HashMap<usize, HashSet<Uuid>>,
    old_in_storage: Option<usize>,
    old_last_write: Option<usize>,
    old_closings: HashSet<usize>,
    replaced_unread: HashSet<usize>,
    /// Per write of the 3.3.x tab, the pages of 3.4.0 that received its `storage` event.
    receivers: HashMap<usize, HashSet<usize>>,
    /// `(page, entry)`: an entry a page of 3.4.0 still kept when it died, its `e` key not written by
    /// that page.
    died_keeping: HashSet<(usize, Uuid)>,
    lives: usize,
    covers_seen: HashMap<Uuid, Vec<i64>>,
    /// The parked entries the adversary of `Config::foreign_s` replaced, each with its creation.
    replaced: HashMap<Uuid, Uuid>,
    /// Every creation the adversary replaced each entry by, with the tab and the step.
    foreign_replacements: HashMap<Uuid, Vec<(Uuid, usize, usize)>>,
    /// How each entry in `left` left, for the messages.
    left_how: HashMap<Uuid, String>,
    /// Projects whose creations the server refuses with a 404 for good, as a project gone; never
    /// applied.
    gone: HashSet<Uuid>,
    /// For each `v` key, every value written under it with the `l`, `x` and `s` keys of its entry
    /// that its writer had read, named as `ends` names them.
    reads: HashMap<String, Vec<(Value, BTreeSet<String>)>>,
    /// What each tab confirming a choice had read when its sheet opened, while it writes it.
    decision_reads: HashMap<usize, BTreeSet<String>>,
    /// Each entry and generation a drain parked for a reason: a 404 or Park answer, or a key of the
    /// entry that the writer of the version it read had not read.
    park_reasons: HashSet<(Uuid, i64)>,
    /// Each entry and generation a drain parked for a 404: a creation's project gone, or the row an
    /// edit names.
    gone_parks: HashSet<(Uuid, i64)>,
    /// Every `x` key that reached storage, by entry: its generation and who wrote it.
    x_by: HashMap<Uuid, Vec<(i64, Cause)>>,
    /// Every entry a value that reached storage named in `after`, and every entry a `v` key of
    /// which reached storage, for (o).
    named_in_after: HashSet<Uuid>,
    versioned: HashSet<Uuid>,
    /// Every entry a value of which that reached storage named a row, or a creation's row through
    /// `after`, for (q).
    named_a_row: HashSet<Uuid>,
    /// The greatest generation of each entry whose `v` key reached storage.
    top_gen: HashMap<Uuid, i64>,
    /// The greatest generation a discard or a drop recorded in `left` ended, from its own `x` key.
    left_gen: HashMap<Uuid, i64>,
    /// Every request that reached the server, in order.
    wire: Vec<Wire>,
    /// Who deleted each row: the entry and what it names in `after`.
    row_deleters: HashMap<i32, Deletion>,
    /// The tab and the key the adversary of `Config::foreign_s` is writing, not a build.
    foreign: Option<(usize, String)>,
    violations: Vec<String>,
}

impl World {
    fn new(seed: u64, cfg: Config) -> World {
        let mut world = World {
            rng: Rng(seed),
            cfg,
            quiet: false,
            now: 1_000,
            step: 0,
            depth: 0,
            truth: BTreeMap::new(),
            commits: Vec::new(),
            deliveries: Vec::new(),
            events: Vec::new(),
            tabs: Vec::new(),
            lock: None,
            rows: BTreeMap::new(),
            applied: HashMap::new(),
            sent_by_new: HashMap::new(),
            sent_by_old: HashSet::new(),
            made: Vec::new(),
            left: HashMap::new(),
            forgets: Vec::new(),
            erases: Vec::new(),
            stored: HashMap::new(),
            rolled_back: HashSet::new(),
            in_flight: Vec::new(),
            late: HashSet::new(),
            edits: HashMap::new(),
            made_order: 0,
            row_log: HashMap::new(),
            stale_pairs: HashSet::new(),
            late_pairs: HashSet::new(),
            stamp_pairs: HashSet::new(),
            unseen_at_send: HashMap::new(),
            first_stamp: HashMap::new(),
            stamp_covers: HashMap::new(),
            e_written: HashSet::new(),
            unread_stamps: HashSet::new(),
            sender_stamp: HashMap::new(),
            stamp_at_send: HashMap::new(),
            send_covers: HashMap::new(),
            uses: [false; 7],
            reached: [0; COVERAGE.len()],
            moves: Vec::new(),
            copies: HashMap::new(),
            deleted_expenses: HashSet::new(),
            refused_ever: HashSet::new(),
            online: true,
            old_writes: HashMap::new(),
            old_in_storage: None,
            old_last_write: None,
            old_closings: HashSet::new(),
            replaced_unread: HashSet::new(),
            receivers: HashMap::new(),
            died_keeping: HashSet::new(),
            lives: cfg.tabs,
            covers_seen: HashMap::new(),
            replaced: HashMap::new(),
            foreign_replacements: HashMap::new(),
            left_how: HashMap::new(),
            gone: HashSet::new(),
            reads: HashMap::new(),
            decision_reads: HashMap::new(),
            park_reasons: HashSet::new(),
            gone_parks: HashSet::new(),
            x_by: HashMap::new(),
            named_in_after: HashSet::new(),
            versioned: HashSet::new(),
            named_a_row: HashSet::new(),
            top_gen: HashMap::new(),
            left_gen: HashMap::new(),
            wire: Vec::new(),
            row_deleters: HashMap::new(),
            foreign: None,
            violations: Vec::new(),
        };
        world.truth.insert(DEV.into(), json!(PROJECTS).to_string());
        for (n, project) in PROJECTS.iter().cycle().take(9).enumerate() {
            world.rows.insert(n as i32 + 1, Row { project: *project, client: None, alive: true, expense: n as u64 + 1 });
        }
        for t in 0..cfg.tabs {
            let old = cfg.old_tab && t == cfg.tabs - 1;
            world.tabs.push(Tab::fresh(world.truth.clone(), old, t, build_of(&cfg, t)));
        }
        world
    }

    /// The last creation of the chain of replacements that starts at `id`, `id` itself if none.
    fn final_of(&self, id: Uuid) -> Uuid {
        let mut at = id;
        for _ in 0..=self.replaced.len() {
            match self.replaced.get(&at) {
                Some(by) => at = *by,
                None => break,
            }
        }
        at
    }

    fn uuid(&mut self) -> Uuid {
        Uuid::from_u64_pair(self.rng.next(), self.rng.next())
    }

    fn write(&mut self, t: usize, key: &str, value: Option<String>) {
        if self.cfg.one_view {
            self.apply_truth(key, value.clone());
            for tab in &mut self.tabs {
                match &value {
                    Some(v) => tab.view.insert(key.to_string(), v.clone()),
                    None => tab.view.remove(key),
                };
            }
            return;
        }
        if let (Some((id, seq)), Some(_)) = (key.strip_prefix(&format!("{PREFIX}t.")).and_then(|rest| rest.split_once('.')), &value) {
            if let (Ok(id), Ok(seq)) = (Uuid::parse_str(id), seq.parse::<i64>()) {
                let at = self.first_stamp.entry(id).or_insert(seq);
                *at = (*at).min(seq);
                let view = &self.tabs[t].view;
                let covers = view.iter().filter(|(k, _)| k.starts_with(&format!("{PREFIX}p.")) || k.starts_with(&format!("{PREFIX}z.")));
                self.stamp_covers.entry((id, seq)).or_default().extend(covers.map(|(k, v)| (k.clone(), v.clone())));
                let unread: Vec<Uuid> = self.e_written.iter().filter(|other| !view.contains_key(&format!("{PREFIX}e.{other}"))).copied().collect();
                self.unread_stamps.extend(unread.into_iter().map(|other| (id, other, seq)));
            }
        }
        if let (Some(Ok(id)), Some(_)) = (key.strip_prefix(&format!("{PREFIX}e.")).map(Uuid::parse_str), &value) {
            self.e_written.insert(id);
            self.tabs[t].wrote.insert(id);
        }
        let (mut read, mut old_write) = (None, None);
        if key == OLD_KEY {
            match self.tabs[t].old.is_some() {
                true => {
                    let n = self.old_last_write.map_or(1, |n| n + 1);
                    self.old_last_write = Some(n);
                    old_write = Some(n);
                }
                false => read = self.tabs[t].view.get(OLD_KEY).cloned(),
            }
        }
        match &value {
            Some(v) => self.tabs[t].view.insert(key.to_string(), v.clone()),
            None => self.tabs[t].view.remove(key),
        };
        self.commits.push(Commit { tab: t, key: key.to_string(), value, read, old_write });
    }

    /// A write reaches storage, and every view after a delay; a write of the old key also reaches
    /// every other living tab of 3.4.0 as a `storage` event carrying its text. Records a `[ ]`, or an
    /// erase's removal of the key, that replaces a write of the 3.3.x tab its writer had not read,
    /// for the one excused loss of (a).
    fn apply_commit(&mut self, at: usize) {
        let c = self.commits.remove(at);
        if c.key == OLD_KEY {
            if let (Some(n), None) = (self.old_in_storage, c.old_write) {
                let empties = c.value.as_deref() == Some(EMPTIED) || c.value.is_none();
                if empties && c.read != self.truth.get(OLD_KEY).cloned() {
                    self.replaced_unread.insert(n);
                }
            }
            self.old_in_storage = c.old_write;
            if let (Some(n), Some(text)) = (c.old_write, &c.value) {
                let ids = serde_json::from_str::<Vec<Value>>(text).unwrap_or_default().iter().filter_map(|e| e["id"].as_str().and_then(|s| Uuid::parse_str(s).ok())).collect();
                self.old_writes.insert(n, ids);
            }
            for u in 0..self.tabs.len() {
                if u != c.tab && self.tabs[u].alive && self.tabs[u].old.is_none() {
                    self.events.push((u, c.old_write, c.value.clone()));
                }
            }
        }
        self.apply_truth(&c.key, c.value);
        for u in 0..self.tabs.len() {
            self.deliveries.push((u, c.key.clone()));
        }
    }

    fn apply_truth(&mut self, key: &str, value: Option<String>) {
        if let (Some(rest), Some(v)) = (key.strip_prefix(&format!("{PREFIX}e.")), &value) {
            if let Ok(id) = Uuid::parse_str(rest) {
                let entry = Entry::read(serde_json::from_str(v).unwrap_or(Value::Null));
                let step = self.step;
                self.stored.entry(id).or_insert((entry.seq, entry.project, step));
            }
        }
        if let (Some(rest), Some(v)) = (key.strip_prefix(&format!("{PREFIX}v.")), &value) {
            let id = rest.split('.').next().and_then(|id| Uuid::parse_str(id).ok());
            let gen = serde_json::from_str::<Value>(v).ok().and_then(|v| v["gen"].as_i64());
            if let (Some(id), Some(gen)) = (id, gen) {
                let top = self.top_gen.entry(id).or_insert(gen);
                *top = (*top).max(gen);
                self.versioned.insert(id);
            }
        }
        let stored = (key.starts_with(&format!("{PREFIX}e.")) || key.starts_with(&format!("{PREFIX}v.")))
            .then(|| value.as_deref().and_then(|v| serde_json::from_str::<Value>(v).ok()))
            .flatten();
        let mut probe: Option<Uuid> = None;
        if let Some(raw) = &stored {
            let own = raw["id"].as_str().and_then(|s| Uuid::parse_str(s).ok());
            if let Some(own) = own.filter(|_| names_a_row(raw)) {
                self.named_a_row.insert(own);
            }
            if let Some(after) = raw["after"].as_str().and_then(|a| Uuid::parse_str(a).ok()) {
                self.named_in_after.insert(after);
                probe = Some(after);
            }
            if key.starts_with(&format!("{PREFIX}v.")) {
                probe = probe.or(own).filter(|id| self.named_in_after.contains(id));
            }
        }
        match value {
            Some(v) => self.truth.insert(key.to_string(), v),
            None => self.truth.remove(key),
        };
        if let Some(id) = probe.filter(|id| self.versioned.contains(id)) {
            if let Some(what) = choice_accepted(&self.truth, id) {
                self.fail(format!("(o) {what}"));
            }
        }
    }

    /// One event on its way: the oldest pending write of a tab reaches storage, or storage reaches
    /// a view, or the server applies a request a dead tab left at it. A view in the middle of a
    /// synchronous task takes nothing.
    fn deliver_one(&mut self) -> bool {
        if !self.in_flight.is_empty() && self.rng.chance(100) {
            let at = self.rng.below(self.in_flight.len());
            let (entry, sent) = self.in_flight.remove(at);
            self.apply(&entry, None, sent);
            return true;
        }
        let total = self.commits.len() + self.deliveries.len() + self.events.len();
        if total == 0 {
            return false;
        }
        let pick = self.rng.below(total);
        if pick < self.commits.len() {
            let t = self.commits[pick].tab;
            let first = self.commits.iter().position(|c| c.tab == t).unwrap_or(pick);
            self.apply_commit(first);
            return true;
        }
        if pick >= self.commits.len() + self.deliveries.len() {
            let u = self.events[pick - self.commits.len() - self.deliveries.len()].0;
            if self.tabs[u].in_task {
                return false;
            }
            let at = self.events.iter().position(|e| e.0 == u).unwrap_or_default();
            let (_, write, text) = self.events.remove(at);
            self.tabs[u].inbox.push((write, text));
            return true;
        }
        let at = pick - self.commits.len();
        let (u, key) = self.deliveries[at].clone();
        if self.tabs[u].in_task {
            return false;
        }
        self.deliveries.remove(at);
        match self.truth.get(&key).cloned() {
            Some(v) => self.tabs[u].view.insert(key, v),
            None => self.tabs[u].view.remove(&key),
        };
        true
    }

    fn settle(&mut self) {
        for tab in &mut self.tabs {
            tab.in_task = false;
        }
        while let Some((entry, sent)) = self.in_flight.pop() {
            self.apply(&entry, None, sent);
        }
        let mut guard = 0;
        while (!self.commits.is_empty() || !self.deliveries.is_empty() || !self.events.is_empty()) && guard < 1_000_000 {
            self.deliver_one();
            guard += 1;
        }
    }

    fn held(&self, t: usize) -> Vec<Uuid> {
        self.tabs[t].view.get(DEV).and_then(|v| serde_json::from_str(v).ok()).unwrap_or_default()
    }

    fn fail(&mut self, what: String) {
        if self.violations.len() < 20 {
            self.violations.push(format!("step {}: {what}", self.step));
        }
    }

    /// A request through the network: lost before the server, applied, or applied with its answer
    /// lost.
    fn send(&mut self, t: usize, entry: &Entry) -> Outcome {
        let Some(queued) = entry.op.clone() else { return Outcome::Retry };
        if !self.quiet && self.rng.chance(60) {
            return Outcome::Retry;
        }
        self.record_wire(entry, &queued);
        if self.cfg.refusing && queued.op.project_id() == PROJECTS[2] {
            return Outcome::Refused;
        }
        match self.tabs[t].old.is_none() {
            true => {
                self.sent_by_new.entry(queued.id).or_insert(self.step);
            }
            false => {
                self.sent_by_old.insert(queued.id);
            }
        }
        let first_time = !self.applied.contains_key(&queued.id) && !self.in_flight.iter().any(|(e, _)| e.id == entry.id);
        if self.tabs[t].new_build() && !self.quiet && first_time {
            match kind_of(&queued) {
                Kind::Create if self.rng.chance(20) => {
                    self.gone.insert(queued.op.project_id());
                }
                Kind::Edit(_) | Kind::Delete(_) if self.rng.chance(60) => return Outcome::Park,
                _ => {}
            }
        }
        let outcome = self.apply(entry, Some(t), None);
        if !self.quiet && self.rng.chance(40) {
            return Outcome::Retry;
        }
        outcome
    }

    /// The server, with per-row state. A move's delete applied before its add is the loss the
    /// queue exists to prevent. `from` is the sending tab, `None` for a request applied late, which
    /// carries in `late` what its tab's view and storage held as it was sent.
    fn apply(&mut self, entry: &Entry, from: Option<usize>, late: Option<Sent>) -> Outcome {
        let Some(queued) = entry.op.clone() else { return Outcome::Retry };
        let id = queued.id;
        let project = queued.op.project_id();
        if from.is_none() {
            self.late.insert(id);
        }
        let outcome = match kind_of(&queued) {
            Kind::Create if self.gone.contains(&project) => Outcome::Dropped,
            Kind::Create => {
                let found = self.rows.iter().find(|(_, r)| r.project == project && r.client == Some(id)).map(|(n, r)| (*n, r.alive));
                let row = match found {
                    Some((n, true)) => n,
                    Some((_, false)) => return Outcome::DeletedSince,
                    None => {
                        let n = self.rows.keys().next_back().copied().unwrap_or(0) + 1;
                        if self.named_a_row.contains(&id) {
                            self.fail(format!("(q) the entry {id}, a value of which named a row, created row {n} at generation {}", entry.gen));
                        }
                        let expense = self.copies.get(&id).copied().unwrap_or(1_000 + n as u64);
                        self.rows.insert(n, Row { project, client: Some(id), alive: true, expense });
                        n
                    }
                };
                Outcome::Landed(Some(i64::from(row)))
            }
            Kind::Edit(row) => match self.rows.get(&row) {
                Some(r) if r.alive && r.project == project => {
                    if matches!(queued.op, OpKind::EditExpense(_)) && !self.applied.contains_key(&id) {
                        let sent = from.map(|t| Sent { seen: covers_in_view(&self.tabs[t].view, project), stored: covers_in_view(&self.truth, project) }).or(late);
                        if let Some(sent) = sent {
                            self.send_covers.insert(id, sent);
                        }
                        self.edit_reached(row, id, from.map(|t| (t, entry.seq)));
                    }
                    Outcome::Landed(None)
                }
                _ => Outcome::Dropped,
            },
            Kind::Delete(row) => {
                if let Some(add) = entry.after.map(|a| self.final_of(a)).filter(|a| !self.applied.contains_key(a)) {
                    self.fail(format!("(e) the delete {id} of a move ran before its add {add} landed"));
                }
                if let Some(r) = self.rows.get_mut(&row).filter(|r| r.alive && r.project == project) {
                    r.alive = false;
                    let expense = r.expense;
                    if entry.after.is_none() {
                        self.deleted_expenses.insert(expense);
                    }
                    self.row_deleters.insert(row, (id, entry.after));
                }
                Outcome::Landed(None)
            }
            Kind::Unaddressed => return Outcome::Retry,
            Kind::Other => Outcome::Landed(None),
        };
        if matches!(outcome, Outcome::Landed(_)) {
            *self.applied.entry(id).or_insert(0) += 1;
        }
        outcome
    }

    /// (f): an edit first reaches the server; any edit of that row made earlier that has not, and
    /// that the sender's view held, will reach it later out of order. Pairs the sender could not see
    /// are recorded as stale, which (f) accepts; for a request applied late, as its tab saw them when
    /// it sent it.
    fn edit_reached(&mut self, row: i32, id: Uuid, from: Option<(usize, i64)>) {
        self.row_log.entry(row).or_default().push(id);
        match from {
            Some((t, seq)) => {
                let (unseen, unstamped) = self.unseen_at(t, id, seq);
                self.stale_pairs.extend(unseen.into_iter().map(|other| (id, other)));
                self.stamp_pairs.extend(unstamped.into_iter().map(|other| (id, other)));
                if let Some(stamp) = self.stamp_read(t, id) {
                    self.sender_stamp.insert(id, stamp);
                }
            }
            None => {
                let (unseen, unstamped) = self.unseen_at_send.remove(&id).unwrap_or_default();
                self.late_pairs.extend(unseen.into_iter().map(|other| (id, other)));
                self.stamp_pairs.extend(unstamped.into_iter().map(|other| (id, other)));
                if let Some(stamp) = self.stamp_at_send.remove(&id) {
                    self.sender_stamp.insert(id, stamp);
                }
            }
        }
    }

    /// The smallest stamp of `id` tab `t`'s view holds.
    fn stamp_read(&self, t: usize, id: Uuid) -> Option<i64> {
        let stamps = format!("{PREFIX}t.{id}.");
        self.tabs[t].view.keys().filter_map(|k| k.strip_prefix(&stamps)).filter_map(|s| s.parse::<i64>().ok()).min()
    }

    /// The earlier edits of `id`'s row not applied yet that tab `t`'s view does not hold when it
    /// sends `id` ordered at `seq`; then the moved entries of the 3.3.x tab it holds with no stamp
    /// below `seq` though a tab had written one, ordered by the stamps it has (Q0). For a request
    /// applied late, taken when its tab sent it.
    fn unseen_at(&self, t: usize, id: Uuid, seq: i64) -> (Vec<Uuid>, Vec<Uuid>) {
        let Some(edit) = self.edits.get(&id) else { return Default::default() };
        let view = &self.tabs[t].view;
        let older = self.edits.iter().filter(|(other, e)| e.row == edit.row && e.order < edit.order && !self.applied.contains_key(*other));
        let (held, unseen): (Vec<_>, Vec<_>) = older.partition(|(other, _)| view.contains_key(&format!("{PREFIX}e.{other}")));
        let stamped_below = |other: &Uuid| {
            let stamps = format!("{PREFIX}t.{other}.");
            view.keys().filter_map(|k| k.strip_prefix(&stamps)).filter_map(|s| s.parse::<i64>().ok()).any(|at| at < seq)
        };
        let written_below = |other: &Uuid| self.first_stamp.get(other).is_some_and(|at| *at < seq);
        let unstamped = held.into_iter().filter(|(other, e)| e.seq.is_none() && written_below(other) && !stamped_below(other)).map(|(other, _)| *other).collect();
        (unseen.into_iter().map(|(other, _)| *other).collect(), unstamped)
    }

    /// What reaches the server for an entry of a type up to 3.4.0, as stored: a creation names its
    /// own id. A `write` or a `remove` goes through the real sender, and `ModelServer` records what
    /// it sends.
    fn record_wire(&mut self, entry: &Entry, queued: &QueuedOp) {
        let (id, gen) = (queued.id, entry.gen);
        let creation = matches!(kind_of(queued), Kind::Create);
        let ids = match &queued.op {
            OpKind::AddExpense(_) => vec![id],
            _ => Vec::new(),
        };
        self.wire.push(Wire { entry: id, gen, creation, ids, served: None });
    }
}

/// What `history_id` derives from `id` at `gen`, for an entry whose id is never sent: here taken
/// for any id, as the server, knowing a creation's id, could compute it.
fn derived_history_id(id: Uuid, gen: i64) -> Uuid {
    let unsealed = EncryptedPair { ct: String::new(), iv: String::new() };
    let project_row = super::write_fresh::Entry { id, gen: gen as u64, project_id: PROJECTS[0], slot: super::write_fresh::Slot::Project, eid: None, row: None, base_rev: None, base: None, op: super::write_fresh::Op::Write { intent: unsealed } };
    super::write_fresh::history_id(&project_row).expect("the project row derives one")
}

/// The server the real sender (`queue_send::send`) meets when tab `tab` sends the `write` or the
/// `remove` `entry`, on top of `World`. A read serves the entry's own `base` sealed again with a
/// `rev`, or, when the model draws a park, a row its user did not see; a row that is gone is a 404,
/// at which a remove lands, as the model's server lands a delete of a row gone. A write, a delete
/// and a creation go through `World::apply`, lost before the server or with their answer lost as
/// `World::send` loses them, and put on the model's wire every id they carry in clear. (c) and the
/// checks of `check_send` are judged at every request. With `capture`, the tab dies with its first
/// request at the server, which applies it later.
struct ModelServer<'a> {
    cell: &'a RefCell<World>,
    tab: usize,
    entry: &'a Entry,
    capture: bool,
}

enum Reached {
    Lost,
    Refused,
    Applied(Outcome),
}

const REFUSED_CODE: &str = "MODEL_REFUSED";

impl ModelServer<'_> {
    fn request(&mut self, ids: Vec<Uuid>, served: Option<Uuid>) -> Reached {
        let (t, entry) = (self.tab, self.entry);
        let mut w = self.cell.borrow_mut();
        let Some(queued) = entry.op.clone() else { return Reached::Lost };
        if !w.tabs[t].alive {
            return Reached::Lost;
        }
        let id = queued.id;
        let unread = unread_markers(&w, t, entry);
        if !unread.is_empty() {
            let keys: Vec<&String> = w.tabs[t].view.keys().filter(|k| k.contains(&id.to_string())).collect();
            let what = format!("(c) tab {t} sent generation {} of {id} from {} after {unread:?} reached it, which the writer of that value had not read; its keys in the view {keys:?}, ends {:?}, left at step {:?}, {}", entry.gen, entry.key, entry.ends(), w.left.get(&id), w.left_how.get(&id).map_or("", String::as_str));
            w.fail(what);
        }
        check_send(&mut w, t, entry);
        let wire = Wire { entry: id, gen: entry.gen, creation: entry.creates(), ids, served };
        if self.capture {
            let step = w.step;
            w.sent_by_new.entry(id).or_insert(step);
            let unseen = w.unseen_at(t, id, entry.seq);
            w.unseen_at_send.insert(id, unseen);
            let sent = entry.project.map(|project| Sent { seen: covers_in_view(&w.tabs[t].view, project), stored: covers_in_view(&w.truth, project) });
            if let Some(stamp) = w.stamp_read(t, id) {
                w.stamp_at_send.insert(id, stamp);
            }
            w.wire.push(wire);
            w.in_flight.push((entry.clone(), sent));
            return Reached::Lost;
        }
        if !w.quiet && w.rng.chance(60) {
            return Reached::Lost;
        }
        w.wire.push(wire);
        if w.cfg.refusing && queued.op.project_id() == PROJECTS[2] {
            return Reached::Refused;
        }
        let step = w.step;
        w.sent_by_new.entry(id).or_insert(step);
        let first_time = !w.applied.contains_key(&id) && !w.in_flight.iter().any(|(e, _)| e.id == entry.id);
        if entry.creates() && !w.quiet && first_time && w.rng.chance(20) {
            w.gone.insert(queued.op.project_id());
        }
        let outcome = w.apply(entry, Some(t), None);
        if !w.quiet && w.rng.chance(40) {
            return Reached::Lost;
        }
        Reached::Applied(outcome)
    }

    /// A request's `eid` as the clear id the server holds for the row it addresses, or as any other
    /// id it carries.
    fn as_served(&self, at: Address, eid: Option<Uuid>) -> (Option<Uuid>, Option<Uuid>) {
        let held = match at {
            Address::Expense { row, .. } => self.cell.borrow().rows.get(&row).and_then(|r| r.client),
            Address::Project(_) => None,
        };
        match eid.is_some() && eid == held {
            true => (eid, None),
            false => (None, eid),
        }
    }

    fn answer(reached: Reached) -> Answer {
        match reached {
            Reached::Lost | Reached::Applied(Outcome::Retry | Outcome::Refused | Outcome::Park) => Answer::Unreachable,
            Reached::Refused => Answer::Refused { status: 403, code: REFUSED_CODE.into() },
            Reached::Applied(Outcome::Landed(_)) => Answer::Landed { rev: Some(2) },
            Reached::Applied(Outcome::Dropped | Outcome::DeletedSince) => Answer::Gone,
        }
    }
}

impl Rows for ModelServer<'_> {
    async fn read(&mut self, at: Address) -> Read {
        await_point(self.cell, self.tab);
        let (t, entry) = (self.tab, self.entry);
        let mut w = self.cell.borrow_mut();
        let Some(queued) = entry.op.clone() else { return Read::Unreachable };
        if w.cfg.refusing && queued.op.project_id() == PROJECTS[2] {
            return Read::Refused { status: 403, code: REFUSED_CODE.into() };
        }
        let Address::Expense { project_id, row } = at else { return Read::Refused { status: 400, code: "MODEL_HAS_NO_PROJECT_ROW".into() } };
        let Some(eid) = w.rows.get(&row).filter(|r| r.alive && r.project == project_id).map(|r| r.client) else {
            if matches!(queued.op, OpKind::Remove(_)) && w.tabs[t].alive {
                let step = w.step;
                w.sent_by_new.entry(queued.id).or_insert(step);
                w.apply(entry, Some(t), None);
            }
            return Read::Gone;
        };
        let first_time = !w.applied.contains_key(&queued.id) && !w.in_flight.iter().any(|(e, _)| e.id == entry.id);
        let unseen = !self.capture && !w.quiet && first_time && w.rng.chance(60);
        let base = match &queued.op {
            OpKind::Write(write) => write.base.clone(),
            OpKind::Remove(remove) => remove.base.clone(),
            _ => None,
        };
        Read::Row(Served { payload: served_row(base.as_ref(), unseen), rev: Some(1), eid })
    }

    async fn write(&mut self, at: Address, out: Outgoing) -> Answer {
        self.cell.borrow_mut().reached[SENT_WRITE] += 1;
        let (served, other) = self.as_served(at, out.eid);
        let ids = out.history.as_ref().and_then(|h| h.eid).into_iter().chain(other).collect();
        let reached = self.request(ids, served);
        ModelServer::answer(reached)
    }

    async fn delete(&mut self, at: Address, out: Removal) -> Answer {
        self.cell.borrow_mut().reached[SENT_REMOVE] += 1;
        let (served, other) = self.as_served(at, out.eid);
        let ids = out.history.as_ref().and_then(|h| h.eid).into_iter().chain(other).collect();
        match self.request(ids, served) {
            Reached::Applied(Outcome::Dropped | Outcome::DeletedSince) => Answer::Landed { rev: None },
            reached => ModelServer::answer(reached),
        }
    }
}

impl Creations for ModelServer<'_> {
    async fn create(&mut self, request: CreatableExpense) -> Created {
        self.cell.borrow_mut().reached[SENT_CREATION] += 1;
        let derived = self.cell.borrow().cfg.broken == Broken::CreationHistoryDerived;
        let history = match (derived, request.client_op_id) {
            (true, Some(id)) => Some(derived_history_id(id, self.entry.gen)),
            _ => request.history.as_ref().and_then(|h| h.eid),
        };
        let ids = request.client_op_id.into_iter().chain(history).collect();
        match self.request(ids, None) {
            Reached::Lost | Reached::Applied(Outcome::Retry | Outcome::Refused | Outcome::Park) => Created::Unreachable,
            Reached::Refused => Created::Refused { status: 403, code: REFUSED_CODE.into() },
            Reached::Applied(Outcome::Dropped) => Created::Gone,
            Reached::Applied(Outcome::DeletedSince) => Created::DeletedSince,
            Reached::Applied(Outcome::Landed(row)) => {
                let expense = shared::Expense {
                    id: row.and_then(|r| i32::try_from(r).ok()).unwrap_or_default(),
                    author_id: None,
                    project_id: request.project_id,
                    created_at: shared::time::DateTime::from_unix_millis(0).expect("the epoch is a date"),
                    payload: request.payload,
                    eid: request.client_op_id,
                    rev: Some(1),
                };
                Created::Landed(ExpenseWithPayments { expense, payments: Vec::new() })
            }
        }
    }
}

/// The row a read serves: `base` sealed again, as its user saw it, or another value of its name
/// when `unseen`, which a write then meets as a conflict and a remove as a change since.
fn served_row(base: Option<&EncryptedPair>, unseen: bool) -> EncryptedPair {
    let opened = base.and_then(|b| crate::crypto::decrypt(&MODEL_KEY, b).ok()).and_then(|plain| serde_json::from_str::<Value>(&plain).ok());
    let mut row = opened.unwrap_or_else(|| expense_payload("seen", None));
    if unseen {
        row["name"] = json!("changed elsewhere");
    }
    crate::crypto::encrypt_padded_json(&MODEL_KEY, &row).expect("a row seals")
}

fn now<F: Future>(f: F) -> F::Output {
    use std::task::{Context, Poll, Waker};
    match std::pin::pin!(f).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(v) => v,
        Poll::Pending => panic!("the model's server never waits"),
    }
}

fn worded(line: Line) -> String {
    format!("{line:?}")
}

/// Whether the park of `id` at `gen` was written: its `v` key, or an `l`, `x` or `s` key that ended
/// it since, in storage or in the view of tab `t`, where its own writes go at once.
fn park_written(w: &World, t: usize, id: Uuid, gen: i64) -> bool {
    let markers = ["l", "x", "s"].map(|kind| format!("{PREFIX}{kind}.{id}.{gen}"));
    let versions = format!("{PREFIX}v.{id}.");
    let at_gen = |v: &String| serde_json::from_str::<Value>(v).ok().and_then(|v| v["gen"].as_i64()) == Some(gen);
    [&w.truth, &w.tabs[t].view].into_iter().any(|keys| markers.iter().any(|m| keys.contains_key(m)) || keys.iter().any(|(k, v)| k.starts_with(&versions) && at_gen(v)))
}

/// A `write` or a `remove` a tab of 3.4.1 sends through the real sender.
fn sent_for_real(entry: &Entry) -> bool {
    matches!(entry.op.as_ref().map(|q| &q.op), Some(OpKind::Write(_) | OpKind::Remove(_)))
}

/// The drain of 3.4.1 for a `write` or a `remove`, as `queue_replay::drain` takes it: the real
/// sender, storage read again before each request, then the real `settle`. False when the drain
/// stops.
fn send_for_real(cell: &RefCell<World>, t: usize, entry: &Entry) -> bool {
    let (Some(queued), Some(id)) = (entry.op.clone(), entry.id) else { return false };
    let (capture, broken, build) = {
        let mut w = cell.borrow_mut();
        (!w.quiet && w.rng.chance(15), w.cfg.broken, w.tabs[t].build)
    };
    let recheck = || match broken {
        Broken::SendDiscarded => Recheck::Send,
        _ => match before_attempt(&mut TabStore { world: cell, tab: t }, build, entry) {
            Recheck::Overtaken if broken == Broken::IgnoreEnds => Recheck::Send,
            now => now,
        },
    };
    let history = History { actor: Some(1), summary: worded };
    let mut server = ModelServer { cell, tab: t, entry, capture };
    let step = now(send(&mut server, &KeySealer(&MODEL_KEY), build, entry, &queued, &history, recheck));
    if capture {
        die(&mut cell.borrow_mut(), t);
        return false;
    }
    if !cell.borrow().tabs[t].alive {
        return false;
    }
    let parked = (id, entry.gen + 1);
    let (reasoned, gone) = {
        let mut w = cell.borrow_mut();
        match &step {
            Step::Parked(Parked::Fresh(Park::Conflict(_) | Park::ChangedSinceRemoved(_))) => (w.park_reasons.insert(parked), false),
            Step::Parked(Parked::Fresh(Park::Gone { .. }) | Parked::CreationGone) => (w.park_reasons.insert(parked), w.gone_parks.insert(parked)),
            _ => (false, false),
        }
    };
    let rid = cell.borrow_mut().uuid();
    let settled = settle_step(&mut TabStore { world: cell, tab: t }, build, entry, &step, rid);
    let mut w = cell.borrow_mut();
    if (reasoned || gone) && !park_written(&w, t, id, parked.1) {
        if reasoned {
            w.park_reasons.remove(&parked);
        }
        if gone {
            w.gone_parks.remove(&parked);
        }
        w.reached[REASON_WITHDRAWN] += 1;
    }
    match settled {
        Settled::Landed => {
            if entry.gen > 0 && w.named_in_after.contains(&id) {
                w.fail(format!("(o) tab {t} landed generation {} of {id}, which an entry names in after", entry.gen));
            }
            if w.cfg.broken == Broken::LandingTakesDependents {
                drop(w);
                let mut store = TabStore { world: cell, tab: t };
                let snap = Snapshot::read(&mut store);
                for dependent in snap.queue().into_iter().filter(|e| e.after == Some(id)) {
                    leave(&mut store, &snap, &dependent);
                }
            }
            true
        }
        Settled::Parked => {
            let again = usize::from(entry.gen > 0);
            match &step {
                Step::Parked(Parked::Fresh(Park::Conflict(_) | Park::ChangedSinceRemoved(_))) => {
                    w.reached[CONFLICT] += 1;
                    w.reached[AGAIN] += again;
                }
                Step::Parked(Parked::Fresh(Park::Gone { .. })) => {
                    w.reached[GONE] += 1;
                    w.reached[AGAIN] += again;
                }
                Step::Parked(Parked::CreationGone) => {
                    w.reached[MOVE_ADD_PARKED] += usize::from(w.moves.iter().any(|m| m.add == id));
                }
                Step::Parked(Parked::Overtaken) | Step::Landed { sent: false, .. } => {
                    w.reached[AGAIN] += 1;
                    w.reached[UNREAD] += 1;
                }
                _ => {}
            }
            true
        }
        Settled::Moot | Settled::Kept if !matches!(step, Step::Later(_) | Step::Refused(_)) => true,
        Settled::Rejected | Settled::Kept if !matches!(step, Step::Later(_)) => {
            w.tabs[t].refused.insert(id);
            w.refused_ever.insert(id);
            true
        }
        Settled::Moot | Settled::Kept | Settled::Rejected | Settled::Storage => false,
    }
}

struct TabStore<'a> {
    world: &'a RefCell<World>,
    tab: usize,
}

/// A storage call is where another process gets its turn: writes reach storage and views, another
/// tab runs a whole action, or this tab dies.
fn interleave(cell: &RefCell<World>, t: usize) {
    let (events, crash, nested) = {
        let mut w = cell.borrow_mut();
        if w.quiet {
            return;
        }
        let events = w.rng.below(4);
        let crash = w.tabs[t].old.is_none() && w.rng.chance(4);
        let nested_chance = if w.cfg.crossing { 200 } else { 60 };
        let nested = w.depth == 0 && !(w.cfg.one_view && w.tabs[t].in_task) && w.rng.chance(nested_chance);
        (events, crash, nested)
    };
    for _ in 0..events {
        cell.borrow_mut().deliver_one();
        handle_events(cell);
    }
    if crash {
        die(&mut cell.borrow_mut(), t);
    }
    if nested {
        let other = {
            let mut w = cell.borrow_mut();
            let others: Vec<usize> = (0..w.tabs.len()).filter(|&u| u != t && w.tabs[u].alive && !w.tabs[u].in_task).collect();
            (!others.is_empty()).then(|| others[w.rng.below(others.len())])
        };
        if let Some(u) = other {
            cell.borrow_mut().depth += 1;
            action(cell, u);
            cell.borrow_mut().depth -= 1;
        }
    }
}

fn die(w: &mut World, t: usize) {
    let dying: Vec<usize> = if w.cfg.one_view { (0..w.tabs.len()).collect() } else { vec![t] };
    for u in dying {
        if w.tabs[u].alive {
            let tab = &w.tabs[u];
            let kept: Vec<Value> = tab.kept.as_deref().and_then(|k| serde_json::from_str(k).ok()).unwrap_or_default();
            let unwritten: Vec<(usize, Uuid)> = kept.iter().filter_map(|e| e["id"].as_str().and_then(|s| Uuid::parse_str(s).ok())).filter(|id| !tab.wrote.contains(id)).map(|id| (tab.life, id)).collect();
            w.died_keeping.extend(unwritten);
        }
        w.tabs[u].alive = false;
        if w.lock == Some(u) {
            w.lock = None;
        }
    }
}

/// Each tab of 3.4.0 not in a task takes the `storage` events for the old key that reached it, one
/// at a time as the app does: it keeps the entries of the event's text, then moves in a task of its
/// own (Q0). An event is dispatched once the tab's storage holds its write or a later one, so the
/// view of the old key is brought to that event's text or to storage, either one, unless the tab's
/// own write of it is still on its way.
fn handle_events(cell: &RefCell<World>) {
    loop {
        let next = {
            let w = cell.borrow();
            if w.depth > 1 {
                return;
            }
            (0..w.tabs.len()).find(|&u| w.tabs[u].alive && !w.tabs[u].in_task && !w.tabs[u].inbox.is_empty())
        };
        let Some(u) = next else { return };
        let (broken, text) = {
            let mut w = cell.borrow_mut();
            let (write, text) = w.tabs[u].inbox.remove(0);
            if let Some(n) = write {
                let life = w.tabs[u].life;
                w.receivers.entry(n).or_default().insert(life);
            }
            if !w.commits.iter().any(|c| c.tab == u && c.key == OLD_KEY) {
                let shown = if w.rng.chance(500) { text.clone() } else { w.truth.get(OLD_KEY).cloned() };
                match shown {
                    Some(v) => w.tabs[u].view.insert(OLD_KEY.to_string(), v),
                    None => w.tabs[u].view.remove(OLD_KEY),
                };
            }
            (w.cfg.broken, text)
        };
        if broken != Broken::MoveFromKeyOnly {
            receive_old_text(&mut TabStore { world: cell, tab: u }, text);
        }
        if broken != Broken::MoveOnlyInDrain {
            move_task(cell, u);
        }
    }
}

/// The queue as the tab's build reads it.
fn read_as_tab(store: &mut TabStore) -> Snapshot {
    let build = {
        let w = store.world.borrow();
        match w.cfg.broken {
            Broken::OldReadsNew => Build::V341,
            _ => w.tabs[store.tab].build,
        }
    };
    Snapshot::read_as(build, store)
}

/// A move as a task of its own, so what it reads does not count as read by an operation of the tab
/// that awaits meanwhile (I2).
fn move_task(cell: &RefCell<World>, u: usize) {
    let outer_reads = {
        let mut w = cell.borrow_mut();
        w.tabs[u].in_task = true;
        w.depth += 1;
        std::mem::take(&mut w.tabs[u].read_present)
    };
    let broken = cell.borrow().cfg.broken;
    let mut store = TabStore { world: cell, tab: u };
    if broken == Broken::EmptiedKeyDropsKept && store.get(OLD_KEY).as_deref() == Some(EMPTIED) {
        store.set_kept(None);
    }
    let snap = read_as_tab(&mut store);
    move_old(&mut store, &snap);
    let mut w = cell.borrow_mut();
    w.depth -= 1;
    w.tabs[u].in_task = false;
    w.tabs[u].read_present = outer_reads;
}

/// Q0 at start: each page of 3.4.0 opened since the last step moves what it sees, online or not and
/// under no lock.
fn start_pages(cell: &RefCell<World>) {
    let starting: Vec<usize> = {
        let mut w = cell.borrow_mut();
        let starting = (0..w.tabs.len()).filter(|&u| w.tabs[u].alive && w.tabs[u].old.is_none() && !w.tabs[u].started).collect::<Vec<_>>();
        starting.iter().for_each(|&u| w.tabs[u].started = true);
        starting
    };
    if cell.borrow().cfg.broken == Broken::MoveOnlyInDrain {
        return;
    }
    for u in starting {
        if cell.borrow().tabs[u].alive {
            move_task(cell, u);
        }
    }
}

/// An `await`: this tab's view takes what reached storage meanwhile.
fn await_point(cell: &RefCell<World>, t: usize) {
    cell.borrow_mut().tabs[t].in_task = false;
    interleave(cell, t);
    let extra = cell.borrow_mut().rng.below(6);
    for _ in 0..extra {
        cell.borrow_mut().deliver_one();
        handle_events(cell);
    }
    cell.borrow_mut().tabs[t].in_task = true;
}

impl Store for TabStore<'_> {
    fn get(&self, key: &str) -> Option<String> {
        interleave(self.world, self.tab);
        let mut w = self.world.borrow_mut();
        let tab = &mut w.tabs[self.tab];
        let value = tab.view.get(key).cloned();
        match value.is_some() {
            true => tab.read_present.insert(key.to_string()),
            false => tab.read_present.remove(key),
        };
        value
    }

    fn set(&mut self, key: &str, value: &str) -> bool {
        interleave(self.world, self.tab);
        let mut w = self.world.borrow_mut();
        if !w.tabs[self.tab].alive {
            return true;
        }
        let exempt = !key.starts_with(PREFIX) || key.starts_with(&format!("{PREFIX}o."));
        if !exempt && w.tabs[self.tab].read_present.contains(key) {
            let t = self.tab;
            w.fail(format!("I2: tab {t} wrote {key} again after reading it present"));
        }
        if !w.tabs[self.tab].new_build() && (key.starts_with(&format!("{PREFIX}v.")) || key.starts_with(&format!("{PREFIX}s."))) {
            let t = self.tab;
            w.fail(format!("(j) tab {t}, not of 3.4.1, wrote {key}"));
        }
        if key.starts_with(&format!("{PREFIX}s.")) && w.foreign.as_ref() != Some(&(self.tab, key.to_string())) {
            let t = self.tab;
            w.fail(format!("(j) tab {t} wrote {key}: no build writes an `s` key"));
        }
        if key.starts_with(PREFIX) && !w.quiet && w.rng.chance(15) {
            return false;
        }
        if w.cfg.broken == Broken::LandWithoutMarker && key.starts_with(&format!("{PREFIX}l.")) {
            return true;
        }
        let below_read = match key.strip_prefix(&format!("{PREFIX}t.")).and_then(|rest| rest.split_once('.')) {
            Some((id, _)) if w.cfg.broken == Broken::StampBelowRead => w.tabs[self.tab]
                .view
                .iter()
                .filter(|(k, _)| k.starts_with(&format!("{PREFIX}e.")))
                .filter_map(|(_, v)| serde_json::from_str::<Value>(v).ok()?["seq"].as_i64())
                .min()
                .map(|seq| format!("{PREFIX}t.{id}.{}", seq - 1)),
            _ => None,
        };
        if let Some(read) = writer_reads(&mut w, self.tab, key) {
            w.reads.entry(key.to_string()).or_default().push((serde_json::from_str(value).unwrap_or(Value::Null), read));
        }
        w.write(self.tab, below_read.as_deref().unwrap_or(key), Some(value.to_string()));
        if let Some((id, gen)) = key.strip_prefix(&format!("{PREFIX}x.")).and_then(|rest| rest.split_once('.')) {
            if let (Ok(id), Ok(gen)) = (Uuid::parse_str(id), gen.parse::<i64>()) {
                let cause = w.tabs[self.tab].cause;
                w.x_by.entry(id).or_default().push((gen, cause));
            }
        }
        if let Some(id) = key.strip_prefix(&format!("{PREFIX}o.")).filter(|_| w.cfg.broken == Broken::MoveRemovesUncovered) {
            let (view, stamps) = (&w.tabs[self.tab].view, format!("{PREFIX}t.{id}."));
            let smallest = view.keys().filter_map(|k| k.strip_prefix(&stamps)).filter_map(|s| s.parse::<i64>().ok()).min();
            let covers = view.keys().filter_map(|k| k.strip_prefix(&format!("{PREFIX}z.")).or_else(|| k.strip_prefix(&format!("{PREFIX}p.")).and_then(|r| r.rsplit_once('.').map(|(_, s)| s))));
            let covered = covers.filter_map(|s| s.parse::<i64>().ok()).any(|at| smallest.is_some_and(|s| at >= s));
            let entry = format!("{PREFIX}e.{id}");
            if smallest.is_some() && !covered && view.contains_key(&entry) {
                w.write(self.tab, &entry, None);
            }
        }
        true
    }

    fn remove(&mut self, key: &str) {
        interleave(self.world, self.tab);
        let mut w = self.world.borrow_mut();
        if w.tabs[self.tab].alive {
            w.write(self.tab, key, None);
        }
    }

    fn all(&self) -> Vec<(String, String)> {
        interleave(self.world, self.tab);
        let mut w = self.world.borrow_mut();
        let stamps_unread = w.cfg.broken == Broken::StampsUnread;
        let forgets_unread = w.cfg.broken == Broken::ForgetsUnread && self.tab == 0;
        let versions_unread = w.cfg.broken == Broken::VersionsUnread;
        let replaced_as_landed = w.cfg.broken == Broken::ReplacedReadAsLanded;
        let tab = &mut w.tabs[self.tab];
        let all: Vec<(String, String)> = tab
            .view
            .iter()
            .filter(|(k, _)| k.starts_with(PREFIX) && !(stamps_unread && k.starts_with(&format!("{PREFIX}t."))))
            .filter(|(k, _)| !(versions_unread && k.starts_with(&format!("{PREFIX}v."))))
            .filter(|(k, _)| !(forgets_unread && k.starts_with(&format!("{PREFIX}p."))))
            .map(|(k, v)| match k.strip_prefix(&format!("{PREFIX}s.")) {
                Some(rest) if replaced_as_landed => (format!("{PREFIX}l.{rest}"), v.clone()),
                _ => (k.clone(), v.clone()),
            })
            .collect();
        let view = &tab.view;
        tab.read_present.retain(|k| view.contains_key(k));
        tab.read_present.extend(all.iter().map(|(k, _)| k.clone()));
        all
    }

    /// Each tab's clock: tied with another tab's now and then, and stepped back now and then.
    fn now_ms(&self) -> i64 {
        let mut w = self.world.borrow_mut();
        if w.quiet || !w.rng.chance(300) {
            w.now += 1;
        }
        if !w.quiet && w.rng.chance(10) {
            let back = 1 + w.rng.below(5) as i64;
            w.tabs[self.tab].clock_offset -= back;
        }
        w.now + w.tabs[self.tab].clock_offset
    }

    fn seen_seq(&self) -> i64 {
        self.world.borrow().tabs[self.tab].seen
    }

    fn saw_seq(&mut self, seq: i64) {
        let mut w = self.world.borrow_mut();
        let tab = &mut w.tabs[self.tab];
        tab.seen = tab.seen.max(seq);
    }

    fn kept(&self) -> Option<String> {
        self.world.borrow().tabs[self.tab].kept.clone()
    }

    fn set_kept(&mut self, text: Option<String>) {
        self.world.borrow_mut().tabs[self.tab].kept = text;
    }
}

/// An expense payload named `name`, bound to `bound` as a creation binds its row (W1).
fn expense_payload(name: &str, bound: Option<Uuid>) -> Value {
    let mut payload = json!({ "name": name, "amount": 10.0, "expenseType": "expense", "date": "2026-11-24", "shares": [{ "userId": 1, "amount": 10.0, "isDebt": false }, { "userId": 1, "amount": 10.0, "isDebt": true }] });
    if let Some(id) = bound {
        payload["eid"] = json!(id);
        payload["slot"] = json!("expense");
    }
    payload
}

fn sealed(payload: &Value) -> EncryptedPair {
    crate::crypto::encrypt_padded_json(&MODEL_KEY, payload).expect("a payload seals")
}

/// The row as its user saw it, a `base`: an expense sealed under `MODEL_KEY`.
fn pair() -> EncryptedPair {
    sealed(&expense_payload("seen", None))
}

/// The payload a change's form sealed: an expense sealed under `MODEL_KEY`, a ciphertext of its
/// own.
fn pair_of(id: Uuid) -> EncryptedPair {
    sealed(&expense_payload(&format!("e-{id}"), None))
}

/// The payload of the creation `id`, bound to its id.
fn created_pair(id: Uuid) -> EncryptedPair {
    sealed(&expense_payload(&format!("e-{id}"), Some(id)))
}

fn raw(id: Uuid, op: OpKind, after: Option<Uuid>) -> Value {
    serde_json::to_value(QueuedOp { id, label: String::new(), sealed_label: None, op, after, queued_at: Some(1) }).unwrap()
}

fn add_op(id: Uuid, project: Uuid) -> Value {
    let add = shared::CreatableExpense { project_id: project, author_id: None, payload: created_pair(id), payers: vec![], debtors: vec![], history: None, client_op_id: Some(id) };
    raw(id, OpKind::AddExpense(add), None)
}

fn edit_op(id: Uuid, project: Uuid, row: i32) -> Value {
    let edit = shared::EditableExpense { id: row, project_id: project, author_id: None, payload: pair_of(id), payers: vec![], debtors: vec![], history: None, eid: None, expected_rev: None };
    raw(id, OpKind::EditExpense(edit), None)
}

fn delete_op(id: Uuid, project: Uuid, row: i32, after: Option<Uuid>) -> Value {
    raw(id, OpKind::DeleteExpense(shared::DeleteExpenseRequest { id: row, project_id: project, history: None, eid: None, expected_rev: None }), after)
}

/// What an op does at the server.
enum Kind {
    Create,
    Edit(i32),
    Delete(i32),
    /// A `write` or a `remove` of an expense with no row that is no creation, or a row outside
    /// `i32`: as built, the real sender refuses it before any request (`fresh_entry`), so none
    /// reaches the server. Under `Broken::OldReadsNew` a tab of 3.4.0 sends one through
    /// `World::send`, which the server does not apply.
    Unaddressed,
    Other,
}

fn kind_of(queued: &QueuedOp) -> Kind {
    let row = |row: Option<i64>| row.and_then(|r| i32::try_from(r).ok());
    match &queued.op {
        OpKind::AddExpense(_) => Kind::Create,
        OpKind::EditExpense(e) => Kind::Edit(e.id),
        OpKind::DeleteExpense(d) => Kind::Delete(d.id),
        OpKind::Write(w) if w.slot == Slot::Expense && w.row.is_none() && w.eid == Some(queued.id) => Kind::Create,
        OpKind::Write(w) if w.slot == Slot::Expense => row(w.row).map_or(Kind::Unaddressed, Kind::Edit),
        OpKind::Remove(r) => row(r.row).map_or(Kind::Unaddressed, Kind::Delete),
        _ => Kind::Other,
    }
}

/// A value of an expense entry that is no creation: an edit or a delete of a row, or a `write` or
/// a `remove` of an expense that names a row or, through `after`, a creation's row.
fn names_a_row(raw: &Value) -> bool {
    match raw["op"]["type"].as_str() {
        Some("edit_expense" | "delete_expense") => true,
        Some("write" | "remove") => raw["op"]["slot"] == "expense" && !row_of(raw).1,
        _ => false,
    }
}

/// (o), judged by the real code on a copy of `truth`: the live version of `id`, when it is above
/// generation 0, takes no choice from `write_version`: neither its own op, nor "keep mine", nor a
/// creation of its id. What it accepted, if it did.
fn choice_accepted(truth: &BTreeMap<String, String>, id: Uuid) -> Option<String> {
    let copy = || {
        let mut store = MemStore::new();
        store.map = truth.clone();
        let snap = Snapshot::read_as(Build::V341, &mut store);
        (store, snap)
    };
    let (_, snap) = copy();
    let live = snap.entries().into_iter().find(|e| e.id == Some(id) && e.gen > 0)?;
    let queued = live.op.as_ref()?;
    let creation = OpKind::Write(WriteOp { project_id: queued.op.project_id(), slot: Slot::Expense, eid: Some(id), row: None, base_rev: None, base: None, intent: pair_of(id) });
    let keep = chosen_op(&live).or_else(|| match &queued.op {
        OpKind::Write(w) => Some(OpKind::Write(WriteOp { base_rev: Some(2), base: Some(pair()), ..w.clone() })),
        _ => None,
    });
    let ops = [Some(queued.op.clone()), keep, Some(creation)];
    ops.into_iter().flatten().find_map(|op| {
        let (mut store, snap) = copy();
        write_version(&mut store, &snap, &live, &op, None, Uuid::from_u128(0x0c40_1ce0)).then(|| format!("write_version accepts a choice {op:?} on generation {} of {id} ({:?}), which an entry names in after", live.gen, live.status))
    })
}

/// A change as 3.4.1 queues it: what the user meant, as a `write` or a `remove`.
fn as_3_4_1(raw: &Value) -> Value {
    let mut out = raw.clone();
    let (id, project) = (raw["id"].clone(), raw["op"]["projectId"].clone());
    let row = raw["op"]["id"].clone();
    let intent = raw["op"]["payload"].clone();
    out["op"] = match raw["op"]["type"].as_str() {
        Some("add_expense") => json!({ "type": "write", "project_id": project, "slot": "expense", "eid": id, "row": null, "base_rev": null, "base": null, "intent": intent }),
        Some("edit_expense") => json!({ "type": "write", "project_id": project, "slot": "expense", "eid": null, "row": row, "base_rev": 1, "base": pair(), "intent": intent }),
        Some("delete_expense") => json!({ "type": "remove", "project_id": project, "slot": "expense", "eid": null, "row": row, "base_rev": 1, "base": pair() }),
        _ => return out,
    };
    out
}

/// What R0 forbids, which tabs of 3.4.1 try now and then: an edit or a removal of a creation still
/// queued in the tab's view, of a project it holds, under an `e` key, or under the `v` key of a
/// creation parked. It names the creation in `after`, has no row and the creation's id as `eid`.
fn of_a_queued_creation(w: &mut World, t: usize, id: Uuid) -> Option<(Value, Uuid, Option<Uuid>)> {
    let held = w.held(t);
    let creations: Vec<(Uuid, Uuid)> = w.tabs[t]
        .view
        .iter()
        .filter(|(k, _)| k.starts_with(&format!("{PREFIX}e.")) || k.starts_with(&format!("{PREFIX}v.")))
        .filter_map(|(k, v)| {
            let under = if k.starts_with(&format!("{PREFIX}v.")) { super::offline_queue::Under::VersionKey } else { super::offline_queue::Under::EntryKey };
            let entry = Entry::read_as(Build::V341, serde_json::from_str(v).ok()?, under);
            Some((entry.id?, entry.project?)).filter(|(_, p)| entry.creates() && held.contains(p))
        })
        .collect();
    if creations.is_empty() {
        return None;
    }
    let (creation, project) = creations[w.rng.below(creations.len())];
    let op = match w.rng.chance(700) {
        true => OpKind::Write(WriteOp { project_id: project, slot: Slot::Expense, eid: Some(creation), row: None, base_rev: Some(1), base: Some(pair()), intent: pair_of(id) }),
        false => OpKind::Remove(RemoveOp { project_id: project, slot: Slot::Expense, eid: Some(creation), row: None, base_rev: Some(1), base: Some(pair()) }),
    };
    Some((raw(id, op, Some(creation)), project, Some(creation)))
}

/// The next version 3.4.1 writes when its replay cannot decide alone (SPEC §15.9.5): an add becomes
/// a creation, an edit a `write` of its row and a delete a `remove`, with no `base`.
fn parked_op(entry: &Entry) -> Option<OpKind> {
    let queued = entry.op.as_ref()?;
    let expense = |eid, row, intent| OpKind::Write(WriteOp { project_id: queued.op.project_id(), slot: Slot::Expense, eid, row, base_rev: None, base: None, intent });
    Some(match &queued.op {
        OpKind::AddExpense(c) => expense(Some(queued.id), None, c.payload.clone()),
        OpKind::EditExpense(e) => expense(None, Some(e.id.into()), e.payload.clone()),
        OpKind::DeleteExpense(d) => OpKind::Remove(RemoveOp { project_id: d.project_id, slot: Slot::Expense, eid: None, row: Some(d.id.into()), base_rev: None, base: None }),
        OpKind::Write(_) | OpKind::Remove(_) => queued.op.clone(),
        _ => return None,
    })
}

/// "Keep mine": the next version with a `base` read now. A creation has no choice but its discard.
fn chosen_op(entry: &Entry) -> Option<OpKind> {
    if entry.creates() {
        return None;
    }
    Some(match &entry.op.as_ref()?.op {
        OpKind::Write(w) => OpKind::Write(WriteOp { base_rev: Some(2), base: Some(pair()), ..w.clone() }),
        OpKind::Remove(r) => OpKind::Remove(RemoveOp { base_rev: Some(2), base: Some(pair()), ..r.clone() }),
        _ => return None,
    })
}

/// What the user does in a tab: a list of entries the handler writes, those naming others first,
/// and the move it makes, if any.
type Changes = (Vec<(Value, Uuid, Option<Uuid>)>, Option<Move>);

fn changes(cell: &RefCell<World>, t: usize) -> Changes {
    let mut w = cell.borrow_mut();
    let mut held = w.held(t);
    if w.cfg.crossing {
        held.retain(|p| PROJECTS[..2].contains(p));
    }
    if held.is_empty() {
        return (Vec::new(), None);
    }
    if w.cfg.one_row && held.contains(&PROJECTS[0]) {
        let id = w.uuid();
        return (vec![(edit_op(id, PROJECTS[0], 1), PROJECTS[0], None)], None);
    }
    let project = held[w.rng.below(held.len())];
    let rows: Vec<i32> = w.rows.iter().filter(|(_, r)| r.project == project).map(|(n, _)| *n).collect();
    let id = w.uuid();
    let pick = match (w.cfg.crossing, w.tabs[t].new_build()) {
        (true, true) if w.rng.chance(150) => 4,
        (true, _) => 7 + w.rng.below(3),
        (false, _) => w.rng.below(10),
    };
    match pick {
        0..=3 => (vec![(add_op(id, project), project, None)], None),
        4..=5 if !rows.is_empty() => {
            let row = rows[w.rng.below(rows.len())];
            (vec![(edit_op(id, project, row), project, None)], None)
        }
        6 if !rows.is_empty() => {
            let row = rows[w.rng.below(rows.len())];
            (vec![(delete_op(id, project, row, None), project, None)], None)
        }
        _ => {
            let others: Vec<Uuid> = held.iter().copied().filter(|p| *p != project).collect();
            let alive: Vec<i32> = w.rows.iter().filter(|(_, r)| r.project == project && r.alive).map(|(n, _)| *n).collect();
            if others.is_empty() || alive.is_empty() {
                return (vec![(add_op(id, project), project, None)], None);
            }
            let to = others[w.rng.below(others.len())];
            let row = alive[w.rng.below(alive.len())];
            let add = w.uuid();
            let expense = w.rows[&row].expense;
            let step = w.step;
            let entries = vec![(delete_op(id, project, row, Some(add)), project, Some(add)), (add_op(add, to), to, None)];
            (entries, Some(Move { delete: id, add, expense, source: project, to, step }))
        }
    }
}

fn action(cell: &RefCell<World>, t: usize) {
    if !cell.borrow().tabs[t].alive {
        return;
    }
    if cell.borrow().tabs[t].old.is_some() {
        return old_action(cell, t);
    }
    let pick = cell.borrow_mut().rng.below(100);
    cell.borrow_mut().tabs[t].in_task = true;
    let mut store = TabStore { world: cell, tab: t };
    let broken = cell.borrow().cfg.broken;
    match pick {
        0..=39 => {
            let (mut made, mut moved) = changes(cell, t);
            if cell.borrow().tabs[t].new_build() {
                let mut w = cell.borrow_mut();
                made = made.into_iter().map(|(r, project, after)| (as_3_4_1(&r), project, after)).collect();
                if w.rng.chance(250) {
                    let id = w.uuid();
                    if let Some(change) = of_a_queued_creation(&mut w, t, id) {
                        made = vec![change];
                        moved = None;
                    }
                }
            }
            if made.is_empty() {
                cell.borrow_mut().tabs[t].in_task = false;
                return;
            }
            let held = {
                let device: Vec<Uuid> = store.get(DEV).and_then(|v| serde_json::from_str(&v).ok()).unwrap_or_default();
                made.iter().all(|(_, p, _)| device.contains(p))
            };
            let raws: Vec<Value> = made.iter().map(|(r, _, _)| r.clone()).collect();
            let r0 = cell.borrow().tabs[t].new_build() && broken != Broken::DependentOnCreation;
            let ok = held
                && match broken {
                    Broken::MoveOnlyInDrain => write_entries(&mut store, &raws),
                    _ if r0 => write_change_as(Build::V341, &mut store, &raws),
                    _ => write_change(&mut store, &raws),
                };
            let mut w = cell.borrow_mut();
            let step = w.step;
            for (r, project, after) in &made {
                let id = Uuid::parse_str(r["id"].as_str().unwrap_or_default()).unwrap_or_default();
                if ok && w.tabs[t].alive {
                    w.made.push(Made { id, step, project: *project, after: *after });
                    let covers = covers_in_view(&w.tabs[t].view, *project);
                    w.covers_seen.insert(id, covers);
                    w.made_order += 1;
                    let order = w.made_order;
                    if let Some(row) = r["op"]["type"].as_str().filter(|k| *k == "edit_expense").and_then(|_| r["op"]["id"].as_i64()) {
                        let seq = w.tabs[t].view.get(&format!("{PREFIX}e.{id}")).and_then(|v| serde_json::from_str::<Value>(v).ok()).and_then(|v| v["seq"].as_i64()).unwrap_or(0);
                        w.edits.insert(id, Edit { row: row as i32, order, seq: Some(seq) });
                        unseen_older_edits(&mut w, t, id, row as i32, order);
                    }
                } else if !ok {
                    w.rolled_back.insert(id);
                }
            }
            if let Some(moved) = moved.filter(|_| ok && w.tabs[t].alive) {
                w.copies.insert(moved.add, moved.expense);
                w.moves.push(moved);
            }
        }
        40..=47 => {
            let snap = read_as_tab(&mut store);
            let queue = snap.queue();
            if !queue.is_empty() {
                let entry = queue[cell.borrow_mut().rng.below(queue.len())].clone();
                let id = entry.id.unwrap_or_default();
                let before = left_marks(&cell.borrow(), t, id);
                let new_build = cell.borrow().tabs[t].new_build();
                cell.borrow_mut().tabs[t].cause = Cause::User;
                let discarded = match (new_build, entry.id) {
                    (true, Some(id)) => discard_live(&mut store, Build::V341, id),
                    _ => leave(&mut store, &snap, &entry),
                };
                cell.borrow_mut().tabs[t].cause = Cause::Rule;
                record_left(cell, t, id, discarded, &before, format!("discarded by tab {t} from a list at generation {}", entry.gen));
            }
        }
        48..=49 => {
            let held = cell.borrow().held(t);
            if !held.is_empty() {
                let project = held[cell.borrow_mut().rng.below(held.len())];
                let step = cell.borrow().step;
                cell.borrow_mut().forgets.push((project, step));
                let kept: Vec<Uuid> = held.into_iter().filter(|p| *p != project).collect();
                store.set(DEV, &json!(kept).to_string());
                let snap = read_as_tab(&mut store);
                forget(&mut store, &snap, project);
            }
        }
        50..=52 => {
            let mut held = cell.borrow().held(t);
            let missing: Vec<Uuid> = PROJECTS.iter().copied().filter(|p| !held.contains(p)).collect();
            if !missing.is_empty() {
                held.push(missing[cell.borrow_mut().rng.below(missing.len())]);
                store.set(DEV, &json!(held).to_string());
            }
        }
        53 if cell.borrow_mut().rng.chance(300) => {
            let step = cell.borrow().step;
            cell.borrow_mut().erases.push(step);
            store.set(DEV, "[]");
            erase(&mut store);
        }
        54..=63 if cell.borrow().tabs[t].new_build() => choose(cell, t),
        64..=67 if cell.borrow().cfg.foreign_s && cell.borrow().tabs[t].new_build() => replace_foreign(cell, t),
        _ => drain(cell, t, 8),
    }
    cell.borrow_mut().tabs[t].in_task = false;
}

/// The `x` keys of `id` in tab `t`'s view, where its own writes go at once.
fn left_marks(w: &World, t: usize, id: Uuid) -> BTreeSet<String> {
    let own = format!("{PREFIX}x.{id}.");
    w.tabs[t].view.keys().filter(|k| k.starts_with(&own)).cloned().collect()
}

/// Records that `id` left, only when the call that discarded or dropped it says so and wrote an `x`
/// key of it: a discard that failed excuses nothing.
fn record_left(cell: &RefCell<World>, t: usize, id: Uuid, done: bool, before: &BTreeSet<String>, how: String) {
    let mut w = cell.borrow_mut();
    let ended = left_marks(&w, t, id).difference(before).filter_map(|k| k.rsplit('.').next()?.parse::<i64>().ok()).max();
    if let (true, Some(gen)) = (done, ended) {
        let step = w.step;
        w.left.insert(id, step);
        w.left_how.insert(id, how);
        let at = w.left_gen.entry(id).or_insert(gen);
        *at = (*at).max(gen);
    }
}

/// The adversary of `Config::foreign_s`: over a creation parked for a 404, which no tab sends,
/// that an entry in the tab's view names in `after`, a creation of its own in a project the server
/// still has, then an `s` key at the parked generation naming it.
fn replace_foreign(cell: &RefCell<World>, t: usize) {
    let picked = {
        let mut w = cell.borrow_mut();
        let view = &w.tabs[t].view;
        let named: BTreeSet<Uuid> = view.values().filter_map(|v| serde_json::from_str::<Value>(v).ok()?["after"].as_str().and_then(|a| Uuid::parse_str(a).ok())).collect();
        let parked: Vec<(Uuid, i64)> = named
            .into_iter()
            .filter(|c| markers_in(view, *c).is_empty() && !w.applied.contains_key(c))
            .filter_map(|c| {
                let versions = format!("{PREFIX}v.{c}.");
                let raw: Value = view.iter().filter(|(k, _)| k.starts_with(&versions)).filter_map(|(_, v)| serde_json::from_str::<Value>(v).ok()).max_by_key(|v| v["gen"].as_i64())?;
                let gen = raw["gen"].as_i64()?;
                (row_of(&raw).1 && raw["state"] == NEEDS_CHOICE && raw.get("ends").is_none()).then_some((c, gen))
            })
            .collect();
        let elsewhere: Vec<Uuid> = w.held(t).into_iter().filter(|p| !w.gone.contains(p)).collect();
        if parked.is_empty() || elsewhere.is_empty() {
            return;
        }
        let (creation, gen) = parked[w.rng.below(parked.len())];
        let project = elsewhere[w.rng.below(elsewhere.len())];
        (creation, project, gen, w.uuid())
    };
    let (creation, project, gen, by) = picked;
    let mut store = TabStore { world: cell, tab: t };
    let theirs = raw(by, OpKind::Write(WriteOp { project_id: project, slot: Slot::Expense, eid: Some(by), row: None, base_rev: None, base: None, intent: created_pair(by) }), None);
    if !write_entries(&mut store, &[theirs]) || !cell.borrow().tabs[t].view.contains_key(&format!("{PREFIX}e.{by}")) {
        return;
    }
    {
        let mut w = cell.borrow_mut();
        let step = w.step;
        w.made.push(Made { id: by, step, project, after: None });
        let covers = covers_in_view(&w.tabs[t].view, project);
        w.covers_seen.insert(by, covers);
        if let Some(expense) = w.copies.get(&creation).copied() {
            w.copies.insert(by, expense);
        }
    }
    let seq = store.now_ms().max(store.seen_seq() + 1);
    store.saw_seq(seq);
    let s = format!("{PREFIX}s.{creation}.{gen}");
    let foreign = (cell.borrow().cfg.broken != Broken::SKeyByABuild).then(|| (t, s.clone()));
    cell.borrow_mut().foreign = foreign;
    let written = store.set(&s, &json!({ "seq": seq, "by": by }).to_string());
    cell.borrow_mut().foreign = None;
    if written && cell.borrow().tabs[t].view.contains_key(&s) {
        let mut w = cell.borrow_mut();
        w.replaced.insert(creation, by);
        let step = w.step;
        w.foreign_replacements.entry(creation).or_default().push((by, t, step));
    }
}

/// The test-only choice of a 3.4.1 user on a parked entry: keep theirs, the next version without
/// `state`, its row kept, whether the row is gone at the server or not; a parked creation, which
/// only a 404 parks, is discarded. The sheet opens on one read and the choice is confirmed later,
/// at once or in a later action of the tab, with other tabs' steps between: what the user decided
/// on is the read the sheet opened on.
fn choose(cell: &RefCell<World>, t: usize) {
    if cell.borrow().tabs[t].sheet.is_none() {
        if !open_sheet(cell, t) || cell.borrow_mut().rng.chance(500) {
            return;
        }
        await_point(cell, t);
        if !cell.borrow().tabs[t].alive {
            return;
        }
    }
    let Some(sheet) = cell.borrow_mut().tabs[t].sheet.take() else { return };
    confirm(cell, t, sheet);
}

fn open_sheet(cell: &RefCell<World>, t: usize) -> bool {
    let mut store = TabStore { world: cell, tab: t };
    let snap = read_as_tab(&mut store);
    let parked: Vec<Entry> = snap.queue().into_iter().filter(|e| e.status == Status::Parked).collect();
    if parked.is_empty() {
        return false;
    }
    let mut w = cell.borrow_mut();
    let entry = parked[w.rng.below(parked.len())].clone();
    let rid = w.uuid();
    let read = markers_in(&w.tabs[t].view, entry.id.unwrap_or_default());
    w.tabs[t].sheet = Some(Sheet { snap, entry, rid, read });
    true
}

/// `Broken::ResendGoneCreation`: `op` as the next version of
/// `entry` without `state`, written straight to storage, past `write_version`.
fn write_past_the_store(store: &mut TabStore, entry: &Entry, op: &OpKind, rid: Uuid) {
    let (Some(id), Value::Object(mut fields)) = (entry.id, entry.next_version(op, None, None)) else { return };
    fields.insert("id".into(), json!(id));
    fields.insert("gen".into(), json!(entry.gen + 1));
    fields.insert("seq".into(), json!(entry.seq));
    store.set(&version_key(id, rid), &Value::Object(fields).to_string());
}

/// What tabs of 3.4.1 try now and then on a parked entry that names a row, which the real
/// `write_version` must refuse: a creation of its id, another row, another project, the other
/// type, another `eid` or the project slot as a choice, and a park that rewrites its `base`.
fn forbidden_choice(w: &mut World, entry: &Entry) -> Option<(&'static str, OpKind, Option<&'static str>)> {
    let id = entry.id?;
    let own = &entry.op.as_ref()?.op;
    let (project, row, base) = match own {
        OpKind::Write(w) => (w.project_id, w.row, w.base.clone().unwrap_or_else(pair)),
        OpKind::Remove(r) => (r.project_id, r.row, r.base.clone().unwrap_or_else(pair)),
        _ => return None,
    };
    let other = PROJECTS.iter().copied().find(|p| *p != project)?;
    let another_eid = Some(Uuid::from_u128(0xe1d0));
    let write = |project_id: Uuid, eid: Option<Uuid>, row: Option<i64>, base: Option<shared::EncryptedPair>| OpKind::Write(WriteOp { project_id, slot: Slot::Expense, eid, row, base_rev: base.as_ref().map(|_| 2), base, intent: pair_of(id) });
    let rebased = |base_rev: Option<i64>| (Some(base_rev.map_or(2, |r| r + 1)), Some(pair_of(id)));
    let choices = [
        ("a creation of its id", write(project, Some(id), None, None), None),
        ("another row", write(project, None, Some(row.map_or(1, |r| r + 1)), Some(base.clone())), None),
        ("another project", write(other, None, row, Some(base.clone())), None),
        ("the other type", match own {
            OpKind::Write(w) => OpKind::Remove(RemoveOp { project_id: w.project_id, slot: w.slot, eid: w.eid, row: w.row, base_rev: Some(2), base: Some(base.clone()) }),
            OpKind::Remove(r) => OpKind::Write(WriteOp { project_id: r.project_id, slot: r.slot, eid: r.eid, row: r.row, base_rev: Some(2), base: Some(base.clone()), intent: pair_of(id) }),
            _ => return None,
        }, None),
        ("another eid", match own {
            OpKind::Write(w) => OpKind::Write(WriteOp { eid: another_eid, base_rev: Some(2), base: Some(base.clone()), ..w.clone() }),
            OpKind::Remove(r) => OpKind::Remove(RemoveOp { eid: another_eid, base_rev: Some(2), base: Some(base.clone()), ..r.clone() }),
            _ => return None,
        }, None),
        ("the project slot", OpKind::Write(WriteOp { project_id: project, slot: Slot::Project, eid: None, row: None, base_rev: Some(2), base: Some(base), intent: pair_of(id) }), None),
        ("a park with a base", match own {
            OpKind::Write(w) => {
                let (base_rev, base) = rebased(w.base_rev);
                OpKind::Write(WriteOp { base_rev, base, ..w.clone() })
            }
            OpKind::Remove(r) => {
                let (base_rev, base) = rebased(r.base_rev);
                OpKind::Remove(RemoveOp { base_rev, base, ..r.clone() })
            }
            _ => return None,
        }, Some(NEEDS_CHOICE)),
    ];
    let pick = w.rng.below(choices.len());
    choices.into_iter().nth(pick)
}

fn confirm(cell: &RefCell<World>, t: usize, sheet: Sheet) {
    let mut store = TabStore { world: cell, tab: t };
    let Sheet { snap, entry, rid, read } = sheet;
    let Some(id) = entry.id else { return };
    let broken = cell.borrow().cfg.broken;
    if entry.creates() {
        if broken == Broken::ResendGoneCreation {
            if let Some(op) = entry.op.as_ref().map(|q| q.op.clone()) {
                write_past_the_store(&mut store, &entry, &op, rid);
            }
            return;
        }
        let before = left_marks(&cell.borrow(), t, id);
        cell.borrow_mut().tabs[t].cause = Cause::User;
        let discarded = discard_live(&mut store, Build::V341, id);
        cell.borrow_mut().tabs[t].cause = Cause::Rule;
        let chosen = cell.borrow().gone_parks.contains(&(id, entry.gen));
        record_left(cell, t, id, discarded && chosen, &before, format!("its parked creation discarded by tab {t}"));
        return;
    }
    let (snap, entry) = match broken {
        Broken::EndsFromFreshRead => {
            let fresh = read_as_tab(&mut store);
            match fresh.queue().into_iter().find(|e| e.id == Some(id) && e.gen == entry.gen && e.status == Status::Parked) {
                Some(now) => (fresh, now),
                None => return,
            }
        }
        _ => (snap, entry),
    };
    let forbidden = {
        let mut w = cell.borrow_mut();
        (!w.quiet && w.rng.chance(300)).then(|| forbidden_choice(&mut w, &entry)).flatten()
    };
    if let Some((what, op, state)) = forbidden {
        if write_version(&mut store, &snap, &entry, &op, state, rid) {
            cell.borrow_mut().fail(format!("(q) write_version accepted {what} on generation {} of {id}", entry.gen));
            return;
        }
    }
    cell.borrow_mut().decision_reads.insert(t, read);
    if let Some(op) = chosen_op(&entry) {
        if write_version(&mut store, &snap, &entry, &op, None, rid) {
            cell.borrow_mut().reached[CHOSEN] += 1;
        }
    }
    cell.borrow_mut().decision_reads.remove(&t);
}

// Q4 as it stood at 07ab6bf0, for `Broken::NoOptionB`.
fn next_before_option_b(queue: &[Entry], mut blocked: impl FnMut(&Entry) -> bool) -> Option<usize> {
    let mut stops: Vec<(Uuid, Option<i64>)> = Vec::new();
    for (position, entry) in queue.iter().enumerate() {
        let project = entry.project?;
        let behind = stops.iter().any(|&(p, row)| p == project && !(row.is_some() && entry.row().is_some() && row != entry.row()));
        if entry.status == Status::Ready && !behind && !blocked(entry) {
            return Some(position);
        }
        stops.push((project, entry.row()));
    }
    None
}


/// (i), (j), (k) and the send of (o), judged when tab `t` sends `entry` from its view and from what
/// the server holds.
fn check_send(w: &mut World, t: usize, entry: &Entry) {
    let id = entry.id.unwrap_or_default();
    let own = id.to_string();
    let higher = w.tabs[t].view.iter().find(|(k, v)| {
        let parts: Vec<&str> = k.strip_prefix(PREFIX).unwrap_or_default().split('.').collect();
        match parts[..] {
            ["v", of, _] if of == own => serde_json::from_str::<Value>(v).ok().and_then(|v| v["gen"].as_i64()).is_some_and(|g| g > entry.gen),
            ["l" | "x" | "s", of, g] if of == own => g.parse::<i64>().is_ok_and(|g| g > entry.gen),
            _ => false,
        }
    });
    if let Some((key, _)) = higher {
        let key = key.clone();
        w.fail(format!("(i) tab {t} sent generation {} of {id} after {key} reached it", entry.gen));
    }
    if entry.gen > 0 && w.named_in_after.contains(&id) {
        w.fail(format!("(o) tab {t} sent generation {} of {id} from {}, which an entry names in after", entry.gen, entry.key));
    }
    let raw = entry.raw();
    let new_vocabulary = matches!(raw["op"]["type"].as_str(), Some("write" | "remove")) || raw.get("state").is_some() || entry.key.starts_with(&format!("{PREFIX}v."));
    if !w.tabs[t].new_build() && new_vocabulary {
        w.fail(format!("(j) tab {t}, not of 3.4.1, sent {id} read from {}: {raw}", entry.key));
    }
    let Some(named) = entry.after else { return };
    let last = w.final_of(named);
    if last != named && !w.applied.contains_key(&last) {
        let replacements = w.foreign_replacements.get(&named).cloned().unwrap_or_default();
        let keys: Vec<String> = w.tabs[t].view.keys().filter(|k| k.contains(&named.to_string()) || replacements.iter().any(|(c, _, _)| k.contains(&c.to_string()))).cloned().collect();
        w.fail(format!("(k) tab {t} sent {id}, which names {named} replaced by {last}, before {last} landed; {named} was replaced by the adversary as {replacements:?}; the keys of those in its view {keys:?}"));
    }
}

/// The `l`, `x` and `s` keys of `id` in `view`, without the prefix.
fn markers_in(view: &BTreeMap<String, String>, id: Uuid) -> BTreeSet<String> {
    let own = id.to_string();
    view.keys()
        .filter_map(|k| k.strip_prefix(PREFIX))
        .filter(|rest| matches!(rest.split('.').collect::<Vec<_>>()[..], ["l" | "x" | "s", of, _] if of == own))
        .map(str::to_string)
        .collect()
}

/// What the writer of `key` read of its entry: for a choice, its `l`, `x` and `s` keys in tab `t`'s
/// view when the sheet opened, for any other `v` key in the view as it writes.
/// `None` for any other key, whose writer read none.
fn writer_reads(w: &mut World, t: usize, key: &str) -> Option<BTreeSet<String>> {
    let version = key.strip_prefix(PREFIX)?.strip_prefix("v.")?;
    let id = Uuid::parse_str(version.split('.').next()?).ok()?;
    Some(w.decision_reads.get(&t).cloned().unwrap_or_else(|| markers_in(&w.tabs[t].view, id)))
}

/// (c): the keys of `entry`'s own id that reached tab `t` and that the writer of the value sent had
/// not read. A value written twice under one key counts what both writers read.
fn unread_markers(w: &World, t: usize, entry: &Entry) -> Vec<String> {
    let id = entry.id.unwrap_or_default();
    let read: BTreeSet<String> = w
        .reads
        .get(&entry.key)
        .map(|writes| {
            let mut matching = writes.iter().filter(|(value, _)| value == entry.raw()).map(|(_, read)| read.clone());
            let first = matching.next().unwrap_or_default();
            matching.fold(first, |all, read| all.intersection(&read).cloned().collect())
        })
        .unwrap_or_default();
    markers_in(&w.tabs[t].view, id).into_iter().filter(|name| !read.contains(name)).collect()
}

/// The replay of SPEC §15.9.5 Q2e, step for step as `queue_replay::drain` takes them.
fn drain(cell: &RefCell<World>, t: usize, budget: usize) {
    {
        let mut w = cell.borrow_mut();
        if !w.online {
            return;
        }
        if w.cfg.locks {
            if w.lock.is_some() {
                return;
            }
            w.lock = Some(t);
        }
    }
    await_point(cell, t);
    let mut store = TabStore { world: cell, tab: t };
    for _ in 0..budget {
        if !cell.borrow().tabs[t].alive {
            break;
        }
        let snap = read_as_tab(&mut store);
        let snap = match move_old(&mut store, &snap) {
            Moved::Nothing => snap,
            _ => read_as_tab(&mut store),
        };
        tidy(&mut store, &snap);
        let held = cell.borrow().held(t);
        let queue = snap.queue();
        let blocked = |e: &Entry| cell.borrow().tabs[t].refused.contains(&e.id.unwrap_or_default()) || !e.project.is_some_and(|p| held.contains(&p));
        let next = match cell.borrow().cfg.broken {
            Broken::IgnoreAfter => queue.iter().position(|e| e.op.is_some() && !blocked(e)),
            Broken::NoOptionB => next_before_option_b(&queue, blocked),
            Broken::Reverse => queue.iter().rposition(|e| e.status == Status::Ready && e.project.is_some() && !blocked(e)),
            _ => next_to_send(&queue, blocked),
        };
        let Some(i) = next else { break };
        let entry = queue[i].clone();
        let id = entry.id.unwrap_or_default();
        let new_build = cell.borrow().tabs[t].new_build();
        let broken = cell.borrow().cfg.broken;
        let unreasoned = broken == Broken::ParkWithoutReason && cell.borrow_mut().rng.chance(300);
        let choice_parked = broken == Broken::ChoicesParkedAgain && entry.gen > 0;
        if new_build && (unreasoned || choice_parked) {
            let rid = cell.borrow_mut().uuid();
            let parked = parked_op(&entry).is_some_and(|op| write_version(&mut store, &snap, &entry, &op, Some(NEEDS_CHOICE), rid));
            if !parked {
                break;
            }
            continue;
        }
        if new_build && entry.creates() && !cell.borrow().quiet && cell.borrow_mut().rng.chance(150) {
            discard_in_3_4_0(cell, t, id);
        }
        if !cell.borrow().tabs[t].alive {
            break;
        }
        if new_build && sent_for_real(&entry) {
            if !send_for_real(cell, t, &entry) {
                break;
            }
            await_point(cell, t);
            continue;
        }
        {
            let mut w = cell.borrow_mut();
            let unread = unread_markers(&w, t, &entry);
            if !unread.is_empty() {
                let keys: Vec<&String> = w.tabs[t].view.keys().filter(|k| k.contains(&id.to_string())).collect();
                let what = format!("(c) tab {t} sent generation {} of {id} from {} after {unread:?} reached it, which the writer of that value had not read; its keys in the view {keys:?}, ends {:?}, left at step {:?}, {}", entry.gen, entry.key, entry.ends(), w.left.get(&id), w.left_how.get(&id).map_or("", String::as_str));
                w.fail(what);
            }
            check_send(&mut w, t, &entry);
            if !w.quiet && w.rng.chance(15) {
                let step = w.step;
                w.sent_by_new.entry(id).or_insert(step);
                let unseen = w.unseen_at(t, id, entry.seq);
                w.unseen_at_send.insert(id, unseen);
                let sent = entry.project.map(|project| Sent { seen: covers_in_view(&w.tabs[t].view, project), stored: covers_in_view(&w.truth, project) });
                if let Some(stamp) = w.stamp_read(t, id) {
                    w.stamp_at_send.insert(id, stamp);
                }
                if let Some(queued) = entry.op.as_ref() {
                    w.record_wire(&entry, queued);
                }
                w.in_flight.push((entry.clone(), sent));
                die(&mut w, t);
                break;
            }
        }
        let outcome = cell.borrow_mut().send(t, &entry);
        await_point(cell, t);
        if !cell.borrow().tabs[t].alive {
            break;
        }
        match outcome {
            Outcome::Landed(row) => {
                if entry.gen > 0 && cell.borrow().named_in_after.contains(&id) {
                    cell.borrow_mut().fail(format!("(o) tab {t} landed generation {} of {id}, which an entry names in after", entry.gen));
                }
                land(&mut store, &snap, &entry, row);
                if cell.borrow().cfg.broken == Broken::LandingTakesDependents {
                    let snap = Snapshot::read(&mut store);
                    for dependent in snap.queue().into_iter().filter(|e| e.after == Some(id)) {
                        leave(&mut store, &snap, &dependent);
                    }
                }
            }
            Outcome::DeletedSince if new_build => {
                let rid = cell.borrow_mut().uuid();
                if settle_step(&mut store, Build::V341, &entry, &Step::DeletedSince, rid) == Settled::Storage {
                    break;
                }
            }
            Outcome::Dropped | Outcome::Park if new_build && parked_op(&entry).is_some() => {
                cell.borrow_mut().park_reasons.insert((id, entry.gen + 1));
                if matches!(outcome, Outcome::Dropped) {
                    cell.borrow_mut().gone_parks.insert((id, entry.gen + 1));
                }
                let rid = cell.borrow_mut().uuid();
                let parked = parked_op(&entry).is_some_and(|op| write_version(&mut store, &snap, &entry, &op, Some(NEEDS_CHOICE), rid));
                if !parked {
                    break;
                }
                let mut w = cell.borrow_mut();
                let gone = matches!(outcome, Outcome::Dropped);
                match entry.creates() {
                    true => w.reached[MOVE_ADD_PARKED] += usize::from(w.moves.iter().any(|m| m.add == id)),
                    false => {
                        w.reached[if gone { GONE } else { CONFLICT }] += 1;
                        w.reached[AGAIN] += usize::from(entry.gen > 0);
                    }
                }
            }
            Outcome::Dropped | Outcome::DeletedSince => {
                let before = left_marks(&cell.borrow(), t, id);
                let dropped = leave(&mut store, &snap, &entry);
                record_left(cell, t, id, dropped, &before, format!("dropped on a 404 by tab {t} at generation {}", entry.gen));
            }
            Outcome::Retry | Outcome::Park => break,
            Outcome::Refused => {
                cell.borrow_mut().tabs[t].refused.insert(id);
                cell.borrow_mut().refused_ever.insert(id);
            }
        }
        await_point(cell, t);
    }
    let mut w = cell.borrow_mut();
    if w.lock == Some(t) {
        w.lock = None;
    }
}

/// The model gap design D named: while tab `t` of 3.4.1 sends the creation `id`, a user of 3.4.0
/// in another tab whose view holds a key of it discards it from its list, where it is held, at the
/// generation that view shows.
fn discard_in_3_4_0(cell: &RefCell<World>, t: usize, id: Uuid) {
    let tab = {
        let mut w = cell.borrow_mut();
        let (key, versions) = (format!("{PREFIX}e.{id}"), format!("{PREFIX}v.{id}."));
        let holds = |view: &BTreeMap<String, String>| view.contains_key(&key) || view.keys().any(|k| k.starts_with(&versions));
        let tabs: Vec<usize> = (0..w.tabs.len()).filter(|&u| u != t && w.tabs[u].alive && !w.tabs[u].in_task && !w.tabs[u].new_build() && w.tabs[u].old.is_none() && holds(&w.tabs[u].view)).collect();
        (!tabs.is_empty()).then(|| tabs[w.rng.below(tabs.len())])
    };
    let Some(u) = tab else { return };
    {
        let mut w = cell.borrow_mut();
        w.depth += 1;
        w.tabs[u].in_task = true;
        w.tabs[u].cause = Cause::User;
    }
    let mut store = TabStore { world: cell, tab: u };
    let snap = read_as_tab(&mut store);
    if let Some(entry) = snap.queue().into_iter().find(|e| e.id == Some(id)) {
        let before = left_marks(&cell.borrow(), u, id);
        let discarded = leave(&mut store, &snap, &entry);
        record_left(cell, u, id, discarded, &before, format!("discarded by tab {u} of 3.4.0 while tab {t} sent it"));
        cell.borrow_mut().reached[DISCARDED_IN_FLIGHT] += usize::from(discarded);
    }
    let mut w = cell.borrow_mut();
    w.tabs[u].cause = Cause::Rule;
    w.tabs[u].in_task = false;
    w.depth -= 1;
}

/// A tab of a build before 3.4.0: its queue in memory, written back whole under the old key, sent
/// first to last with no lock, `after` used only to drop dependents with a 404.
fn old_action(cell: &RefCell<World>, t: usize) {
    let mut store = TabStore { world: cell, tab: t };
    let replay = cell.borrow_mut().rng.chance(400);
    if !replay {
        let (made, moved) = changes(cell, t);
        let mut w = cell.borrow_mut();
        let step = w.step;
        for (r, project, after) in made.into_iter().rev() {
            let id = Uuid::parse_str(r["id"].as_str().unwrap_or_default()).unwrap_or_default();
            w.made.push(Made { id, step, project, after });
            if let Some(row) = r["op"]["type"].as_str().filter(|k| *k == "edit_expense").and_then(|_| r["op"]["id"].as_i64()) {
                w.made_order += 1;
                let order = w.made_order;
                w.edits.insert(id, Edit { row: row as i32, order, seq: None });
            }
            if let Some(memory) = w.tabs[t].old.as_mut() {
                memory.push(r);
            }
        }
        if let Some(moved) = moved {
            w.copies.insert(moved.add, moved.expense);
            w.moves.push(moved);
        }
    } else if !old_replay_one(cell, t) {
        return;
    }
    let memory = cell.borrow().tabs[t].old.clone().unwrap_or_default();
    store.set(OLD_KEY, &Value::Array(memory).to_string());
    let mut w = cell.borrow_mut();
    let closes = if w.cfg.old_reopens { 200 } else { 50 };
    if !w.quiet && w.rng.chance(closes) {
        w.tabs[t].alive = false;
        if let Some(last) = w.old_last_write {
            w.old_closings.insert(last);
        }
    }
}

/// Sends the first entry of an old tab's memory, a 404 dropping it with what names it in `after`.
/// False when it stays.
fn old_replay_one(cell: &RefCell<World>, t: usize) -> bool {
    let Some(first) = cell.borrow().tabs[t].old.as_ref().and_then(|m| m.first().cloned()) else { return false };
    let entry = Entry::read(first);
    let outcome = cell.borrow_mut().send(t, &entry);
    let mut w = cell.borrow_mut();
    let step = w.step;
    let memory = w.tabs[t].old.take().unwrap_or_default();
    let (kept, progress) = match outcome {
        Outcome::Landed(_) => (memory[1..].to_vec(), true),
        Outcome::Dropped | Outcome::DeletedSince => {
            let (dropped, kept): (Vec<Value>, Vec<Value>) = memory.into_iter().partition(|e| {
                let read = Entry::read(e.clone());
                read.id == entry.id || read.after == entry.id
            });
            for gone in dropped.into_iter().filter_map(|d| Entry::read(d).id) {
                w.left.insert(gone, step);
            }
            (kept, true)
        }
        _ => (memory, false),
    };
    w.tabs[t].old = Some(kept);
    progress
}

/// A dead tab is replaced by a fresh one reading storage as it is, once the writes the dead page made
/// reached storage.
fn respawn(w: &mut World) {
    for t in 0..w.tabs.len() {
        if !w.tabs[t].alive {
            while let Some(at) = w.commits.iter().position(|c| c.tab == t) {
                w.apply_commit(at);
            }
            w.events.retain(|e| e.0 != t);
            let old = w.cfg.old_reopens && w.cfg.old_tab && t == w.tabs.len() - 1;
            let fresh = Tab::fresh(w.truth.clone(), old, w.lives, build_of(&w.cfg, t));
            w.lives += 1;
            w.tabs[t] = fresh;
        }
    }
}

/// (b): an entry that was in storage and no longer is has a marker, or a `p` or `z` key covers it,
/// at or above its smallest stamp still stored when it has one (Q2), else at or above the `seq` of
/// its first `e` value stored, or it was made before an erase or before its project was forgotten.
/// The last case is an entry of the old key moved by two tabs with two `seq`, one of them before the
/// erase or the `p` key: the value storage keeps decides, and either outcome is one the user's own
/// erase or leave allows.
fn check_markers(w: &mut World) {
    let mut missing = Vec::new();
    for (id, (seq, project, at)) in &w.stored {
        let has = |kind: &str| w.truth.keys().any(|k| k.starts_with(&format!("{PREFIX}{kind}.{id}")));
        if has("e") || has("v") || has("l") || has("x") || has("s") || has("i") || w.rolled_back.contains(id) {
            continue;
        }
        let stamps = format!("{PREFIX}t.{id}.");
        let smallest = w.truth.keys().filter_map(|k| k.strip_prefix(&stamps)).filter_map(|s| s.parse::<i64>().ok()).min().unwrap_or(*seq);
        let covered_by = |kind: String| {
            w.truth.keys().filter_map(|k| k.strip_prefix(&kind)).filter_map(|s| s.parse::<i64>().ok()).any(|at| at >= smallest)
        };
        let made = w.made.iter().find(|m| m.id == *id).map_or(*at, |m| m.step.min(*at));
        let dropped = covered_by(format!("{PREFIX}z.")) || project.is_some_and(|p| covered_by(format!("{PREFIX}p.{p}.")))
            || w.erases.iter().any(|e| *e >= made)
            || w.forgets.iter().any(|&(p, f)| Some(p) == *project && f >= made);
        if !dropped {
            missing.push(format!("{id} (seq {seq}, project {project:?}, stored at step {at})"));
        }
    }
    for what in missing {
        w.fail(format!("(b) the entry {what} left storage without a marker"));
    }
}

/// Whether the change `id` was ended by its own user: an `x` key of it that a user's choice wrote,
/// a forget of its project or an erase made after it, or a `p` or `z` key that ended it unseen.
fn ended_by_user(w: &World, id: Uuid) -> bool {
    let made = w.made.iter().find(|m| m.id == id);
    w.x_by.get(&id).is_some_and(|xs| xs.iter().any(|(_, cause)| *cause == Cause::User))
        || made.is_some_and(|m| w.forgets.iter().any(|&(p, at)| p == m.project && at >= m.step) || w.erases.iter().any(|&at| at >= m.step))
        || dropped_by_key(w, id)
}

/// (p), at the end: every entry naming in `after` a creation that landed, other than a move's add,
/// landed, is still queued, or was ended by its own user: never by a rule.
fn check_dependents(w: &mut World, live: &HashSet<Uuid>) {
    let mut wrong = Vec::new();
    for m in &w.made {
        let Some(named) = m.after else { continue };
        if !w.applied.contains_key(&named) || w.moves.iter().any(|mv| mv.add == named) {
            continue;
        }
        if w.applied.contains_key(&m.id) || live.contains(&m.id) || ended_by_user(w, m.id) {
            continue;
        }
        let keys: Vec<&String> = w.truth.keys().filter(|k| k.contains(&m.id.to_string()) || k.contains(&named.to_string())).collect();
        wrong.push(format!("(p) the entry {} names {named} in after, which landed, and was ended by a rule: its x keys {:?}, those of {named} {:?}, keys {keys:?}", m.id, w.x_by.get(&m.id), w.x_by.get(&named)));
    }
    for what in wrong {
        w.fail(what);
    }
}

/// (n), on every request that reached the server: a clear id that is an entry's is only an
/// ordinary creation's own, at generation 0, or, as the `eid` of the row the request addresses, the
/// clear id the server holds for that row (`ModelServer::as_served`; any other `eid` is judged as
/// every other id); and no clear id is what `history_id` derives, at any generation, from an
/// entry's id a request carried in clear.
fn check_wire(w: &mut World) {
    let entries: HashSet<Uuid> = w.made.iter().map(|m| m.id).chain(w.stored.keys().copied()).collect();
    let top = w.wire.iter().map(|r| r.gen).max().unwrap_or(0) + 1;
    let in_clear: HashSet<Uuid> = w.wire.iter().flat_map(|r| r.ids.iter().chain(&r.served).copied()).filter(|id| entries.contains(id)).collect();
    let derived: HashMap<Uuid, (Uuid, i64)> = in_clear.iter().flat_map(|id| (0..=top).map(move |g| (derived_history_id(*id, g), (*id, g)))).collect();
    let mut wrong = Vec::new();
    for r in &w.wire {
        if let Some((of, g)) = r.served.and_then(|id| derived.get(&id)) {
            wrong.push(format!("(n) a request of generation {} of {} carries as its row's eid what the server computes from {of}, an id sent in clear, for generation {g}", r.gen, r.entry));
        }
        for id in &r.ids {
            if entries.contains(id) && !(r.creation && *id == r.entry && r.gen == 0) {
                wrong.push(format!("(n) a request of generation {} of {} carries the entry id {id}", r.gen, r.entry));
            }
            if let Some((of, g)) = derived.get(id) {
                wrong.push(format!("(n) a request of generation {} of {} carries {id}, which the server computes from {of}, an id sent in clear, for generation {g}", r.gen, r.entry));
            }
        }
    }
    for what in wrong {
        w.fail(what);
    }
}

/// An entry a `p` or `z` key ended by its `seq` (Q2a), made in a tab whose view did not hold that
/// key: the tab had not yet seen that forget or erase, and wrote in the same millisecond or across a
/// clock step back. For an entry moved from the old key, the tab is each one that wrote its smallest
/// stamp. Accepted with (a).
fn dropped_by_key(w: &World, id: Uuid) -> bool {
    let Some((seq, Some(project), _)) = w.stored.get(&id) else { return false };
    let stamp = w.first_stamp.get(&id).and_then(|at| Some((*at, covers_in_view(w.stamp_covers.get(&(id, *at))?, *project))));
    let Some((seq, seen)) = w.covers_seen.get(&id).map(|seen| (*seq, seen.clone())).or(stamp) else { return false };
    covers_in_view(&w.truth, *project).into_iter().any(|at| at >= seq && !seen.contains(&at))
}

/// The `seq` of every `z` key and `p` key of `project` in `view`.
fn covers_in_view(view: &BTreeMap<String, String>, project: Uuid) -> Vec<i64> {
    let (z, p) = (format!("{PREFIX}z."), format!("{PREFIX}p.{project}."));
    view.keys().filter_map(|k| k.strip_prefix(&z).or_else(|| k.strip_prefix(&p))).filter_map(|s| s.parse().ok()).collect()
}

/// (f): an earlier edit of the row that the tab making a new one could not see, neither under its
/// own key, nor in the old key, nor in a `storage` event it received, may be stamped after it.
fn unseen_older_edits(w: &mut World, t: usize, id: Uuid, row: i32, order: usize) {
    let tab = &w.tabs[t];
    let old: Vec<Value> = tab.view.get(OLD_KEY).into_iter().chain(&tab.kept).flat_map(|v| serde_json::from_str::<Vec<Value>>(v).unwrap_or_default()).collect();
    let in_old = |other: &Uuid| old.iter().any(|e| e["id"].as_str() == Some(&other.to_string()));
    let older: Vec<Uuid> = w.edits.iter().filter(|(other, e)| **other != id && e.row == row && e.order < order).map(|(other, _)| *other).collect();
    for other in older {
        let seen = w.tabs[t].view.contains_key(&format!("{PREFIX}e.{other}")) || in_old(&other);
        if !seen {
            w.stale_pairs.insert((id, other));
        }
    }
}

/// The one loss (a) excuses, the one Q0 names, from what was recorded as it happened: the change was
/// in a 3.3.x tab's last write of the old key before that tab closed, a `[ ]` or an erase's removal
/// whose writer had not read that write replaced it, and either no tab of 3.4.0 received its
/// `storage` event, or every tab that received it died still keeping the change, before a move of
/// its own wrote the change's `e` key. A tab still alive, or one that had dropped the change or
/// written it, excuses nothing.
fn replaced_unseen(w: &World, id: Uuid) -> bool {
    w.old_closings.iter().any(|last| {
        let unmoved = w.receivers.get(last).is_none_or(|pages| pages.iter().all(|page| w.died_keeping.contains(&(*page, id))));
        w.old_writes.get(last).is_some_and(|ids| ids.contains(&id)) && w.replaced_unread.contains(last) && unmoved
    })
}

/// A discard or a drop ends an entry with versions only at its greatest generation stored (Q2a): one
/// of a generation below, from a tab that had not read the later one, leaves the later one live, and
/// counts only if a discard or drop recorded since reached that generation.
fn left_for_good(w: &World, id: Uuid) -> bool {
    w.left.contains_key(&id) && w.top_gen.get(&id).is_none_or(|top| w.left_gen.get(&id).is_some_and(|g| g >= top))
}

fn reason(w: &World, id: Uuid, made: usize, project: Uuid, after: Option<Uuid>, depth: usize) -> bool {
    if left_for_good(w, id) || w.forgets.iter().any(|&(p, at)| p == project && at >= made) || w.erases.iter().any(|&at| at >= made) || dropped_by_key(w, id) {
        return true;
    }
    let Some(target) = after.filter(|_| depth < 8).map(|a| w.final_of(a)) else { return false };
    match w.made.iter().find(|m| m.id == target) {
        Some(m) => reason(w, m.id, m.step, m.project, m.after, depth + 1),
        None => false,
    }
}

/// What an entry's stored value says, read here rather than through the code's reader.
fn row_of(raw: &Value) -> (Option<i64>, bool) {
    let op = &raw["op"];
    match op["type"].as_str() {
        Some("add_expense") => (None, true),
        Some("edit_expense" | "delete_expense") => (op["id"].as_i64(), false),
        Some("write") if op["slot"] == "expense" => (op["row"].as_i64(), op["row"].is_null() && op["eid"].is_string() && op["eid"] == raw["id"]),
        Some("remove") if op["slot"] == "expense" => (op["row"].as_i64(), false),
        _ => (None, false),
    }
}

/// Q2a: `op.projectId` for the three expense types up to 3.4.0, `op.id` for `update_project`,
/// `op.project_id` for every other type.
fn project_of(raw: &Value) -> Option<Uuid> {
    let field = match raw["op"]["type"].as_str() {
        Some("add_expense" | "edit_expense" | "delete_expense") => "projectId",
        Some("update_project") => "id",
        _ => "project_id",
    };
    raw["op"][field].as_str().and_then(|p| Uuid::parse_str(p).ok())
}

/// Parked, read from the stored value: a `write` or a `remove` with a `state`, or with no `base`
/// and no creation.
fn parked_raw(raw: &Value) -> bool {
    let op = &raw["op"];
    let creation = op["type"] == "write" && op["row"].is_null() && op["eid"].is_string() && op["eid"] == raw["id"];
    matches!(op["type"].as_str(), Some("write" | "remove")) && (raw.get("state").is_some() || (op["base"].is_null() && !creation))
}

/// The id an entry naming `named` in `after` waits on, from storage: `named`, or while it has no
/// `e` or `v` key and its markers of the greatest generation are an `s` key, the creation that key
/// names, down the chain.
fn waited_on(truth: &BTreeMap<String, String>, named: Uuid) -> Uuid {
    let mut at = named;
    for _ in 0..16 {
        let stored = |kind: &str| truth.keys().any(|k| k.starts_with(&format!("{PREFIX}{kind}.{at}")));
        if stored("e") || stored("v") {
            return at;
        }
        let markers: Vec<(i64, &str, &String)> = ["l", "x", "s"]
            .iter()
            .flat_map(|kind| {
                let prefix = format!("{PREFIX}{kind}.{at}.");
                truth.iter().filter_map(move |(k, v)| Some((k.strip_prefix(&prefix)?.parse::<i64>().ok()?, *kind, v)))
            })
            .collect();
        let Some(top) = markers.iter().map(|(g, _, _)| *g).max() else { return at };
        let by = markers.iter().find(|(g, kind, _)| *g == top && *kind == "s").and_then(|(_, _, v)| serde_json::from_str::<Value>(v).ok()?["by"].as_str().and_then(|s| Uuid::parse_str(s).ok()));
        match by {
            Some(by) => at = by,
            None => return at,
        }
    }
    at
}

/// (a), judged from the final storage: Q9's list (held, no key held, refused, waiting on an id with
/// no `e`, `v`, `l`, `x`, `s` or `i` key, in a cycle), then what stands behind a listed or explained
/// entry of its project and is not about another row (Q4), or waits on an explained entry.
fn judge_listed(w: &World, queue: &[Entry], held: &[Uuid], refused: &HashSet<Uuid>) -> HashSet<Uuid> {
    let has_key = |id: Uuid| ["e", "v", "l", "x", "s", "i"].iter().any(|k| w.truth.keys().any(|key| key.starts_with(&format!("{PREFIX}{k}.{id}"))));
    let afters: HashMap<Uuid, Uuid> = queue.iter().filter_map(|e| Some((e.id?, e.raw().get("after").and_then(Value::as_str).and_then(|a| Uuid::parse_str(a).ok())?))).collect();
    let in_cycle = |id: Uuid| {
        let mut at = id;
        for _ in 0..=queue.len() {
            match afters.get(&at) {
                Some(next) if *next == id => return true,
                Some(next) => at = *next,
                None => return false,
            }
        }
        false
    };
    queue
        .iter()
        .filter(|e| {
            let id = e.id.unwrap_or_default();
            let project = project_of(e.raw());
            e.op.is_none()
                || !project.is_some_and(|p| held.contains(&p))
                || refused.contains(&id)
                || afters.get(&id).is_some_and(|a| !has_key(waited_on(&w.truth, *a)))
                || in_cycle(id)
        })
        .filter_map(|e| e.id)
        .collect()
}

/// What stays queued explained: listed by Q9; parked for its user, a readable parked entry with a
/// recorded reason for its park at its generation; then what stands behind one of those or waits
/// on one.
fn judge_explained(w: &World, queue: &[Entry], listed: &HashSet<Uuid>) -> HashSet<Uuid> {
    let truth = &w.truth;
    let mut explained = listed.clone();
    let reasoned = |e: &Entry| e.id.is_some_and(|id| w.park_reasons.contains(&(id, e.raw()["gen"].as_i64().unwrap_or(0))));
    explained.extend(queue.iter().filter(|e| e.op.is_some() && parked_raw(e.raw()) && reasoned(e)).filter_map(|e| e.id));
    loop {
        let before = explained.len();
        for (i, e) in queue.iter().enumerate() {
            let id = e.id.unwrap_or_default();
            let (row, creates) = row_of(e.raw());
            let project = project_of(e.raw());
            let behind = queue[..i].iter().any(|d| {
                let (d_row, d_creates) = row_of(d.raw());
                let another_row = match (d_row, row) {
                    (Some(a), Some(b)) => a != b,
                    (Some(_), None) => creates,
                    (None, Some(_)) => d_creates,
                    (None, None) => false,
                };
                explained.contains(&d.id.unwrap_or_default()) && project_of(d.raw()) == project && !another_row
            });
            let waits = e.raw().get("after").and_then(Value::as_str).and_then(|a| Uuid::parse_str(a).ok()).is_some_and(|a| explained.contains(&waited_on(truth, a)));
            if behind || waits {
                explained.insert(id);
            }
        }
        if explained.len() == before {
            return explained;
        }
    }
}

/// (f), with the accepted exceptions of docs/plans/format-v2-f2a.md "Step 1a amended": an older
/// edit that first reaches the server after a newer one of the same row is a violation, unless
/// - the older one was applied late, its tab dead with the request at the server;
/// - either was sent by the 3.3.x tab, which replays its memory with no lock;
/// - there are no Web Locks, so two tabs send at once;
/// - the older one's `seq` is not below the newer one's: two tabs in one millisecond, or a clock
///   step back, and the order falls to `id`;
/// - the sending tab's view did not hold the older one when it sent the newer (the model delays a
///   write to a view without bound; browsers deliver it within milliseconds), judged when it sent
///   it for a request applied late;
/// - the older one is a moved entry of the 3.3.x tab with a stamp below the newer one's `seq`
///   already written, of which the sending tab's view held none when it sent the newer one, so it
///   ordered the older one by a later stamp (owner's decision: one tab's writes to two keys
///   reach another tab in order in the browsers measured, the model delivers them in any order);
/// - the newer one is a moved entry of the 3.3.x tab whose smallest stamp its sender's view held,
///   at or below the older one's `seq`, was written after the older one's `e` key by a tab whose
///   view did not hold it: that `seq` ran ahead of the clock (several writes in one millisecond, or
///   a clock step back), as above;
/// - the older one was ended by a `p` key of its project or a `z` key in storage as it was sent,
///   its `seq` at or below the key's, and the view of the tab that sent it held no such key then:
///   that tab had not yet seen the forget or the erase (owner's decision of 2026-11-25).
///
/// A re-send of an edit that already landed is not judged here: only first applications are.
fn check_row_order(w: &mut World) {
    let mut out_of_order = Vec::new();
    let mut uses = [false; 4];
    let mut ended_unseen = false;
    for (row, log) in &w.row_log {
        for (later_at, newer) in log.iter().enumerate() {
            let Some(n) = w.edits.get(newer) else { continue };
            for older in &log[later_at + 1..] {
                let Some(o) = w.edits.get(older) else { continue };
                if o.order > n.order {
                    continue;
                }
                let pair = (*newer, *older);
                let excused = w.late.contains(older)
                    || w.sent_by_old.contains(older)
                    || w.sent_by_old.contains(newer)
                    || !w.cfg.locks
                    || o.seq.zip(n.seq).is_some_and(|(o, n)| o >= n);
                let unread_stamp = n.seq.is_none()
                    && o.seq.zip(w.sender_stamp.get(newer)).is_some_and(|(at, &stamp)| stamp <= at && w.unread_stamps.contains(&(*newer, *older, stamp)));
                let stale = [&w.stale_pairs, &w.late_pairs, &w.stamp_pairs].iter().position(|pairs| pairs.contains(&pair)).or(unread_stamp.then_some(3));
                if let (false, Some(excuse)) = (excused, stale) {
                    uses[excuse] = true;
                }
                let ended = !excused && stale.is_none() && ended_unseen_by_sender(w, *older, o.seq);
                ended_unseen |= ended;
                if !excused && stale.is_none() && !ended {
                    out_of_order.push(format!("(f) row {row}: the edit {older} (seq {:?}) first reached the server after the later {newer} (seq {:?})", o.seq, n.seq));
                }
            }
        }
    }
    for what in out_of_order {
        w.fail(what);
    }
    for (excuse, used) in uses.into_iter().enumerate() {
        w.uses[excuse] |= used;
    }
    w.uses[6] |= ended_unseen;
}

/// The edit `id`, ordered at `seq`, was ended by a `p` key of its project or a `z` key that storage
/// held as the request that first reached the server was sent, and the view of the tab that sent
/// it then held none at or above `seq`.
fn ended_unseen_by_sender(w: &World, id: Uuid, seq: Option<i64>) -> bool {
    let (Some(seq), Some(sent)) = (seq, w.send_covers.get(&id)) else { return false };
    sent.stored.iter().any(|at| *at >= seq) && sent.seen.iter().all(|at| *at < seq)
}

/// (g), with the accepted exceptions: a moved expense is in exactly one project at the end, unless
/// - either entry of the move left by its user's choice or was dropped with a notice;
/// - its source or destination project was forgotten, or the device erased, after the move;
/// - another change deleted a row of that expense, or another move moved the same expense;
/// - the 3.3.x tab made the move or sent one of its entries;
/// - one of its entries is still queued, or was refused for good: listed, its user decides;
/// - one of its entries was ended by a `p` or `z` key it was made after, in a tab that had not seen
///   that forget or erase (same millisecond or a clock step back), as (a) accepts;
/// - one of its entries is the loss Q0 names, on the conditions (a) excuses it: neither queued nor
///   applied, and `replaced_unseen` (owner's decision of 2026-11-25). No variant shows this edge
///   on (g): `EmptiedKeyDropsKept`, which shows it on (a), fails (g) in none of the 2500 schedules
///   from 0x5eed0000 of OLD_REOPENS.
fn check_moves(w: &mut World, live: &HashSet<Uuid>) {
    let mut wrong = Vec::new();
    let mut lost_unseen = false;
    let lost = |id: Uuid| !live.contains(&id) && !w.applied.contains_key(&id) && replaced_unseen(w, id);
    for m in &w.moves {
        let in_projects: Vec<Uuid> = w.rows.values().filter(|r| r.alive && r.expense == m.expense).map(|r| r.project).collect();
        if in_projects.len() == 1 {
            continue;
        }
        let excused = w.left.contains_key(&m.delete)
            || w.left.contains_key(&m.add)
            || w.forgets.iter().any(|&(p, at)| (p == m.source || p == m.to) && at >= m.step)
            || w.erases.iter().any(|&at| at >= m.step)
            || w.deleted_expenses.contains(&m.expense)
            || dropped_by_key(w, m.delete)
            || dropped_by_key(w, m.add)
            || live.contains(&m.delete)
            || live.contains(&m.add)
            || w.refused_ever.contains(&m.delete)
            || w.refused_ever.contains(&m.add)
            || w.moves.iter().filter(|o| o.expense == m.expense).count() > 1
            || w.sent_by_old.contains(&m.delete)
            || w.sent_by_old.contains(&m.add)
            || w.tabs.iter().filter_map(|t| t.old.as_ref()).flatten().any(|e| e["id"].as_str() == Some(&m.delete.to_string()));
        if !excused && (lost(m.delete) || lost(m.add)) {
            lost_unseen = true;
            continue;
        }
        if !excused {
            let facts = |id: Uuid| format!("late {} dropped by key {} applied {:?} gone {} replaced by the adversary as {:?} keys {:?}", w.late.contains(&id), dropped_by_key(w, id), w.applied.get(&id), w.gone.contains(&id), w.foreign_replacements.get(&id), w.truth.keys().filter(|k| k.contains(&id.to_string())).collect::<Vec<_>>());
            let rows: Vec<_> =
                w.rows.iter().filter(|(_, r)| r.expense == m.expense).map(|(n, r)| (*n, r.project, r.client, r.alive, w.row_deleters.get(n))).collect();
            let moves: Vec<(Uuid, Uuid, Uuid, Uuid, usize)> = w.moves.iter().filter(|o| o.expense == m.expense).map(|o| (o.delete, o.add, o.source, o.to, o.step)).collect();
            wrong.push(format!("(g) the expense {} moved by {} ends in {} projects: {in_projects:?}; its rows (row, project, creation, alive, deleted by, naming) {rows:?}, its moves {moves:?}; delete {}; add {}; forgets {:?} erases {:?} step {}", m.expense, m.delete, in_projects.len(), facts(m.delete), facts(m.add), w.forgets, w.erases, m.step));
        }
    }
    for what in wrong {
        w.fail(what);
    }
    w.uses[5] |= lost_unseen;
}

/// At most this many rounds of the last drains; with every entry a 404 parks again discarded after
/// `FINAL_TRIES` choices, none is left long before.
const FINAL_ROUNDS: usize = 12;
const FINAL_TRIES: usize = 3;

fn parked_in_view(cell: &RefCell<World>, t: usize) -> Vec<Uuid> {
    let mut store = TabStore { world: cell, tab: t };
    read_as_tab(&mut store).queue().into_iter().filter(|e| e.status == Status::Parked).filter_map(|e| e.id).collect()
}

/// The last drains' decisions of tab `t` of 3.4.1: a sheet it left open is confirmed, then every
/// parked entry a fresh read shows is decided from that read, "keep mine" or a creation's discard.
/// Once an entry has been chosen on `FINAL_TRIES` times, it is discarded if a 404 parked its live
/// generation, as "keep mine" on a row that is gone goes on for ever; any other is a choice never
/// sent, which fails (a).
fn decide_all(cell: &RefCell<World>, t: usize, tries: &mut HashMap<Uuid, usize>) {
    let open = cell.borrow_mut().tabs[t].sheet.take();
    if let Some(sheet) = open {
        confirm(cell, t, sheet);
        settle(cell);
    }
    for id in parked_in_view(cell, t) {
        let mut store = TabStore { world: cell, tab: t };
        let snap = read_as_tab(&mut store);
        let Some(entry) = snap.queue().into_iter().find(|e| e.id == Some(id) && e.status == Status::Parked) else { continue };
        let tried = tries.entry(id).or_insert(0);
        *tried += 1;
        let gone = cell.borrow().gone_parks.contains(&(id, entry.gen));
        if *tried > FINAL_TRIES && !entry.creates() && !gone {
            if *tried == FINAL_TRIES + 1 {
                let what = format!("(a) the entry {id} was chosen on {FINAL_TRIES} times in the last drains and never sent: parked again at generation {} with no 404 recorded for it, ends {:?}", entry.gen, entry.ends());
                cell.borrow_mut().fail(what);
            }
        } else if *tried > FINAL_TRIES && !entry.creates() {
            let before = left_marks(&cell.borrow(), t, id);
            cell.borrow_mut().tabs[t].cause = Cause::User;
            let discarded = discard_live(&mut store, Build::V341, id);
            cell.borrow_mut().tabs[t].cause = Cause::Rule;
            record_left(cell, t, id, discarded, &before, format!("discarded by tab {t} in the last drains after {FINAL_TRIES} choices, its live generation parked for a 404"));
        } else {
            let (rid, read) = {
                let mut w = cell.borrow_mut();
                (w.uuid(), markers_in(&w.tabs[t].view, id))
            };
            confirm(cell, t, Sheet { snap, entry, rid, read });
        }
        settle(cell);
    }
}

/// Every write, view and event arrives, and each tab takes the events that reached it.
fn settle(cell: &RefCell<World>) {
    for _ in 0..100 {
        cell.borrow_mut().settle();
        if cell.borrow().tabs.iter().all(|t| t.inbox.is_empty()) {
            return;
        }
        handle_events(cell);
    }
}

/// What the schedules of 3.4.1 reach, counted per schedule in `World::reached`.
const COVERAGE: [&str; 11] = [
    "edits parked for a 404",
    "edits and removes parked for a conflict",
    "choices written",
    "versions written by a choice parked again",
    "of those for a key their writer had not read",
    "creations discarded by 3.4.0 while 3.4.1 sent them",
    "moves whose add was parked",
    "writes the real sender sent",
    "removes the real sender sent",
    "creations the real sender sent",
    "park reasons withdrawn, the park never written",
];
const GONE: usize = 0;
const CONFLICT: usize = 1;
const CHOSEN: usize = 2;
const AGAIN: usize = 3;
const UNREAD: usize = 4;
const DISCARDED_IN_FLIGHT: usize = 5;
const MOVE_ADD_PARKED: usize = 6;
const SENT_WRITE: usize = 7;
const SENT_REMOVE: usize = 8;
const SENT_CREATION: usize = 9;
const REASON_WITHDRAWN: usize = 10;

thread_local! {
    /// Per excuse (`World::uses`), the schedules this thread ran that used it.
    static EXCUSED: Cell<[usize; 7]> = const { Cell::new([0; 7]) };
    /// Per case of `COVERAGE`, how often the schedules this thread ran reached it, and how many of
    /// them did.
    static REACHED: Cell<[(usize, usize); COVERAGE.len()]> = const { Cell::new([(0, 0); COVERAGE.len()]) };
}

/// Runs one schedule, then lets every write arrive and drains until nothing moves.
pub fn run(seed: u64, cfg: Config) -> Result<(), String> {
    super::queue_store::ACCEPT_ANY_VERSION.set(cfg.broken == Broken::AnyVersionAccepted);
    let cell = RefCell::new(World::new(seed, cfg));
    for step in 0..cfg.steps {
        {
            let mut w = cell.borrow_mut();
            w.step = step;
            if w.rng.chance(300) {
                w.deliver_one();
            }
            if w.rng.chance(40) {
                w.online = !w.online;
            }
        }
        start_pages(&cell);
        handle_events(&cell);
        let t = cell.borrow_mut().rng.below(cfg.tabs);
        action(&cell, t);
        handle_events(&cell);
        respawn(&mut cell.borrow_mut());
        if step % 25 == 0 {
            check_markers(&mut cell.borrow_mut());
        }
    }
    {
        let mut w = cell.borrow_mut();
        w.quiet = true;
        w.step = cfg.steps;
        w.online = true;
        w.lock = None;
    }
    settle(&cell);
    let new_tab = (0..cfg.tabs).find(|&t| cell.borrow().tabs[t].old.is_none()).unwrap_or(0);
    let mut tries: HashMap<Uuid, usize> = HashMap::new();
    for round in 0..FINAL_ROUNDS {
        if round >= 3 && (0..cfg.new_tabs).all(|t| parked_in_view(&cell, t).is_empty()) {
            break;
        }
        for t in 0..cfg.new_tabs {
            decide_all(&cell, t, &mut tries);
        }
        let old: Vec<usize> = (0..cfg.tabs).filter(|&t| cell.borrow().tabs[t].old.is_some()).collect();
        for t in old {
            for _ in 0..40 {
                if !old_replay_one(&cell, t) {
                    break;
                }
            }
            let memory = cell.borrow().tabs[t].old.clone().unwrap_or_default();
            let mut store = TabStore { world: &cell, tab: t };
            store.set(OLD_KEY, &Value::Array(memory).to_string());
        }
        settle(&cell);
        for _ in 0..40 {
            drain(&cell, new_tab, 50);
            settle(&cell);
        }
    }

    super::queue_store::ACCEPT_ANY_VERSION.set(false);
    let mut w = cell.into_inner();
    check_markers(&mut w);
    let mut view = TabStore { world: &RefCell::new(World::new(0, Config { tabs: 1, ..cfg })), tab: 0 };
    {
        let mut inner = view.world.borrow_mut();
        inner.quiet = true;
        inner.tabs[0].view = w.truth.clone();
    }
    let snap = read_as_tab(&mut view);
    let queue = snap.queue();
    let held: Vec<Uuid> = w.truth.get(DEV).and_then(|v| serde_json::from_str(v).ok()).unwrap_or_default();
    let refused = w.tabs[new_tab].refused.clone();
    let live: HashSet<Uuid> = queue.iter().filter_map(|e| e.id).collect();
    let blocked = |e: &Entry| refused.contains(&e.id.unwrap_or_default()) || !e.project.is_some_and(|p| held.contains(&p));
    if cfg.broken == Broken::None && next_to_send(&queue, &blocked).is_some() {
        w.fail("(a) the drain stopped with an entry it could send".into());
    }
    let judged = judge_listed(&w, &queue, &held, &refused);
    let by_code: HashSet<Uuid> = queue.iter().filter(|e| matches!(e.status, Status::Held | Status::Stuck) || blocked(e)).filter_map(|e| e.id).collect();
    if judged != by_code {
        let differ: Vec<String> = queue.iter().filter(|e| e.id.is_some_and(|id| judged.contains(&id) != by_code.contains(&id))).map(|e| format!("{:?} {} {}", e.status, e.key, e.raw())).collect();
        w.fail(format!("(a) Q9 lists {by_code:?}, the judge {judged:?}; they differ on {differ:?}"));
    }
    let explained = judge_explained(&w, &queue, &judged);
    let invisible: Vec<String> = queue
        .iter()
        .filter(|e| !explained.contains(&e.id.unwrap_or_default()))
        .map(|e| format!("{} {:?} after {:?} seq {} project {:?}", e.id.unwrap_or_default(), e.status, e.after, e.seq, e.project))
        .collect();
    for what in invisible {
        w.fail(format!("(a) the entry {what} stays queued with nothing in the way and nothing listed"));
    }
    let made: Vec<(Uuid, usize, Uuid, Option<Uuid>)> = w.made.iter().map(|m| (m.id, m.step, m.project, m.after)).collect();
    for (id, step, project, after) in made {
        if live.contains(&id) || w.applied.contains_key(&id) || reason(&w, id, step, project, after, 0) {
            continue;
        }
        if replaced_unseen(&w, id) {
            w.uses[4] = true;
            continue;
        }
        let keys: Vec<&String> = w.truth.keys().filter(|k| k.contains(&id.to_string())).collect();
        let what = format!("(a) the change {id} made at step {step} is lost: not landed, discarded, dropped with its project, erased or queued; project {project} after {after:?} stored {:?} keys {keys:?} sent {:?} late {} in flight {} forgets {:?} erases {:?}; its target: {:?} keys {:?} left {:?} replaced by {:?} applied {:?}; its x keys by {:?}, parks for a reason {:?}, for a 404 {:?}, its own applied {:?}, sent by a 3.4.1 tab at step {:?}, left at step {:?} at generation {:?} as {:?}, its greatest generation stored {:?}{}", w.stored.get(&id), w.sent_by_new.get(&id), w.late.contains(&id), w.in_flight.iter().any(|(e, _)| e.id == Some(id)), w.forgets, w.erases, after, after.map(|a| w.truth.keys().filter(|k| k.contains(&a.to_string())).cloned().collect::<Vec<_>>()), after.and_then(|a| w.left_how.get(&a).cloned()), after.and_then(|a| w.foreign_replacements.get(&a).cloned()), after.map(|a| w.applied.contains_key(&a)), w.x_by.get(&id), w.park_reasons.iter().filter(|(e, _)| *e == id).collect::<Vec<_>>(), w.gone_parks.iter().filter(|(e, _)| *e == id).collect::<Vec<_>>(), w.applied.get(&id), w.sent_by_new.get(&id), w.left.get(&id), w.left_gen.get(&id), w.left_how.get(&id), w.top_gen.get(&id), w.replaced.get(&id).map_or(String::new(), |by| format!("; the adversary replaced it by {by}")));
        w.fail(what);
    }
    let sent: Vec<Uuid> = w.sent_by_new.keys().copied().collect();
    for id in sent {
        let landed = w.truth.keys().any(|k| k.starts_with(&format!("{PREFIX}l.{id}.")));
        let left = match w.made.iter().find(|m| m.id == id) {
            Some(m) => reason(&w, m.id, m.step, m.project, m.after, 0),
            None => w.stored.get(&id).is_some_and(|&(_, project, at)| {
                w.left.contains_key(&id) || w.erases.iter().any(|&e| e >= at) || w.forgets.iter().any(|&(p, f)| Some(p) == project && f >= at)
            }),
        };
        if !landed && !left && !dropped_by_key(&w, id) && w.applied.contains_key(&id) && !live.contains(&id) {
            let keys: Vec<&String> = w.truth.keys().filter(|k| k.contains(&id.to_string())).collect();
            let what = format!("(d) the entry {id} was applied but is neither marked landed nor left for a reason; late {} stored {:?} keys {keys:?} forgets {:?} erases {:?}", w.late.contains(&id), w.stored.get(&id), w.forgets, w.erases);
            w.fail(what);
        }
    }
    for key in w.truth.keys().filter(|k| k.starts_with(&format!("{PREFIX}l."))).cloned().collect::<Vec<_>>() {
        let id = key.split('.').nth(2).and_then(|s| Uuid::parse_str(s).ok()).unwrap_or_default();
        if !w.applied.contains_key(&id) {
            w.fail(format!("(d) {key} marks a landing the server never saw"));
        }
    }
    check_row_order(&mut w);
    check_moves(&mut w, &live);
    check_wire(&mut w);
    check_dependents(&mut w, &live);
    EXCUSED.set(std::array::from_fn(|i| EXCUSED.get()[i] + usize::from(w.uses[i])));
    REACHED.set(std::array::from_fn(|i| {
        let (events, schedules) = REACHED.get()[i];
        (events + w.reached[i], schedules + usize::from(w.reached[i] > 0))
    }));
    match w.violations.is_empty() {
        true => Ok(()),
        false => Err(format!("seed {seed:#x} {cfg:?}:\n  {}", w.violations.join("\n  "))),
    }
}

fn schedules_from(base: u64, count: u64, cfg: Config) -> Vec<String> {
    (0..count).filter_map(|n| run(base + n, cfg).err()).collect()
}

/// 25 schedules per configuration by default; `make preflight-build` and the CI job `model-check`
/// run 500 (`QUEUE_MODEL_RUNS`) from the same first seed. `QUEUE_MODEL_SEED` (hex) moves it: the CI
/// job `model-explore` does, so each merge request pipeline tries new schedules.
fn count() -> u64 {
    std::env::var("QUEUE_MODEL_RUNS").ok().and_then(|s| s.parse().ok()).unwrap_or(25)
}

const WEB: Config = Config { tabs: 3, steps: 120, locks: true, one_view: false, old_tab: false, refusing: false, crossing: false, one_row: false, old_reopens: false, new_tabs: 0, foreign_s: false, broken: Broken::None };
const CROSSING: Config = Config { steps: 60, crossing: true, ..WEB };

const OLD_ROW: Config = Config { old_tab: true, one_row: true, ..WEB };
const OLD_REOPENS: Config = Config { old_tab: true, old_reopens: true, ..WEB };

/// Two tabs of 3.4.1 beside one of 3.4.0.
const NEW_WEB: Config = Config { new_tabs: 2, ..WEB };
/// One tab of each build: 3.4.1, two of 3.4.0 and 3.3.x, and a refusing server.
const NEW_BESIDE_OLD: Config = Config { tabs: 4, old_tab: true, refusing: true, new_tabs: 1, ..WEB };
const NEW_CROSSING: Config = Config { new_tabs: 2, ..CROSSING };
const NEW_OLD_ROW: Config = Config { new_tabs: 1, ..OLD_ROW };

/// Also prints how many schedules use the one loss (a) excuses, and asserts `assert_sent`.
fn assert_none_fail(cfg: Config) {
    let base: u64 = std::env::var("QUEUE_MODEL_SEED").ok().and_then(|s| u64::from_str_radix(s.trim_start_matches("0x"), 16).ok()).unwrap_or(0x5eed_0000);
    let mut failures = Vec::new();
    EXCUSED.set([0; 7]);
    REACHED.set([(0, 0); COVERAGE.len()]);
    for n in 0..count() {
        if let Err(failure) = run(base + n, cfg) {
            failures.push(failure);
        }
    }
    let [stale, late, stamp, unread, lost, moved, ended] = EXCUSED.get();
    let reached: Vec<String> = COVERAGE.iter().zip(REACHED.get()).map(|(what, (events, schedules))| format!("{what} {events} in {schedules}")).collect();
    println!("COVERAGE {cfg:?}: of {} schedules: {}", count(), reached.join(", "));
    println!("{cfg:?}: of {} schedules, (f) excuses a stale sender in {stale}, a stale sender of a late request in {late}, a sender without the first stamp in {stamp}, a stamp by a tab that had not read the other edit in {unread}, an edit ended by a key its sender had not read in {ended}; (a) excuses the loss Q0 names in {lost}, (g) in {moved}", count());
    let (mut markers, mut other) = (Vec::new(), Vec::new());
    for failure in &failures {
        let seed = failure.split_whitespace().nth(1).unwrap_or_default();
        let kinds: BTreeSet<&str> = failure.lines().skip(1).filter_map(|line| line.split_once(": ")?.1.split(' ').next()).collect();
        println!("failing schedule {seed} on {kinds:?}");
        match kinds.iter().all(|k| *k == "(b)") {
            true => markers.push(seed),
            false => other.push(seed),
        }
    }
    println!("RESULT {cfg:?} from {base:#x}: {} schedules, {} failing: (b) {} {markers:?}, other {} {other:?}", count(), failures.len(), markers.len(), other.len());
    assert!(failures.is_empty(), "{} failing schedules, first:\n{}", failures.len(), failures[0]);
    assert_sent(cfg, count());
}

/// With a tab of 3.4.1, the real sender sent a write, a remove and a creation over the `runs`
/// schedules this thread ran since `REACHED` was reset; one of `one_row`, whose tab of 3.4.1 edits
/// only row 1 while it holds its project, need send only a write.
fn assert_sent(cfg: Config, runs: u64) {
    if cfg.new_tabs > 0 {
        let sent = |what: usize| REACHED.get()[what].0 > 0;
        assert!(sent(SENT_WRITE), "{cfg:?}: the real sender sent no write in {runs} schedules");
        if !cfg.one_row {
            assert!(sent(SENT_REMOVE) && sent(SENT_CREATION), "{cfg:?}: the real sender sent no remove or no creation in {runs} schedules");
        }
    }
}

#[test]
fn the_model_check_finds_no_lost_change_with_the_lock() {
    assert_none_fail(WEB);
}

#[test]
fn the_model_check_finds_no_lost_change_without_web_locks() {
    assert_none_fail(Config { locks: false, ..WEB });
}

#[test]
fn the_model_check_finds_no_lost_change_beside_an_older_build_and_a_refusing_server() {
    assert_none_fail(Config { tabs: 4, old_tab: true, refusing: true, ..WEB });
}

/// I14: the phone, one process and one view, every change one step.
#[test]
fn the_model_check_finds_no_lost_change_on_the_phone() {
    assert_none_fail(Config { tabs: 2, one_view: true, ..WEB });
}

/// Moves between two projects made inside one another's handlers: crossing moves form often.
#[test]
fn the_model_check_finds_no_lost_change_with_crossing_moves() {
    assert_none_fail(CROSSING);
}

/// Every change an edit of one row, beside the 3.3.x tab: old and new edits of the row cross.
#[test]
fn the_model_check_finds_no_lost_change_when_edits_of_one_row_cross() {
    assert_none_fail(OLD_ROW);
}

/// The 3.3.x tab closes often and opens again: the loss Q0 names, and its exact excuse, occur often.
#[test]
fn the_model_check_finds_no_lost_change_when_the_old_tab_reopens() {
    assert_none_fail(OLD_REOPENS);
}

/// The check catches what it is for: each rule broken on purpose fails some of `count` schedules on
/// its own property. Fixed seeds, so the demonstration does not depend on the pipeline's.
fn catches(broken: Broken, cfg: Config, property: &str) {
    catches_from(0x5eed_0000, 50, broken, cfg, property);
}

/// The same `count` schedules from `first` are run as built first, and none may fail anything, so
/// that every catch is the variant's own.
fn catches_from(first: u64, count: u64, broken: Broken, cfg: Config, property: &str) {
    let as_built = schedules_from(first, count, cfg);
    assert!(as_built.is_empty(), "{} of the {count} schedules from {first:#x} that show {broken:?} fail as built, first:\n{}", as_built.len(), as_built[0]);
    let failures = schedules_from(first, count, Config { broken, ..cfg });
    let on_its_property: Vec<&String> = failures.iter().filter(|f| fails_on(f, property)).collect();
    assert!(!on_its_property.is_empty(), "{broken:?} went unnoticed by {property}: {} failures, first: {:?}", failures.len(), failures.first());
    println!("{broken:?}: {} of {count} schedules fail on {property}, first:\n{}", on_its_property.len(), on_its_property[0]);
}

/// Whether a line of `failure` is a failure of `property`: its message starts with the property's
/// letter, the first word of `property`, and holds the rest of `property`, if any.
fn fails_on(failure: &str, property: &str) -> bool {
    let (letter, detail) = property.split_once(' ').unwrap_or((property, ""));
    failure.lines().skip(1).filter_map(|line| line.split_once(": ")).any(|(_, what)| what.starts_with(&format!("{letter} ")) && what.contains(detail))
}

#[test]
fn the_model_check_catches_a_landing_without_its_marker() {
    catches(Broken::LandWithoutMarker, WEB, "(b)");
}

/// (b) judges a moved entry by its smallest stamp still stored: a removal no `p` or `z` key covers
/// is still caught.
#[test]
fn the_model_check_catches_a_moved_entry_removed_with_no_marker_and_no_cover() {
    catches(Broken::MoveRemovesUncovered, OLD_REOPENS, "(b)");
}

#[test]
fn the_model_check_catches_a_drain_that_ignores_after() {
    catches(Broken::IgnoreAfter, WEB, "(e)");
}

#[test]
fn the_model_check_catches_crossing_moves_that_stop_each_other() {
    catches(Broken::NoOptionB, CROSSING, "(a)");
}

#[test]
fn the_model_check_catches_changes_to_a_row_sent_out_of_order() {
    catches(Broken::Reverse, Config { one_row: true, ..WEB }, "(f)");
}

#[test]
fn the_model_check_catches_a_moved_expense_left_in_two_projects() {
    catches(Broken::LandingTakesDependents, WEB, "(g)");
}

#[test]
fn the_model_check_catches_an_old_entry_stamped_after_a_newer_edit() {
    catches(Broken::MoveOnlyInDrain, OLD_ROW, "(f)");
}

#[test]
fn the_model_check_catches_an_entry_ordered_by_its_e_key_rather_than_its_first_stamp() {
    catches(Broken::StampsUnread, OLD_ROW, "(f)");
}

/// Caught in 9 of the 400 schedules from 0x5eed0000: the text is lost only when the tab's view has
/// gone past it, so the seeds start near one that shows it.
#[test]
fn the_model_check_catches_a_move_that_skips_the_storage_event_s_text() {
    catches_from(0x5eed_0060, 10, Broken::MoveFromKeyOnly, OLD_REOPENS, "(a)");
}

/// The loss Q0 names is excused only when every tab that received the write died still keeping
/// the change: one still alive, or one that dropped it before it died, is caught. Caught in 7 of
/// the 300 schedules from 0x5eed0000, so the seeds start near the first.
#[test]
fn the_model_check_catches_kept_entries_dropped_on_an_emptied_key() {
    catches_from(0x5eed_0040, 72, Broken::EmptiedKeyDropsKept, OLD_REOPENS, "(a)");
}

/// The narrowed excuse of (f): a tab that had read the older edit and still stamps below it is
/// caught, whatever stamps other tabs wrote unaware.
#[test]
fn the_model_check_catches_a_stamp_below_an_edit_its_tab_had_read() {
    catches(Broken::StampBelowRead, OLD_ROW, "(f)");
}

/// (f) excuses an edit ended by a forget only when its sender's view held no such key: a tab that
/// sends past a `p` key its view holds is caught. Caught in 1 of the 2500 schedules from
/// 0x5eed0000, none of which fails (f) without it, and in 1 of those of OLD_ROW (0x5eed089e): a
/// forget must fall between two edits of one row whose older one the first tab then sends, so the
/// seeds start at the one that shows it.
#[test]
fn the_model_check_catches_an_edit_sent_past_a_forget_its_tab_had_read() {
    catches_from(0x5eed_0014, 10, Broken::ForgetsUnread, Config { one_row: true, ..WEB }, "(f)");
}

/// (f) excuses an edit ended by a forget only when the key was in storage as the edit was sent: a
/// forget made after edits landed out of order excuses nothing. Each of these seeds went unnoticed
/// while the excuse read the keys in storage at the end of the schedule.
#[test]
fn the_model_check_catches_edits_sent_out_of_order_before_a_later_forget() {
    for seed in [0x4d7f_0001, 0x4d7f_0003, 0x4d7f_0004] {
        catches_from(seed, 1, Broken::Reverse, Config { one_row: true, ..WEB }, "(f)");
    }
}

#[test]
fn the_model_check_finds_no_lost_change_beside_tabs_of_3_4_1() {
    assert_none_fail(NEW_WEB);
}

#[test]
fn the_model_check_finds_no_lost_change_with_every_build_at_once() {
    assert_none_fail(NEW_BESIDE_OLD);
}

/// Moves made by tabs of 3.4.1 too: their adds can be parked and are then discarded.
#[test]
fn the_model_check_finds_no_lost_change_with_crossing_moves_of_3_4_1() {
    assert_none_fail(NEW_CROSSING);
}

#[test]
fn the_model_check_finds_no_lost_change_when_edits_of_one_row_cross_three_builds() {
    assert_none_fail(NEW_OLD_ROW);
}

/// The phone of 3.4.1: one process, one view.
#[test]
fn the_model_check_finds_no_lost_change_on_a_phone_of_3_4_1() {
    assert_none_fail(Config { tabs: 2, one_view: true, new_tabs: 2, ..WEB });
}

#[test]
fn the_model_check_catches_a_generation_sent_after_a_later_one_reached_its_tab() {
    catches(Broken::VersionsUnread, NEW_WEB, "(i)");
}

#[test]
fn the_model_check_catches_a_tab_of_3_4_0_that_sends_what_3_4_1_wrote() {
    catches(Broken::OldReadsNew, NEW_WEB, "(j)");
}

/// Only the adversary of `Config::foreign_s` writes an `s` key over a creation named in `after`:
/// with it the replay as built follows `by` everywhere, and a reader that takes the `s` key for an
/// `l` key is caught. Caught in 10 of the 300 schedules from 0x5eed0000 (`variant_rates`). As built,
/// ADVERSARY fails (a) in 10 of those 300 (0x5eed0033, 0x41, 0x51, 0x8b, 0x94, 0x96, 0xa1, 0xc3,
/// 0xe2, 0xe5) and nothing else: a change whose entry the adversary's `s` key replaced, which (a)
/// does not follow to its replacement; whether it should is the owner's to decide. So the window
/// shown runs from the seed after 0x5eed0051 to the first catch with a clean window, 0x5eed0072.
#[test]
fn the_model_check_catches_an_entry_that_does_not_follow_by() {
    catches_from(0x5eed_0052, 0x21, Broken::ReplacedReadAsLanded, ADVERSARY, "(k)");
}

/// No tab of any build writes an `s` key, which only (a) would notice otherwise: the adversary's
/// key written as a build writes its keys is caught, in the window the (k) demonstration shows.
#[test]
fn the_model_check_catches_a_build_that_writes_an_s_key() {
    catches_from(0x5eed_0052, 0x21, Broken::SKeyByABuild, ADVERSARY, "(j)");
}

/// Caught in 191 of the 300 schedules from 0x5eed0000 (`variant_rates`), none of which fails (a)
/// without it.
#[test]
fn the_model_check_catches_a_park_with_no_reason() {
    catches(Broken::ParkWithoutReason, NEW_WEB, "(a)");
}

/// A key of the parked entry must reach the tab while its sheet is open, and the choice must then be
/// sent: the real sender reads the row first and sends nothing for a row that is gone, which most
/// choices of NEW_WEB are on. Caught in 18 of the 2500 schedules of NEW_OLD_ROW from 0x5eed0000
/// (2 of the first 300, `variant_rates`), whose one row is never deleted, against 2 of the 12500 of NEW_WEB from 0x5eed0a00, 0x5eed1400,
/// 0x5eed1e00, 0x7a3c0000 and none of the 2500 from 0x5eed0000. The window shown ends at the first
/// of NEW_OLD_ROW, 0x5eed0045: none of its seeds fails anything as built.
#[test]
fn the_model_check_catches_a_choice_whose_ends_come_from_a_read_after_its_sheet_opened() {
    catches_from(0x5eed_0000, 0x46, Broken::EndsFromFreshRead, NEW_OLD_ROW, "(c)");
}

/// Caught in 5 of the 300 schedules from 0x5eed0000: a marker its writer had not read must reach a
/// choice before its send, so the window shown ends at the first that shows it, 0x5eed003e, and
/// none of its seeds fails anything as built. What `ends` and parking again are for: without them
/// a version is sent after a discard or a drop of its entry that its user never saw.
#[test]
fn the_model_check_catches_a_choice_sent_after_a_marker_its_writer_had_not_read() {
    catches_from(0x5eed_0000, 0x3f, Broken::IgnoreEnds, NEW_WEB, "(c)");
}

/// Caught in 293 of the 300 schedules from 0x5eed0000.
#[test]
fn the_model_check_catches_a_creation_history_id_derived_from_its_id() {
    catches(Broken::CreationHistoryDerived, NEW_WEB, "(n)");
}

/// What `before_attempt` is for: without it the real sender sends a version a discard, a landing or
/// a replacement ended while its drain read the row. Caught in 15 of the 300 schedules from
/// 0x5eed0000, none of which fails (c) without it.
#[test]
fn the_model_check_catches_a_sender_that_does_not_read_storage_before_each_request() {
    catches(Broken::SendDiscarded, NEW_WEB, "(c)");
}

/// Caught by (p) in 6 of the 300 schedules from 0x5eed0000; the window shown ends past the first,
/// and none of its seeds fails anything as built.
#[test]
fn the_model_check_catches_an_entry_naming_a_creation_still_queued() {
    catches_from(0x5eed_0000, 0x40, Broken::DependentOnCreation, NEW_WEB, "(p)");
}

/// Caught in 26 of the 300 schedules from 0x5eed0000, none of which fails (o) without it.
#[test]
fn the_model_check_catches_a_parked_creation_named_in_after_sent_again() {
    catches(Broken::ResendGoneCreation, NEW_WEB, "(o)");
}

/// Caught in 67 of the 300 schedules from 0x5eed0000, none of which fails (q) without it: every
/// forbidden choice a tab of 3.4.1 tries is written once the store keeps no target.
#[test]
fn the_model_check_catches_a_store_that_writes_a_forbidden_choice() {
    catches(Broken::AnyVersionAccepted, NEW_WEB, "(q)");
}

/// The last drains discard a parked entry only once a 404 parked its live generation: a choice
/// that is parked again for ever and never sent is caught, not taken for its user's discard.
/// Caught in 103 of the 300 schedules from 0x5eed0000, none of
/// which fails (a) without it.
#[test]
fn the_model_check_catches_a_choice_never_sent() {
    catches(Broken::ChoicesParkedAgain, NEW_WEB, "(a) in the last drains and never sent");
}

const PHONE_341: Config = Config { tabs: 2, one_view: true, new_tabs: 2, ..WEB };

/// ADVERSARY as built, over the 300 schedules from 0x5eed0000 whatever `QUEUE_MODEL_SEED` says:
/// nothing fails but (a), and (a) only on a change whose entry the adversary replaced
/// (`World::replaced`), which no build can keep (the header); 10 of the 300 fail so. Other seeds
/// show two more kinds, in the header, not yet analysed.
#[test]
fn the_model_check_beside_a_foreign_writer_loses_only_what_it_replaced() {
    let (base, runs) = (0x5eed_0000_u64, 300);
    REACHED.set([(0, 0); COVERAGE.len()]);
    let failures = schedules_from(base, runs, ADVERSARY);
    let replaced = |line: &str| line.split_once(": ").is_some_and(|(_, what)| what.starts_with("(a) the change ") && what.contains("; the adversary replaced it by "));
    let other: Vec<&String> = failures.iter().filter(|f| !f.lines().skip(1).all(replaced)).collect();
    println!("ADVERSARY from {base:#x}: {} of {runs} schedules fail, all on (a) for a change the adversary replaced but {}", failures.len(), other.len());
    assert!(other.is_empty(), "{} of the {runs} schedules of ADVERSARY from {base:#x} fail on something but a change the adversary replaced, first:\n{}", other.len(), other[0]);
    assert_sent(ADVERSARY, runs);
}
/// The adversary of `Config::foreign_s` beside crossing moves of 3.4.1.
const ADVERSARY: Config = Config { foreign_s: true, ..NEW_CROSSING };

/// The broken variants of the 3.4.1 configurations, each with the configuration and the property
/// it is meant for.
const VARIANTS: [(Broken, Config, &str); 10] = [
    (Broken::ReplacedReadAsLanded, ADVERSARY, "(k)"),
    (Broken::ChoicesParkedAgain, NEW_WEB, "(a)"),
    (Broken::SendDiscarded, NEW_WEB, "(c)"),
    (Broken::CreationHistoryDerived, NEW_WEB, "(n)"),
    (Broken::DependentOnCreation, NEW_WEB, "(p)"),
    (Broken::ResendGoneCreation, NEW_WEB, "(o)"),
    (Broken::AnyVersionAccepted, NEW_WEB, "(q)"),
    (Broken::IgnoreEnds, NEW_WEB, "(c)"),
    (Broken::EndsFromFreshRead, NEW_OLD_ROW, "(c)"),
    (Broken::ParkWithoutReason, NEW_WEB, "(a)"),
];

fn seed_base() -> u64 {
    std::env::var("QUEUE_MODEL_SEED").ok().and_then(|s| u64::from_str_radix(s.trim_start_matches("0x"), 16).ok()).unwrap_or(0x5eed_0000)
}

fn config_named(name: &str) -> Config {
    match name {
        "NEW_BESIDE_OLD" => NEW_BESIDE_OLD,
        "NEW_CROSSING" => NEW_CROSSING,
        "NEW_OLD_ROW" => NEW_OLD_ROW,
        "PHONE" => PHONE_341,
        "ADVERSARY" => ADVERSARY,
        _ => NEW_WEB,
    }
}

/// The catch count of each variant over `QUEUE_MODEL_RUNS` schedules from `QUEUE_MODEL_SEED`, on
/// the property it is meant for and on every property of 3.4.1, beside how many of the same seeds
/// fail that property with no variant, on the configuration named by `QUEUE_MODEL_CONFIG` or the
/// variant's own. Run on demand: `cargo test -p ui --lib variant_rates -- --ignored --nocapture`.
#[test]
#[ignore]
fn variant_rates() {
    let base = seed_base();
    let properties = ["(a)", "(c)", "(e)", "(k)", "(n)", "(o)", "(p)", "(q)"];
    let on = |failures: &[String], p: &str| failures.iter().filter(|f| fails_on(f, p)).count();
    let forced = std::env::var("QUEUE_MODEL_CONFIG").ok().map(|name| config_named(&name));
    let mut as_built: Vec<(String, Vec<String>)> = Vec::new();
    for (broken, cfg, property) in VARIANTS {
        let cfg = forced.unwrap_or(cfg);
        let key = format!("{cfg:?}");
        if !as_built.iter().any(|(k, _)| *k == key) {
            as_built.push((key.clone(), schedules_from(base, count(), cfg)));
        }
        let none = &as_built.iter().find(|(k, _)| *k == key).expect("run above").1;
        let failures = schedules_from(base, count(), Config { broken, ..cfg });
        let all = properties.map(|p| on(&failures, p));
        println!("RATE {broken:?} on {property}: {} of {} schedules from {base:#x}, {} with no variant; on {properties:?} {all:?}, new_tabs {} one_view {}", on(&failures, property), count(), on(none, property), cfg.new_tabs, cfg.one_view);
    }
}

/// The failing schedules of one variant on one property, printed whole, for tracing:
/// `QUEUE_MODEL_VARIANT=<Debug name or None> QUEUE_MODEL_PROPERTY="(o)"`, on NEW_WEB unless
/// `QUEUE_MODEL_CONFIG` names another of the 3.4.1 configurations.
#[test]
#[ignore]
fn failing_seeds() {
    let name = std::env::var("QUEUE_MODEL_VARIANT").unwrap_or_else(|_| "None".into());
    let property = std::env::var("QUEUE_MODEL_PROPERTY").unwrap_or_default();
    let broken = std::iter::once(Broken::None).chain(VARIANTS.map(|(b, _, _)| b)).find(|b| format!("{b:?}") == name).expect("a variant");
    let cfg = config_named(&std::env::var("QUEUE_MODEL_CONFIG").unwrap_or_default());
    for failure in schedules_from(seed_base(), count(), Config { broken, ..cfg }).iter().filter(|f| fails_on(f, &property)) {
        println!("FAIL {failure}");
    }
}
