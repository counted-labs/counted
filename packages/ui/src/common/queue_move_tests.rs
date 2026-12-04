//! W3, the whole move (3.5.0): the format F1-F4 and the rules of the store M1, M2, M4, M6, and
//! every read of the new shapes as the shipped builds 3.4.0 and 3.4.1 make it.

use super::tests::MemStore;
use super::*;
use crate::common::offline_queue::{ArriveOp, MoveOf, QueuedOp, RemoveOp, WriteOp};
use serde_json::json;

const A: Uuid = Uuid::from_u128(0xa0);
const B: Uuid = Uuid::from_u128(0xb0);
const R: Uuid = Uuid::from_u128(0x9a2b0000_0000_4000_8000_0000000000e1);
const C: Uuid = Uuid::from_u128(0x9a2b0000_0000_4000_8000_0000000000c1);
const W: Uuid = Uuid::from_u128(0x9a2b0000_0000_4000_8000_0000000000f1);
const LATER: Uuid = Uuid::from_u128(0x9a2b0000_0000_4000_8000_0000000000f2);
const ORIGINAL: i64 = 41;
const DAY_MS: i64 = 24 * 3600 * 1000;

fn pair(tag: &str) -> shared::EncryptedPair {
    shared::EncryptedPair { ct: format!("ct-{tag}"), iv: format!("iv-{tag}") }
}

fn queued(id: Uuid, op: OpKind, after: Option<Uuid>) -> Value {
    serde_json::to_value(QueuedOp { id, label: String::new(), sealed_label: None, op, after, queued_at: Some(1) }).unwrap()
}

/// R: the `remove` of row 41 in A, naming C in `after`.
fn remove() -> Value {
    queued(R, OpKind::Remove(RemoveOp { project_id: A, slot: Slot::Expense, eid: None, row: Some(ORIGINAL), base_rev: Some(1), base: Some(pair("base")) }), Some(C))
}

/// C: the `arrive` in B, naming R in `of`.
fn arrive() -> Value {
    queued(C, OpKind::Arrive(ArriveOp { project_id: B, slot: Slot::Expense, eid: C, intent: pair("copy"), of: R }), None)
}

fn edit(id: Uuid, project: Uuid, row: i64) -> Value {
    queued(id, OpKind::Write(WriteOp { project_id: project, slot: Slot::Expense, eid: None, row: Some(row), base_rev: Some(1), base: Some(pair("b")), intent: pair("i") }), None)
}

fn moved(build: Build) -> MemStore {
    let mut store = MemStore::new();
    assert!(write_change_as(build, &mut store, &[remove(), arrive()]));
    store
}

fn entry(store: &mut MemStore, build: Build, id: Uuid) -> Option<Entry> {
    Snapshot::read_as(build, store).entries().into_iter().find(|e| e.id == Some(id))
}

fn status(store: &mut MemStore, build: Build, id: Uuid) -> Option<Status> {
    entry(store, build, id).map(|e| e.status)
}

fn set(store: &mut MemStore, key: String, value: Value) {
    assert!(store.set(&key, &value.to_string()));
}

fn left(store: &mut MemStore, id: Uuid, gen: i64) {
    set(store, format!("{PREFIX}x.{id}.{gen}"), json!({ "seq": 5 }));
}

fn committed(store: &mut MemStore) {
    set(store, arrived_key(C), json!({ "seq": 7, "project": B }));
}

/// Shipped builds are fixed: 3.4.0 and 3.4.1 hold an `arrive` under an `e` key and under a `v`
/// key, keep its whole value, read its project, list it, and keep an `a` key they do not know.
/// The `remove` naming it waits there, as it waits on any entry still live.
#[test]
fn a_shipped_build_holds_every_new_shape_and_keeps_the_a_key() {
    for build in [Build::V340, Build::V341] {
        let mut store = moved(Build::V350);
        committed(&mut store);
        let parked = json!({ "id": C, "label": "", "gen": 1, "seq": 9, "state": "needs_choice", "gone": "row", "op": arrive()["op"] });
        set(&mut store, version_key(C, Uuid::from_u128(1)), parked.clone());
        let snap = Snapshot::read_as(build, &mut store);
        let held: Vec<Entry> = snap.versions.get(&C).unwrap().clone();
        assert_eq!(held.len(), 2);
        assert!(held.iter().all(|v| v.op.is_none() && v.project == Some(B) && !v.creates() && v.of().is_none() && v.gone().is_none()), "{build:?}");
        assert_eq!(status(&mut store, build, C), Some(Status::Held), "{build:?}");
        assert_eq!(status(&mut store, build, R), Some(if build == Build::V340 { Status::Held } else { Status::Waits }), "{build:?}");
        assert!(!snap.committed(C) && snap.arrived_in(C).is_none());
        let live = entry(&mut store, build, C).unwrap();
        assert_eq!(live.raw(), &parked, "{build:?}: the whole value kept");
        assert_eq!(live.moving, None);
        assert_eq!(next_to_send(&snap.queue(), |_| false), None, "{build:?}: nothing of the move is sent");
        tidy(&mut store, &snap);
        assert!(store.get(&arrived_key(C)).is_some(), "{build:?}: the a key is kept");
        assert!(store.keys().iter().any(|k| k.starts_with(&format!("{PREFIX}v.{C}."))));
    }
}

