use super::*;
use crate::common::local_storage::{LocalStorageProject, LocalStorageState};
use crate::common::offline_queue::{queued_edit_ids, queued_expenses, Entry, QueuedOp, Status};
use crate::common::queue_replay::unsent;
use crate::common::queue_store::tests::MemStore;
use crate::common::queue_store::{write_change, write_change_as, Snapshot};
use crate::common::test_fixtures::TEST_KEY;
use crate::crypto::{decrypt_json, encrypt_json, encrypt_padded_json, key_to_fragment};
use serde_json::{json, Value};
use shared::time::DateTime;
use shared::{CreatableExpense, HistoryContext, ProjectPayload, ProjectStatus};
use std::collections::{BTreeMap, HashSet};
use uuid::Uuid;

const PROJECT: Uuid = Uuid::from_u128(0x5e1f0000_0000_4000_8000_000000000001);
const SERVED_EID: Uuid = Uuid::from_u128(0x0f8e2c4a_6b1d_4e3f_9a7b_5c2d1e0f3a4b);
const ROW: i32 = 41;

fn expense_payload(name: &str) -> Value {
    json!({
        "name": name, "amount": 30.0, "expenseType": "expense", "date": "2026-11-23",
        "shares": [{"userId": 1, "amount": 30.0, "isDebt": false}, {"userId": 2, "amount": 30.0, "isDebt": true}],
        "eid": SERVED_EID, "slot": "expense"
    })
}

fn served(rev: Option<i64>) -> Expense {
    Expense { chain: None,
        id: ROW,
        author_id: None,
        project_id: PROJECT,
        created_at: DateTime::default(),
        payload: encrypt_padded_json(&TEST_KEY, &expense_payload("Taxi")).unwrap(),
        rev,
        eid: Some(SERVED_EID),
    }
}

fn history() -> Option<HistoryContext> {
    Some(HistoryContext { actor_user_id: None, payload: encrypt_json(&TEST_KEY, &"history").unwrap(), eid: Some(Uuid::from_u128(0x4e)) })
}

fn edit() -> EditableExpense {
    EditableExpense {
        id: ROW,
        project_id: PROJECT,
        author_id: None,
        payload: encrypt_padded_json(&TEST_KEY, &expense_payload("Taxi de nuit")).unwrap(),
        payers: Vec::new(),
        debtors: Vec::new(),
        history: history(),
        eid: None,
        expected_rev: None,
    }
}

fn delete() -> DeleteExpenseRequest {
    DeleteExpenseRequest { id: ROW, project_id: PROJECT, history: history(), eid: None, expected_rev: None }
}

fn project_row(rev: Option<i64>) -> ProjectDto {
    let payload = ProjectPayload { name: "Corse".into(), currency: "EUR".into(), description: Some("été".into()), status: Some(ProjectStatus::Closed), extra: Default::default() };
    ProjectDto { payload: encrypt_padded_json(&TEST_KEY, &payload).unwrap(), rev, ..crate::common::test_fixtures::make_project(&TEST_KEY, PROJECT, "Corse", "EUR") }
}

fn rename() -> ProjectEdit {
    ProjectEdit {
        project_id: PROJECT,
        name_description: Some(encrypt_json(&TEST_KEY, &("Corsica", None::<String>)).unwrap()),
        status: None,
        history: history(),
        emoji: Some(encrypt_json(&TEST_KEY, &Some("🏝️")).unwrap()),
    }
}

fn add(id: Uuid) -> OpKind {
    OpKind::AddExpense(CreatableExpense {
        project_id: PROJECT,
        author_id: None,
        payload: encrypt_padded_json(&TEST_KEY, &expense_payload("Taxi")).unwrap(),
        payers: Vec::new(),
        debtors: Vec::new(),
        history: history(),
        client_op_id: Some(id),
    })
}

