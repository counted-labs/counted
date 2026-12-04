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
//! index after another closed reads what that page wrote. The server keeps rows, each with its
//! payload and its `rev`, and which expense each row is (C8, below). Every schedule is seeded; a
//! failure prints its seed.
//!
//! The properties, each failure tagged with its letter:
//! - (a) every change made is landed, discarded, dropped with its project, erased, or still queued
//!   and explained; explained is judged here from storage and the server, not by the code's own
//!   statuses: listed by Q9's list, or behind a listed entry by Q4, or waiting on an explained one.
//!   The code's own list must be exactly the one judged here. One loss is excused, the one Q0 names:
//!   a change of the 3.3.x tab whose last write was replaced by a `[ ]`, or by an erase's removal
//!   of the old key, whose writer had not read it, no 3.4.0 tab receiving that write's event or
//!   every one that did dying still keeping the change before a move of its own wrote it, and the
//!   3.3.x tab closing before it wrote again. A move of 3.5.0 whose `arrive` its user discarded at a
//!   generation below the one storage held, from a read that did not hold that greater generation,
//!   a park of the `arrive` for a 404 or for its original gone, counts as discarded by its user, the
//!   `arrive` and its `remove` both, once Q3 has ended the `remove` and M1 the parked `arrive` by
//!   rule (F1, owner's decision of 2026-12-02).
//! - (b) no entry leaves storage without a marker.
//! - (c) no tab sends a version after an `l`, `x` or `s` key of its entry that the version's
//!   writer had not read reached it. What the writer read is taken from its view, not from `ends`:
//!   for a choice, when its sheet opened, other tabs' steps coming between that read and the write;
//!   for a version a drain writes, at the write; nothing for an `e` key.
//! - (d) every applied entry is marked landed, left for a logged reason, or ended by a `p` or `z`
//!   key as (a) accepts; every `l` marker matches a landing the server saw: a request it applied,
//!   a delete it answered with a 404, or a remove whose read it answered with a 404, which sends
//!   nothing (SPEC 15.9.4: only a row that is gone answers 404, which a delete reads as done).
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
//! in (a) only when a real server answer was recorded for that park at that generation: a 404, a
//! conflict or a change since removed that the real sender met, or `REV_REQUIRED` for a type up
//! to 3.4.0 that a tab of 3.4.1 sent (since C8, in place of a park drawn at random with no server
//! answer); the real sender's reason is kept while the park at that generation is in storage or in
//! any tab's view, and withdrawn otherwise once `settle` returns (owner's decision of 2026-12-02). A discard counts as its user's choice only when the sheet offered another, or the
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
//! storing nothing again (SPEC 15.9.1), from 3.4.1 on: the server before 3.4.1 stores it again as a
//! new row (C8, below).
//!
//! C8, the server's rows (`World::apply`, `ModelServer`). Each row holds its payload, its `rev`,
//! moved by every accepted write of the payload, the clear id it was created under, alive or
//! deleted, and every version it held. The server answers as `packages/api` does: a write or a
//! delete that names `expected_rev` lands only on the row as named, `rev` and clear id both, else
//! 409 `STALE_REV` (`revisions::check`); a row gone is a 404 `EXPENSE_NOT_FOUND`; a creation is
//! found by its `client_op_id` and answered with the row stored under it as it is now, its live
//! row first, or with a 404 once that row was deleted; the server before 3.4.1 keeps no deleted id
//! and stores such a creation again as a new row, and the deleted expense comes back
//! (`migrations/20261126000000_deleted_expense_ids.up.sql`, its last statement). With tabs of 3.4.1, which server answers changes over the
//! schedule: one before 3.4.1, which serves no `rev` and no clear id and checks none; 3.4.1; 3.4.1
//! once the floor reaches it, which refuses a write or a delete without `expected_rev` with 409
//! `REV_REQUIRED` (`revisions::require`) and every request of a build below the floor with 426. For
//! ten steps after a deploy the one before answers half the requests, so a read can come without a
//! `rev` and its write be refused for naming none; some schedules deploy 3.4.1 with the floor at
//! once to reach that. A third of the rows start in the old format, their shares in `payments`, so
//! the pair rule of SPEC 15.9.5 is reached: an old-format row is written whole only onto the very
//! pair its entry holds as `base`, or its `rev`. Another member edits or deletes rows on the server
//! at the start of steps and at storage calls (only edits where every change edits one row, which
//! stays alive), and in some schedules often between the real sender's read and its request, there
//! a field no form here edits, so that the write refused as stale merges again; a conflict, a change since removed, a row gone and a `STALE_REV`
//! come from what earlier requests and that member wrote, never from a draw at the read. A tab of
//! 3.4.1 queues an edit or a remove as `queue_intent` does, on the row as its copy of the page holds
//! it, mostly as stored, now and then an earlier version or one copied before the server served a
//! `rev`, with its `rev` as `base_rev` and its clear id as `eid`; an edit's payload is that row with
//! its name changed, its other keys kept. "Keep mine" takes the row its sheet read as `base` and its
//! `rev` as `base_rev`. A type up to 3.4.0 that a tab of 3.4.1 sends parks only on a 404 or on
//! `REV_REQUIRED`, as `queue_replay::answer` does. The drain puts aside for the rest of its replay an
//! entry answered `STALE_REV` on every attempt, its project's entries behind it, and goes on, as
//! `queue_replay::drain` does (`refused_now`, `waited`). A read answered with a 404 sends nothing
//! and changes no row; for a remove, that answer is recorded in `World::read_gone` as the landing
//! (d) sees, and the remove counts as sent for (d) and is judged by (e) there, as when the model
//! applied it at the read before C8. A
//! configuration with no tab of 3.4.1 draws none of this: its server is 3.4.1 below the floor, its
//! rows all of the payload format, no other member writes, and its schedules are those before C8,
//! seed for seed. Not modelled:
//! the project row (no tab queues a write of it, and its read is refused), a project gone for
//! anything but its creations, 5xx, 429 and `PROJECT_ROTATING`, and a row served under a clear id
//! other than the one it was created under, which no honest server does.
//!
//! A writer under the queue's prefix that is no build here, as the adversary of `Config::foreign_s`
//! is, can end or replace a queued change: no build can tell its keys from a build's, so none can
//! prevent it, and that is outside what the properties claim. (a) reports such a change lost, and
//! stays strict about it (owner's decision of 2026-11-29): as built, in 4 of the 300 schedules of
//! ADVERSARY from 0x5eed0000 (0x5eed0016, 0x34, 0x46, 0xa4), a change whose entry the adversary
//! replaced (8 before the model's sheets opened through `queue_choice::opened_on`, one more storage
//! call, which moved every schedule again; 6 before `queue_store::land` read its `l` key first;
//! 10 before C8). Since those moves the first 300 also hold kind (1) at 0x5eed0038 ((a) reports a
//! change naming in `after` a creation the adversary replaced) and kind (2) at 0x5eed00a4 (one
//! move's creation replaced twice, from tabs 1 and 0 at steps 45 and 53, over the one `s` key at
//! generation 1, both replacements landing and the delete applied, so (g) finds the expense in two
//! rows, beside (a) on that replaced change, counted above), so the test pinned to them moved, by the owner's decision of 2026-12-02, to the 300 from
//! 0x5eed03c0, where 9 fail, each one a change whose entry the adversary replaced.
//! The (k) and (j) demonstrations run in 0x5eed0047 to 0x5eed00a2, between failing
//! schedules: clean as built, (k) caught at 0x5eed004c, 0x54 and 0x85, (j) at those and 0x5d
//! (0x5eed0019 to 0x5eed003e before the sheets' move, 0x5eed0000 to 0x5eed0021 before `land`'s,
//! 0x5eed0052 to 0x5eed0072 before C8).
//! From other seeds that does not hold, and the test asserting it is pinned to one window (owner's
//! decision of 2026-11-30; the 300 from 0x5eed03c0 since 2026-12-02) until both findings are analysed. (1) (a) also reports a change naming
//! in `after` a creation the adversary replaced (0x4b00133, 0x4b100af; the first failing schedule
//! of five of eight seeds tried). (2) At 0x5dd0149 the adversary replaces one parked creation twice
//! at one generation, from two tabs, and (k) and (e) fail on the move's delete, sent after the
//! first replacement landed and before the second did. (5) Settled (owner's decision of
//! 2026-12-02): at 0x5000265 two tabs of 3.4.1 send one move's creation, the second inside a
//! storage call of the first's `settle`; both meet the project's 404 and the second writes the park.
//! `park_written` looked only in storage and the first tab's view, so the first withdrew the reason
//! both recorded; a reason is now kept while the park at that generation is in storage or in any
//! tab's view (the commit once held on `item.c8-f3-park-reason`).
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
//! the moved entry and the later one has a `seq`; not traced. These seeds, and 0x5000265 above,
//! were measured before `land` read its `l` key first, which moved every schedule.
//!
//! More properties:
//! - (i) no tab sends generation g of an entry after a key of that entry with a higher generation
//!   reached it: an `l`, `x` or `s` key by its name, a `v` key by the `gen` it holds.
//! - (w) on every write or delete of the real sender that lands: the read the request is built on,
//!   in that attempt, served for a delete the payload the entry holds as `base` (a choice takes it
//!   from the row its sheet read), and for a delete or a write of a row of the old format, written
//!   whole, that payload and either the very pair held as `base` or a served `rev` equal to its
//!   `base_rev` (SPEC 15.9.5); and, for a request naming `expected_rev` answered by a server of
//!   3.4.1 only, the row it landed on is exactly the one that read served, pair and `rev` (a
//!   server before 3.4.1 checks nothing, and a request read from one names no `expected_rev`:
//!   SPEC 15.9.3).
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
//!
//! 3.5.0, a move as a whole (SPEC 15.9.5 "From 3.5.0 a move waits as a whole"). Tabs of 3.5.0
//! (`Config::v350`, the first ones) queue a move as `queue_intent::move_of(Build::V350)` does:
//! the `remove` naming the `arrive` in `after`, the `arrive` naming it in `of`. Their drain is
//! `queue_replay::drain` taken step for step, as for 3.4.1: `drain`, `arrive_step`,
//! `attempt_arrival`, `undo_next` and `undo_step` are private and bound to the device's storage,
//! its project keys and Dioxus signals, so the model cannot drive them and runs instead, over
//! `ModelServer` and its tab's storage, the real `left_behind_after_tidy`, `look_left_behind`,
//! `undo_copy`, `drop_arrived`, `send_arrive` with the real `commit` and `before_arrive`,
//! `park_move`, `park_copy`, `leave_unsent` and `settle`. `ModelServer` also lists a project's
//! expenses (`Listing`), each with its `rev` and clear id from a server of 3.4.1, none from the
//! one before; a project gone is a 404. A parked move is decided through the real
//! `queue_choice::move_copy` and `move_view`, on the real look and read: "Cancel the move" before
//! the copy (`discard_move_choice`), "Move anyway" (`write_choice`, `write_move_anyway`), "Cancel
//! the move" after the copy (`cancel_after_copy`), the discard of a parked copy (`discard_choice`).
//! The unsent list of 3.5.0 discards as `offline_queue::discard_stored` does (private): the real
//! `discard_move`, then `discard_live`. A tab of a build before 3.5.0 reads a parked `remove` of a
//! move of 3.5.0 as a move's, which its sheet only discards: its user leaves it to the tab of 3.5.0.
//! While a tab of 3.5.0 has sheet 13 open on a move's parked `remove`, a tab of 3.4.0 whose view
//! still holds that `remove` at an earlier generation now and then discards it from its list as
//! that build does, just before the sheet is confirmed: the real path by which a choice's `remove`
//! is overtaken while it waits on its `arrive`. The drain of 3.5.0 then parks that `remove` again
//! through the real `queue_send::overtaken_move` and `park_move`, as `queue_replay::drain` does
//! before it picks an entry. Without that park the state is left half done and unlisted, and (a)
//! reports it as entries that stay queued with nothing in the way and nothing listed.
//! A `remove` of a copy the model queues (an undo, a cancel after the copy) records the `p` and `z`
//! keys its tab's view held, as every change the model makes does, for the clock race (a) accepts:
//! the undo's entry falls under that existing rule (owner's decision of 2026-12-02).
//! A tab of 3.4.1 reads the queue in the configurations beside it as 3.4.1, a tab of 3.4.0 as 3.4.0, and they hold, list and may discard an `arrive`.
//! In the upgrade in place (`Config::upgrade`), tab 0 starts as 3.4.1 and opens again as 3.5.0
//! each time it dies, reading what it queued as 3.4.1: those moves are drained as before.
//!
//! The gated environment of those configurations (every gate test) differs from the full one in
//! this alone: another member never writes nor deletes the copy of a move queued whole (the row
//! created under its `arrive`'s id), and never deletes its original once its `a` key was written.
//! Those are the stated open states "someone changed the copy", "a copy that landed and was deleted
//! in its project since" and "the original deleted by someone else after the build read it". The
//! full environment (`Config::open_states`) is explored by `explore_open_states` only, which
//! counts (g)'s failures by the stated open state that produced them.
//!
//! - (r) no request for an `arrive` leaves a tab but after a read of that tab's storage, in the same
//!   step as the request, that finds the `arrive` live at that version, ready, with its `a` key,
//!   and its `remove` live; no `a` key is written but in an attempt whose read served the original
//!   as R's `base`, with R live, not parked and waiting on C alone in its tab's view (owner's
//!   decision of 2026-12-02, after F3).
//! - (s) no tab of a build before 3.5.0 sends an `arrive`, writes a version of one, or writes an
//!   `a` key.
//! - (t) a copy is created at the server only by a request whose read, in the same attempt, served
//!   the original as R's `base`, or whose `a` key was stored before.
//! - (u) once R is known ended, a C that is not committed is never sent, and a committed one only
//!   after a list of B in the same attempt.
//! - (v) the undo: with the commit key stored, the copy in B at `rev` 1, R ended by its `x` with no
//!   `l`, the original in A, B not gone, no `p` key since the commit and no live entry
//!   on the original or the copy, a replay by a tab of 3.5.0 holding both keys ends with exactly
//!   one removal of the copy queued or sent; it never queues one when any of those is false. Judged
//!   by the model on its own, from the server's rows and the tab's view after the look, at each
//!   undo and once every write has arrived.
//! - (a) is unchanged. A C that R does not wait on alone is explained by R: an `of` counts as an
//!   `after` wherever a rule asks whether a stored entry names an id (SPEC, the same section), so
//!   the judge follows `of` as it follows `after`, and lists, as Q9 does, an `arrive` whose
//!   `remove` has no key, has landed or was replaced. No excuse was added.
//!
//! Settled by the owner (2026-12-02), the two findings the gate of 3.5.0 failed on before, in 14 of
//! its 2500 schedules: (F1) (a), 10 schedules (V350_ALONE 0x5eed004e, 0x110, 0x13f, 0x1ab;
//! V350_BESIDE_340 0x5eed016c, 0x1c2; V350_BESIDE_33X 0x5eed00f6, 0x1d7, 0x1d8; V350_UPGRADE
//! 0x5eed01b0), now accepted by (a) (its sentence above): a tab whose view lacks the `arrive`'s
//! park at generation 1 (`"gone"`, after a 404) discards it at generation 0, from its list or as
//! 3.4.0 while the tab of 3.5.0 sends it; a tab whose view holds that `x` key and not the park ends
//! the `remove` by Q3, and the tab of 3.5.0 then ends the parked `arrive` by rule (SPEC: "an
//! `arrive` without its `a` key leaves by rule"). The move ends cancelled, as the user's discard
//! asked, but the park's user is never asked and (a) reports both entries lost: the discard was not
//! at the greatest generation stored. (F3) (r), 4 schedules (V350_ALONE 0x5eed0025, 0x6f, 0x84, 0x9b):
//! another tab's erase removes the `a` key while a tab whose view still holds it sends the
//! `arrive`; (r) now reads as SPEC 15.9.5 words the rule, a read of the tab's own storage in the
//! step of the request. (F2), a second landing of one `arrive` writing its `l` key again, was fixed in
//! `queue_store::land`, which writes no `l` key storage already holds with the same `row`. These
//! seeds are those since the sheets open through `queue_choice::opened_on`, which moved every
//! schedule.

use super::offline_queue::{Build, Entry, OpKind, QueuedOp, RemoveOp, Slot, Status, WriteOp, NEEDS_CHOICE};
use super::queue_send::{before_attempt, send, settle as settle_step, Created, Creations, History, Line, Parked, Recheck, Settled, Step};
use super::queue_store::tests::MemStore;
use super::queue_store::{
    discard_live, erase, forget, land, leave, move_old, next_to_send, receive_old_text, tidy, version_key, write_change, write_change_as, write_entries, write_version, Moved, Snapshot, Store, EMPTIED,
    OLD_KEY, PREFIX,
};
use super::write_fresh::{Address, Answer, Deletion as Removal, KeySealer, Later, Outgoing, Park, Read, Refusal, Rows, Served};
use super::offline_queue::{Gone, MoveOf, Moving};
use super::queue_send::{before_arrive, fresh_entry, leave_unsent, look_left_behind, park_copy, park_move, send_arrive, Arrival, Listed, Listing, UndoLook};
use super::queue_store::{commit as commit_copy, drop_arrived, undo_copy, Committed, LeftBehind, Undone};
use serde_json::{json, Value};
use shared::errors::{CLIENT_OUTDATED, REV_REQUIRED};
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
    /// (g): the server stores a creation sent again as a new row rather than answering with the
    /// row stored under its id (C8).
    CreationStoredTwice,
    /// (a): the server serves every row with `rev` 1, whatever it is, as the model did before C8.
    RevAlwaysOne,
    /// (r): the commit of an `arrive` writes nothing and the read before its request lets it go.
    SentUncommitted,
    /// (r): the `a` key is written before the look on the original, whatever it serves.
    CommitBeforeLook,
    /// (s): a tab of 3.4.1 reads the queue as 3.5.0 does and drains a move's `arrive`.
    OldSendsArrive,
    /// (t): the drain of 3.5.0 sends an `arrive` unchecked, as a move's add was sent before 3.5.0.
    ArriveAsAdd,
    /// (u): a committed `arrive` whose `remove` ended is sent again with no list of its project.
    EndedSentUnlisted,
    /// (v): the undo of a copy left behind queues its removal twice.
    UndoTwice,
    /// (v): the undo removes a copy someone changed (`rev` above 1).
    UndoAtAnyRev,
    /// (v): the drain of 3.5.0 never looks at a copy left behind.
    NoUndo,
    /// (w): the server lands a write or a delete whatever `expected_rev` it names.
    RevUnchecked,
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
    /// How many tabs, the first ones, are of 3.4.1 or later; the others of 3.4.0, but the 3.3.x tab.
    pub new_tabs: usize,
    /// How many of those, the first ones, are of 3.5.0, which queue a move as a whole (`arrive`).
    pub v350: usize,
    /// With a tab of 3.5.0: the full environment, which produces the states SPEC 15.9.5 states a
    /// move does not close (explored only); without it, the gated environment of the header.
    pub open_states: bool,
    /// Tab 0, of 3.4.1, opens again as 3.5.0 each time it dies: an upgrade in place, reading what
    /// 3.4.1 queued.
    pub upgrade: bool,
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