/// F1 under 3.4.1, value by value: whatever 3.5.0 writes of an `arrive` is held, exactly as before.
#[test]
fn every_arrive_value_reads_as_held_in_3_4_0_and_3_4_1_and_as_3_5_0_knows_it() {
    let base = arrive();
    let with = |extra: Value| {
        let mut raw = base.clone();
        raw.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        raw
    };
    let in_op = |extra: Value| {
        let mut raw = base.clone();
        raw["op"].as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        raw
    };
    let cases: Vec<(&str, Value, Under, Option<Status>)> = vec![
        ("the arrive", base.clone(), Under::EntryKey, Some(Status::Ready)),
        ("parked as gone", with(json!({ "state": "needs_choice", "gone": "row" })), Under::EntryKey, Some(Status::Parked)),
        ("parked, its project gone, under a v key", with(json!({ "state": "needs_choice", "gone": "project", "gen": 1 })), Under::VersionKey, Some(Status::Parked)),
        ("a version with no state", with(json!({ "gen": 1 })), Under::VersionKey, Some(Status::Ready)),
        ("another gone", with(json!({ "state": "needs_choice", "gone": "later" })), Under::EntryKey, None),
        ("another state", with(json!({ "state": "later" })), Under::EntryKey, None),
        ("ends", with(json!({ "ends": [] })), Under::EntryKey, None),
        ("an eid not its own", in_op(json!({ "eid": W })), Under::EntryKey, None),
        ("of its own id", in_op(json!({ "of": C })), Under::EntryKey, None),
        ("another slot", in_op(json!({ "slot": "project" })), Under::EntryKey, None),
        ("no of", { let mut raw = base.clone(); raw["op"].as_object_mut().unwrap().remove("of"); raw }, Under::EntryKey, None),
    ];
    for (name, raw, under, want) in cases {
        let new = Entry::read_as(Build::V350, raw.clone(), under);
        assert_eq!(new.op.as_ref().map(|_| new.status), want, "{name}");
        if want.is_some() {
            assert!(new.creates() && new.of() == Some(R), "{name}");
            assert_eq!(new.discard_only(), want == Some(Status::Parked), "{name}");
        }
        for build in [Build::V340, Build::V341] {
            let old = Entry::read_as(build, raw.clone(), under);
            assert!(old.op.is_none() && old.status == Status::Held && !old.creates() && old.of().is_none(), "{name} as {build:?}");
            assert_eq!((old.project, old.raw()), (Some(B), &raw), "{name} as {build:?}");
        }
    }
    let gone = |reason: &str| Entry::read_as(Build::V350, with(json!({ "state": "needs_choice", "gone": reason })), Under::EntryKey).gone();
    assert_eq!((gone("row"), gone("project")), (Some(Gone::Row), Some(Gone::Project)));
}

/// M1, row by row: C by its `remove` R, in every read from 3.5.0.
#[test]
fn m1_the_arrive_is_what_its_remove_makes_it() {
    let mut store = moved(Build::V350);
    let c = entry(&mut store, Build::V350, C).unwrap();
    assert_eq!((c.status, c.moving.map(|m| (m.remove, m.committed))), (Status::Ready, Some((MoveOf::Live, false))), "R live: C ready");
    assert_eq!(status(&mut store, Build::V350, R), Some(Status::Waits));

    left(&mut store, R, 0);
    assert_eq!(status(&mut store, Build::V350, C), Some(Status::Leaves), "R ended, C not committed: it leaves by rule");
    let snap = Snapshot::read_as(Build::V350, &mut store);
    tidy(&mut store, &snap);
    assert!(store.get(&format!("{PREFIX}x.{C}.0")).is_some(), "the drain's tidy writes its x");

    let mut store = moved(Build::V350);
    committed(&mut store);
    left(&mut store, R, 0);
    let c = entry(&mut store, Build::V350, C).unwrap();
    assert_eq!((c.status, c.moving.map(|m| (m.remove, m.committed))), (Status::Ready, Some((MoveOf::Ended, true))), "committed: resolved by the look in B");

    let mut store = moved(Build::V350);
    set(&mut store, format!("{PREFIX}p.{A}.{}", i64::MAX - 1), json!({}));
    assert_eq!(status(&mut store, Build::V350, C), Some(Status::Leaves), "R's keys ended by a p key");

    let mut store = MemStore::new();
    assert!(write_entries(&mut store, &[arrive()]));
    let c = entry(&mut store, Build::V350, C).unwrap();
    assert_eq!((c.status, c.moving.map(|m| m.remove)), (Status::Stuck, Some(MoveOf::Unknown)), "R has no key: C waits and is listed");
    let snap = Snapshot::read_as(Build::V350, &mut store);
    let before = store.keys();
    tidy(&mut store, &snap);
    assert_eq!(store.keys(), before, "nothing is written");
    committed(&mut store);
    assert_eq!(status(&mut store, Build::V350, C), Some(Status::Stuck), "committed too");

    let mut store = moved(Build::V350);
    set(&mut store, format!("{PREFIX}l.{R}.0"), json!({ "seq": 5 }));
    assert_eq!(status(&mut store, Build::V350, C), Some(Status::Stuck), "R landed before C: listed, nothing sent");
}