/// SPEC 15.9.5: from 3.4.1 an edit is a `write` of the row served, its `eid` the clear id served
/// with it, its `base` the payload the form opened and `base_rev` that row's `rev`, the form's
/// payload as `intent`; a delete a `remove` of it; the project's fields a `write` of the project
/// row, its `intent` the row opened with the edit applied, its status untouched. No history entry
/// is queued: it is built when the entry is sent.
#[test]
fn under_3_4_1_each_form_queues_what_its_user_meant() {
    let row = served(Some(3));
    let edited = edit();
    assert_eq!(
        json_of(&edit_of(Build::V341, edited.clone(), &row)),
        json_of(&OpKind::Write(WriteOp { project_id: PROJECT, slot: Slot::Expense, eid: Some(SERVED_EID), row: Some(41), base_rev: Some(3), base: Some(row.payload.clone()), intent: edited.payload }))
    );
    assert_eq!(
        json_of(&removal_of(Build::V341, delete(), Some(&row))),
        json_of(&OpKind::Remove(RemoveOp { project_id: PROJECT, slot: Slot::Expense, eid: Some(SERVED_EID), row: Some(41), base_rev: Some(3), base: Some(row.payload.clone()) }))
    );
    let project = project_row(Some(5));
    let OpKind::Write(w) = project_fields_of(Build::V341, rename(), &project, &TEST_KEY).unwrap() else { panic!("not a write") };
    assert_eq!((w.project_id, w.slot, w.eid, w.row, w.base_rev, w.base.as_ref()), (PROJECT, Slot::Project, None, None, Some(5), Some(&project.payload)));
    let meant: ProjectPayload = decrypt_json(&TEST_KEY, &w.intent).unwrap();
    assert_eq!((meant.name.as_str(), meant.description.as_deref(), meant.emoji().as_deref(), meant.currency.as_str()), ("Corsica", None, Some("🏝️"), "EUR"));
    assert_eq!(meant.status, Some(ProjectStatus::Closed), "the status opened, untouched");
    let queued = serde_json::to_string(&OpKind::Write(w)).unwrap();
    assert!(!queued.contains("history"), "{queued}");
}

fn status_of(op: OpKind) -> Status {
    let raw = serde_json::to_value(QueuedOp { id: Uuid::from_u128(0x77), label: String::new(), sealed_label: None, op, after: None, queued_at: None }).unwrap();
    Entry::read_as(Build::V341, raw, crate::common::offline_queue::Under::EntryKey).status
}

/// Owner's decision: a row served with no `rev` (a server before 3.4.1, a row cached before its
/// upgrade) gives its payload as `base`, the pair served, with no `base_rev`: every form queues a
/// based entry, ready (its replay is `write_fresh`'s: merged by content, a row of the old format
/// written only while served under that pair). Only a delete of a row the page did not hold has no
/// base, and parks.
#[test]
fn a_row_served_without_a_rev_is_queued_with_its_base_and_is_ready() {
    let row = served(None);
    let OpKind::Write(w) = edit_of(Build::V341, edit(), &row) else { panic!("not a write") };
    assert_eq!((w.base_rev, w.base.as_ref()), (None, Some(&row.payload)));
    let OpKind::Remove(r) = removal_of(Build::V341, delete(), Some(&row)) else { panic!("not a remove") };
    assert_eq!((r.base_rev, r.base.as_ref()), (None, Some(&row.payload)));
    let project = project_row(None);
    let OpKind::Write(p) = project_fields_of(Build::V341, rename(), &project, &TEST_KEY).unwrap() else { panic!("not a write") };
    assert_eq!((p.base_rev, p.base.as_ref()), (None, Some(&project.payload)));
    for op in [OpKind::Write(w), OpKind::Remove(r), OpKind::Write(p)] {
        assert_eq!(status_of(op.clone()), Status::Ready, "{op:?}");
    }
    assert_eq!(status_of(removal_of(Build::V341, delete(), None)), Status::Parked, "no row held: no base");
}

/// `rev` counts from 1 (SPEC 15.9.3): a row served with a `rev` of 0 or below gives its base with
/// no `base_rev`, as Q1 holds a `base_rev` below 1.
#[test]
fn a_rev_below_1_gives_the_base_without_a_rev() {
    for rev in [0, -1, i64::MIN] {
        let row = served(Some(rev));
        let OpKind::Write(w) = edit_of(Build::V341, edit(), &row) else { panic!("not a write") };
        assert_eq!((w.base_rev, w.base.as_ref()), (None, Some(&row.payload)), "{rev}");
        let OpKind::Remove(r) = removal_of(Build::V341, delete(), Some(&row)) else { panic!("not a remove") };
        assert_eq!((r.base_rev, r.base.as_ref()), (None, Some(&row.payload)), "{rev}");
        let project = project_row(Some(rev));
        let OpKind::Write(p) = project_fields_of(Build::V341, rename(), &project, &TEST_KEY).unwrap() else { panic!("not a write") };
        assert_eq!((p.base_rev, p.base.as_ref()), (None, Some(&project.payload)), "{rev}");
    }
    let OpKind::Write(w) = edit_of(Build::V341, edit(), &served(Some(1))) else { panic!("not a write") };
    assert_eq!(w.base_rev, Some(1));
}