/// What the user decided on: the read the sheet opened on, the entry in it, the choice, the
/// `l`, `x` and `s` keys of that entry in the tab's view at that read, and the row as the
/// server served it then, the `base` and `base_rev` of "keep mine".
struct Sheet {
    snap: Snapshot,
    entry: Entry,
    rid: Uuid,
    read: BTreeSet<String>,
    seen: (EncryptedPair, Option<i64>),
    /// What production's sheet keeps of the read it opened on (`queue_choice::opened_on`).
    opened: Option<BTreeSet<String>>,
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
        self.build >= Build::V341 && self.old.is_none()
    }

    fn whole(&self) -> bool {
        self.build >= Build::V350 && self.old.is_none()
    }
}


/// Tab `t`'s build now: an upgrade in place changes it.
fn tab_build(cell: &RefCell<World>, t: usize) -> Build {
    cell.borrow().tabs[t].build
}

fn build_of(cfg: &Config, t: usize) -> Build {
    match t {
        t if t < cfg.v350 => Build::V350,
        t if t < cfg.new_tabs => Build::V341,
        _ => Build::V340,
    }
}

/// Who deleted a row, as `World::row_deleters` keeps it: the entry and what it names in `after`.
type Deletion = (Uuid, Option<Uuid>);

/// A row as the server stores it: its payload and `rev`, moved by every accepted write of the
/// payload, the clear id it was created under, and every version it held with its `rev`, oldest
/// first, of which a tab's copy of the page may hold any. A deleted row keeps its last version.
struct Row {
    project: Uuid,
    client: Option<Uuid>,
    alive: bool,
    expense: u64,
    pair: EncryptedPair,
    rev: i64,
    versions: Vec<(EncryptedPair, i64)>,
}

impl Row {
    fn new(project: Uuid, client: Option<Uuid>, expense: u64, pair: EncryptedPair) -> Row {
        Row { project, client, alive: true, expense, versions: vec![(pair.clone(), 1)], pair, rev: 1 }
    }

    fn store(&mut self, pair: EncryptedPair) {
        self.rev += 1;
        self.versions.push((pair.clone(), self.rev));
        self.pair = pair;
    }
}

/// Which server answers: before 3.4.1, no `rev` and no clear id served and none checked; 3.4.1,
/// both served and checked beside `expected_rev` (`revisions::check`); 3.4.1 once the floor reaches
/// it, which also refuses a write or a delete without `expected_rev` (`revisions::require`) and
/// answers every request of a build below the floor with 426.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Era {
    Old,
    New,
    Floor,
}

impl Era {
    fn serves(self) -> bool {
        self != Era::Old
    }
}

/// What a request asks of the server, as the wire carries it.
#[derive(Clone, Debug)]
enum Request {
    Write { payload: EncryptedPair, expected_rev: Option<i64>, eid: Option<Uuid> },
    Delete { expected_rev: Option<i64>, eid: Option<Uuid> },
    Create { payload: EncryptedPair },
    Other,
}

/// The request a type up to 3.4.0 is: the stored one itself.
fn stored_request(queued: &QueuedOp) -> Request {
    match &queued.op {
        OpKind::AddExpense(c) => Request::Create { payload: c.payload.clone() },
        OpKind::Arrive(a) => Request::Create { payload: a.intent.clone() },
        OpKind::EditExpense(e) => Request::Write { payload: e.payload.clone(), expected_rev: e.expected_rev, eid: e.eid },
        OpKind::DeleteExpense(d) => Request::Delete { expected_rev: d.expected_rev, eid: d.eid },
        _ => Request::Other,
    }
}

/// A row as a tab's copy of the page holds it: what an edit or a delete is based on.
#[derive(Clone)]
struct Cached {
    pair: EncryptedPair,
    rev: Option<i64>,
    eid: Option<Uuid>,
}

/// A request left at the server by a tab that died, applied later: the entry, what its tab's view
/// and storage held as it was sent, the request, and whether a tab of 3.4.1 sent it.
struct Late {
    entry: Entry,
    sent: Option<Sent>,
    request: Request,
    current: bool,
    /// For an `arrive`: whether its request was licensed (t) when it left its tab.
    licensed: bool,
}

/// The attempt of an `arrive` a tab of 3.5.0 is making (`send_arrive`): the `remove` it names,
/// the original's row and that `remove`'s `base` opened, whether the look in this attempt served
/// the original as that `base`, and whether the copy's project was listed in it.
struct Attempt {
    tab: usize,
    copy: Uuid,
    row: Option<i32>,
    base: Value,
    looked_base: bool,
    listed: bool,
}