/// B1: a view that holds C before R writes nothing, and once R arrives the move goes on.
#[test]
fn a_view_with_the_arrive_before_its_remove_ends_nothing() {
    let mut store = MemStore::new();
    assert!(write_entries(&mut store, &[arrive()]));
    let snap = Snapshot::read_as(Build::V350, &mut store);
    tidy(&mut store, &snap);
    assert!(!store.keys().iter().any(|k| k.starts_with(&format!("{PREFIX}x."))));
    assert!(write_entries(&mut store, &[remove()]));
    assert_eq!(status(&mut store, Build::V350, C), Some(Status::Ready));
}

/// F3, R0 from 3.5.0; 3.4.1's R0 unchanged.
#[test]
fn r0_from_3_5_0_writes_an_arrive_only_with_its_remove_first() {
    let add = queued(C, OpKind::AddExpense(shared::CreatableExpense { project_id: B, author_id: None, payload: pair("copy"), payers: vec![], debtors: vec![], history: None, client_op_id: Some(C) }), None);
    let other_of = { let mut raw = arrive(); raw["op"]["of"] = json!(W); raw };
    let lone_remove = { let mut raw = remove(); raw["after"] = json!(W); raw };
    let cases: Vec<(&str, Vec<Value>, bool, bool)> = vec![
        ("R then C", vec![remove(), arrive()], true, false),
        ("C then R", vec![arrive(), remove()], false, false),
        ("C alone", vec![arrive()], false, true),
        ("R naming an add", vec![remove(), add.clone()], false, true),
        ("C naming another remove", vec![remove(), other_of], false, false),
        ("R naming nothing written", vec![lone_remove], false, false),
        ("an edit alone", vec![edit(W, A, 3)], true, true),
    ];
    for (name, entries, v350, v341) in cases {
        assert_eq!(r0_allows(Build::V350, &entries), v350, "{name} as 3.5.0");
        assert_eq!(r0_allows(Build::V341, &entries), v341, "{name} as 3.4.1");
        assert!(r0_allows(Build::V340, &entries), "{name} as 3.4.0");
    }
}

/// `tidy` from 3.5.0 counts `of` as naming, so R's `x` outlives 30 days while C is stored, and
/// removes the `a` key only once no key of C is stored and no entry names C in `after`.
#[test]
fn tidy_counts_of_and_removes_the_a_key_last() {
    for build in [Build::V341, Build::V350] {
        let mut copy = MemStore::new();
        assert!(write_entries(&mut copy, &[arrive()]));
        left(&mut copy, R, 0);
        committed(&mut copy);
        copy.now += 40 * DAY_MS;
        let snap = Snapshot::read_as(build, &mut copy);
        tidy(&mut copy, &snap);
        let kept = copy.get(&format!("{PREFIX}x.{R}.0")).is_some();
        assert_eq!(kept, build == Build::V350, "{build:?}: 3.4.1 does not know of, as shipped");
        assert!(copy.get(&arrived_key(C)).is_some(), "{build:?}: C stored, the a key stays");
    }

    let mut store = moved(Build::V350);
    committed(&mut store);
    let snap = Snapshot::read_as(Build::V350, &mut store);
    let c = snap.entries().into_iter().find(|e| e.id == Some(C)).unwrap();
    assert!(land(&mut store, &snap, &c, Some(100)));
    store.now += 40 * DAY_MS;
    let snap = Snapshot::read_as(Build::V350, &mut store);
    tidy(&mut store, &snap);
    assert!(store.get(&arrived_key(C)).is_some() && store.get(&format!("{PREFIX}l.{C}.0")).is_some(), "R names C in after: both stay");
    let snap = Snapshot::read_as(Build::V350, &mut store);
    let r = snap.entries().into_iter().find(|e| e.id == Some(R)).unwrap();
    assert!(land(&mut store, &snap, &r, None));
    store.now += 40 * DAY_MS;
    let snap = Snapshot::read_as(Build::V350, &mut store);
    tidy(&mut store, &snap);
    assert!(store.get(&arrived_key(C)).is_some(), "l.C is a key of C, still stored");
    let snap = Snapshot::read_as(Build::V350, &mut store);
    tidy(&mut store, &snap);
    assert!(store.get(&arrived_key(C)).is_none() && store.get(&format!("{PREFIX}l.{C}.0")).is_none(), "{:?}", store.keys());
}