/// Owner's decision: a status is never queued as a project field, nor a change of another project.
#[test]
fn a_status_or_another_project_is_no_project_field() {
    let status = ProjectEdit { status: Some(ProjectStatus::Closed), ..rename() };
    assert!(project_fields_of(Build::V341, status.clone(), &project_row(Some(1)), &TEST_KEY).is_err());
    let elsewhere = ProjectDto { id: Uuid::from_u128(0x99), ..project_row(Some(1)) };
    assert!(project_fields_of(Build::V341, rename(), &elsewhere, &TEST_KEY).is_err());
    assert_eq!(json_of(&project_fields_of(Build::V340, status.clone(), &elsewhere, &TEST_KEY).unwrap()), json_of(&OpKind::EditProject(status)), "3.4.0 as before");
}

fn json_of(op: &OpKind) -> String {
    serde_json::to_string(op).unwrap()
}

/// Proof (2): under 3.4.0 each form queues, byte for byte, the op it queued at b929b072, where the
/// edit modal queued `OpKind::EditExpense(payload)`, the delete action and the move
/// `OpKind::DeleteExpense(req)`, and the project modal `OpKind::EditProject(ProjectEdit { .. })`,
/// whatever row was served.
#[test]
fn under_3_4_0_each_form_queues_the_op_it_queued_before() {
    let (edit, delete, rename) = (edit(), delete(), rename());
    for row in [served(Some(3)), served(None)] {
        assert_eq!(json_of(&edit_of(Build::V340, edit.clone(), &row)), json_of(&OpKind::EditExpense(edit.clone())));
        assert_eq!(json_of(&removal_of(Build::V340, delete.clone(), Some(&row))), json_of(&OpKind::DeleteExpense(delete.clone())));
    }
    assert_eq!(json_of(&removal_of(Build::V340, delete.clone(), None)), json_of(&OpKind::DeleteExpense(delete)));
    for project in [project_row(Some(5)), project_row(None)] {
        assert_eq!(json_of(&project_fields_of(Build::V340, rename.clone(), &project, &TEST_KEY).unwrap()), json_of(&OpKind::EditProject(rename.clone())));
    }
}

fn queued(id: u128, op: OpKind, after: Option<Uuid>) -> QueuedOp {
    QueuedOp { id: Uuid::from_u128(id), label: String::new(), sealed_label: Some(encrypt_json(&TEST_KEY, &"Taxi").unwrap()), op, after, queued_at: Some(1_700_000_000) }
}

fn raws(ops: &[QueuedOp]) -> Vec<Value> {
    ops.iter().map(|op| serde_json::to_value(op).unwrap()).collect()
}

/// Each action as the forms queue it under `build`: an edit, a delete, a move (its delete naming
/// its add, written first), an add, and the project's fields.
fn actions(build: Build) -> Vec<(&'static str, Vec<QueuedOp>)> {
    actions_on(build, Some(1))
}

fn actions_on(build: Build, rev: Option<i64>) -> Vec<(&'static str, Vec<QueuedOp>)> {
    let row = served(rev);
    let moved_add = Uuid::from_u128(0x9a2b0000_0000_4000_8000_0000000000a2);
    vec![
        ("edit", vec![queued(0x9a2b0000_0000_4000_8000_0000000000e1, edit_of(build, edit(), &row), None)]),
        ("delete", vec![queued(0x9a2b0000_0000_4000_8000_0000000000d1, removal_of(build, delete(), Some(&row)), None)]),
        ("move", vec![queued(0x9a2b0000_0000_4000_8000_0000000000d2, removal_of(build, delete(), Some(&row)), Some(moved_add)), queued(moved_add.as_u128(), add(moved_add), None)]),
        ("add", vec![queued(0x9a2b0000_0000_4000_8000_0000000000a1, add(Uuid::from_u128(0x9a2b0000_0000_4000_8000_0000000000a1)), None)]),
        ("project", vec![queued(0x9a2b0000_0000_4000_8000_0000000000f1, project_fields_of(build, rename(), &project_row(rev), &TEST_KEY).unwrap(), None)]),
    ]
}

/// Proof (2), storage: under 3.4.0 a handler writes storage exactly as `write_change` wrote it at
/// b929b072, key for key and byte for byte.
#[test]
fn under_3_4_0_a_handler_writes_storage_as_before() {
    for (name, ops) in actions(Build::V340) {
        let (mut before, mut now) = (MemStore::new(), MemStore::new());
        assert!(write_change(&mut before, &raws(&ops)), "{name}");
        assert!(write_change_as(Build::V340, &mut now, &raws(&ops)), "{name}");
        assert_eq!(before.map, now.map, "{name}");
    }
}