struct Made {
    id: Uuid,
    step: usize,
    project: Uuid,
    after: Option<Uuid>,
    /// The `remove` an `arrive` names in `of`, which counts as `after` (SPEC 15.9.5, from 3.5.0).
    of: Option<Uuid>,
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
    /// 409 `STALE_REV`: `expected_rev` or the clear id named is not the row's.
    Stale,
    /// 409 `REV_REQUIRED`: no `expected_rev`, once the floor reached 3.4.1.
    RevRequired,
    /// 426: a build below the floor.
    Outdated,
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
    in_flight: Vec<Late>,
    /// The server answering now, and from which step each later one answers.
    era: Era,
    eras: Vec<(usize, Era)>,
    /// The server answering before `era`, which still answers half the requests until that step,
    /// as a deploy rolls out.
    rolling: Option<(Era, usize)>,
    /// The server that answered the last request.
    answered_by: Era,
    /// Every remove whose read the server answered with a 404: its row is gone, which a remove
    /// reads as done (SPEC 15.9.4); nothing was sent and nothing applied.
    read_gone: HashSet<Uuid>,
    /// The attempt of an `arrive` under way, for (r), (t) and (u).
    attempt: Option<Attempt>,
    /// For (v): the removals of a copy each undo queued, by copy.
    undone: HashMap<Uuid, usize>,
    /// Every `arrive` whose `a` key a tab wrote.
    committed_ever: HashSet<Uuid>,
    /// (w): the row each tab's real sender last read, as the server held it then (pair and `rev`),
    /// and the `rev` it served.
    served_reads: HashMap<(usize, i32), (EncryptedPair, i64, Option<i64>)>,
    /// The rows another member wrote, and those it deleted.
    member_wrote: HashSet<i32>,
    member_deleted: HashSet<i32>,
    /// Per mille, how often another member writes the row the real sender just read before its
    /// request reaches the server; drawn per schedule, high in some, so that three reads in a row
    /// can each be overtaken.
    race: u64,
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
    /// Each `x` key written from a view that held no later version of its entry.
    x_unaware: HashSet<(Uuid, i64)>,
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
    /// The tab and the key the adversary of `Config::foreign_s` is writing, not a build; one of its
    /// writes nested in another, at a storage call of the outer one, puts the outer one back after.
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
            era: Era::New,
            eras: Vec::new(),
            rolling: None,
            answered_by: Era::New,
            read_gone: HashSet::new(),
            attempt: None,
            undone: HashMap::new(),
            committed_ever: HashSet::new(),
            served_reads: HashMap::new(),
            member_wrote: HashSet::new(),
            member_deleted: HashSet::new(),
            race: 0,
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
            x_unaware: HashSet::new(),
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
            let mut payload = expense_payload(&format!("row {}", n + 1), None);
            if cfg.new_tabs > 0 && world.rng.chance(330) {
                payload.as_object_mut().map(|p| p.remove("shares"));
            }
            world.rows.insert(n as i32 + 1, Row::new(*project, None, n as u64 + 1, sealed(&payload)));
        }
        if cfg.new_tabs > 0 {
            if world.rng.chance(300) {
                world.era = Era::Old;
                world.answered_by = Era::Old;
                let next = if world.rng.chance(300) { Era::Floor } else { Era::New };
                world.eras.push((world.rng.below(cfg.steps / 2), next));
            }
            if world.rng.chance(250) && world.eras.iter().all(|(_, e)| *e != Era::Floor) {
                world.eras.push((cfg.steps / 2 + world.rng.below(cfg.steps / 2), Era::Floor));
            }
            world.race = [0, 0, 0, 0, 0, 100, 100, 100, 600, 600][world.rng.below(10)];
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
            let late = self.in_flight.remove(at);
            self.apply_late(late);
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
        while let Some(late) = self.in_flight.pop() {
            self.apply_late(late);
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

    /// A request left at the server, applied now; (t) judged on the row it creates.
    fn apply_late(&mut self, late: Late) {
        let before = self.rows.len();
        let outcome = self.apply(&late.entry, None, late.sent, &late.request, late.current);
        self.licensed_creation(&late.entry, &outcome, before, late.licensed);
    }

    /// (t): a copy is created at the server only by a request whose look, in the same attempt,
    /// served the original as its move's `base`, or whose `a` key was stored before.
    fn licensed_creation(&mut self, entry: &Entry, outcome: &Outcome, rows_before: usize, licensed: bool) {
        let arrive = matches!(entry.op.as_ref().map(|q| &q.op), Some(OpKind::Arrive(_)));
        if arrive && !licensed && matches!(outcome, Outcome::Landed(_)) && self.rows.len() > rows_before {
            let id = entry.id.unwrap_or_default();
            self.fail(format!("(t) the copy {id} was created by a request whose look did not serve the original as its base and with no a key stored"));
        }
        if arrive && matches!(outcome, Outcome::Landed(_)) && self.rows.len() > rows_before {
            self.reached[COPY_CREATED] += 1;
        }
    }

    /// Whether a write of the key `key` was made: in storage, or on its way there from a tab.
    fn written(&self, key: &str) -> bool {
        self.truth.contains_key(key) || self.commits.iter().any(|c| c.key == key && c.value.is_some())
    }

    /// The server that answers a request now: during a deploy, the one before it answers half.
    fn answering(&mut self) -> Era {
        let era = match self.rolling {
            Some((before, until)) if self.step < until && !self.quiet && self.rng.chance(500) => before,
            _ => self.era,
        };
        self.answered_by = era;
        era
    }

    /// The deploys planned up to `step`, all of them once the schedule is over.
    fn deploy(&mut self, step: usize) {
        while let Some(at) = self.eras.iter().position(|(from, _)| *from <= step) {
            let (_, era) = self.eras.remove(at);
            self.rolling = Some((self.era, step.saturating_add(10)));
            self.era = era;
        }
    }

    /// Another member of the project, on another device, edits or deletes a row on the server, the
    /// row `on` or one drawn: a row of the old format gets its payload again under a new `iv`, as
    /// every write of its `payments` does, or a new name; any other a new name or a new date. In a
    /// configuration whose changes all edit one row, it never deletes.
    fn other_member(&mut self, on: Option<i32>) {
        let alive: Vec<i32> = self.rows.iter().filter(|(n, r)| r.alive && on.is_none_or(|on| on == **n) && !self.kept_from_member(**n, false)).map(|(n, _)| *n).collect();
        if self.quiet || alive.is_empty() {
            return;
        }
        let n = alive[self.rng.below(alive.len())];
        if !self.cfg.one_row && self.rng.chance(100) && !self.kept_from_member(n, true) {
            let row = self.rows.get_mut(&n).expect("an alive row");
            row.alive = false;
            let expense = row.expense;
            self.deleted_expenses.insert(expense);
            self.row_deleters.insert(n, (Uuid::nil(), None));
            self.member_deleted.insert(n);
            self.reached[MEMBER_DELETED] += 1;
            return;
        }
        let pick = self.rng.below(2);
        let row = self.rows.get_mut(&n).expect("an alive row");
        let mut payload = opened_row(&row.pair);
        match (payload.get("shares").is_none(), pick) {
            (true, 0) => {}
            (_, 0) | (true, _) => payload["name"] = json!(format!("{} by another", payload["name"].as_str().unwrap_or_default())),
            _ => payload["date"] = json!("2026-11-25"),
        }
        row.store(sealed(&payload));
        self.member_wrote.insert(n);
        self.reached[MEMBER_EDITED] += 1;
    }

    /// Another member writes the row `n` the real sender just read: a field a form of this model
    /// never edits, so that the write, refused as stale, merges again on the next read; a row of the
    /// old format, its payload again under a new `iv`.
    fn races(&mut self, n: i32) {
        if self.kept_from_member(n, false) {
            return;
        }
        let Some(row) = self.rows.get_mut(&n).filter(|r| r.alive) else { return };
        let mut payload = opened_row(&row.pair);
        if payload.get("shares").is_some() {
            payload["description"] = json!(format!("noted at {}", row.rev));
        }
        row.store(sealed(&payload));
        self.member_wrote.insert(n);
        self.reached[MEMBER_EDITED] += 1;
    }

    /// In the gated environment of a configuration with a tab of 3.5.0 (`Config::open_states`
    /// false), another member never writes nor deletes the copy of a move queued whole (the row
    /// created under its `arrive`'s id), and never deletes its original once its `a` key was
    /// written: `delete` asks about a deletion of row `n`, otherwise about any write.
    fn kept_from_member(&self, n: i32, delete: bool) -> bool {
        let Some(row) = self.rows.get(&n).filter(|_| (self.cfg.v350 > 0 || self.cfg.upgrade) && !self.cfg.open_states) else { return false };
        let whole = |add: Uuid| self.made.iter().any(|m| m.id == add && m.of.is_some());
        self.moves.iter().filter(|m| m.expense == row.expense && whole(m.add)).any(|m| row.client == Some(m.add) || (delete && self.committed_ever.contains(&m.add)))
    }

    /// Landed at the server: applied, or for a remove, its row read gone.
    fn landed_at_server(&self, id: &Uuid) -> bool {
        self.applied.contains_key(id) || self.read_gone.contains(id)
    }

    /// The row `n` as tab `t`'s copy of the page holds it, the base of an edit or a delete: mostly
    /// as the server holds it now, now and then a version from before; its `rev` and clear id as
    /// served, none from a server before 3.4.1 and now and then none from a copy made before it.
    fn copy_of(&mut self, n: i32) -> Option<Cached> {
        let era = self.era;
        let current = self.cfg.new_tabs > 0;
        let before = current && self.rng.chance(100);
        let older = current && self.rng.chance(200);
        let row = self.rows.get(&n)?;
        let (pair, rev) = match older {
            true => row.versions[self.rng.below(row.versions.len())].clone(),
            false => (row.pair.clone(), row.rev),
        };
        let served = era.serves() && !before;
        Some(Cached { pair, rev: served.then_some(rev), eid: row.client.filter(|_| served) })
    }

    /// A request through the network: lost before the server, applied, or applied with its answer
    /// lost. The server's answer as the drain of a type up to 3.4.0 reads it: a 404 is a landing
    /// for a delete; `REV_REQUIRED` parks the entry in a tab of 3.4.1; 426 is sent again later.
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
        let first_time = !self.applied.contains_key(&queued.id) && !self.in_flight.iter().any(|l| l.entry.id == entry.id);
        if self.tabs[t].new_build() && !self.quiet && first_time && matches!(kind_of(&queued), Kind::Create) && self.rng.chance(20) {
            self.gone.insert(queued.op.project_id());
        }
        let current = self.tabs[t].new_build();
        let (before, committed) = (self.rows.len(), self.written(&format!("{PREFIX}a.{}", queued.id)));
        let outcome = match self.apply(entry, Some(t), None, &stored_request(&queued), current) {
            Outcome::Dropped if matches!(queued.op, OpKind::DeleteExpense(_)) => Outcome::Landed(None),
            Outcome::RevRequired if current => Outcome::Park,
            Outcome::Outdated | Outcome::Stale | Outcome::RevRequired => Outcome::Retry,
            outcome => outcome,
        };
        self.licensed_creation(entry, &outcome, before, committed);
        if !self.quiet && self.rng.chance(40) {
            return Outcome::Retry;
        }
        outcome
    }

    /// The server, with per-row state, as `packages/api` answers: an expense add, edit or delete
    /// (`server/expenses/mod.rs`, `expenses_repository.rs`, `revisions.rs`). A move's delete applied
    /// before its add is the loss the queue exists to prevent. `from` is the sending tab, `None` for
    /// a request applied late, which carries in `late` what its tab's view and storage held as it
    /// was sent; `current` when a tab of 3.4.1 sent it.
    fn apply(&mut self, entry: &Entry, from: Option<usize>, late: Option<Sent>, request: &Request, current: bool) -> Outcome {
        let Some(queued) = entry.op.clone() else { return Outcome::Retry };
        let id = queued.id;
        let project = queued.op.project_id();
        if from.is_none() {
            self.late.insert(id);
        }
        let era = self.answering();
        if era == Era::Floor && !current {
            return Outcome::Outdated;
        }
        let required = |expected_rev: &Option<i64>| era == Era::Floor && expected_rev.is_none();
        let checks = self.cfg.broken != Broken::RevUnchecked;
        let stale = |r: &Row, expected_rev: &Option<i64>, eid: &Option<Uuid>| checks && era.serves() && expected_rev.is_some_and(|rev| rev != r.rev || *eid != r.client);
        let outcome = match (kind_of(&queued), request) {
            (Kind::Create, _) if self.gone.contains(&project) => Outcome::Dropped,
            (Kind::Create, Request::Create { payload }) => {
                let found = self.rows.iter().filter(|(_, r)| r.project == project && r.client == Some(id)).map(|(n, r)| (*n, r.alive)).max_by_key(|(_, alive)| *alive);
                let again = match self.cfg.broken {
                    Broken::CreationStoredTwice => found.filter(|(_, alive)| !alive),
                    _ => found,
                };
                let again = again.filter(|(_, alive)| *alive || era != Era::Old);
                self.reached[STORED_AGAIN] += usize::from(found.is_some_and(|(_, alive)| !alive) && again.is_none());
                let row = match again {
                    Some((n, true)) => n,
                    Some((_, false)) => return Outcome::DeletedSince,
                    None => {
                        let n = self.rows.keys().next_back().copied().unwrap_or(0) + 1;
                        if self.named_a_row.contains(&id) {
                            self.fail(format!("(q) the entry {id}, a value of which named a row, created row {n} at generation {}", entry.gen));
                        }
                        let expense = self.copies.get(&id).copied().unwrap_or(1_000 + n as u64);
                        self.rows.insert(n, Row::new(project, Some(id), expense, payload.clone()));
                        n
                    }
                };
                Outcome::Landed(Some(i64::from(row)))
            }
            (Kind::Edit(_), Request::Write { expected_rev, .. }) if required(expected_rev) => Outcome::RevRequired,
            (Kind::Edit(row), Request::Write { payload, expected_rev, eid }) => match self.rows.get(&row) {
                Some(r) if r.alive && r.project == project && stale(r, expected_rev, eid) => Outcome::Stale,
                Some(r) if r.alive && r.project == project => {
                    if matches!(queued.op, OpKind::EditExpense(_)) && !self.applied.contains_key(&id) {
                        let sent = from.map(|t| Sent { seen: covers_in_view(&self.tabs[t].view, project), stored: covers_in_view(&self.truth, project) }).or(late);
                        if let Some(sent) = sent {
                            self.send_covers.insert(id, sent);
                        }
                        self.edit_reached(row, id, from.map(|t| (t, entry.seq)));
                    }
                    self.rows.get_mut(&row).expect("the row read above").store(payload.clone());
                    Outcome::Landed(None)
                }
                _ => Outcome::Dropped,
            },
            (Kind::Delete(row), Request::Delete { expected_rev, eid }) => {
                if let Some(add) = entry.after.map(|a| self.final_of(a)).filter(|a| !self.applied.contains_key(a)) {
                    self.fail(format!("(e) the delete {id} of a move ran before its add {add} landed"));
                }
                match self.rows.get(&row).filter(|r| r.alive && r.project == project) {
                    _ if required(expected_rev) => Outcome::RevRequired,
                    Some(r) if stale(r, expected_rev, eid) => Outcome::Stale,
                    Some(_) => {
                        let r = self.rows.get_mut(&row).expect("the row read above");
                        r.alive = false;
                        let expense = r.expense;
                        if entry.after.is_none() {
                            self.deleted_expenses.insert(expense);
                        }
                        self.row_deleters.insert(row, (id, entry.after));
                        Outcome::Landed(None)
                    }
                    None => Outcome::Dropped,
                }
            }
            (Kind::Unaddressed, _) => return Outcome::Retry,
            (Kind::Other, _) => Outcome::Landed(None),
            (_, request) => {
                self.fail(format!("model: the entry {id} reached the server as {request:?}"));
                return Outcome::Retry;
            }
        };
        let deleted = matches!((&outcome, request), (Outcome::Dropped, Request::Delete { .. }));
        if matches!(outcome, Outcome::Landed(_)) || deleted {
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
/// `remove` `entry`: the rows `World::apply` keeps, answered as `write_fresh_rows` maps the routes'
/// answers (`read_answer`, `write_answer`, `created_answer`). A read serves the row as stored, with
/// its `rev` and clear id when the server answering serves them; a row that is gone is a 404, which
/// sends nothing and changes no row; for a remove it is recorded in `World::read_gone` and in
/// `sent_by_new`, and (e) is judged on it. A read
/// can go unanswered. A write, a delete and a creation go through `World::apply`, lost before the
/// server or with their answer lost as `World::send` loses them, and put on the model's wire every
/// id they carry in clear. (c) and the checks of `check_send` are judged at every request. With
/// `capture`, the tab dies with its first request at the server, which applies it later.
struct ModelServer<'a> {
    cell: &'a RefCell<World>,
    tab: usize,
    /// `None` for a look (the original of a move, a copy left behind, a sheet), which sends
    /// nothing and is no replay of any entry.
    entry: Option<&'a Entry>,
    capture: bool,
}

enum Reached {
    Lost,
    Refused,
    Applied(Outcome),
}

const REFUSED_CODE: &str = "MODEL_REFUSED";

impl ModelServer<'_> {
    fn request(&mut self, ids: Vec<Uuid>, served: Option<Uuid>, request: Request) -> Reached {
        let (t, Some(entry)) = (self.tab, self.entry) else { return Reached::Lost };
        let mut w = self.cell.borrow_mut();
        let Some(queued) = entry.op.clone() else { return Reached::Lost };
        if !w.tabs[t].alive {
            return Reached::Lost;
        }
        let id = queued.id;
        let licensed = match &queued.op {
            OpKind::Arrive(_) => arrive_request(&mut w, t, entry),
            _ => true,
        };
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
            w.in_flight.push(Late { entry: entry.clone(), sent, request, current: true, licensed });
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
        let first_time = !w.applied.contains_key(&id) && !w.in_flight.iter().any(|l| l.entry.id == entry.id);
        if entry.creates() && !w.quiet && first_time && w.rng.chance(20) {
            w.gone.insert(queued.op.project_id());
        }
        let before = w.rows.len();
        let target = entry.row().and_then(|n| i32::try_from(n).ok()).filter(|_| matches!(request, Request::Write { .. } | Request::Delete { .. }));
        let held = target.and_then(|n| w.rows.get(&n).filter(|r| r.alive).map(|r| (n, r.pair.clone(), r.rev)));
        let outcome = w.apply(entry, Some(t), None, &request, true);
        w.licensed_creation(entry, &outcome, before, licensed);
        if let (Some((n, pair, rev)), Outcome::Landed(_)) = (held, &outcome) {
            content_check(&mut w, t, entry, &request, n, &pair, rev);
        }
        match &outcome {
            Outcome::Stale => w.reached[STALE] += 1,
            Outcome::RevRequired => w.reached[REQUIRED] += 1,
            _ => {}
        }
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

    /// `write_answer`: `rev` is what a landed write is answered with.
    fn answer(reached: Reached, rev: Option<i64>) -> Answer {
        match reached {
            Reached::Lost | Reached::Applied(Outcome::Retry | Outcome::Refused | Outcome::Park) => Answer::Unreachable,
            Reached::Refused => Answer::Refused { status: 403, code: REFUSED_CODE.into() },
            Reached::Applied(Outcome::Landed(_)) => Answer::Landed { rev },
            Reached::Applied(Outcome::Dropped | Outcome::DeletedSince) => Answer::Gone,
            Reached::Applied(Outcome::Stale) => Answer::Stale,
            Reached::Applied(Outcome::RevRequired) => Answer::Refused { status: 409, code: REV_REQUIRED.into() },
            Reached::Applied(Outcome::Outdated) => Answer::Refused { status: 426, code: CLIENT_OUTDATED.into() },
        }
    }

    /// The `rev` the server answered a landed write of row `at` with: none from a server before
    /// 3.4.1.
    fn rev_after(&self, at: Address) -> Option<i64> {
        let w = self.cell.borrow();
        let Address::Expense { row, .. } = at else { return None };
        w.rows.get(&row).filter(|_| w.answered_by.serves()).map(|r| r.rev)
    }
}

impl Rows for ModelServer<'_> {
    async fn read(&mut self, at: Address) -> Read {
        await_point(self.cell, self.tab);
        let entry = self.entry;
        let mut w = self.cell.borrow_mut();
        let queued = entry.and_then(|e| e.op.clone());
        if entry.is_some() && queued.is_none() {
            return Read::Unreachable;
        }
        if !w.quiet && w.rng.chance(20) {
            return Read::Unreachable;
        }
        let project = match at {
            Address::Expense { project_id, .. } => project_id,
            Address::Project(project_id) => project_id,
        };
        if w.cfg.refusing && project == PROJECTS[2] {
            return Read::Refused { status: 403, code: REFUSED_CODE.into() };
        }
        let Address::Expense { project_id, row } = at else { return Read::Refused { status: 400, code: "MODEL_HAS_NO_PROJECT_ROW".into() } };
        let era = w.answering();
        let one = w.cfg.broken == Broken::RevAlwaysOne;
        let served = w.rows.get(&row).filter(|r| r.alive && r.project == project_id).map(|r| Served { payload: r.pair.clone(), rev: era.serves().then_some(if one { 1 } else { r.rev }), eid: r.client.filter(|_| era.serves()) });
        match served {
            Some(served) => {
                w.reached[SERVED_NO_REV] += usize::from(served.rev.is_none());
                let tab = self.tab;
                if let (Some(_), Some((pair, rev))) = (entry, w.rows.get(&row).map(|r| (r.pair.clone(), r.rev))) {
                    w.served_reads.insert((tab, row), (pair, rev, served.rev));
                }
                if let (None, Some(attempt)) = (entry, w.attempt.as_mut().filter(|a| a.tab == tab && a.row == Some(row))) {
                    attempt.looked_base = opened_row(&served.payload) == attempt.base;
                }
                let race = w.race;
                if !w.quiet && race > 0 && w.rng.chance(race) {
                    w.races(row);
                }
                Read::Row(served)
            }
            None => {
                let tab = self.tab;
                if let Some(attempt) = w.attempt.as_mut().filter(|a| a.tab == tab && a.row == Some(row) && entry.is_none()) {
                    attempt.looked_base = false;
                }
                let (Some(entry), Some(queued)) = (entry, queued) else { return Read::Gone };
                if matches!(queued.op, OpKind::Remove(_)) {
                    w.read_gone.insert(queued.id);
                    if w.tabs[self.tab].alive {
                        let step = w.step;
                        w.sent_by_new.entry(queued.id).or_insert(step);
                        if let Some(add) = entry.after.map(|a| w.final_of(a)).filter(|a| !w.applied.contains_key(a)) {
                            w.fail(format!("(e) the delete {} of a move ran before its add {add} landed", queued.id));
                        }
                    }
                }
                Read::Gone
            }
        }
    }

    async fn write(&mut self, at: Address, out: Outgoing) -> Answer {
        self.cell.borrow_mut().reached[SENT_WRITE] += 1;
        let (served, other) = self.as_served(at, out.eid);
        let ids = out.history.as_ref().and_then(|h| h.eid).into_iter().chain(other).collect();
        let request = Request::Write { payload: out.payload, expected_rev: out.expected_rev, eid: out.eid };
        let legacy = match at {
            Address::Expense { row, .. } => self.cell.borrow().rows.get(&row).is_some_and(|r| opened_row(&r.pair).get("shares").is_none()),
            Address::Project(_) => false,
        };
        let reached = self.request(ids, served, request);
        if legacy && matches!(reached, Reached::Applied(Outcome::Landed(_))) {
            self.cell.borrow_mut().reached[LEGACY_WHOLE] += 1;
        }
        let rev = self.rev_after(at);
        ModelServer::answer(reached, rev)
    }

    async fn delete(&mut self, at: Address, out: Removal) -> Answer {
        self.cell.borrow_mut().reached[SENT_REMOVE] += 1;
        let (served, other) = self.as_served(at, out.eid);
        let ids = out.history.as_ref().and_then(|h| h.eid).into_iter().chain(other).collect();
        let reached = self.request(ids, served, Request::Delete { expected_rev: out.expected_rev, eid: out.eid });
        ModelServer::answer(reached, None)
    }
}

impl Creations for ModelServer<'_> {
    async fn create(&mut self, request: CreatableExpense) -> Created {
        self.cell.borrow_mut().reached[SENT_CREATION] += 1;
        let derived = self.cell.borrow().cfg.broken == Broken::CreationHistoryDerived;
        let history = match (derived, request.client_op_id) {
            (true, Some(id)) => Some(derived_history_id(id, self.entry.map_or(0, |e| e.gen))),
            _ => request.history.as_ref().and_then(|h| h.eid),
        };
        let ids = request.client_op_id.into_iter().chain(history).collect();
        match self.request(ids, None, Request::Create { payload: request.payload.clone() }) {
            Reached::Lost | Reached::Applied(Outcome::Retry | Outcome::Refused | Outcome::Park | Outcome::Stale | Outcome::RevRequired) => Created::Unreachable,
            Reached::Refused => Created::Refused { status: 403, code: REFUSED_CODE.into() },
            Reached::Applied(Outcome::Outdated) => Created::Refused { status: 426, code: CLIENT_OUTDATED.into() },
            Reached::Applied(Outcome::Dropped) => Created::Gone,
            Reached::Applied(Outcome::DeletedSince) => Created::DeletedSince,
            Reached::Applied(Outcome::Landed(row)) => {
                let mut w = self.cell.borrow_mut();
                let n = row.and_then(|r| i32::try_from(r).ok()).unwrap_or_default();
                let serves = w.answered_by.serves();
                let Some((pair, rev, eid)) = w.rows.get(&n).map(|r| (r.pair.clone(), r.rev, r.client)) else { return Created::Unreachable };
                w.reached[CREATED_EDITED] += usize::from(pair != request.payload);
                let expense = shared::Expense {
                    id: n,
                    author_id: None,
                    project_id: request.project_id,
                    created_at: shared::time::DateTime::from_unix_millis(0).expect("the epoch is a date"),
                    payload: pair,
                    eid: eid.filter(|_| serves),
                    rev: serves.then_some(rev),
                };
                Created::Landed(ExpenseWithPayments { expense, payments: Vec::new() })
            }
        }
    }
}

impl Listing for ModelServer<'_> {
    /// `get_expenses_by_project_id`: every row of the project as stored, with its `rev` and clear
    /// id from a server of 3.4.1 (`expenses_repository.rs`, `row_to_expense`); a project gone is
    /// a 404 `PROJECT_NOT_FOUND`.
    async fn list(&mut self, project_id: Uuid) -> Listed {
        await_point(self.cell, self.tab);
        let mut w = self.cell.borrow_mut();
        let tab = self.tab;
        if let Some(attempt) = w.attempt.as_mut().filter(|a| a.tab == tab) {
            attempt.listed = true;
        }
        if !w.quiet && w.rng.chance(20) {
            return Listed::Unreachable;
        }
        if w.cfg.refusing && project_id == PROJECTS[2] {
            return Listed::Refused { status: 403, code: REFUSED_CODE.into() };
        }
        if w.gone.contains(&project_id) {
            return Listed::Gone;
        }
        let era = w.answering();
        let rows = w.rows.iter().filter(|(_, r)| r.alive && r.project == project_id).map(|(n, r)| shared::Expense {
            id: *n,
            author_id: None,
            project_id,
            created_at: shared::time::DateTime::from_unix_millis(0).expect("the epoch is a date"),
            payload: r.pair.clone(),
            eid: r.client.filter(|_| era.serves()),
            rev: era.serves().then_some(r.rev),
        });
        Listed::Rows(rows.collect())
    }
}

/// The queue as tab `t`'s build reads its view now, with no storage call.
fn view_snapshot(w: &World, t: usize) -> Snapshot {
    let mut store = MemStore::new();
    store.map = w.tabs[t].view.clone();
    Snapshot::read_as(w.tabs[t].build, &mut store)
}

/// What a request for the `arrive` `entry` from tab `t` must satisfy as it leaves: (s), (r)'s
/// first half and (u). Whether it is licensed for (t).
fn arrive_request(w: &mut World, t: usize, entry: &Entry) -> bool {
    let id = entry.id.unwrap_or_default();
    if !w.tabs[t].whole() {
        w.fail(format!("(s) tab {t}, of a build before 3.5.0, sent the arrive {id}"));
    }
    let stored = w.tabs[t].view.contains_key(&format!("{PREFIX}a.{id}"));
    let snap = view_snapshot(w, t);
    let read = snap.entries().into_iter().find(|e| e.id == Some(id));
    let live = read.as_ref().is_some_and(|e| e.key == entry.key && e.gen == entry.gen && e.status == Status::Ready && e.moving.is_some_and(|m| m.remove == MoveOf::Live && m.committed));
    if !(stored && live) {
        w.fail(format!("(r) tab {t} sent the arrive {id} after a read of its storage that held its a key {stored}, the arrive live and ready at that version with its remove live {live}"));
    }
    let attempt = w.attempt.as_ref().filter(|a| a.tab == t && a.copy == id);
    let (looked, listed) = attempt.map_or((false, false), |a| (a.looked_base, a.listed));
    let ended = view_snapshot(w, t).entries().into_iter().find(|e| e.id == Some(id)).and_then(|e| e.moving).is_some_and(|m| m.remove == MoveOf::Ended);
    if ended && !(stored && listed) {
        w.fail(format!("(u) tab {t} sent the arrive {id} after its remove ended, committed {stored}, its project listed {listed}"));
    }
    looked || stored
}

/// (w), at a write or a delete of the real sender that landed on row `n`, which held `pair` at
/// `rev` just before. A request naming `expected_rev`, answered by a server of 3.4.1, landed on the
/// row exactly as the sender's own read in this attempt served it, pair and `rev` (a server before
/// 3.4.1 checks nothing, and a request read from one names no `expected_rev`: SPEC 15.9.3). And
/// that read, which the request is built on: for a delete, it served the payload the entry holds as
/// `base`, which a choice takes from the row its sheet read; for a delete or a write of a row of the
/// old format, written whole, that payload and either the very pair held as `base` or a served
/// `rev` equal to its `base_rev` (SPEC 15.9.5).
fn content_check(w: &mut World, t: usize, entry: &Entry, request: &Request, n: i32, pair: &EncryptedPair, rev: i64) {
    let id = entry.id.unwrap_or_default();
    let read = w.served_reads.get(&(t, n)).cloned();
    let checked = matches!(request, Request::Write { expected_rev: Some(_), .. } | Request::Delete { expected_rev: Some(_), .. }) && w.answered_by.serves();
    if checked && read.as_ref().is_none_or(|(p, r, _)| p != pair || *r != rev) {
        let what = format!("(w) tab {t} landed generation {} of {id} on row {n} at rev {rev}, which its read served as {:?}, the same pair {}, {}", entry.gen, read.as_ref().map(|(_, r, _)| *r), read.as_ref().is_some_and(|(p, _, _)| p == pair), worded_request(request));
        w.fail(what);
    }
    let (base, base_rev) = match entry.op.as_ref().map(|q| &q.op) {
        Some(OpKind::Remove(r)) => (r.base.clone(), r.base_rev),
        Some(OpKind::Write(o)) => (o.base.clone(), o.base_rev),
        _ => (None, None),
    };
    let Some((seen, _, served_rev)) = read else {
        let what = format!("(w) tab {t} landed generation {} of {id} on row {n} with no read of it in this attempt", entry.gen);
        w.fail(what);
        return;
    };
    let legacy = opened_row(&seen).get("shares").is_none();
    let same_payload = base.as_ref().is_some_and(|b| opened_row(b) == opened_row(&seen));
    let as_seen = base.as_ref() == Some(&seen) || (base_rev.is_some() && base_rev == served_rev);
    let wrong = match (request, legacy) {
        (Request::Delete { .. }, false) => !same_payload,
        (_, true) => !(same_payload && as_seen),
        _ => false,
    };
    if wrong {
        let what = format!("(w) tab {t} landed generation {} of {id} on row {n} after a read of it, the old format {legacy}, whose payload is the base's {same_payload}, its pair the base's or its served rev the base_rev {as_seen}; {}, the server {:?}", entry.gen, worded_request(request), w.answered_by);
        w.fail(what);
    }
}