/// The forget dialog's count follows `of`: forgetting A takes R and a C not committed; a
/// committed C stays, for the look in B.
#[test]
fn the_forget_count_follows_of() {
    let mut store = moved(Build::V350);
    assert_eq!(Snapshot::read_as(Build::V350, &mut store).dropped_with(A), 2);
    assert_eq!(Snapshot::read_as(Build::V350, &mut store).dropped_with(B), 2);
    assert_eq!(Snapshot::read_as(Build::V341, &mut store).dropped_with(A), 1, "3.4.1 as shipped: R only");
    committed(&mut store);
    assert_eq!(Snapshot::read_as(Build::V350, &mut store).dropped_with(A), 1);
}

/// M4: the `a` key is written once, only while C and R are at the versions the look ran on and R
/// is neither parked nor overtaken.
#[test]
fn m4_commits_only_on_the_versions_looked_at() {
    let mut store = moved(Build::V350);
    let (c, r) = (entry(&mut store, Build::V350, C).unwrap(), entry(&mut store, Build::V350, R).unwrap());
    assert_eq!(commit(&mut store, Build::V341, &c, &r), Committed::Moot, "no build before 3.5.0 commits");
    assert_eq!(commit(&mut store, Build::V350, &c, &r), Committed::Done);
    let value: Value = serde_json::from_str(&store.get(&arrived_key(C)).unwrap()).unwrap();
    assert_eq!(value["project"], json!(B));
    let changes = store.changes;
    assert_eq!(commit(&mut store, Build::V350, &c, &r), Committed::Done, "written once");
    assert_eq!(store.changes, changes);

    let mut store = moved(Build::V350);
    let (c, r) = (entry(&mut store, Build::V350, C).unwrap(), entry(&mut store, Build::V350, R).unwrap());
    let snap = Snapshot::read_as(Build::V350, &mut store);
    let own = r.op.as_ref().unwrap().op.clone();
    assert!(write_version(&mut store, &snap, &r, &own, Some(NEEDS_CHOICE), Uuid::from_u128(1)));
    assert_eq!(commit(&mut store, Build::V350, &c, &r), Committed::Moot, "R is at another version");
    let parked = entry(&mut store, Build::V350, R).unwrap();
    assert_eq!(commit(&mut store, Build::V350, &c, &parked), Committed::Moot, "R parked");
    let snap = Snapshot::read_as(Build::V350, &mut store);
    let OpKind::Remove(own) = own else { panic!() };
    let choice = OpKind::Remove(RemoveOp { base: Some(pair("read")), ..own });
    assert!(write_version(&mut store, &snap, &parked, &choice, None, Uuid::from_u128(2)));
    let chosen = entry(&mut store, Build::V350, R).unwrap();
    assert_eq!(chosen.status, Status::Waits);
    assert_eq!(commit(&mut store, Build::V350, &c, &parked), Committed::Moot, "the look ran on a version since replaced by a choice");
    left(&mut store, R, 0);
    assert_eq!(commit(&mut store, Build::V350, &c, &chosen), Committed::Moot, "R overtaken");
    assert!(store.get(&arrived_key(C)).is_none());

    let mut store = moved(Build::V350);
    let (c, r) = (entry(&mut store, Build::V350, C).unwrap(), entry(&mut store, Build::V350, R).unwrap());
    store.refuse = Some(format!("{PREFIX}a."));
    assert_eq!(commit(&mut store, Build::V350, &c, &r), Committed::Storage);
}

/// M6: a discard of R while C is live and not committed is C's `x`, in one step; committed, it
/// writes nothing; with no live C, R is discarded as any entry.
#[test]
fn m6_a_discard_of_the_remove_before_the_commit_ends_the_copy() {
    let mut store = moved(Build::V350);
    assert_eq!(discard_move(&mut store, Build::V341, R), MoveDiscard::NoCopy);
    assert_eq!(discard_move(&mut store, Build::V350, R), MoveDiscard::CopyLeft);
    assert!(store.get(&format!("{PREFIX}x.{C}.0")).is_some());
    assert_eq!(status(&mut store, Build::V350, R), Some(Status::Leaves), "R leaves by Q3");

    let mut store = moved(Build::V350);
    committed(&mut store);
    let before = store.keys();
    assert_eq!(discard_move(&mut store, Build::V350, R), MoveDiscard::Committed);
    assert_eq!(store.keys(), before);

    let mut store = moved(Build::V350);
    let snap = Snapshot::read_as(Build::V350, &mut store);
    let c = snap.entries().into_iter().find(|e| e.id == Some(C)).unwrap();
    assert!(land(&mut store, &snap, &c, Some(100)));
    assert_eq!(discard_move(&mut store, Build::V350, R), MoveDiscard::NoCopy);
}