/// Proof (1), each form: every set of entries a form writes under 3.4.1 passes `write_change_as`
/// (R0: only a move's `remove` names its add), and none is of a type up to 3.4.0 but the add.
#[test]
fn under_3_4_1_every_form_s_entries_pass_r0_and_none_is_an_old_type_but_an_add() {
    for (name, ops) in actions(Build::V341) {
        let mut store = MemStore::new();
        assert!(write_change_as(Build::V341, &mut store, &raws(&ops)), "{name}");
        for op in &ops {
            assert!(matches!(op.op, OpKind::Write(_) | OpKind::Remove(_) | OpKind::AddExpense(_)), "{name}: {:?}", op.op);
        }
    }
    let old_move = actions(Build::V340).remove(2).1;
    assert!(!write_change_as(Build::V341, &mut MemStore::new(), &raws(&old_move)), "3.4.0's move breaks R0 under 3.4.1");
}

fn holding() -> LocalStorageState {
    LocalStorageState {
        projects: vec![LocalStorageProject { project_id: PROJECT, encryption_key: Some(key_to_fragment(&TEST_KEY)), ..Default::default() }],
        ..Default::default()
    }
}

#[derive(Debug, PartialEq)]
struct Shown {
    pending: usize,
    statuses: Vec<Status>,
    names: Vec<String>,
    rows: Vec<(i32, String)>,
    edited: HashSet<i32>,
    unsent: usize,
}

fn shown(build: Build, ops: &[QueuedOp]) -> Shown {
    let mut store = MemStore::new();
    assert!(write_change_as(build, &mut store, &raws(ops)));
    let queue = Snapshot::read_as(build, &mut store).queue();
    let now = DateTime::from_unix_millis(2_000_000).unwrap();
    Shown {
        pending: queue.len(),
        statuses: queue.iter().map(|e| e.status).collect(),
        names: queue.iter().map(|e| e.name_under(std::iter::once(&TEST_KEY))).collect(),
        rows: queued_expenses(&queue, PROJECT, now).into_iter().map(|e| (e.id, decrypt_json::<Value>(&TEST_KEY, &e.payload).unwrap()["name"].to_string())).collect(),
        edited: queued_edit_ids(&queue, PROJECT),
        unsent: unsent(&queue, &holding(), &BTreeMap::new()).len(),
    }
}

/// Proof (4): for the same action the queue shows the same thing under 3.4.1 as under 3.4.0: as
/// many pending entries, each with its status and name, the same pending rows (`queued_expenses`),
/// the same rows flagged "En attente" (`queued_edit_ids`), and nothing listed as unsent.
#[test]
fn the_queue_shows_the_same_thing_under_3_4_1_as_under_3_4_0() {
    for ((name, old), (_, new)) in actions(Build::V340).into_iter().zip(actions(Build::V341)) {
        let (before, after) = (shown(Build::V340, &old), shown(Build::V341, &new));
        assert_eq!(before, after, "{name}");
        assert_eq!(before.unsent, 0, "{name}");
    }
    assert_eq!(shown(Build::V341, &actions(Build::V341)[0].1).edited, [ROW].into(), "an edit flags its row");
    assert_eq!(shown(Build::V341, &actions(Build::V341)[3].1).rows.len(), 1, "an add is a pending row");
}

/// The browser report (a toast, a badge and a sheet after one offline edit): for a row served with
/// no `rev`, the queue shows under 3.4.1 what it shows for a row with one, and what 3.4.0 shows: no
/// entry parked, nothing listed as unsent, and a move's `remove` waiting on its add only.
#[test]
fn a_row_served_without_a_rev_shows_the_same_thing_as_one_with_a_rev() {
    for ((name, with_rev), (_, without)) in actions_on(Build::V341, Some(1)).into_iter().zip(actions_on(Build::V341, None)) {
        let (before, after) = (shown(Build::V341, &with_rev), shown(Build::V341, &without));
        assert_eq!(before, after, "{name}");
        assert!(!after.statuses.contains(&Status::Parked), "{name}: {:?}", after.statuses);
        assert_eq!(after.unsent, 0, "{name}");
    }
}

#[test]
fn a_name_the_user_left_alone_keeps_the_confirmed_row_s_name_offline() {
    let served = crate::common::test_fixtures::make_project(&TEST_KEY, PROJECT, "Corsica", "EUR");
    let described = name_description_of(Build::V341, ("Corse".into(), Some("hiver".into())), ("Corse", "ete"), &served, &TEST_KEY).unwrap();
    assert_eq!(described, ("Corsica".to_string(), Some("hiver".to_string())), "the name another device changed stands, the description is the user's");
    let padded = name_description_of(Build::V341, ("Corse".into(), Some("ete".into())), (" Corse ", "ete "), &served, &TEST_KEY).unwrap();
    assert_eq!(padded.0, "Corsica", "a name shown with spaces around it and left alone is not a change");
}