fn worded_request(request: &Request) -> String {
    match request {
        Request::Write { expected_rev, .. } => format!("a write naming expected_rev {expected_rev:?}"),
        Request::Delete { expected_rev, .. } => format!("a delete naming expected_rev {expected_rev:?}"),
        _ => String::new(),
    }
}

/// A row's payload, opened under `MODEL_KEY`.
fn opened_row(pair: &EncryptedPair) -> Value {
    crate::crypto::decrypt(&MODEL_KEY, pair).ok().and_then(|plain| serde_json::from_str::<Value>(&plain).ok()).unwrap_or(Value::Null)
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

/// Whether the park of `id` at `gen` was written, by this tab or another one that met the same
/// answer while this one sent: its `v` key, or an `l`, `x` or `s` key that ended it since, in
/// storage or in the view of any tab, where its own writes go at once.
fn park_written(w: &World, id: Uuid, gen: i64) -> bool {
    let markers = ["l", "x", "s"].map(|kind| format!("{PREFIX}{kind}.{id}.{gen}"));
    let versions = format!("{PREFIX}v.{id}.");
    let at_gen = |v: &String| serde_json::from_str::<Value>(v).ok().and_then(|v| v["gen"].as_i64()) == Some(gen);
    std::iter::once(&w.truth).chain(w.tabs.iter().map(|tab| &tab.view)).any(|keys| markers.iter().any(|m| keys.contains_key(m)) || keys.iter().any(|(k, v)| k.starts_with(&versions) && at_gen(v)))
}

/// A `write` or a `remove` a tab of 3.4.1 sends through the real sender.
fn sent_for_real(entry: &Entry) -> bool {
    matches!(entry.op.as_ref().map(|q| &q.op), Some(OpKind::Write(_) | OpKind::Remove(_)))
}

/// What the drain of 3.4.1 does after a `write` or a `remove` was sent, as `queue_replay::drain`
/// does: go on, stop, or put the entry aside for the rest of the replay, its project's entries
/// behind it, and go on (`Later::Stale`: `refused_now`, `waited`).
#[derive(PartialEq)]
enum Drained {
    Next,
    Stop,
    Aside,
}

/// The drain of 3.4.1 for a `write` or a `remove`, as `queue_replay::drain` takes it: the real
/// sender, storage read again before each request, then the real `settle`.
fn send_for_real(cell: &RefCell<World>, t: usize, entry: &Entry) -> Drained {
    let (Some(queued), Some(_)) = (entry.op.clone(), entry.id) else { return Drained::Stop };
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
    let mut server = ModelServer { cell, tab: t, entry: Some(entry), capture };
    let step = now(send(&mut server, &KeySealer(&MODEL_KEY), build, entry, &queued, &history, recheck));
    if capture {
        die(&mut cell.borrow_mut(), t);
        return Drained::Stop;
    }
    if !cell.borrow().tabs[t].alive {
        return Drained::Stop;
    }
    settled_send(cell, t, entry, &queued, step)
}

/// What the drain writes for the step a request came to, through the real `settle`, and whether it
/// goes on (`queue_replay::drain`, its arm for a `write`, a `remove` and an `arrive` sent).
fn settled_send(cell: &RefCell<World>, t: usize, entry: &Entry, queued: &QueuedOp, step: Step) -> Drained {
    let Some(id) = entry.id else { return Drained::Stop };
    let build = cell.borrow().tabs[t].build;
    {
        let mut w = cell.borrow_mut();
        match &step {
            Step::Parked(Parked::Fresh(Park::NoBase { .. })) => w.reached[NO_BASE] += 1,
            Step::Refused(Refusal::Legacy) => w.reached[LEGACY_REFUSED] += 1,
            Step::Later(Later::Stale) => w.reached[STALE_ASIDE] += 1,
            Step::Later(Later::RevRequired) => w.reached[REV_LATER] += 1,
            Step::Landed { sent: false, .. } if matches!(queued.op, OpKind::Write(_)) => w.reached[ALREADY_THERE] += 1,
            _ => {}
        }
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
    if (reasoned || gone) && !park_written(&w, id, parked.1) {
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
            Drained::Next
        }
        Settled::Parked => {
            let again = usize::from(entry.gen > 0);
            if entry.whole_move() {
                w.reached[MOVE_PARKED_AFTER] += 1;
            }
            match &step {
                Step::Parked(Parked::Fresh(Park::Conflict(_))) => {
                    w.reached[CONFLICT] += 1;
                    w.reached[AGAIN] += again;
                }
                Step::Parked(Parked::Fresh(Park::ChangedSinceRemoved(_))) => {
                    w.reached[CHANGED_SINCE_REMOVED] += 1;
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
            Drained::Next
        }
        Settled::Moot | Settled::Kept if !matches!(step, Step::Later(_) | Step::Refused(_)) => Drained::Next,
        Settled::Kept if step == Step::Later(Later::Stale) => Drained::Aside,
        Settled::Rejected | Settled::Kept if !matches!(step, Step::Later(_)) => {
            w.tabs[t].refused.insert(id);
            w.refused_ever.insert(id);
            Drained::Next
        }
        Settled::Moot | Settled::Kept | Settled::Rejected | Settled::Storage => Drained::Stop,
    }
}

/// The drain of 3.5.0 for a move's `arrive`, as `queue_replay::arrive_step` takes it (private
/// there, so re-coded from its public parts): the live `remove` it names, prepared as
/// `write_fresh` takes it; the real `send_arrive`, with the real `commit` and `before_arrive` on
/// this tab's storage; then what `settled_arrival` writes for each `Arrival`, through the real
/// `park_move`, `park_copy` and `leave_unsent`, or `settle` for a request sent.
fn arrive_for_real(cell: &RefCell<World>, t: usize, entry: &Entry, snap: &Snapshot, moving: Moving) -> Drained {
    let (Some(queued), Some(id)) = (entry.op.clone(), entry.id) else { return Drained::Stop };
    let (capture, broken, build) = {
        let mut w = cell.borrow_mut();
        let build = if w.cfg.broken == Broken::OldSendsArrive { Build::V350 } else { w.tabs[t].build };
        (!w.quiet && w.rng.chance(15), w.cfg.broken, build)
    };
    let remove = snap.entries().into_iter().find(|e| e.id == Some(moving.of) && moving.remove == MoveOf::Live);
    let prepared = remove.as_ref().and_then(|r| fresh_entry(moving.of, r.gen, &r.op.as_ref()?.op).ok());
    let base = remove.as_ref().and_then(|r| match &r.op.as_ref()?.op {
        OpKind::Remove(op) => op.base.as_ref().map(opened_row),
        _ => None,
    });
    cell.borrow_mut().attempt = Some(Attempt { tab: t, copy: id, row: prepared.as_ref().and_then(|p| p.row), base: base.unwrap_or(Value::Null), looked_base: false, listed: false });
    if let (Broken::CommitBeforeLook, Some(r)) = (broken, remove.as_ref()) {
        commit_copy(&mut TabStore { world: cell, tab: t }, build, entry, r);
    }
    let commit = || match (broken, remove.as_ref()) {
        (Broken::SentUncommitted, Some(_)) => Committed::Done,
        (_, Some(r)) => commit_copy(&mut TabStore { world: cell, tab: t }, build, entry, r),
        (_, None) => Committed::Moot,
    };
    let recheck = || match broken {
        Broken::SentUncommitted => Recheck::Send,
        _ => before_arrive(&mut TabStore { world: cell, tab: t }, build, entry),
    };
    if broken == Broken::EndedSentUnlisted && moving.remove == MoveOf::Ended && moving.committed {
        let write = WriteOp { project_id: queued.op.project_id(), slot: Slot::Expense, eid: Some(id), row: None, base_rev: None, base: None, intent: match &queued.op {
            OpKind::Arrive(a) => a.intent.clone(),
            _ => return Drained::Stop,
        } };
        let history = History { actor: Some(1), summary: worded };
        if let Ok(request) = super::queue_send::creation_request(id, &write, &KeySealer(&MODEL_KEY), &history) {
            let mut target = ModelServer { cell, tab: t, entry: Some(entry), capture: false };
            let created = now(target.create(request));
            cell.borrow_mut().attempt = None;
            let step = match created {
                super::queue_send::Created::Landed(c) => Step::Landed { sent: true, created: Some(c) },
                _ => Step::Later(Later::Unreachable),
            };
            return settled_send(cell, t, entry, &queued, step);
        }
    }
    let history = History { actor: Some(1), summary: worded };
    let mut target = ModelServer { cell, tab: t, entry: Some(entry), capture };
    let sealer = KeySealer(&MODEL_KEY);
    let arrival = match &prepared {
        Some(fresh) => {
            let mut rows = ModelServer { cell, tab: t, entry: None, capture: false };
            now(send_arrive(Some((&mut rows, &sealer, fresh)), &mut target, &sealer, build, entry, &queued, &history, commit, recheck))
        }
        None => now(send_arrive(None::<(&mut ModelServer, &KeySealer, &super::write_fresh::Entry)>, &mut target, &sealer, build, entry, &queued, &history, commit, recheck)),
    };
    let looked_base = cell.borrow_mut().attempt.take().is_some_and(|a| a.looked_base);
    if capture {
        die(&mut cell.borrow_mut(), t);
        return Drained::Stop;
    }
    if !cell.borrow().tabs[t].alive {
        return Drained::Stop;
    }
    let rid = cell.borrow_mut().uuid();
    let mut store = TabStore { world: cell, tab: t };
    match arrival {
        Arrival::Sent(step) => settled_send(cell, t, entry, &queued, step),
        Arrival::Later(Later::Stale) | Arrival::Unknown => Drained::Aside,
        Arrival::Later(_) | Arrival::Storage => Drained::Stop,
        Arrival::CopyRefused(refusal) => settled_send(cell, t, entry, &queued, Step::Refused(refusal)),
        Arrival::Moot => Drained::Next,
        Arrival::ParkMove => {
            let Some((r, remove_id)) = remove.as_ref().and_then(|r| Some((r, r.id?))) else { return Drained::Next };
            match park_move(&mut store, build, r, rid) {
                Settled::Parked => {
                    let mut w = cell.borrow_mut();
                    if !looked_base {
                        w.park_reasons.insert((remove_id, r.gen + 1));
                    }
                    w.reached[MOVE_PARKED_BEFORE] += 1;
                    Drained::Next
                }
                Settled::Storage => Drained::Stop,
                Settled::Rejected => {
                    let mut w = cell.borrow_mut();
                    w.tabs[t].refused.insert(remove_id);
                    w.refused_ever.insert(remove_id);
                    Drained::Next
                }
                _ => Drained::Next,
            }
        }
        Arrival::ParkCopy(gone) => match park_copy(&mut store, build, entry, gone, rid) {
            Settled::Parked => {
                let mut w = cell.borrow_mut();
                w.park_reasons.insert((id, entry.gen + 1));
                w.gone_parks.insert((id, entry.gen + 1));
                w.reached[ORIGINAL_GONE] += usize::from(gone == Gone::Row);
                Drained::Next
            }
            Settled::Storage => Drained::Stop,
            _ => Drained::Next,
        },
        Arrival::NotFound => match leave_unsent(&mut store, build, entry) {
            true => Drained::Next,
            false => Drained::Stop,
        },
        Arrival::RemoveRefused(_) => {
            let mut w = cell.borrow_mut();
            w.tabs[t].refused.insert(moving.of);
            w.refused_ever.insert(moving.of);
            Drained::Next
        }
    }
}

/// U3 in the drain of 3.5.0, as `queue_replay::undo_step` takes it (private there): with both
/// projects' keys held, the real `look_left_behind`, then the real `undo_copy` with R' built as
/// `copy_remove` builds it (the copy as listed, through `queue_choice::copy_removal`), or the
/// real `drop_arrived`. The time is this tab's clock, against the same two minutes
/// (`project_create::SETTLED_AFTER_MS`).
fn undo_for_real(cell: &RefCell<World>, t: usize, left: &LeftBehind) {
    let (held, build) = {
        let w = cell.borrow();
        (w.held(t), w.tabs[t].build)
    };
    if !held.contains(&left.from) || !held.contains(&left.into) {
        return;
    }
    let mut store = TabStore { world: cell, tab: t };
    let now_ms = store.now_ms();
    let mut origin = ModelServer { cell, tab: t, entry: None, capture: false };
    let mut target = ModelServer { cell, tab: t, entry: None, capture: false };
    let looked = now(look_left_behind(&mut origin, &mut target, left, now_ms, super::project_create::SETTLED_AFTER_MS));
    let state = undo_state(&cell.borrow(), t, left);
    match looked {
        UndoLook::Undo(copy) => {
            let Some(raw) = copy_remove(cell, left, &copy) else { return };
            let broken = cell.borrow().cfg.broken;
            let undone = match broken {
                Broken::UndoTwice => {
                    let _ = undo_copy(&mut store, build, left.copy, &raw);
                    let again = copy_remove(cell, left, &copy).unwrap_or(Value::Null);
                    super::queue_store::write_change_as(build, &mut store, &[again]);
                    Undone::Queued
                }
                _ => undo_copy(&mut store, build, left.copy, &raw),
            };
            let id = raw["id"].as_str().and_then(|s| Uuid::parse_str(s).ok()).unwrap_or_default();
            if undone == Undone::Queued && cell.borrow().written(&format!("{PREFIX}e.{id}")) {
                let mut w = cell.borrow_mut();
                let step = w.step;
                w.made.push(Made { id, step, project: left.into, after: None, of: None });
                let covers = covers_in_view(&w.tabs[t].view, left.into);
                w.covers_seen.insert(id, covers);
                *w.undone.entry(left.copy).or_insert(0) += 1;
                let queued_now = queued_removals(&w, t, left);
                if queued_now > 1 {
                    w.fail(format!("(v) tab {t} left {queued_now} removals of the copy {} queued", left.copy));
                }
                w.reached[UNDO_QUEUED] += 1;
                if !state.holds() {
                    w.fail(format!("(v) tab {t} queued the removal of the copy {} while {}", left.copy, state.why()));
                }
            }
        }
        UndoLook::Drop if cell.borrow().cfg.broken == Broken::UndoAtAnyRev && state.copy_found && state.original => {
            let row = cell.borrow().rows.iter().find(|(_, r)| r.alive && r.project == left.into && r.client == Some(left.copy)).map(|(n, r)| (*n, r.pair.clone(), r.rev));
            if let Some((n, pair, rev)) = row {
                let copy = shared::Expense { id: n, author_id: None, project_id: left.into, created_at: shared::time::DateTime::from_unix_millis(0).expect("the epoch is a date"), payload: pair, eid: Some(left.copy), rev: Some(rev) };
                if let Some(raw) = copy_remove(cell, left, &copy) {
                    let id = raw["id"].as_str().and_then(|s| Uuid::parse_str(s).ok()).unwrap_or_default();
                    if undo_copy(&mut store, build, left.copy, &raw) == Undone::Queued && cell.borrow().written(&format!("{PREFIX}e.{id}")) {
                        let mut w = cell.borrow_mut();
                        let step = w.step;
                        w.made.push(Made { id, step, project: left.into, after: None, of: None });
                let covers = covers_in_view(&w.tabs[t].view, left.into);
                w.covers_seen.insert(id, covers);
                        if !state.holds() {
                            w.fail(format!("(v) tab {t} queued the removal of the copy {} while {}", left.copy, state.why()));
                        }
                    }
                }
            }
        }
        UndoLook::Drop => {
            drop_arrived(&mut store, left.copy);
            let mut w = cell.borrow_mut();
            w.reached[state.declined()] += 1;
            if state.holds() && w.cfg.broken != Broken::UndoTwice {
                w.fail(format!("(v) tab {t} dropped the a key of the copy {} although every condition of the undo held", left.copy));
            }
        }
        UndoLook::Keep => cell.borrow_mut().reached[UNDO_KEPT] += 1,
    }
}

/// (v) once every write has arrived: an `a` key still stored that names its move whole, both
/// projects held, read by a tab of 3.5.0, whose undo conditions all hold, was never undone.
fn check_undone(w: &mut World) {
    let Some(t) = (0..w.tabs.len()).find(|&t| w.tabs[t].old.is_none()).filter(|&t| w.tabs[t].whole()) else { return };
    w.tabs[t].view = w.truth.clone();
    let lefts = commits_in_view(w, t);
    for left in lefts {
        let state = undo_state(w, t, &left);
        if state.holds() {
            w.fail(format!("(v) the copy {} is left behind, every condition of its undo holding, with no removal of it queued or sent", left.copy));
        }
    }
}

/// The `a` keys in tab `t`'s view that hold `of`, `from` and `row`, both projects held by the tab.
fn commits_in_view(w: &World, t: usize) -> Vec<LeftBehind> {
    let held = w.held(t);
    let uuid = |v: &Value, k: &str| v[k].as_str().and_then(|s| Uuid::parse_str(s).ok());
    w.tabs[t]
        .view
        .iter()
        .filter_map(|(k, v)| {
            let copy = Uuid::parse_str(k.strip_prefix(&format!("{PREFIX}a."))?).ok()?;
            let v: Value = serde_json::from_str(v).ok()?;
            Some(LeftBehind { copy, remove: uuid(&v, "of")?, from: uuid(&v, "from")?, row: v["row"].as_i64()?, into: uuid(&v, "project")?, copy_end: super::queue_store::CopyEnd::Landed })
        })
        .filter(|l| held.contains(&l.from) && held.contains(&l.into))
        .collect()
}

/// (v) at the end of a replay that ran until nothing was left to send: every copy the model judges
/// left behind from tab `t`'s view as the replay last read storage (a key that reached it since is
/// the next replay's) (its `a` key, the `remove` ended by its `x` with no
/// `l`, the `arrive` ended by an `l` or an `x` key, no `p` key since, no live entry on the
/// original or the copy) was looked at in that replay.
fn check_looked(w: &mut World, t: usize, looked: &HashSet<Uuid>) {
    for left in commits_in_view(w, t) {
        let state = undo_state(w, t, &left);
        let view = &w.tabs[t].view;
        let ended = ["l", "x"].iter().any(|kind| view.keys().any(|k| k.starts_with(&format!("{PREFIX}{kind}.{}.", left.copy))));
        if ended && state.remove_ended && !state.forgotten && !state.entry_on_either && !looked.contains(&left.copy) {
            w.fail(format!("(v) tab {t} ended a replay without looking at the copy {} left behind", left.copy));
        }
    }
}

/// The removals of the copy `left` queued in tab `t`'s view: live `remove` entries of its project
/// naming the copy's id as `eid`.
fn queued_removals(w: &World, t: usize, left: &LeftBehind) -> usize {
    view_snapshot(w, t).entries().iter().filter(|e| e.project == Some(left.into) && matches!(e.op.as_ref().map(|q| &q.op), Some(OpKind::Remove(r)) if r.eid == Some(left.copy))).count()
}

/// R' of a copy left behind, as `queue_replay::copy_remove` builds it: the copy as listed, its
/// label the copy's name, through `queue_choice::copy_removal`.
fn copy_remove(cell: &RefCell<World>, left: &LeftBehind, copy: &shared::Expense) -> Option<Value> {
    let payload = super::queue_choice::opened(&KeySealer(&MODEL_KEY), Slot::Expense, &copy.payload)?;
    let name = payload.get("name").and_then(Value::as_str).unwrap_or_default().to_string();
    let seen = super::write_fresh::Seen { pair: copy.payload.clone(), payload, rev: copy.rev, eid: copy.eid };
    let op = super::queue_choice::copy_removal(left.into, i64::from(copy.id), &seen);
    let id = cell.borrow_mut().uuid();
    let queued = QueuedOp { id, label: String::new(), sealed_label: crate::crypto::encrypt_json(&MODEL_KEY, &name).ok(), op, after: None, queued_at: Some(1) };
    serde_json::to_value(queued).ok()
}

/// (v), judged by the model on its own, independently of `left_behind` and `look_left_behind`: the
/// copy in its project at `rev` 1 and that project not gone (its list a 404), the original alive
/// in its own, and in the tab's view the move's `remove` ended by its `x` key with no `l` key, no
/// `p` key of either project at or after the commit, and no live entry on the original or on the
/// copy, by its id as `eid` or by the row its `l` key says it landed as.
struct UndoState {
    copy_at_one: bool,
    copy_found: bool,
    original: bool,
    remove_ended: bool,
    forgotten: bool,
    entry_on_either: bool,
}

impl UndoState {
    fn holds(&self) -> bool {
        self.copy_at_one && self.original && self.remove_ended && !self.forgotten && !self.entry_on_either
    }

    fn why(&self) -> String {
        format!("copy at rev 1 {}, original in its project {}, remove ended by x {}, a p key since {}, a live entry on either {}", self.copy_at_one, self.original, self.remove_ended, self.forgotten, self.entry_on_either)
    }

    fn declined(&self) -> usize {
        match (self.original, self.copy_found, self.copy_at_one) {
            (false, _, _) => UNDO_ORIGINAL_GONE,
            (true, true, false) => UNDO_COPY_CHANGED,
            (true, false, _) => UNDO_COPY_GONE,
            _ => UNDO_OTHER,
        }
    }
}

fn undo_state(w: &World, t: usize, left: &LeftBehind) -> UndoState {
    let view = &w.tabs[t].view;
    let copy_row = w.rows.values().find(|r| r.alive && r.project == left.into && r.client == Some(left.copy) && !w.gone.contains(&left.into));
    let original = w.rows.iter().any(|(n, r)| i64::from(*n) == left.row && r.alive && r.project == left.from);
    let has = |kind: &str, id: Uuid| view.keys().any(|k| k.starts_with(&format!("{PREFIX}{kind}.{id}.")));
    let remove_ended = has("x", left.remove) && !has("l", left.remove);
    let a_seq = view.get(&format!("{PREFIX}a.{}", left.copy)).and_then(|v| serde_json::from_str::<Value>(v).ok()).and_then(|v| v["seq"].as_i64()).unwrap_or(i64::MAX);
    let forgotten = [left.from, left.into].iter().any(|p| covers_in_view(view, *p).iter().any(|at| *at >= a_seq && !view.contains_key(&format!("{PREFIX}z.{at}"))));
    let entries = view_snapshot(w, t).entries();
    let landed_as = view.iter().filter(|(k, _)| k.starts_with(&format!("{PREFIX}l.{}.", left.copy))).find_map(|(_, v)| serde_json::from_str::<Value>(v).ok()?["row"].as_i64());
    let on_copy = |e: &Entry| e.project == Some(left.into) && (e.raw()["op"]["eid"].as_str() == Some(&left.copy.to_string()) || (landed_as.is_some() && e.row() == landed_as));
    let entry_on_either = entries.iter().any(|e| (e.project == Some(left.from) && e.row() == Some(left.row)) || on_copy(e) || e.id == Some(left.copy));
    UndoState { copy_at_one: copy_row.is_some_and(|r| r.rev == 1), copy_found: copy_row.is_some(), original, remove_ended, forgotten, entry_on_either }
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
        if w.cfg.new_tabs > 0 && w.rng.chance(MEMBER_AT_A_CALL) {
            w.other_member(None);
        }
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
            Broken::OldSendsArrive if w.tabs[store.tab].new_build() => Build::V350,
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
        if let Some(copy) = key.strip_prefix(&format!("{PREFIX}a.")).and_then(|c| Uuid::parse_str(c).ok()) {
            committed_here(&mut w, self.tab, copy, key);
        }
        if key.starts_with(&format!("{PREFIX}v.")) && value.contains("\"arrive\"") && !w.tabs[self.tab].whole() {
            let t = self.tab;
            w.fail(format!("(s) tab {t}, of a build before 3.5.0, wrote a version of an arrive under {key}"));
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
                let versions = format!("{PREFIX}v.{id}.");
                if !w.tabs[self.tab].view.keys().any(|k| k.strip_prefix(&versions).and_then(|g| g.parse::<i64>().ok()).is_some_and(|g| g > gen)) {
                    w.x_unaware.insert((id, gen));
                }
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

/// What a form seals when its user edits the row as `base` holds it: the same payload, every key
/// kept (W2), its name changed and its shares in the payload, as an edit writes them.
fn edited(base: &EncryptedPair, id: Uuid) -> EncryptedPair {
    let mut payload = opened_row(base);
    if !payload.is_object() {
        payload = expense_payload("seen", None);
    }
    payload["name"] = json!(format!("e-{id}"));
    if payload.get("shares").is_none() {
        payload["shares"] = expense_payload("", None)["shares"].clone();
    }
    sealed(&payload)
}

fn edit_op(id: Uuid, project: Uuid, row: i32, payload: EncryptedPair) -> Value {
    let edit = shared::EditableExpense { id: row, project_id: project, author_id: None, payload, payers: vec![], debtors: vec![], history: None, eid: None, expected_rev: None };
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
        OpKind::AddExpense(_) | OpKind::Arrive(_) => Kind::Create,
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
    let keep = chosen_op(&live, &pair(), Some(2)).or_else(|| match &queued.op {
        OpKind::Write(w) => Some(OpKind::Write(WriteOp { base_rev: Some(2), base: Some(pair()), ..w.clone() })),
        _ => None,
    });
    let ops = [Some(queued.op.clone()), keep, Some(creation)];
    ops.into_iter().flatten().find_map(|op| {
        let (mut store, snap) = copy();
        write_version(&mut store, &snap, &live, &op, None, Uuid::from_u128(0x0c40_1ce0)).then(|| format!("write_version accepts a choice {op:?} on generation {} of {id} ({:?}), which an entry names in after", live.gen, live.status))
    })
}

/// A change as 3.4.1 queues it: what the user meant, as a `write` or a `remove`, an edit or a
/// remove naming the row by the clear id it was served with, the payload the form started from as
/// `base` and its `rev`, when served, as `base_rev` (`queue_intent::edit_of`, `removal_of`).
fn as_3_4_1(raw: &Value, copy: Option<&Cached>) -> Value {
    let mut out = raw.clone();
    let (id, project) = (raw["id"].clone(), raw["op"]["projectId"].clone());
    let row = raw["op"]["id"].clone();
    let intent = raw["op"]["payload"].clone();
    let (eid, base_rev, base) = match copy {
        Some(c) => (json!(c.eid), json!(c.rev.filter(|rev| *rev >= 1)), json!(c.pair)),
        None => (Value::Null, Value::Null, Value::Null),
    };
    out["op"] = match raw["op"]["type"].as_str() {
        Some("add_expense") => json!({ "type": "write", "project_id": project, "slot": "expense", "eid": id, "row": null, "base_rev": null, "base": null, "intent": intent }),
        Some("edit_expense") => json!({ "type": "write", "project_id": project, "slot": "expense", "eid": eid, "row": row, "base_rev": base_rev, "base": base, "intent": intent }),
        Some("delete_expense") => json!({ "type": "remove", "project_id": project, "slot": "expense", "eid": eid, "row": row, "base_rev": base_rev, "base": base }),
        _ => return out,
    };
    out
}

/// A move as 3.5.0 queues it (`queue_intent::move_of`): the `remove` naming the copy in `after`,
/// then the copy as an `arrive` naming that `remove` in `of`, built from the form's `add_expense`.
fn whole_move(made: Vec<(Value, Uuid, Option<Uuid>, Option<Cached>)>, add: Value) -> Vec<(Value, Uuid, Option<Uuid>, Option<Cached>)> {
    let (Some(remove), Ok(add)) = (made.first().and_then(|(r, _, _, _)| serde_json::from_value::<QueuedOp>(r.clone()).ok()), serde_json::from_value::<QueuedOp>(add)) else { return made };
    let ops = super::queue_intent::move_of(Build::V350, remove, add);
    made.into_iter().zip(ops).map(|((_, project, after, copy), op)| (serde_json::to_value(op).unwrap_or(Value::Null), project, after, copy)).collect()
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

/// "Keep mine": the next version with the row its sheet read as `base`, and that read's `rev` as
/// `base_rev` (`queue_choice::chosen_op` of `write_fresh::adopt`). A creation has no choice but
/// its discard.
fn chosen_op(entry: &Entry, base: &EncryptedPair, base_rev: Option<i64>) -> Option<OpKind> {
    if entry.creates() {
        return None;
    }
    Some(match &entry.op.as_ref()?.op {
        OpKind::Write(w) => OpKind::Write(WriteOp { base_rev, base: Some(base.clone()), ..w.clone() }),
        OpKind::Remove(r) => OpKind::Remove(RemoveOp { base_rev, base: Some(base.clone()), ..r.clone() }),
        _ => return None,
    })
}

/// The row `entry` names as the server serves it now, for a sheet: a row that is gone as it was
/// last, which "keep mine" sends to a 404 again.
fn served_now(w: &mut World, entry: &Entry) -> (EncryptedPair, Option<i64>) {
    let era = w.answering();
    let row = entry.row().and_then(|r| i32::try_from(r).ok());
    match row.and_then(|n| w.rows.get(&n)) {
        Some(r) => (r.pair.clone(), era.serves().then_some(r.rev)),
        None => (pair(), None),
    }
}

/// What the user does in a tab: a list of entries the handler writes, those naming others first,
/// each with its project, what it names in `after` and the row it is based on as the tab's copy
/// of the page holds it, and the move it makes, if any.
type Changes = (Vec<(Value, Uuid, Option<Uuid>, Option<Cached>)>, Option<Move>);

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
        let copy = w.copy_of(1).expect("row 1");
        return (vec![(edit_op(id, PROJECTS[0], 1, edited(&copy.pair, id)), PROJECTS[0], None, Some(copy))], None);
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
        0..=3 => (vec![(add_op(id, project), project, None, None)], None),
        4..=5 if !rows.is_empty() => {
            let row = rows[w.rng.below(rows.len())];
            let copy = w.copy_of(row).expect("a row of the project");
            (vec![(edit_op(id, project, row, edited(&copy.pair, id)), project, None, Some(copy))], None)
        }
        6 if !rows.is_empty() => {
            let row = rows[w.rng.below(rows.len())];
            let copy = w.copy_of(row);
            (vec![(delete_op(id, project, row, None), project, None, copy)], None)
        }
        _ => {
            let others: Vec<Uuid> = held.iter().copied().filter(|p| *p != project).collect();
            let alive: Vec<i32> = w.rows.iter().filter(|(_, r)| r.project == project && r.alive).map(|(n, _)| *n).collect();
            if others.is_empty() || alive.is_empty() {
                return (vec![(add_op(id, project), project, None, None)], None);
            }
            let to = others[w.rng.below(others.len())];
            let row = alive[w.rng.below(alive.len())];
            let add = w.uuid();
            let expense = w.rows[&row].expense;
            let step = w.step;
            let copy = w.copy_of(row);
            let entries = vec![(delete_op(id, project, row, Some(add)), project, Some(add), copy), (add_op(add, to), to, None, None)];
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
                let add = made.get(1).map(|(r, _, _, _)| r.clone()).filter(|_| moved.is_some());
                made = made.into_iter().map(|(r, project, after, copy)| (as_3_4_1(&r, copy.as_ref()), project, after, None)).collect();
                if let (true, Some(add)) = (w.tabs[t].whole(), add) {
                    made = whole_move(made, add);
                    w.reached[WHOLE_QUEUED] += 1;
                }
                if w.rng.chance(250) {
                    let id = w.uuid();
                    if let Some((r, project, after)) = of_a_queued_creation(&mut w, t, id) {
                        made = vec![(r, project, after, None)];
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
                made.iter().all(|(_, p, _, _)| device.contains(p))
            };
            let raws: Vec<Value> = made.iter().map(|(r, _, _, _)| r.clone()).collect();
            let r0 = cell.borrow().tabs[t].new_build() && broken != Broken::DependentOnCreation;
            let ok = held
                && match broken {
                    Broken::MoveOnlyInDrain => write_entries(&mut store, &raws),
                    _ if r0 => write_change_as(tab_build(cell, t), &mut store, &raws),
                    _ => write_change(&mut store, &raws),
                };
            let mut w = cell.borrow_mut();
            let step = w.step;
            for (r, project, after, _) in &made {
                let id = Uuid::parse_str(r["id"].as_str().unwrap_or_default()).unwrap_or_default();
                if ok && w.tabs[t].alive {
                    let of = r["op"]["of"].as_str().and_then(|s| Uuid::parse_str(s).ok());
                    w.made.push(Made { id, step, project: *project, after: *after, of });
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
                let (new_build, whole) = (cell.borrow().tabs[t].new_build(), cell.borrow().tabs[t].whole());
                let copy = entry.after.filter(|_| whole);
                let copy_before = copy.map(|c| left_marks(&cell.borrow(), t, c));
                cell.borrow_mut().tabs[t].cause = Cause::User;
                let moved = match whole {
                    true => super::queue_store::discard_move(&mut store, tab_build(cell, t), id),
                    false => super::queue_store::MoveDiscard::NoCopy,
                };
                let discarded = match (moved, new_build, entry.id) {
                    (super::queue_store::MoveDiscard::NoCopy, true, Some(id)) => discard_live(&mut store, tab_build(cell, t), id),
                    (super::queue_store::MoveDiscard::NoCopy, _, _) => leave(&mut store, &snap, &entry),
                    _ => false,
                };
                cell.borrow_mut().tabs[t].cause = Cause::Rule;
                match (moved, copy, copy_before) {
                    (super::queue_store::MoveDiscard::CopyLeft, Some(copy), Some(copy_before)) => {
                        record_left(cell, t, copy, true, &copy_before, format!("its move discarded by tab {t} from a list"));
                        cell.borrow_mut().reached[MOVE_DISCARDED] += 1;
                    }
                    _ => record_left(cell, t, id, discarded, &before, format!("discarded by tab {t} from a list at generation {}", entry.gen)),
                }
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
        w.made.push(Made { id: by, step, project, after: None, of: None });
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
    let outer = std::mem::replace(&mut cell.borrow_mut().foreign, foreign);
    let written = store.set(&s, &json!({ "seq": seq, "by": by }).to_string());
    cell.borrow_mut().foreign = outer;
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
    let entry = {
        let mut w = cell.borrow_mut();
        parked[w.rng.below(parked.len())].clone()
    };
    let opened = super::queue_choice::opened_on(&mut store, tab_build(cell, t), &entry);
    let mut w = cell.borrow_mut();
    let rid = w.uuid();
    let read = markers_in(&w.tabs[t].view, entry.id.unwrap_or_default());
    let seen = served_now(&mut w, &entry);
    w.tabs[t].sheet = Some(Sheet { snap, entry, rid, read, seen, opened });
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
    let Sheet { snap, entry, rid, read, seen, opened } = sheet;
    let Some(id) = entry.id else { return };
    let broken = cell.borrow().cfg.broken;
    if cell.borrow().tabs[t].whole() && entry.whole_move() {
        stale_discard_beside(cell, t, &entry);
    }
    if cell.borrow().tabs[t].whole() && entry.whole_move() && decide_move(cell, t, &snap, &entry, rid, &read, opened.as_ref()) {
        return;
    }
    if !offers_choice(&cell.borrow(), t, &snap, &entry) {
        return;
    }
    if entry.creates() {
        if broken == Broken::ResendGoneCreation {
            if let Some(op) = entry.op.as_ref().map(|q| q.op.clone()) {
                write_past_the_store(&mut store, &entry, &op, rid);
            }
            return;
        }
        let before = left_marks(&cell.borrow(), t, id);
        cell.borrow_mut().tabs[t].cause = Cause::User;
        let discarded = super::queue_choice::discard_choice(&mut store, tab_build(cell, t), &entry) == super::queue_choice::Discarded::Done;
        cell.borrow_mut().tabs[t].cause = Cause::Rule;
        let chosen = cell.borrow().gone_parks.contains(&(id, entry.gen));
        record_left(cell, t, id, discarded && chosen, &before, format!("its parked creation discarded by tab {t}"));
        return;
    }
    let opened = match broken {
        Broken::EndsFromFreshRead => super::queue_choice::opened_on(&mut store, tab_build(cell, t), &entry),
        _ => opened,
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
    if let Some(op) = chosen_op(&entry, &seen.0, seen.1) {
        if super::queue_choice::write_choice(&mut store, tab_build(cell, t), &entry, &op, opened.as_ref(), rid) == super::queue_choice::Written::Done {
            cell.borrow_mut().reached[CHOSEN] += 1;
        }
    }
    cell.borrow_mut().decision_reads.remove(&t);
}

/// S2: the real path to an overtaken move. While a tab of 3.5.0 has sheet 13 open on a move's parked
/// `remove`, a tab of 3.4.0 whose view still holds that `remove` at an earlier generation (its `v`
/// key not yet arrived) lists it held, and its user discards it as that build does: `leave` at the
/// generation shown, `x.R.<g>`. Drawn now and then just before the sheet's user confirms.
fn stale_discard_beside(cell: &RefCell<World>, t: usize, sheet_entry: &Entry) {
    let Some(id) = sheet_entry.id else { return };
    let lagging = {
        let w = cell.borrow();
        (0..w.tabs.len()).find(|&u| {
            let tab = &w.tabs[u];
            u != t && tab.alive && !tab.in_task && !tab.new_build() && tab.old.is_none() && view_snapshot(&w, u).queue().iter().any(|e| e.id == Some(id) && e.gen < sheet_entry.gen)
        })
    };
    let Some(u) = lagging.filter(|_| cell.borrow_mut().rng.chance(500)) else { return };
    let mut store = TabStore { world: cell, tab: u };
    let snap = read_as_tab(&mut store);
    let Some(shown) = snap.queue().into_iter().find(|e| e.id == Some(id) && e.gen < sheet_entry.gen) else { return };
    let before = left_marks(&cell.borrow(), u, id);
    cell.borrow_mut().tabs[u].cause = Cause::User;
    let discarded = leave(&mut store, &snap, &shown);
    cell.borrow_mut().tabs[u].cause = Cause::Rule;
    record_left(cell, u, id, discarded, &before, format!("discarded by tab {u} from a list at generation {} beside a sheet open in tab {t}", shown.gen));
    cell.borrow_mut().reached[STALE_MOVE_DISCARDED] += 1;
}

/// (r)'s second half and (s), at a write of the `a` key of `copy` by tab `t`: only a tab of 3.5.0,
/// only in an attempt whose look served the original as its move's `base`, with that `remove` live,
/// not parked and waiting on the `arrive` alone in the tab's view.
fn committed_here(w: &mut World, t: usize, copy: Uuid, key: &str) {
    if !w.tabs[t].whole() {
        w.fail(format!("(s) tab {t}, of a build before 3.5.0, wrote {key}"));
    }
    let looked = w.attempt.as_ref().filter(|a| a.tab == t && a.copy == copy).is_some_and(|a| a.looked_base);
    let snap = view_snapshot(w, t);
    let entries = snap.entries();
    let of = entries.iter().find(|e| e.id == Some(copy)).and_then(Entry::of);
    let waiting = entries.iter().find(|e| e.id.is_some() && e.id == of).is_some_and(|r| r.status == Status::Waits && !r.parked() && !snap.overtaken(r) && r.after == Some(copy));
    if !(looked && waiting) {
        w.fail(format!("(r) tab {t} wrote {key} in an attempt whose look served the original as its base {looked}, its remove live and waiting on it alone {waiting}"));
    }
    w.reached[COMMITTED] += 1;
    w.committed_ever.insert(copy);
}

/// A user of 3.5.0 deciding on a parked move's `remove` through the sheet production derives
/// (`queue_choice::move_copy`, `move_view`, on the look on the original and the read of the copy):
/// sheet 13, "Cancel the move" (`discard_move_choice`) or "Move anyway" (`write_choice`); sheet
/// 14, "Cancel the move" (`cancel_after_copy`, its R' the sheet's `cancel`) or "Move anyway"
/// (`write_move_anyway`); a parked copy's sheet, its discard (`discard_choice`); the "cannot
/// check now" view, nothing. False for any other view, which the model's own choice then takes.
fn decide_move(cell: &RefCell<World>, t: usize, snap: &Snapshot, entry: &Entry, rid: Uuid, read: &BTreeSet<String>, opened: Option<&BTreeSet<String>>) -> bool {
    let (Some(copy), Some(id), Some(queued)) = (super::queue_choice::move_copy(snap, entry), entry.id, entry.op.as_ref()) else { return false };
    let build = cell.borrow().tabs[t].build;
    let sealer = KeySealer(&MODEL_KEY);
    let Ok(fresh) = fresh_entry(id, entry.gen, &queued.op) else { return false };
    let looked = now(super::write_fresh::look(&mut ModelServer { cell, tab: t, entry: None, capture: false }, &sealer, &fresh, super::write_fresh::expense_check));
    let copy_read = match copy {
        super::queue_choice::MoveCopy::Landed { row: Some(row), into: Some(into) } => {
            let Ok(row) = i32::try_from(row) else { return false };
            let read = now(ModelServer { cell, tab: t, entry: None, capture: false }.read(Address::Expense { project_id: into, row }));
            Some(super::queue_choice::copy_read(read, &sealer))
        }
        _ => None,
    };
    let view = super::queue_choice::move_view(entry, copy, looked, copy_read, "", &sealer);
    let mut store = TabStore { world: cell, tab: t };
    let cancel = cell.borrow_mut().rng.chance(500);
    match view {
        super::queue_choice::View::Move(removal) if cancel => {
            let Some(arrive) = entry.after else { return true };
            let before = left_marks(&cell.borrow(), t, arrive);
            cell.borrow_mut().tabs[t].cause = Cause::User;
            let done = super::queue_choice::discard_move_choice(&mut store, build, entry) == super::queue_choice::Discarded::Done;
            cell.borrow_mut().tabs[t].cause = Cause::Rule;
            record_left(cell, t, arrive, done, &before, format!("its move cancelled before the copy by tab {t}"));
            cell.borrow_mut().reached[MOVE_CANCELLED_BEFORE] += usize::from(done);
            let _ = removal;
        }
        super::queue_choice::View::Move(removal) => {
            cell.borrow_mut().decision_reads.insert(t, read.clone());
            if super::queue_choice::write_choice(&mut store, build, entry, &removal.op, opened, rid) == super::queue_choice::Written::Done {
                cell.borrow_mut().reached[CHOSEN] += 1;
            }
            cell.borrow_mut().decision_reads.remove(&t);
        }
        super::queue_choice::View::Moved(moved) if cancel => cancel_after_copy(cell, t, entry, &moved),
        super::queue_choice::View::Moved(moved) => {
            cell.borrow_mut().decision_reads.insert(t, read.clone());
            let anyway = super::queue_choice::write_move_anyway(&mut store, build, entry, &moved.removal.op, moved.into, moved.row, opened, rid);
            cell.borrow_mut().decision_reads.remove(&t);
            match anyway {
                super::queue_choice::Written::Done => cell.borrow_mut().reached[CHOSEN] += 1,
                super::queue_choice::Written::Rejected => cancel_after_copy(cell, t, entry, &moved),
                _ => {}
            }
        }
        super::queue_choice::View::Redirect(arrive) => {
            let Some(parked) = snap.entries().into_iter().find(|e| e.id == Some(arrive)) else { return true };
            let before = left_marks(&cell.borrow(), t, arrive);
            cell.borrow_mut().tabs[t].cause = Cause::User;
            let done = super::queue_choice::discard_choice(&mut store, build, &parked) == super::queue_choice::Discarded::Done;
            cell.borrow_mut().tabs[t].cause = Cause::Rule;
            let chosen = cell.borrow().gone_parks.contains(&(arrive, parked.gen));
            record_left(cell, t, arrive, done && chosen, &before, format!("its parked copy discarded by tab {t}"));
        }
        super::queue_choice::View::Unreachable(_) => {}
        _ => return false,
    }
    true
}

/// Sheet 14's "Cancel the move", also what its user does when "Move anyway" is refused for a removal
/// of the copy queued: the real `cancel_after_copy`, its R' the sheet's `cancel`. Its `x` key is its
/// user's choice also when the R' after it could not be written (`Discarded::Moved`).
fn cancel_after_copy(cell: &RefCell<World>, t: usize, entry: &Entry, moved: &super::queue_choice::Moved) {
    let (Some(id), build) = (entry.id, tab_build(cell, t)) else { return };
    let OpKind::Remove(RemoveOp { base: Some(base), .. }) = &moved.cancel else { return };
    let name = super::queue_choice::opened(&KeySealer(&MODEL_KEY), Slot::Expense, base).and_then(|p| p.get("name").and_then(Value::as_str).map(str::to_string)).unwrap_or_default();
    let r_id = cell.borrow_mut().uuid();
    let queued = QueuedOp { id: r_id, label: String::new(), sealed_label: crate::crypto::encrypt_json(&MODEL_KEY, &name).ok(), op: moved.cancel.clone(), after: None, queued_at: Some(1) };
    let Ok(raw) = serde_json::to_value(queued) else { return };
    let before = left_marks(&cell.borrow(), t, id);
    cell.borrow_mut().tabs[t].cause = Cause::User;
    let cancelled = super::queue_choice::cancel_after_copy(&mut TabStore { world: cell, tab: t }, build, entry, &raw);
    let done = cancelled == super::queue_choice::Discarded::Done;
    let ended = matches!(cancelled, super::queue_choice::Discarded::Done | super::queue_choice::Discarded::Moved);
    cell.borrow_mut().tabs[t].cause = Cause::Rule;
    record_left(cell, t, id, ended, &before, format!("its move cancelled after the copy by tab {t}"));
    if done && cell.borrow().written(&format!("{PREFIX}e.{r_id}")) {
        let mut w = cell.borrow_mut();
        let step = w.step;
        w.made.push(Made { id: r_id, step, project: moved.into, after: None, of: None });
        let covers = covers_in_view(&w.tabs[t].view, moved.into);
        w.covers_seen.insert(r_id, covers);
        w.reached[MOVE_CANCELLED_AFTER] += 1;
    }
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
    let mut refused_now: HashSet<Uuid> = HashSet::new();
    let mut undone_now: HashSet<Uuid> = HashSet::new();
    for _ in 0..budget {
        if !cell.borrow().tabs[t].alive {
            break;
        }
        let snap = read_as_tab(&mut store);
        let mut read_view = cell.borrow().tabs[t].view.clone();
        let snap = match move_old(&mut store, &snap) {
            Moved::Nothing => snap,
            _ => {
                let again = read_as_tab(&mut store);
                read_view = cell.borrow().tabs[t].view.clone();
                again
            }
        };
        tidy(&mut store, &snap);
        let whole = cell.borrow().tabs[t].whole();
        let read_again = whole && snap.entries().iter().any(|e| e.status == Status::Leaves);
        if whole && cell.borrow().cfg.broken == Broken::NoUndo && read_again {
            read_view = cell.borrow().tabs[t].view.clone();
        }
        if whole && cell.borrow().cfg.broken != Broken::NoUndo {
            let left = snap.left_behind_after_tidy(&mut store);
            if read_again {
                read_view = cell.borrow().tabs[t].view.clone();
            }
            if let Some(left) = left.into_iter().find(|left| !undone_now.contains(&left.copy)) {
                undone_now.insert(left.copy);
                undo_for_real(cell, t, &left);
                await_point(cell, t);
                continue;
            }
        }
        if whole {
            let overtaken = super::queue_send::overtaken_move(&snap.queue(), |e| e.id.is_some_and(|id| refused_now.contains(&id))).cloned();
            if let Some((remove, remove_id)) = overtaken.and_then(|r| Some((r.clone(), r.id?))) {
                let rid = cell.borrow_mut().uuid();
                match super::queue_send::park_move(&mut store, tab_build(cell, t), &remove, rid) {
                    Settled::Parked => cell.borrow_mut().reached[OVERTAKEN_PARKED] += 1,
                    Settled::Storage => break,
                    Settled::Kept | Settled::Rejected => {
                        refused_now.insert(remove_id);
                    }
                    _ => {}
                }
                await_point(cell, t);
                continue;
            }
        }
        let held = cell.borrow().held(t);
        let queue = snap.queue();
        let blocked = |e: &Entry| {
            let id = e.id.unwrap_or_default();
            refused_now.contains(&id) || cell.borrow().tabs[t].refused.contains(&id) || !e.project.is_some_and(|p| held.contains(&p))
        };
        let next = match cell.borrow().cfg.broken {
            Broken::IgnoreAfter => queue.iter().position(|e| e.op.is_some() && !blocked(e)),
            Broken::NoOptionB => next_before_option_b(&queue, blocked),
            Broken::Reverse => queue.iter().rposition(|e| e.status == Status::Ready && e.project.is_some() && !blocked(e)),
            _ => next_to_send(&queue, blocked),
        };
        let Some(i) = next else {
            let mut w = cell.borrow_mut();
            if whole && w.tabs[t].alive {
                let now = std::mem::replace(&mut w.tabs[t].view, read_view);
                check_looked(&mut w, t, &undone_now);
                w.tabs[t].view = now;
            }
            break;
        };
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
        let arrives = matches!(entry.op.as_ref().map(|q| &q.op), Some(OpKind::Arrive(_))) && broken != Broken::ArriveAsAdd;
        if whole && entry.creates() && !arrives && cell.borrow().moves.iter().any(|m| m.add == id) {
            cell.borrow_mut().reached[OLD_MOVE_DRAINED] += 1;
        }
        if let (true, Some(moving)) = (arrives && (whole || (broken == Broken::OldSendsArrive && new_build)), entry.moving) {
            match arrive_for_real(cell, t, &entry, &snap, moving) {
                Drained::Stop => break,
                Drained::Aside => {
                    refused_now.insert(id);
                }
                Drained::Next => {}
            }
            await_point(cell, t);
            continue;
        }
        if new_build && sent_for_real(&entry) {
            match send_for_real(cell, t, &entry) {
                Drained::Stop => break,
                Drained::Aside => {
                    refused_now.insert(id);
                }
                Drained::Next => {}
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
                    let request = stored_request(queued);
                    let current = w.tabs[t].new_build();
                    w.in_flight.push(Late { entry: entry.clone(), sent, request, current, licensed: true });
                }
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
                if settle_step(&mut store, tab_build(cell, t), &entry, &Step::DeletedSince, rid) == Settled::Storage {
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
                        w.reached[if gone { GONE } else { REQUIRED_PARKED }] += 1;
                        w.reached[AGAIN] += usize::from(entry.gen > 0);
                    }
                }
            }
            Outcome::Dropped | Outcome::DeletedSince => {
                let before = left_marks(&cell.borrow(), t, id);
                let dropped = leave(&mut store, &snap, &entry);
                record_left(cell, t, id, dropped, &before, format!("dropped on a 404 by tab {t} at generation {}", entry.gen));
            }
            Outcome::Retry | Outcome::Park | Outcome::Stale | Outcome::RevRequired | Outcome::Outdated => break,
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
        for (r, project, after, _) in made.into_iter().rev() {
            let id = Uuid::parse_str(r["id"].as_str().unwrap_or_default()).unwrap_or_default();
            w.made.push(Made { id, step, project, after, of: None });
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
            let build = match w.cfg.upgrade && t == 0 {
                true => Build::V350,
                false => build_of(&w.cfg, t),
            };
            w.reached[UPGRADED] += usize::from(build != w.tabs[t].build);
            let fresh = Tab::fresh(w.truth.clone(), old, w.lives, build);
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
        if w.landed_at_server(&m.id) || live.contains(&m.id) || ended_by_user(w, m.id) {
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
    w.left.contains_key(&id) && (w.top_gen.get(&id).is_none_or(|top| w.left_gen.get(&id).is_some_and(|g| g >= top)) || discarded_below_its_park(w, id))
}

/// F1 (owner's decision of 2026-12-02): the `arrive` `id` of a move of 3.5.0, discarded by its user
/// at a generation below its greatest one stored from a view that held no later version of it, that
/// greatest one being its park for a 404 or for its original gone, then ended at that generation
/// by a rule (M1), its `remove` ended by rules only and never landed, those rules being Q3: no
/// forget of either project and no erase since the move, which end entries by rule too. Nothing
/// else: not a `remove`, not a park for another reason, not a discard at the greatest generation.
fn discarded_below_its_park(w: &World, id: Uuid) -> bool {
    let (Some(copy), Some(&top), Some(&left_at)) = (w.made.iter().find(|m| m.id == id), w.top_gen.get(&id), w.left_gen.get(&id)) else { return false };
    let Some(source) = copy.of.and_then(|remove| w.made.iter().find(|m| m.id == remove)) else { return false };
    let remove = source.id;
    let dropped = |m: &Made| w.forgets.iter().any(|&(p, at)| p == m.project && at >= m.step) || w.erases.iter().any(|&at| at >= m.step);
    let own = w.x_by.get(&id).cloned().unwrap_or_default();
    let users_below = own.iter().any(|&(g, cause)| cause == Cause::User && g < top && w.x_unaware.contains(&(id, g)));
    let rule_at_top = own.iter().any(|&(g, cause)| cause == Cause::Rule && g == top);
    let by_rules = w.x_by.get(&remove).is_some_and(|x| !x.is_empty() && x.iter().all(|&(_, cause)| cause == Cause::Rule));
    let landed = w.truth.keys().any(|k| k.starts_with(&format!("{PREFIX}l.{remove}.")));
    left_at < top && users_below && rule_at_top && w.gone_parks.contains(&(id, top)) && by_rules && !landed && !dropped(copy) && !dropped(source)
}

fn reason(w: &World, id: Uuid, made: usize, project: Uuid, after: Option<Uuid>, depth: usize) -> bool {
    if left_for_good(w, id) || w.forgets.iter().any(|&(p, at)| p == project && at >= made) || w.erases.iter().any(|&at| at >= made) || dropped_by_key(w, id) {
        return true;
    }
    let Some(target) = after.filter(|_| depth < 8).map(|a| w.final_of(a)) else { return false };
    match w.made.iter().find(|m| m.id == target) {
        Some(m) => reason(w, m.id, m.step, m.project, m.after.or(m.of), depth + 1),
        None => false,
    }
}

/// What an entry's stored value says, read here rather than through the code's reader.
fn row_of(raw: &Value) -> (Option<i64>, bool) {
    let op = &raw["op"];
    match op["type"].as_str() {
        Some("add_expense" | "arrive") => (None, true),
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
    matches!(op["type"].as_str(), Some("write" | "remove")) && (raw.get("state").is_some() || (op["base"].is_null() && !creation)) || (op["type"] == "arrive" && raw.get("state").is_some())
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
    let ended_by = |id: Uuid, kind: &str| w.truth.keys().any(|key| key.starts_with(&format!("{PREFIX}{kind}.{id}.")));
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
                || e.raw()["op"]["of"].as_str().and_then(|r| Uuid::parse_str(r).ok()).is_some_and(|r| !has_key(r) || (ended_by(r, "l") || ended_by(r, "s")) && !queue.iter().any(|q| q.id == Some(r)))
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
            let waits = e.raw().get("after").and_then(Value::as_str).and_then(|a| Uuid::parse_str(a).ok()).is_some_and(|a| explained.contains(&waited_on(truth, a)))
                || e.raw()["op"]["of"].as_str().and_then(|r| Uuid::parse_str(r).ok()).is_some_and(|r| explained.contains(&r));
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
    let lost = |id: Uuid| !live.contains(&id) && !w.landed_at_server(&id) && replaced_unseen(w, id);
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
            let copies: Vec<i32> = w.rows.iter().filter(|(_, r)| r.client == Some(m.add)).map(|(n, _)| *n).collect();
            let open = match (copies.iter().any(|n| w.member_wrote.contains(n)), copies.iter().any(|n| w.member_deleted.contains(n))) {
                (true, _) => "; stated open state: someone changed the copy",
                (_, true) => "; stated open state: the copy deleted in its project since",
                _ => "",
            };
            wrong.push(format!("(g) the expense {} moved by {} ends in {} projects: {in_projects:?}; its rows (row, project, creation, alive, deleted by, naming) {rows:?}, its moves {moves:?}; delete {}; add {}; forgets {:?} erases {:?} step {}{open}", m.expense, m.delete, in_projects.len(), facts(m.delete), facts(m.add), w.forgets, w.erases, m.step));
        }
    }
    for what in wrong {
        w.fail(what);
    }
    w.uses[5] |= lost_unseen;
}

/// At most this many rounds of the last drains; with every entry a 404 parks again discarded after
/// `FINAL_TRIES` choices, none is left long before. Each round decides what is parked then, and a
/// parked entry stops its row's entries behind it (Q4): once the floor refuses the types up to 3.4.0
/// with `REV_REQUIRED` (C8), a row with many such edits queued parks them one round each, more than
/// the 12 rounds there were before C8 (0x207048e of NEW_OLD_ROW). A round's drains stop at the first
/// that changes nothing in storage.
const FINAL_ROUNDS: usize = 64;
const FINAL_TRIES: usize = 3;

fn parked_in_view(cell: &RefCell<World>, t: usize) -> Vec<Uuid> {
    let mut store = TabStore { world: cell, tab: t };
    read_as_tab(&mut store).queue().into_iter().filter(|e| e.status == Status::Parked).filter_map(|e| e.id).collect()
}

/// Whether tab `t`'s sheet offers its user any choice on `entry` the model acts on: a build before
/// 3.5.0 reads a parked `remove` of a move of 3.5.0, which names an `arrive` in `after`, as a move's
/// remove, and its sheet only discards it (`queue_choice::view_of`, `moving`); its user then leaves
/// it parked, listed, for the tab of 3.5.0 to decide.
fn offers_choice(w: &World, t: usize, snap: &Snapshot, entry: &Entry) -> bool {
    let arrive = |id: Uuid| snap.entries().iter().any(|e| e.id == Some(id) && matches!(e.raw()["op"]["type"].as_str(), Some("arrive")));
    w.tabs[t].whole() || !matches!(entry.op.as_ref().map(|q| &q.op), Some(OpKind::Remove(_))) || !entry.after.is_some_and(arrive)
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
        if !offers_choice(&cell.borrow(), t, &snap, &entry) {
            continue;
        }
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
            let discarded = super::queue_choice::discard_choice(&mut store, tab_build(cell, t), &entry) == super::queue_choice::Discarded::Done;
            cell.borrow_mut().tabs[t].cause = Cause::Rule;
            record_left(cell, t, id, discarded, &before, format!("discarded by tab {t} in the last drains after {FINAL_TRIES} choices, its live generation parked for a 404"));
        } else {
            let opened = super::queue_choice::opened_on(&mut store, tab_build(cell, t), &entry);
            let (rid, read, seen) = {
                let mut w = cell.borrow_mut();
                let seen = served_now(&mut w, &entry);
                (w.uuid(), markers_in(&w.tabs[t].view, id), seen)
            };
            confirm(cell, t, Sheet { snap, entry, rid, read, seen, opened });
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
const COVERAGE: [&str; 46] = [
    "edits parked for a 404",
    "edits parked for a conflict",
    "choices written",
    "versions written by a choice parked again",
    "of those for a key their writer had not read",
    "creations discarded by 3.4.0 while 3.4.1 sent them",
    "moves whose add was parked",
    "writes the real sender sent",
    "removes the real sender sent",
    "creations the real sender sent",
    "park reasons withdrawn, the park never written",
    "removes parked as changed since removed",
    "rows another member edited",
    "rows another member deleted",
    "requests of the real sender answered STALE_REV",
    "entries put aside on Later::Stale",
    "requests of the real sender answered REV_REQUIRED",
    "entries kept on Later::RevRequired",
    "rows served to the real sender without a rev",
    "writes parked on a row of the old format not as seen",
    "writes refused on a row of the old format not as seen",
    "writes found already on the row",
    "creations answered with their row edited since",
    "types up to 3.4.0 parked for REV_REQUIRED",
    "writes landed whole on a row of the old format",
    "creations of a deleted row stored again by the server before 3.4.1",
    "copies created at the server by an arrive",
    "a keys written",
    "moves parked before the copy",
    "moves parked after the copy",
    "copies parked as their original gone",
    "moves cancelled before the copy",
    "moves cancelled after the copy",
    "copies left behind whose removal the undo queued",
    "undos declined, the original gone",
    "undos declined, the copy changed",
    "undos declined, the copy gone",
    "undos declined for another reason",
    "undos waiting, nothing written",
    "moves queued as a whole",
    "moves of a build before 3.5.0 drained by a tab of 3.5.0",
    "moves discarded from the list as their copy's x",
    "tabs opened again as 3.5.0 over a queue of 3.4.1",
    "removes overtaken waiting on their arrive, the arrive skipped, neither listed, at the end",
    "moves discarded by a lagging tab of 3.4.0 beside an open sheet",
    "overtaken moves parked again by the drain",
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
const CHANGED_SINCE_REMOVED: usize = 11;
const MEMBER_EDITED: usize = 12;
const MEMBER_DELETED: usize = 13;
const STALE: usize = 14;
const STALE_ASIDE: usize = 15;
const REQUIRED: usize = 16;
const REV_LATER: usize = 17;
const SERVED_NO_REV: usize = 18;
const NO_BASE: usize = 19;
const LEGACY_REFUSED: usize = 20;
const ALREADY_THERE: usize = 21;
const CREATED_EDITED: usize = 22;
const REQUIRED_PARKED: usize = 23;
const LEGACY_WHOLE: usize = 24;
const STORED_AGAIN: usize = 25;
const COPY_CREATED: usize = 26;
const COMMITTED: usize = 27;
const MOVE_PARKED_BEFORE: usize = 28;
const MOVE_PARKED_AFTER: usize = 29;
const ORIGINAL_GONE: usize = 30;
const MOVE_CANCELLED_BEFORE: usize = 31;
const MOVE_CANCELLED_AFTER: usize = 32;
const UNDO_QUEUED: usize = 33;
const UNDO_ORIGINAL_GONE: usize = 34;
const UNDO_COPY_CHANGED: usize = 35;
const UNDO_COPY_GONE: usize = 36;
const UNDO_OTHER: usize = 37;
const UNDO_KEPT: usize = 38;
const WHOLE_QUEUED: usize = 39;
const OLD_MOVE_DRAINED: usize = 40;
const MOVE_DISCARDED: usize = 41;
const UPGRADED: usize = 42;
const OVERTAKEN_MOVE_STUCK: usize = 43;
const STALE_MOVE_DISCARDED: usize = 44;
const OVERTAKEN_PARKED: usize = 45;

/// How often, per mille, another member edits or deletes a row on the server at the start of a
/// step, and at a storage call.
const MEMBER_AT_A_STEP: u64 = 80;
const MEMBER_AT_A_CALL: u64 = 10;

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
            w.deploy(step);
            if w.rng.chance(300) {
                w.deliver_one();
            }
            if w.cfg.new_tabs > 0 && w.rng.chance(MEMBER_AT_A_STEP) {
                w.other_member(None);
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
        w.deploy(usize::MAX);
        w.rolling = None;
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
            let before = cell.borrow().truth.clone();
            drain(&cell, new_tab, 50);
            settle(&cell);
            if cell.borrow().truth == before {
                break;
            }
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
    let listed = |e: &Entry| matches!(e.status, Status::Held | Status::Stuck) || blocked(e);
    let stuck = queue.iter().filter(|r| {
        let copy = queue.iter().find(|c| c.id.is_some() && c.id == r.after && c.moving.is_some_and(|m| Some(m.of) == r.id && !m.committed));
        r.status == Status::Waits && r.overtaken && copy.is_some_and(|c| !listed(c)) && !listed(r)
    });
    w.reached[OVERTAKEN_MOVE_STUCK] += stuck.count();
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
    let made: Vec<(Uuid, usize, Uuid, Option<Uuid>)> = w.made.iter().map(|m| (m.id, m.step, m.project, m.after.or(m.of))).collect();
    for (id, step, project, after) in made {
        if live.contains(&id) || w.landed_at_server(&id) || reason(&w, id, step, project, after, 0) {
            continue;
        }
        if replaced_unseen(&w, id) {
            w.uses[4] = true;
            continue;
        }
        let keys: Vec<&String> = w.truth.keys().filter(|k| k.contains(&id.to_string())).collect();
        let what = format!("(a) the change {id} made at step {step} is lost: not landed, discarded, dropped with its project, erased or queued; project {project} after {after:?} stored {:?} keys {keys:?} sent {:?} late {} in flight {} forgets {:?} erases {:?}; its target: {:?} keys {:?} left {:?} replaced by {:?} applied {:?}; its x keys by {:?}, parks for a reason {:?}, for a 404 {:?}, its own applied {:?}, sent by a 3.4.1 tab at step {:?}, left at step {:?} at generation {:?} as {:?}, its greatest generation stored {:?}{}", w.stored.get(&id), w.sent_by_new.get(&id), w.late.contains(&id), w.in_flight.iter().any(|l| l.entry.id == Some(id)), w.forgets, w.erases, after, after.map(|a| w.truth.keys().filter(|k| k.contains(&a.to_string())).cloned().collect::<Vec<_>>()), after.and_then(|a| w.left_how.get(&a).cloned()), after.and_then(|a| w.foreign_replacements.get(&a).cloned()), after.map(|a| w.applied.contains_key(&a)), w.x_by.get(&id), w.park_reasons.iter().filter(|(e, _)| *e == id).collect::<Vec<_>>(), w.gone_parks.iter().filter(|(e, _)| *e == id).collect::<Vec<_>>(), w.applied.get(&id), w.sent_by_new.get(&id), w.left.get(&id), w.left_gen.get(&id), w.left_how.get(&id), w.top_gen.get(&id), w.replaced.get(&id).map_or(String::new(), |by| format!("; the adversary replaced it by {by}")));
        w.fail(what);
    }
    let sent: Vec<Uuid> = w.sent_by_new.keys().copied().collect();
    for id in sent {
        let landed = w.truth.keys().any(|k| k.starts_with(&format!("{PREFIX}l.{id}.")));
        let left = match w.made.iter().find(|m| m.id == id) {
            Some(m) => reason(&w, m.id, m.step, m.project, m.after.or(m.of), 0),
            None => w.stored.get(&id).is_some_and(|&(_, project, at)| {
                w.left.contains_key(&id) || w.erases.iter().any(|&e| e >= at) || w.forgets.iter().any(|&(p, f)| Some(p) == project && f >= at)
            }),
        };
        if !landed && !left && !dropped_by_key(&w, id) && w.landed_at_server(&id) && !live.contains(&id) {
            let keys: Vec<&String> = w.truth.keys().filter(|k| k.contains(&id.to_string())).collect();
            let what = format!("(d) the entry {id} was applied but is neither marked landed nor left for a reason; late {} stored {:?} keys {keys:?} forgets {:?} erases {:?}", w.late.contains(&id), w.stored.get(&id), w.forgets, w.erases);
            w.fail(what);
        }
    }
    for key in w.truth.keys().filter(|k| k.starts_with(&format!("{PREFIX}l."))).cloned().collect::<Vec<_>>() {
        let id = key.split('.').nth(2).and_then(|s| Uuid::parse_str(s).ok()).unwrap_or_default();
        if !w.landed_at_server(&id) {
            w.fail(format!("(d) {key} marks a landing the server never saw"));
        }
    }
    check_row_order(&mut w);
    check_moves(&mut w, &live);
    check_undone(&mut w);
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

const WEB: Config = Config { tabs: 3, steps: 120, locks: true, one_view: false, old_tab: false, refusing: false, crossing: false, one_row: false, old_reopens: false, new_tabs: 0, v350: 0, open_states: false, upgrade: false, foreign_s: false, broken: Broken::None };
const CROSSING: Config = Config { steps: 60, crossing: true, ..WEB };

const OLD_ROW: Config = Config { old_tab: true, one_row: true, ..WEB };
const OLD_REOPENS: Config = Config { old_tab: true, old_reopens: true, ..WEB };

/// Two tabs of 3.4.1 beside one of 3.4.0.
const NEW_WEB: Config = Config { new_tabs: 2, ..WEB };
/// One tab of each build: 3.4.1, two of 3.4.0 and 3.3.x, and a refusing server.
const NEW_BESIDE_OLD: Config = Config { tabs: 4, old_tab: true, refusing: true, new_tabs: 1, ..WEB };
const NEW_CROSSING: Config = Config { new_tabs: 2, ..CROSSING };
const NEW_OLD_ROW: Config = Config { new_tabs: 1, ..OLD_ROW };

/// Two tabs of 3.5.0, mostly moves: every move waits as a whole.
const V350_ALONE: Config = Config { tabs: 2, new_tabs: 2, v350: 2, ..CROSSING };
/// A tab of 3.5.0 beside one of 3.4.1, whose moves are a `remove` and a creation, and one of 3.4.0.
const V350_BESIDE_341: Config = Config { new_tabs: 2, v350: 1, ..CROSSING };
/// A tab of 3.5.0 beside two of 3.4.0, which hold an `arrive` and may discard it.
const V350_BESIDE_340: Config = Config { new_tabs: 1, v350: 1, ..CROSSING };
/// A tab of 3.5.0, two of 3.4.0 and the 3.3.x tab.
const V350_BESIDE_33X: Config = Config { tabs: 4, old_tab: true, new_tabs: 1, v350: 1, ..CROSSING };
/// V350_ALONE in the full environment, for exploration and for the variants it alone can show.
const V350_OPEN: Config = Config { open_states: true, ..V350_ALONE };
/// A tab of 3.4.1 that opens again as 3.5.0, beside one of 3.4.1 and one of 3.4.0.
const V350_UPGRADE: Config = Config { new_tabs: 2, upgrade: true, ..CROSSING };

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
/// only row 1 while it holds its project, need send only a write. Then `assert_reached`.
fn assert_sent(cfg: Config, runs: u64) {
    if cfg.new_tabs > 0 {
        let sent = |what: usize| REACHED.get()[what].0 > 0;
        assert!(sent(SENT_WRITE), "{cfg:?}: the real sender sent no write in {runs} schedules");
        if !cfg.one_row {
            assert!(sent(SENT_REMOVE) && sent(SENT_CREATION), "{cfg:?}: the real sender sent no remove or no creation in {runs} schedules");
        }
        assert_reached(cfg, runs);
    }
}

/// C8: over the gate's schedules, 500 from 0x5eed0000, of a configuration with a tab of 3.4.1,
/// the states the server's rows bring are each reached, every one that those 500 reach in 10
/// schedules or more of that configuration. Any other window only prints what it did not reach, so
/// that `model-explore` cannot go red on coverage by chance. Not asserted, reached more rarely: `REV_REQUIRED` answered to the
/// real sender and `Later::RevRequired` everywhere, and in NEW_OLD_ROW and NEW_BESIDE_OLD,
/// `Later::Stale`, a write parked on an old-format row, a write found already on the row and a
/// creation answered with its row edited since. With a tab of 3.5.0 or an upgrade to it: a move
/// queued whole, an `a` key written, a copy created, a move parked before and after its copy, a
/// copy parked as its original gone, a move cancelled before its copy, one discarded from the list
/// as its copy's `x`, an undo waiting; with a tab of 3.5.0, a move cancelled after its copy; beside
/// an older tab, its move drained by a tab of 3.5.0; with two tabs of 3.4.1 or later, an undo
/// queued and one declined as the original is gone; in the upgrade, a tab opened again as 3.5.0.
/// Not asserted, reached in fewer than 10 of the 500: an undo declined as the copy is gone, as it
/// was changed (the gated environment never changes it) or for another reason.
fn assert_reached(cfg: Config, runs: u64) {
    let mut expected = vec![MEMBER_EDITED, CONFLICT, CHANGED_SINCE_REMOVED, GONE, STALE, SERVED_NO_REV, LEGACY_REFUSED, LEGACY_WHOLE];
    if !cfg.one_row {
        expected.push(MEMBER_DELETED);
    }
    if cfg.new_tabs < cfg.tabs {
        expected.push(REQUIRED_PARKED);
    }
    if cfg.new_tabs > 1 {
        expected.extend([STALE_ASIDE, NO_BASE, ALREADY_THERE, CREATED_EDITED]);
    }
    if cfg.v350 > 0 || cfg.upgrade {
        expected.extend([WHOLE_QUEUED, COMMITTED, COPY_CREATED, MOVE_PARKED_BEFORE, MOVE_PARKED_AFTER, ORIGINAL_GONE, MOVE_CANCELLED_BEFORE, MOVE_DISCARDED, UNDO_KEPT]);
    }
    if cfg.v350 > 0 {
        expected.push(MOVE_CANCELLED_AFTER);
    }
    if cfg.v350 > 0 && cfg.tabs > cfg.v350 {
        expected.push(OLD_MOVE_DRAINED);
    }
    if cfg.v350 > 0 && cfg.new_tabs > 1 {
        expected.extend([UNDO_QUEUED, UNDO_ORIGINAL_GONE]);
    }
    if cfg.upgrade {
        expected.push(UPGRADED);
    }
    let missing: Vec<&str> = expected.into_iter().filter(|what| REACHED.get()[*what].0 == 0).map(|what| COVERAGE[what]).collect();
    let gate = runs == 500 && seed_base() == 0x5eed_0000;
    assert!(!gate || missing.is_empty(), "{cfg:?}: none of {missing:?} in the gate's {runs} schedules");
    if !missing.is_empty() {
        println!("COVERAGE {cfg:?}: none of {missing:?} in {runs} schedules from {:#x}", seed_base());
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

/// The variants of 3.5.0 run from 0x5eed0000 over schedules before the first that fails as built in
/// their configuration (0x5eed0025 in V350_ALONE, a finding of the header; none of the 500 of
/// V350_BESIDE_341 fails), or between two such for `EndedSentUnlisted` (0x5eed009b and 0x110); `UndoAtAnyRev` needs a copy changed,
/// which only the full environment makes, and is caught twice in its first 200 schedules, at
/// 0x5eed0097 and 0x5eed00b9.
#[test]
fn the_model_check_catches_an_arrive_sent_with_no_a_key() {
    catches_from(0x5eed_0000, 0x22, Broken::SentUncommitted, V350_ALONE, "(r)");
}

#[test]
fn the_model_check_catches_an_a_key_written_before_the_look() {
    catches_from(0x5eed_0000, 0x22, Broken::CommitBeforeLook, V350_ALONE, "(r)");
}

#[test]
fn the_model_check_catches_an_arrive_sent_by_a_tab_of_3_4_1() {
    catches_from(0x5eed_0000, 0x23, Broken::OldSendsArrive, V350_BESIDE_341, "(s)");
}

#[test]
fn the_model_check_catches_an_arrive_sent_as_an_add() {
    catches_from(0x5eed_0000, 0x22, Broken::ArriveAsAdd, V350_ALONE, "(t)");
}

#[test]
fn the_model_check_catches_a_committed_arrive_sent_unlisted_after_its_remove_ended() {
    catches_from(0x5eed_009c, 0x74, Broken::EndedSentUnlisted, V350_ALONE, "(u)");
}

#[test]
fn the_model_check_catches_a_copy_undone_twice() {
    catches_from(0x5eed_0000, 0x22, Broken::UndoTwice, V350_ALONE, "(v)");
}

#[test]
fn the_model_check_catches_a_copy_undone_at_any_rev() {
    catches_from(0x5eed_0085, 0x35, Broken::UndoAtAnyRev, V350_OPEN, "(v)");
}

#[test]
fn the_model_check_catches_a_copy_left_behind_never_undone() {
    catches_from(0x5eed_0000, 0x22, Broken::NoUndo, V350_ALONE, "(v)");
}

/// (w): a server that lands a write or a delete whatever `expected_rev` it names lets the real
/// sender's request land on a row another member changed after the sender read it.
#[test]
fn the_model_check_catches_a_write_landed_on_a_row_changed_since_its_read() {
    catches(Broken::RevUnchecked, NEW_WEB, "(w)");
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

/// Caught in 8 of the 400 schedules from 0x5eed0000 (the first at 0x5eed0038): the text is lost
/// only when the tab's view has gone past it, so the seeds start at one that shows it.
#[test]
fn the_model_check_catches_a_move_that_skips_the_storage_event_s_text() {
    catches_from(0x5eed_0038, 10, Broken::MoveFromKeyOnly, OLD_REOPENS, "(a)");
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
/// sends past a `p` key its view holds is caught; WEB with one row no longer shows it. Caught in none of the 5400 schedules of WEB with
/// one row from 0x5eed0000, and in 5 of the 4096 of OLD_ROW (0x5eed04f3, 0x65c, 0x716, 0x911,
/// 0xe3d, two of which fail as built): a forget must fall between two edits of one row whose older
/// one the first tab then sends, so the seeds start just before one that shows it (it was 1 of
/// 2500 of WEB with one row before `land` read its `l` key first, which moved every schedule).
#[test]
fn the_model_check_catches_an_edit_sent_past_a_forget_its_tab_had_read() {
    catches_from(0x5eed_04f0, 4, Broken::ForgetsUnread, OLD_ROW, "(f)");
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

#[test]
fn the_model_check_finds_no_lost_change_with_moves_of_3_5_0() {
    assert_none_fail(V350_ALONE);
}

#[test]
fn the_model_check_finds_no_lost_change_with_moves_of_3_5_0_beside_3_4_1() {
    assert_none_fail(V350_BESIDE_341);
}

#[test]
fn the_model_check_finds_no_lost_change_with_moves_of_3_5_0_beside_3_4_0() {
    assert_none_fail(V350_BESIDE_340);
}

#[test]
fn the_model_check_finds_no_lost_change_with_moves_of_3_5_0_beside_3_3_x() {
    assert_none_fail(V350_BESIDE_33X);
}

#[test]
fn the_model_check_finds_no_lost_change_with_moves_of_3_5_0_upgraded_in_place() {
    assert_none_fail(V350_UPGRADE);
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
/// `l` key is caught. Caught in 10 of the 300 schedules from 0x5eed0000. As built, ADVERSARY fails
/// in 5 of those 300 (the header): a change whose entry the adversary's `s` key replaced, which (a)
/// does not follow to its replacement, and two kinds still waiting for the owner. So the window
/// shown runs from 0x5eed0047 to 0x5eed00a2, between two of those, catching at 0x5eed004c, 0x54 and
/// 0x85 (the window moved with the schedules: the header).
#[test]
fn the_model_check_catches_an_entry_that_does_not_follow_by() {
    catches_from(0x5eed_0047, 0x5c, Broken::ReplacedReadAsLanded, ADVERSARY, "(k)");
}

/// No tab of any build writes an `s` key, which only (a) would notice otherwise: the adversary's
/// key written as a build writes its keys is caught, in the window the (k) demonstration shows.
#[test]
fn the_model_check_catches_a_build_that_writes_an_s_key() {
    catches_from(0x5eed_0047, 0x5c, Broken::SKeyByABuild, ADVERSARY, "(j)");
}

/// Caught in 320 of the 500 schedules from 0x5eed0000 (`variant_rates`, at C8), none of which
/// fails (a) without it.
#[test]
fn the_model_check_catches_a_park_with_no_reason() {
    catches(Broken::ParkWithoutReason, NEW_WEB, "(a)");
}

/// A key of the parked entry must reach the tab while its sheet is open, and the choice must then be
/// sent: the real sender reads the row first and sends nothing for a row that is gone, which most
/// choices of NEW_WEB are on. Since the model's sheets write through the real `write_choice`,
/// with what `opened_on` kept, this variant is that function as it was: `ends` from a read at
/// confirm. Caught in 7 of the 1000 schedules of NEW_OLD_ROW from 0x5eed01f4 and none of its first
/// 500, whose one row is never deleted, and in 1 of 500 of NEW_BESIDE_OLD. The window shown,
/// 0x5eed01f4 to 0x5eed0228, catches it twice and none of its seeds fails anything as built.
#[test]
fn the_model_check_catches_a_choice_whose_ends_come_from_a_read_after_its_sheet_opened() {
    catches_from(0x5eed_01f4, 0x35, Broken::EndsFromFreshRead, NEW_OLD_ROW, "(c)");
}

/// Caught in 7 of the 500 schedules from 0x5eed0000 (the first at 0x5eed00a3): a marker its writer
/// had not read must reach a choice before its send, so the window shown, 0x5eed00a3 to 0x5eed00aa,
/// is one that catches it twice, and none of its seeds fails anything as built. What `ends` and parking again are for: without them
/// a version is sent after a discard or a drop of its entry that its user never saw.
#[test]
fn the_model_check_catches_a_choice_sent_after_a_marker_its_writer_had_not_read() {
    catches_from(0x5eed_00a3, 8, Broken::IgnoreEnds, NEW_WEB, "(c)");
}

/// Caught in 493 of the 500 schedules from 0x5eed0000 (at C8).
#[test]
fn the_model_check_catches_a_creation_history_id_derived_from_its_id() {
    catches(Broken::CreationHistoryDerived, NEW_WEB, "(n)");
}

/// What `before_attempt` is for: without it the real sender sends a version a discard, a landing or
/// a replacement ended while its drain read the row. Caught in 2 of the 100 schedules from
/// 0x5eed0000 (0x5eed0036, 0x5a; 26 of 500 at C8), none of which fails (c) without it.
#[test]
fn the_model_check_catches_a_sender_that_does_not_read_storage_before_each_request() {
    catches_from(0x5eed_0000, 0x37, Broken::SendDiscarded, NEW_WEB, "(c)");
}

/// Caught by (p) in 14 of the 500 schedules from 0x5eed0000 (at C8); the window shown catches it,
/// and none of its seeds fails anything as built.
#[test]
fn the_model_check_catches_an_entry_naming_a_creation_still_queued() {
    catches_from(0x5eed_0000, 0x40, Broken::DependentOnCreation, NEW_WEB, "(p)");
}

/// Caught in 39 of the 500 schedules from 0x5eed0000 (at C8), none of which fails (o) without it.
#[test]
fn the_model_check_catches_a_parked_creation_named_in_after_sent_again() {
    catches(Broken::ResendGoneCreation, NEW_WEB, "(o)");
}

/// Caught in 120 of the 500 schedules from 0x5eed0000 (at C8), none of which fails (q) without it: every
/// forbidden choice a tab of 3.4.1 tries is written once the store keeps no target.
#[test]
fn the_model_check_catches_a_store_that_writes_a_forbidden_choice() {
    catches(Broken::AnyVersionAccepted, NEW_WEB, "(q)");
}

/// The last drains discard a parked entry only once a 404 parked its live generation: a choice
/// that is parked again for ever and never sent is caught, not taken for its user's discard.
/// Caught in 242 of the 500 schedules from 0x5eed0000 (at C8), none of which fails (a) without it.
#[test]
fn the_model_check_catches_a_choice_never_sent() {
    catches(Broken::ChoicesParkedAgain, NEW_WEB, "(a) in the last drains and never sent");
}

/// C8: what the stored `rev` is for. A server that serves every row at `rev` 1 refuses every write
/// built on a row written since as stale, for ever, and the drains end with an entry they could
/// send. Caught in 271 of the 500 schedules from 0x5eed0000, none of which fails (a) without it.
#[test]
fn the_model_check_catches_a_server_that_serves_a_stale_rev() {
    catches(Broken::RevAlwaysOne, NEW_WEB, "(a)");
}

/// C8: a creation sent again after a lost answer is answered with the row stored under its id. A
/// server that stores it again leaves a moved expense in two rows. Caught in 5 of the 500 schedules
/// of NEW_CROSSING from 0x5eed0000 (0x5eed0068, 0x7e, 0xc2, 0x168, 0x1d8), none of which fails
/// anything without it; the window shown ends at the first.
#[test]
fn the_model_check_catches_a_creation_stored_twice() {
    catches_from(0x5eed_0060, 9, Broken::CreationStoredTwice, NEW_CROSSING, "(g)");
}

const PHONE_341: Config = Config { tabs: 2, one_view: true, new_tabs: 2, ..WEB };

/// ADVERSARY as built, over the 300 schedules from 0x5eed03c0 whatever `QUEUE_MODEL_SEED` says:
/// nothing fails but (a), and (a) only on a change whose entry the adversary replaced
/// (`World::replaced`), which no build can keep (the header); 9 of the 300 fail so. Other seeds
/// show the kinds of the header; the window moved from 0x5eed0000, whose 300 now hold kind (1) at
/// 0x5eed0038 and kind (2) at 0x5eed00a4 (owner's decision of 2026-12-02).
#[test]
fn the_model_check_beside_a_foreign_writer_loses_only_what_it_replaced() {
    let (base, runs) = (0x5eed_03c0_u64, 300);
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
const VARIANTS: [(Broken, Config, &str); 21] = [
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
    (Broken::CreationStoredTwice, NEW_CROSSING, "(g)"),
    (Broken::RevAlwaysOne, NEW_WEB, "(a)"),
    (Broken::SentUncommitted, V350_ALONE, "(r)"),
    (Broken::CommitBeforeLook, V350_ALONE, "(r)"),
    (Broken::OldSendsArrive, V350_BESIDE_341, "(s)"),
    (Broken::ArriveAsAdd, V350_ALONE, "(t)"),
    (Broken::EndedSentUnlisted, V350_ALONE, "(u)"),
    (Broken::UndoTwice, V350_ALONE, "(v)"),
    (Broken::UndoAtAnyRev, V350_OPEN, "(v)"),
    (Broken::NoUndo, V350_ALONE, "(v)"),
    (Broken::RevUnchecked, NEW_WEB, "(w)"),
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
        "V350_ALONE" => V350_ALONE,
        "V350_BESIDE_341" => V350_BESIDE_341,
        "V350_BESIDE_340" => V350_BESIDE_340,
        "V350_BESIDE_33X" => V350_BESIDE_33X,
        "V350_UPGRADE" => V350_UPGRADE,
        "V350_OPEN" => V350_OPEN,
        "OLD_REOPENS" => OLD_REOPENS,
        "OLD_ROW" => OLD_ROW,
        "ONE_ROW_WEB" => Config { one_row: true, ..WEB },
        _ => match name.strip_suffix("_OPEN") {
            Some(base) => Config { open_states: true, ..config_named(base) },
            None => NEW_WEB,
        },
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
    let properties = ["(a)", "(b)", "(c)", "(d)", "(e)", "(f)", "(g)", "(i)", "(j)", "(k)", "(n)", "(o)", "(p)", "(q)", "(r)", "(s)", "(t)", "(u)", "(v)"];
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

/// Exploration only, not a gate: the configurations with a tab of 3.5.0 in the full environment
/// (`Config::open_states`), where another member also writes and deletes a copy, and deletes an
/// original once its `a` key was written. Over `QUEUE_MODEL_RUNS` schedules from
/// `QUEUE_MODEL_SEED`, (g)'s failures are counted by the stated open state that produced them, and
/// every one it cannot attribute is printed whole, as every failure of another property is:
/// `cargo test -p ui --lib explore_open_states -- --ignored --nocapture`.
#[test]
#[ignore]
fn explore_open_states() {
    let base = seed_base();
    for (name, cfg) in [("V350_ALONE", V350_ALONE), ("V350_BESIDE_341", V350_BESIDE_341), ("V350_BESIDE_340", V350_BESIDE_340), ("V350_BESIDE_33X", V350_BESIDE_33X), ("V350_UPGRADE", V350_UPGRADE)] {
        let mut by_state: BTreeMap<String, usize> = BTreeMap::new();
        let mut other: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for n in 0..count() {
            let Err(failure) = run(base + n, Config { open_states: true, ..cfg }) else { continue };
            let seed = format!("{:#x}", base + n);
            for line in failure.lines().skip(1) {
                let Some((_, what)) = line.split_once(": ") else { continue };
                let letter = what.split(' ').next().unwrap_or_default().to_string();
                match what.split_once("; stated open state: ") {
                    Some((_, state)) if letter == "(g)" => *by_state.entry(state.to_string()).or_default() += 1,
                    _ => {
                        if letter == "(g)" {
                            println!("UNATTRIBUTED {name} {seed}:
{failure}");
                        }
                        other.entry(letter).or_default().push(seed.clone());
                    }
                }
            }
        }
        for seeds in other.values_mut() {
            seeds.dedup();
        }
        println!("EXPLORE {name} open states from {base:#x} over {}: (g) by stated open state {by_state:?}; unattributed or other {other:?}", count());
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

/// How a catch test's window is chosen: the seeds at which one variant fails its property and the
/// seeds failing as built, over `QUEUE_MODEL_RUNS` schedules from `QUEUE_MODEL_SEED`, with
/// `QUEUE_MODEL_VARIANT`, `QUEUE_MODEL_PROPERTY` and `QUEUE_MODEL_CONFIG` as for `failing_seeds`.
#[test]
#[ignore]
fn window_search() {
    let name = std::env::var("QUEUE_MODEL_VARIANT").unwrap_or_default();
    let property = std::env::var("QUEUE_MODEL_PROPERTY").unwrap_or_default();
    let all = [Broken::None, Broken::SKeyByABuild, Broken::ReplacedReadAsLanded, Broken::ChoicesParkedAgain, Broken::SendDiscarded, Broken::CreationHistoryDerived, Broken::DependentOnCreation, Broken::ResendGoneCreation, Broken::AnyVersionAccepted, Broken::IgnoreEnds, Broken::EndsFromFreshRead, Broken::ParkWithoutReason, Broken::VersionsUnread, Broken::OldReadsNew, Broken::CreationStoredTwice, Broken::RevAlwaysOne, Broken::MoveFromKeyOnly, Broken::ForgetsUnread];
    let broken = all.into_iter().chain(VARIANTS.map(|(b, _, _)| b)).find(|b| format!("{b:?}") == name).expect("a variant");
    let cfg = config_named(&std::env::var("QUEUE_MODEL_CONFIG").unwrap_or_default());
    let base = seed_base();
    let (mut catches, mut built) = (Vec::new(), Vec::new());
    for n in 0..count() {
        if run(base + n, cfg).is_err() {
            built.push(format!("{:#x}", base + n));
        }
        if run(base + n, Config { broken, ..cfg }).err().is_some_and(|f| fails_on(&f, &property)) {
            catches.push(format!("{:#x}", base + n));
        }
    }
    println!("WINDOW {name} {property} from {base:#x} over {}: catches {} {catches:?}; as built fail {} {built:?}", count(), catches.len(), built.len());
}