/// P2: a parked `arrive` is written by `park_arrive` only, with its reason, read back parked and
/// discard-only; no choice is ever written on it, and 3.4.1 holds that version.
#[test]
fn a_parked_arrive_is_a_version_with_its_reason_and_takes_no_choice() {
    let mut store = moved(Build::V350);
    let c = entry(&mut store, Build::V350, C).unwrap();
    let snap = Snapshot::read_as(Build::V341, &mut store);
    assert!(!park_arrive(&mut store, &snap, &c, Gone::Row, Uuid::from_u128(1)), "a 3.4.1 snapshot writes none");
    let snap = Snapshot::read_as(Build::V350, &mut store);
    let own = c.op.as_ref().unwrap().op.clone();
    assert!(!takes_version(&snap, &c, &own, None), "no choice on an arrive");
    let OpKind::Arrive(arrive_op) = own.clone() else { panic!() };
    assert!(!takes_version(&snap, &c, &OpKind::Arrive(ArriveOp { project_id: A, ..arrive_op }), Some(NEEDS_CHOICE)), "nor another target");
    assert!(takes_version(&snap, &c, &own, Some(NEEDS_CHOICE)));
    assert!(park_arrive(&mut store, &snap, &c, Gone::Row, Uuid::from_u128(1)));
    let parked = entry(&mut store, Build::V350, C).unwrap();
    assert_eq!((parked.status, parked.gen, parked.gone(), parked.discard_only()), (Status::Parked, 1, Some(Gone::Row), true));
    assert_eq!(parked.op.as_ref().unwrap().op.project_id(), B);
    assert_eq!(status(&mut store, Build::V350, R), Some(Status::Waits), "R waits on its parked C, explained by it");
    assert_eq!(status(&mut store, Build::V341, C), Some(Status::Held));
    let snap = Snapshot::read_as(Build::V350, &mut store);
    let choice = parked.op.as_ref().unwrap().op.clone();
    assert!(!write_version(&mut store, &snap, &parked, &choice, None, Uuid::from_u128(2)));
}

fn sendable(store: &mut MemStore, blocked: &[Uuid]) -> Option<Uuid> {
    let queue = Snapshot::read_as(Build::V350, store).queue();
    next_to_send(&queue, |e| e.id.is_some_and(|id| blocked.contains(&id))).and_then(|i| queue[i].id)
}

/// M2 in `next_to_send`, each condition: C not committed is sent only while R waits on it alone,
/// and a skipped C stops nothing in B.
#[test]
fn m2_a_copy_not_committed_goes_only_while_its_remove_waits_on_it_alone() {
    let mut store = moved(Build::V350);
    assert_eq!(sendable(&mut store, &[]), Some(C));
    assert_eq!(sendable(&mut store, &[R]), None, "R blocked (refused, or does not open)");

    let mut store = MemStore::new();
    assert!(write_entries(&mut store, &[edit(W, A, ORIGINAL)]));
    assert!(write_change_as(Build::V350, &mut store, &[remove(), arrive()]));
    assert!(write_entries(&mut store, &[edit(LATER, B, 9)]));
    assert_eq!(sendable(&mut store, &[]), Some(W), "W first");
    assert_eq!(sendable(&mut store, &[W]), Some(LATER), "R behind W: C skipped, and it stops nothing in B");
    let later_add = queued(LATER, OpKind::AddExpense(shared::CreatableExpense { project_id: B, author_id: None, payload: pair("n"), payers: vec![], debtors: vec![], history: None, client_op_id: Some(LATER) }), None);
    let mut store = MemStore::new();
    assert!(write_entries(&mut store, &[edit(W, A, ORIGINAL)]));
    assert!(write_change_as(Build::V350, &mut store, &[remove(), arrive()]));
    assert!(write_entries(&mut store, &[later_add]));
    assert_eq!(sendable(&mut store, &[W]), Some(LATER), "not even a later creation in B waits behind a skipped C");

    let mut store = moved(Build::V350);
    assert!(write_entries(&mut store, &[edit(LATER, B, 9)]));
    let snap = Snapshot::read_as(Build::V350, &mut store);
    let r = snap.entries().into_iter().find(|e| e.id == Some(R)).unwrap();
    let own = r.op.as_ref().unwrap().op.clone();
    assert!(write_version(&mut store, &snap, &r, &own, Some(NEEDS_CHOICE), Uuid::from_u128(1)));
    assert_eq!(sendable(&mut store, &[]), Some(LATER), "R parked: C skipped");
    committed(&mut store);
    assert_eq!(sendable(&mut store, &[]), Some(C), "committed: sent whatever R's status");

    let mut store = moved(Build::V350);
    let snap = Snapshot::read_as(Build::V350, &mut store);
    let r = snap.entries().into_iter().find(|e| e.id == Some(R)).unwrap();
    assert!(write_version(&mut store, &snap, &r, &own, Some(NEEDS_CHOICE), Uuid::from_u128(1)));
    let parked = entry(&mut store, Build::V350, R).unwrap();
    let snap = Snapshot::read_as(Build::V350, &mut store);
    let OpKind::Remove(base) = own.clone() else { panic!() };
    assert!(write_version(&mut store, &snap, &parked, &OpKind::Remove(RemoveOp { base: Some(pair("read")), ..base }), None, Uuid::from_u128(2)));
    assert_eq!(sendable(&mut store, &[]), Some(C), "chosen on: waits again");
    left(&mut store, R, 0);
    assert!(entry(&mut store, Build::V350, R).unwrap().overtaken);
    assert_eq!(sendable(&mut store, &[]), None, "R overtaken: C skipped");

    let mut store = moved(Build::V350);
    assert!(write_entries(&mut store, &[edit(LATER, B, 9), queued(W, OpKind::AddExpense(shared::CreatableExpense { project_id: B, author_id: None, payload: pair("n"), payers: vec![], debtors: vec![], history: None, client_op_id: Some(W) }), None)]));
    let snap = Snapshot::read_as(Build::V350, &mut store);
    let c = snap.entries().into_iter().find(|e| e.id == Some(C)).unwrap();
    assert!(park_arrive(&mut store, &snap, &c, Gone::Row, Uuid::from_u128(3)));
    assert_eq!(sendable(&mut store, &[]), Some(LATER), "a parked C is never sent; an edit of a row passes it");
    assert_eq!(sendable(&mut store, &[LATER]), None, "a later creation in B waits behind it (Q4)");
}

/// M2's one pass needs R before C: no build writes them otherwise, and a C met first is skipped.
#[test]
fn m2_skips_a_copy_whose_remove_comes_after_it() {
    let mut store = MemStore::new();
    assert!(write_entries(&mut store, &[arrive(), remove()]));
    assert_eq!(status(&mut store, Build::V350, C), Some(Status::Ready));
    assert_eq!(sendable(&mut store, &[]), None);
}

/// 3.4.1 as shipped on a queue without an `arrive`: `next_to_send` asks `blocked` of the same
/// entries as before, and picks the same one.
#[test]
fn m2_changes_nothing_on_a_queue_without_an_arrive() {
    let add = queued(C, OpKind::AddExpense(shared::CreatableExpense { project_id: B, author_id: None, payload: pair("copy"), payers: vec![], debtors: vec![], history: None, client_op_id: Some(C) }), None);
    for build in [Build::V341, Build::V350] {
        let mut store = MemStore::new();
        assert!(write_change_as(Build::V341, &mut store, &[remove(), add.clone()]));
        let queue = Snapshot::read_as(build, &mut store).queue();
        let mut asked = Vec::new();
        let next = next_to_send(&queue, |e| {
            asked.push(e.id);
            false
        });
        assert_eq!((next.and_then(|i| queue[i].id), asked), (Some(C), vec![Some(C)]), "{build:?}");
    }
}

/// C2: `park` refuses an R that waits on its C (it is not ready); the park writer of M3 parks it,
/// only while C is live and not committed.
#[test]
fn park_refuses_a_waiting_remove_and_the_move_s_park_writer_takes_it() {
    use crate::common::queue_send::{park, park_move, Settled};
    let mut store = moved(Build::V350);
    let r = entry(&mut store, Build::V350, R).unwrap();
    let own = r.op.as_ref().unwrap().op.clone();
    assert_eq!(park(&mut store, Build::V350, &r, &own, Uuid::from_u128(1)), Settled::Moot);
    assert_eq!(park_move(&mut store, Build::V350, &r, Uuid::from_u128(1)), Settled::Parked);
    let parked = entry(&mut store, Build::V350, R).unwrap();
    assert_eq!((parked.status, parked.gen, serde_json::to_value(&parked.op.as_ref().unwrap().op).unwrap()), (Status::Parked, 1, serde_json::to_value(&own).unwrap()));
    assert_eq!(park_move(&mut store, Build::V350, &r, Uuid::from_u128(2)), Settled::Moot, "an older version");

    let mut store = moved(Build::V350);
    committed(&mut store);
    let r = entry(&mut store, Build::V350, R).unwrap();
    assert_eq!(park_move(&mut store, Build::V350, &r, Uuid::from_u128(1)), Settled::Moot, "C committed meanwhile");
    assert_eq!(entry(&mut store, Build::V350, R).unwrap().gen, 0);
}

/// M4's read before the request relies on M1: C ready, committed, and R live.
#[test]
fn the_read_before_the_copy_s_request_needs_it_committed_and_its_remove_live() {
    use crate::common::queue_send::{before_arrive, Recheck};
    let mut store = moved(Build::V350);
    let c = entry(&mut store, Build::V350, C).unwrap();
    assert_eq!(before_arrive(&mut store, Build::V350, &c), Recheck::Moot, "not committed: no request");
    committed(&mut store);
    assert_eq!(before_arrive(&mut store, Build::V341, &c), Recheck::Moot, "no build before 3.5.0 sends one");
    assert_eq!(before_arrive(&mut store, Build::V350, &c), Recheck::Send);
    left(&mut store, R, 0);
    assert_eq!(before_arrive(&mut store, Build::V350, &c), Recheck::Moot, "R ended: only the look in B");
}

/// A creation answered 404 `PROJECT_NOT_FOUND` parks the arrive with `"gone": "project"`, never
/// as a plain parked creation.
#[test]
fn a_copy_whose_project_is_gone_is_parked_with_that_reason() {
    use crate::common::queue_send::{park_copy, settle, Parked, Settled, Step};
    let mut store = moved(Build::V350);
    committed(&mut store);
    let c = entry(&mut store, Build::V350, C).unwrap();
    assert_eq!(settle(&mut store, Build::V350, &c, &Step::Parked(Parked::CreationGone), Uuid::from_u128(1)), Settled::Parked);
    let parked = entry(&mut store, Build::V350, C).unwrap();
    assert_eq!((parked.status, parked.gone()), (Status::Parked, Some(Gone::Project)));
    assert_eq!(park_copy(&mut store, Build::V350, &parked, Gone::Row, Uuid::from_u128(2)), Settled::Moot, "parked once");
}

/// F2's "no stored entry names C in `after`" is not implied by `knows(C)` in every view: one that
/// holds R and an `a` key past 30 days but none of C's keys yet (a storage lag) keeps the `a` key.
/// Without it, C would arrive there uncommitted and be checked as if never sent.
#[test]
fn a_view_with_none_of_the_copy_s_keys_keeps_its_a_key_while_the_remove_names_it() {
    let mut store = MemStore::new();
    assert!(write_entries(&mut store, &[remove()]));
    committed(&mut store);
    store.now += 40 * DAY_MS;
    let snap = Snapshot::read_as(Build::V350, &mut store);
    tidy(&mut store, &snap);
    assert!(store.get(&arrived_key(C)).is_some());
}

/// U1 and U2's base case: the move committed through `commit`, the copy landed as row 100, then R
/// discarded by a 3.4.1 tab. Its `a` key names the move whole, and the copy is left behind.
fn left_behind_store() -> MemStore {
    let mut store = moved(Build::V350);
    let (c, r) = (entry(&mut store, Build::V350, C).unwrap(), entry(&mut store, Build::V350, R).unwrap());
    assert_eq!(commit(&mut store, Build::V350, &c, &r), Committed::Done);
    let snap = Snapshot::read_as(Build::V350, &mut store);
    let c = snap.entries().into_iter().find(|e| e.id == Some(C)).unwrap();
    assert!(land(&mut store, &snap, &c, Some(100)));
    assert!(discard_live(&mut store, Build::V341, R));
    store
}

fn behind(store: &mut MemStore) -> Vec<LeftBehind> {
    Snapshot::read_as(Build::V350, store).left_behind()
}

/// U1: the commit key holds the remove, the original's project and row beside the copy's project.
#[test]
fn u1_the_commit_key_names_the_move_whole() {
    let mut store = left_behind_store();
    let value: Value = serde_json::from_str(&store.get(&arrived_key(C)).unwrap()).unwrap();
    assert_eq!((value["project"].clone(), value["of"].clone(), value["from"].clone(), value["row"].clone()), (json!(B), json!(R), json!(A), json!(ORIGINAL)));
    assert_eq!(behind(&mut store), vec![LeftBehind { copy: C, remove: R, from: A, row: ORIGINAL, into: B, copy_end: CopyEnd::Landed }]);
    assert!(Snapshot::read_as(Build::V341, &mut store).left_behind().is_empty(), "3.4.1 reads no a key");
}

/// U2, each condition that keeps a copy from being undone.
#[test]
fn u2_never_undone() {
    let mut store = left_behind_store();
    set(&mut store, format!("{PREFIX}l.{R}.1"), json!({ "seq": 9 }));
    assert!(behind(&mut store).is_empty(), "R landed at a later generation than an old discard's x");

    let mut store = left_behind_store();
    store.remove(&format!("{PREFIX}x.{R}.0"));
    assert!(behind(&mut store).is_empty(), "R with no key");

    for project in [A, B] {
        let mut store = left_behind_store();
        let after = store.now + 1_000_000;
        set(&mut store, format!("{PREFIX}p.{project}.{after}"), json!({}));
        assert!(behind(&mut store).is_empty(), "a p key of {project} after the commit: forgotten, then joined again");
    }

    let mut store = moved(Build::V350);
    let (c, r) = (entry(&mut store, Build::V350, C).unwrap(), entry(&mut store, Build::V350, R).unwrap());
    assert_eq!(commit(&mut store, Build::V350, &c, &r), Committed::Done);
    assert!(discard_live(&mut store, Build::V341, R));
    assert_eq!(entry(&mut store, Build::V350, C).unwrap().status, Status::Ready);
    assert!(behind(&mut store).is_empty(), "C still live: M1 and M5 first");

    for queued in [edit(W, A, ORIGINAL), queued(W, OpKind::Remove(RemoveOp { project_id: A, slot: Slot::Expense, eid: None, row: Some(ORIGINAL), base_rev: Some(1), base: Some(pair("b")) }), None)] {
        let mut store = left_behind_store();
        assert!(write_entries(&mut store, &[queued]));
        assert!(behind(&mut store).is_empty(), "a live edit or delete of the original goes first");
    }

    let mut store = left_behind_store();
    let copy_remove = queued(LATER, OpKind::Remove(RemoveOp { project_id: B, slot: Slot::Expense, eid: Some(C), row: Some(100), base_rev: Some(1), base: Some(pair("c")) }), None);
    assert!(write_entries(&mut store, &[copy_remove]));
    assert!(behind(&mut store).is_empty(), "a removal of the copy is live");

    let mut store = moved(Build::V350);
    set(&mut store, arrived_key(C), json!({ "seq": 7, "project": B }));
    let snap = Snapshot::read_as(Build::V350, &mut store);
    let c = snap.entries().into_iter().find(|e| e.id == Some(C)).unwrap();
    assert!(land(&mut store, &snap, &c, Some(100)));
    assert!(discard_live(&mut store, Build::V341, R));
    assert!(behind(&mut store).is_empty(), "a short a key is never undone");
}

/// U2: a `p` key of A written before the commit is no forget of this move.
#[test]
fn u2_an_old_p_key_does_not_stop_the_undo() {
    let mut store = MemStore::new();
    set(&mut store, format!("{PREFIX}p.{A}.5"), json!({}));
    assert!(write_change_as(Build::V350, &mut store, &[remove(), arrive()]));
    let (c, r) = (entry(&mut store, Build::V350, C).unwrap(), entry(&mut store, Build::V350, R).unwrap());
    assert_eq!(commit(&mut store, Build::V350, &c, &r), Committed::Done);
    let snap = Snapshot::read_as(Build::V350, &mut store);
    let c = snap.entries().into_iter().find(|e| e.id == Some(C)).unwrap();
    assert!(land(&mut store, &snap, &c, Some(100)));
    assert!(discard_live(&mut store, Build::V341, R));
    assert_eq!(behind(&mut store).len(), 1);
}

fn copy_remove_raw() -> Value {
    queued(LATER, OpKind::Remove(RemoveOp { project_id: B, slot: Slot::Expense, eid: Some(C), row: Some(100), base_rev: Some(1), base: Some(pair("c")) }), None)
}

/// U3's one step: R' written and the `a` key removed, only while storage read again holds the copy
/// left behind; a live entry on the original that arrived since makes it write nothing.
#[test]
fn u3_the_undo_is_one_step_that_reads_again() {
    let mut store = left_behind_store();
    assert_eq!(undo_copy(&mut store, Build::V350, C, &copy_remove_raw()), Undone::Queued);
    assert!(store.get(&arrived_key(C)).is_none());
    assert_eq!(entry(&mut store, Build::V350, LATER).map(|e| (e.project, e.row())), Some((Some(B), Some(100))));
    assert!(behind(&mut store).is_empty());
    assert_eq!(undo_copy(&mut store, Build::V350, C, &copy_remove_raw()), Undone::Moot, "once");

    let mut store = left_behind_store();
    assert!(write_entries(&mut store, &[edit(W, A, ORIGINAL)]));
    let before = store.keys();
    assert_eq!(undo_copy(&mut store, Build::V350, C, &copy_remove_raw()), Undone::Moot);
    assert_eq!(store.keys(), before);
}

/// X1 at its edge: a `p` key with the very `seq` of the commit counts as written at the commit.
#[test]
fn u2_a_p_key_at_the_commit_s_own_seq_stops_the_undo() {
    for project in [A, B] {
        let mut store = left_behind_store();
        let value: Value = serde_json::from_str(&store.get(&arrived_key(C)).unwrap()).unwrap();
        let at = value["seq"].as_i64().unwrap();
        set(&mut store, format!("{PREFIX}p.{project}.{at}"), json!({}));
        assert!(behind(&mut store).is_empty(), "{project}");
        let mut store = left_behind_store();
        set(&mut store, format!("{PREFIX}p.{project}.{}", at - 1), json!({}));
        assert_eq!(behind(&mut store).len(), 1, "{project}: one ms before the commit");
    }
}
