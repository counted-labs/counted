use super::*;
use crate::common::offline_queue::{RemoveOp, NEEDS_CHOICE};
use crate::common::queue_store::tests::MemStore;
use crate::common::queue_store::{forget, land, version_key, write_entries, write_version, PREFIX};
use crate::common::test_fixtures::TEST_KEY;
use crate::common::write_fresh::KeySealer;
use crate::crypto::{decrypt, encrypt_padded_json};
use serde_json::json;
use shared::merge::{Group, Payload};
use shared::{DeleteExpenseRequest, EncryptedPair, HistoryAction, HistoryEntity};

const PROJECT: Uuid = Uuid::from_u128(0x5e1f0000_0000_4000_8000_000000000001);
const ENTRY: Uuid = Uuid::from_u128(0x9a2b0000_0000_4000_8000_000000000002);
const SERVED: Uuid = Uuid::from_u128(0x0f8e2c4a_6b1d_4e3f_9a7b_5c2d1e0f3a4b);
const OTHER_KEY: [u8; 32] = [7u8; 32];

fn pair(tag: &str) -> EncryptedPair {
    EncryptedPair { ct: format!("ct-{tag}"), iv: format!("iv-{tag}") }
}

fn sealer() -> KeySealer<'static> {
    KeySealer(&TEST_KEY)
}

fn p(v: serde_json::Value) -> Payload {
    match v {
        serde_json::Value::Object(m) => m,
        other => panic!("not an object: {other}"),
    }
}

fn taxi(eid: Uuid) -> Payload {
    p(json!({
        "name": "Taxi", "amount": 30.0, "expenseType": "expense", "date": "2026-11-23",
        "shares": [{"userId": 1, "amount": 30.0, "isDebt": false}, {"userId": 2, "amount": 30.0, "isDebt": true}],
        "eid": eid, "slot": "expense"
    }))
}

fn creation_of(intent: &Payload) -> WriteOp {
    WriteOp { project_id: PROJECT, slot: Slot::Expense, eid: Some(ENTRY), row: None, base_rev: None, base: None, intent: encrypt_padded_json(&TEST_KEY, intent).unwrap() }
}

fn worded(line: Line) -> String {
    match line {
        Line::Added(name) => format!("Added: {name}"),
        Line::Edited(name) => format!("Edited: {name}"),
        Line::Deleted(name) => format!("Deleted: {name}"),
        Line::Moved(name) => format!("Moved: {name}"),
        Line::ProjectEdited(name) => format!("ProjectEdited: {name}"),
        Line::NameChanged { from, to } => format!("Name: {from} -> {to}"),
        Line::DescriptionAdded(value) => format!("Description added: {value}"),
        Line::DescriptionRemoved(value) => format!("Description removed: {value}"),
        Line::DescriptionChanged { from, to } => format!("Description: {from} -> {to}"),
    }
}

fn acting() -> History {
    History { actor: Some(3), summary: worded }
}

fn nobody() -> History {
    History { actor: None, summary: worded }
}

fn opened(pair: &EncryptedPair) -> serde_json::Value {
    serde_json::from_str(&decrypt(&TEST_KEY, pair).unwrap()).unwrap()
}

/// W1, 15.9.1: the creation's id travels in clear once, as `client_op_id`; the history entry's id
/// is another, sealed in its payload; no actor, author or share is in clear.
#[test]
fn a_creation_request_names_its_id_once_and_nothing_in_clear_beside_it() {
    let write = creation_of(&taxi(ENTRY));
    let request = creation_request(ENTRY, &write, &sealer(), &acting()).unwrap();
    assert_eq!((request.project_id, request.client_op_id, request.author_id), (PROJECT, Some(ENTRY), None));
    assert!(request.payers.is_empty() && request.debtors.is_empty());
    assert_eq!(request.payload, write.intent, "the sealed intent is sent as it is");
    let history = request.history.clone().unwrap();
    assert_eq!(history.actor_user_id, None);
    assert_ne!(history.eid, Some(ENTRY));
    let sealed = opened(&history.payload);
    assert_eq!((sealed["eid"].clone(), sealed["slot"].clone()), (json!(history.eid.unwrap()), json!("history")));
    let recorded: HistoryPayload = serde_json::from_value(sealed).unwrap();
    assert_eq!((recorded.summary.as_str(), recorded.actor_user_id, recorded.entity_id), ("Added: Taxi", Some(3), None));
    assert_eq!((recorded.action, recorded.entity), (Some(HistoryAction::Created), Some(HistoryEntity::Expense)));
    let wire = serde_json::to_string(&request).unwrap();
    assert_eq!(wire.matches(&ENTRY.to_string()).count(), 1, "{wire}");
    let fields = serde_json::from_str::<serde_json::Value>(&wire).unwrap();
    assert!(fields["authorId"].is_null() && fields["history"]["actorUserId"].is_null(), "{wire}");
}

/// 15.9.1: a creation's history id is drawn at random at each send, since a creation's id is sent
/// as its row's; the server stores only the first, as a repeat returns before its history insert.
#[test]
fn two_sends_of_one_creation_draw_two_history_ids() {
    let write = creation_of(&taxi(ENTRY));
    let first = creation_request(ENTRY, &write, &sealer(), &acting()).unwrap();
    let second = creation_request(ENTRY, &write, &sealer(), &acting()).unwrap();
    let (a, b) = (first.history.unwrap().eid.unwrap(), second.history.unwrap().eid.unwrap());
    assert_ne!(a, b);
    assert_eq!((first.client_op_id, first.payload), (second.client_op_id, second.payload), "the row's id and payload are the same");
    assert!(creation_request(ENTRY, &write, &sealer(), &nobody()).unwrap().history.is_none());
}

#[test]
fn an_intent_bound_to_another_id_is_refused() {
    let other = Uuid::from_u128(0x0b);
    assert_eq!(creation_request(ENTRY, &creation_of(&taxi(other)), &sealer(), &nobody()).err(), Some(Refusal::EntryUnreadable));
    let mut unbound = taxi(ENTRY);
    unbound.remove("eid");
    unbound.remove("slot");
    assert_eq!(creation_request(ENTRY, &creation_of(&unbound), &sealer(), &nobody()).err(), Some(Refusal::EntryUnreadable), "W1: a creation writes both keys");
    let mut participant = taxi(ENTRY);
    participant.insert("slot".into(), json!("participant"));
    assert_eq!(creation_request(ENTRY, &creation_of(&participant), &sealer(), &nobody()).err(), Some(Refusal::EntryUnreadable), "R1");
    let mut unnamed = taxi(ENTRY);
    unnamed.insert("name".into(), json!(" "));
    assert_eq!(creation_request(ENTRY, &creation_of(&unnamed), &sealer(), &nobody()).err(), Some(Refusal::Unfixable(vec![Group::Known("name")])));
    let foreign = WriteOp { intent: encrypt_padded_json(&OTHER_KEY, &taxi(ENTRY)).unwrap(), ..creation_of(&taxi(ENTRY)) };
    assert_eq!(creation_request(ENTRY, &foreign, &sealer(), &nobody()).err(), Some(Refusal::EntryDoesNotOpen), "under another key: never sent");
}

fn write_op(row: Option<i64>, eid: Option<Uuid>) -> WriteOp {
    WriteOp { project_id: PROJECT, slot: Slot::Expense, eid, row, base_rev: Some(4), base: Some(pair("base")), intent: pair("intent") }
}

fn landing<'a>(at: Address, before: &'a Payload, after: Option<&'a Payload>) -> Landing<'a> {
    Landing { id: ENTRY, at, before, after, changed: &[] }
}

const ROW_41: Address = Address::Expense { project_id: PROJECT, row: 41 };

/// 15.9.5: the history entry is built when the replay sends, named after the row as merged, with
/// the action and the entity the forms set.
#[test]
fn the_history_names_the_merged_row_and_its_action() {
    let before = taxi(SERVED);
    let mut after = taxi(SERVED);
    after.insert("name".into(), json!("Taxi de nuit"));
    let edited = replay_history(&landing(ROW_41, &before, Some(&after)), false, &acting()).unwrap();
    assert_eq!((edited.summary.as_str(), edited.actor_user_id, edited.entity_id), ("Edited: Taxi de nuit", Some(3), Some(41)));
    assert_eq!((edited.action, edited.entity), (Some(HistoryAction::Updated), Some(HistoryEntity::Expense)));
    let deleted = replay_history(&landing(ROW_41, &after, None), false, &acting()).unwrap();
    assert_eq!((deleted.summary.as_str(), deleted.entity_id, deleted.action), ("Deleted: Taxi de nuit", Some(41), Some(HistoryAction::Deleted)));
    let project = p(json!({ "name": "Corse", "currency": "EUR" }));
    let renamed = replay_history(&landing(Address::Project(PROJECT), &project, Some(&project)), false, &acting()).unwrap();
    assert_eq!((renamed.summary.as_str(), renamed.entity_id), ("ProjectEdited: Corse", None));
    assert_eq!((renamed.action, renamed.entity), (Some(HistoryAction::Updated), Some(HistoryEntity::Project)));
}

/// A queued project edit records the line `edit_project_modal` records online: each of the name
/// and the description that differs, joined with " • ", or the name when neither does.
#[test]
fn a_project_edit_records_what_the_form_records() {
    let project = |name: &str, description: serde_json::Value| p(json!({ "name": name, "currency": "EUR", "description": description }));
    let none = serde_json::Value::Null;
    let cases = [
        (project("Corse", none.clone()), project("Corsica", none.clone()), "Name: Corse -> Corsica"),
        (project("Corse", none.clone()), project("Corse", json!("été")), "Description added: été"),
        (project("Corse", json!("été")), project("Corse", none.clone()), "Description removed: été"),
        (project("Corse", json!("été")), project("Corse", json!("hiver")), "Description: été -> hiver"),
        (project("Corse", json!("été")), project("Corsica", json!("hiver")), "Name: Corse -> Corsica • Description: été -> hiver"),
        (project("Corse", json!("été")), project("Corse", json!("été")), "ProjectEdited: Corse"),
        (project("Corse", none.clone()), project("Corse", json!("")), "ProjectEdited: Corse"),
    ];
    for (before, after, want) in cases {
        let recorded = replay_history(&landing(Address::Project(PROJECT), &before, Some(&after)), false, &acting()).unwrap();
        assert_eq!(recorded.summary, want);
        assert_eq!((recorded.action, recorded.entity, recorded.entity_id), (Some(HistoryAction::Updated), Some(HistoryEntity::Project), None));
    }
}

#[test]
fn a_move_s_remove_is_recorded_as_moved() {
    let row = taxi(SERVED);
    let moved = replay_history(&landing(ROW_41, &row, None), true, &acting()).unwrap();
    assert_eq!((moved.summary.as_str(), moved.entity_id, moved.action), ("Moved: Taxi", Some(41), Some(HistoryAction::Deleted)));
    let after = taxi(SERVED);
    let edit = replay_history(&landing(ROW_41, &row, Some(&after)), true, &acting()).unwrap();
    assert_eq!(edit.action, Some(HistoryAction::Updated), "only a remove is a move's");
}

/// Review fix 2: a device that acts as no participant of the project records what 3.4.0 records:
/// an edit credited to the author of the row read at send, or nothing when it names none
/// (`edit_expense_modal`: the editor, else the expense's author); a delete, a move's included, as
/// actor 0 (`delete_expense_request` with `unwrap_or(0)`); a project edit with no actor
/// (`edit_project_modal`). A creation without an actor records nothing, as before.
#[test]
fn with_no_identity_the_history_is_the_one_3_4_0_records() {
    let mut authored = taxi(SERVED);
    authored.insert("authorId".into(), json!(5));
    let after = named("Taxi de nuit");
    let edit = replay_history(&landing(ROW_41, &authored, Some(&after)), false, &nobody()).unwrap();
    assert_eq!((edit.actor_user_id, edit.summary.as_str()), (Some(5), "Edited: Taxi de nuit"));
    assert!(replay_history(&landing(ROW_41, &taxi(SERVED), Some(&after)), false, &nobody()).is_none(), "no author either: nothing");
    for moved in [false, true] {
        let removed = replay_history(&landing(ROW_41, &authored, None), moved, &nobody()).unwrap();
        assert_eq!((removed.actor_user_id, removed.action), (Some(0), Some(HistoryAction::Deleted)));
    }
    let project = p(json!({ "name": "Corse", "currency": "EUR" }));
    let renamed = replay_history(&landing(Address::Project(PROJECT), &project, Some(&project)), false, &nobody()).unwrap();
    assert_eq!((renamed.actor_user_id, renamed.entity), (None, Some(HistoryEntity::Project)));
    let acting = replay_history(&landing(ROW_41, &authored, Some(&after)), false, &acting()).unwrap();
    assert_eq!(acting.actor_user_id, Some(3), "the editor first");
    assert!(creation_request(ENTRY, &creation_of(&taxi(ENTRY)), &sealer(), &nobody()).unwrap().history.is_none());
}

#[test]
fn fresh_entry_keeps_every_field_of_a_write_and_a_remove() {
    let write = fresh_entry(ENTRY, 3, &OpKind::Write(write_op(Some(41), Some(SERVED)))).unwrap();
    assert_eq!(
        write,
        write_fresh::Entry {
            id: ENTRY,
            gen: 3,
            project_id: PROJECT,
            slot: write_fresh::Slot::Expense,
            eid: Some(SERVED),
            row: Some(41),
            base_rev: Some(4),
            base: Some(pair("base")),
            op: Op::Write { intent: pair("intent") },
        }
    );
    let remove = RemoveOp { project_id: PROJECT, slot: Slot::Expense, eid: None, row: Some(7), base_rev: None, base: None };
    let removed = fresh_entry(ENTRY, 0, &OpKind::Remove(remove)).unwrap();
    assert_eq!((removed.gen, removed.eid, removed.row, removed.base_rev, removed.base, removed.op), (0, None, Some(7), None, None, Op::Remove));
    let project = WriteOp { slot: Slot::Project, eid: None, row: None, ..write_op(None, None) };
    let row = fresh_entry(ENTRY, 1, &OpKind::Write(project)).unwrap();
    assert_eq!((row.slot, row.eid, row.row), (write_fresh::Slot::Project, None, None));
}

/// The test it replaces cast with `as i32`, which wraps 2^32 + 41 onto row 41.
#[test]
fn a_row_outside_i32_is_unaddressed_not_wrapped() {
    for row in [i64::from(i32::MAX) + 1, (1 << 32) + 41, i64::from(i32::MIN) - 1] {
        assert_eq!(fresh_entry(ENTRY, 0, &OpKind::Write(write_op(Some(row), None))), Err(Refusal::Unaddressed), "{row}");
        let remove = RemoveOp { project_id: PROJECT, slot: Slot::Expense, eid: None, row: Some(row), base_rev: Some(1), base: Some(pair("base")) };
        assert_eq!(fresh_entry(ENTRY, 0, &OpKind::Remove(remove)), Err(Refusal::Unaddressed), "{row}");
    }
    assert_eq!(fresh_entry(ENTRY, 0, &OpKind::Write(write_op(Some(i64::from(i32::MAX)), None))).unwrap().row, Some(i32::MAX));
}

/// Owner's decision of 2026-11-25: an entry with no row that names a queued creation in `after`
/// is refused and listed, never addressed through it.
#[test]
fn an_entry_naming_a_queued_creation_is_unaddressed() {
    let creation = Uuid::from_u128(0xc0);
    let write = WriteOp { row: None, eid: Some(creation), ..write_op(None, None) };
    assert_eq!(fresh_entry(ENTRY, 0, &OpKind::Write(write.clone())), Err(Refusal::Unaddressed));
    let unbased = WriteOp { base: None, base_rev: None, ..write };
    assert_eq!(fresh_entry(ENTRY, 1, &OpKind::Write(unbased)), Err(Refusal::Unaddressed), "not taken for a creation");
    let remove = RemoveOp { project_id: PROJECT, slot: Slot::Expense, eid: Some(creation), row: None, base_rev: Some(1), base: Some(pair("base")) };
    assert_eq!(fresh_entry(ENTRY, 0, &OpKind::Remove(remove)), Err(Refusal::Unaddressed));
}

/// Owner's decision of 2026-11-25, on purpose and not a gap: an edit with no row naming in `after`
/// a creation that has LANDED, its `eid` the creation's, is refused as unaddressed and nothing is
/// sent, although `Snapshot::addressed` could resolve the row the creation landed as. It is never
/// resolved through `after`; no build writes such an entry (R0), and one that exists is listed.
#[test]
fn an_edit_naming_a_landed_creation_is_unaddressed_by_decision_and_nothing_is_sent() {
    let creation = Uuid::from_u128(0x9a2b0000_0000_4000_8000_0000000000c0);
    let mut store = MemStore::new();
    let raw = json!({ "id": creation, "label": "", "op": { "type": "write", "project_id": PROJECT, "slot": "expense", "eid": creation, "row": null, "base_rev": null, "base": null, "intent": sealed_under(&TEST_KEY, &taxi(creation)) } });
    assert!(write_entries(&mut store, &[raw]));
    let snap = Snapshot::read_as(Build::V341, &mut store);
    let landed = snap.queue().remove(0);
    assert!(land(&mut store, &snap, &landed, Some(57)));
    let edit = json!({ "id": ENTRY, "label": "", "after": creation, "op": { "type": "write", "project_id": PROJECT, "slot": "expense", "eid": creation, "row": null, "base_rev": 1, "base": sealed_under(&TEST_KEY, &taxi(creation)), "intent": sealed_under(&TEST_KEY, &named("Taxi de nuit")) } });
    assert!(write_entries(&mut store, &[edit]));
    let snap = Snapshot::read_as(Build::V341, &mut store);
    let entry = live(&mut store);
    assert_eq!((entry.status, snap.addressed(&entry)), (Status::Ready, Some((57, creation))), "resolvable, and deliberately not resolved");
    let mut server = Server::holding(&taxi(creation));
    assert_eq!(sending(&mut server, &entry), Step::Refused(Refusal::Unaddressed));
    assert!(server.requests.is_empty(), "nothing is sent");
}

#[test]
fn old_types_and_creations_are_not_converted() {
    let creation = WriteOp { row: None, base_rev: None, base: None, ..write_op(None, Some(ENTRY)) };
    assert_eq!(fresh_entry(ENTRY, 0, &OpKind::Write(creation)), Err(Refusal::Creation));
    let delete = DeleteExpenseRequest { id: 3, project_id: PROJECT, history: None, eid: None, expected_rev: None };
    assert_eq!(fresh_entry(ENTRY, 0, &OpKind::DeleteExpense(delete)), Err(Refusal::EntryUnreadable));
    assert_eq!(fresh_entry(ENTRY, -1, &OpKind::Write(write_op(Some(41), None))), Err(Refusal::EntryUnreadable), "a generation below 0");
}

const ROW: i64 = 41;

struct Stored {
    pair: EncryptedPair,
    rev: i64,
    eid: Option<Uuid>,
}

/// A server that checks `expected_rev` and the clear id as `revisions::check` does, answers a
/// repeated creation with the row stored under its id and no second history entry, as
/// `server/expenses/mod.rs` does, leaves out a history entry under a taken id, and can be told to
/// answer stale, to answer for it, or to apply a request and lose its answer.
#[derive(Default)]
struct Server {
    row: Option<Stored>,
    stale: usize,
    forced: Option<Answer>,
    lose: bool,
    project_gone: bool,
    no_rev: bool,
    forced_create: Option<Created>,
    listed: Option<Listed>,
    read_unreachable: bool,
    created: Vec<ExpenseWithPayments>,
    history: Vec<Uuid>,
    requests: Vec<&'static str>,
    writes: Vec<Outgoing>,
    deletes: Vec<Deletion>,
}

impl Server {
    fn holding(payload: &Payload) -> Self {
        Self::under(&TEST_KEY, payload)
    }

    fn under(key: &[u8; 32], payload: &Payload) -> Self {
        Server { row: Some(Stored { pair: encrypt_padded_json(key, payload).unwrap(), rev: 1, eid: Some(SERVED) }), ..Default::default() }
    }

    fn name(&self) -> String {
        opened(&self.row.as_ref().unwrap().pair)["name"].as_str().unwrap().to_string()
    }

    fn keep_history(&mut self, history: &Option<HistoryContext>) {
        if let Some(eid) = history.as_ref().and_then(|h| h.eid) {
            if !self.history.contains(&eid) {
                self.history.push(eid);
            }
        }
    }

    fn named(&self, expected_rev: Option<i64>, eid: Option<Uuid>) -> Option<Answer> {
        match &self.row {
            None => Some(Answer::Gone),
            Some(row) if !self.no_rev && (expected_rev != Some(row.rev) || eid != row.eid) => Some(Answer::Stale),
            Some(_) => None,
        }
    }

    fn answered(&mut self, landed: Answer) -> Answer {
        match std::mem::take(&mut self.lose) {
            true => Answer::Unreachable,
            false => landed,
        }
    }
}

impl Rows for Server {
    async fn read(&mut self, _: Address) -> Read {
        self.requests.push("read");
        if self.read_unreachable {
            return Read::Unreachable;
        }
        match &self.row {
            None => Read::Gone,
            Some(row) => Read::Row(write_fresh::Served { payload: row.pair.clone(), rev: (!self.no_rev).then_some(row.rev), eid: row.eid }),
        }
    }

    async fn write(&mut self, _: Address, out: Outgoing) -> Answer {
        self.requests.push("write");
        self.writes.push(out.clone());
        if self.stale > 0 {
            self.stale -= 1;
            return Answer::Stale;
        }
        if let Some(forced) = self.forced.clone() {
            return forced;
        }
        if let Some(refused) = self.named(out.expected_rev, out.eid) {
            return refused;
        }
        let row = self.row.as_mut().unwrap();
        row.pair = out.payload.clone();
        row.rev += 1;
        let rev = row.rev;
        self.keep_history(&out.history);
        self.answered(Answer::Landed { rev: (!self.no_rev).then_some(rev) })
    }

    async fn delete(&mut self, _: Address, out: Deletion) -> Answer {
        self.requests.push("delete");
        self.deletes.push(out.clone());
        if let Some(forced) = self.forced.clone() {
            return forced;
        }
        if let Some(refused) = self.named(out.expected_rev, out.eid) {
            return refused;
        }
        self.row = None;
        self.keep_history(&out.history);
        self.answered(Answer::Landed { rev: None })
    }
}

impl Creations for Server {
    async fn create(&mut self, request: CreatableExpense) -> Created {
        self.requests.push("create");
        if let Some(forced) = self.forced_create.take() {
            return forced;
        }
        if self.project_gone {
            return Created::Gone;
        }
        if let Some(stored) = self.created.iter().find(|c| c.expense.eid == request.client_op_id) {
            return Created::Landed(stored.clone());
        }
        let expense = shared::Expense { chain: None,
            id: 100 + self.created.len() as i32,
            author_id: None,
            project_id: request.project_id,
            created_at: shared::time::DateTime::from_unix_millis(0).unwrap(),
            payload: request.payload,
            eid: request.client_op_id,
            rev: Some(1),
        };
        let landed = ExpenseWithPayments { expense, payments: Vec::new() };
        self.created.push(landed.clone());
        self.keep_history(&request.history);
        match std::mem::take(&mut self.lose) {
            true => Created::Unreachable,
            false => Created::Landed(landed),
        }
    }
}

/// The list of B's expenses: what it was told to answer, else the rows it created.
impl Listing for Server {
    async fn list(&mut self, _: Uuid) -> Listed {
        self.requests.push("list");
        match self.listed.clone() {
            Some(listed) => listed,
            None => Listed::Rows(self.created.iter().map(|c| c.expense.clone()).collect()),
        }
    }
}

fn now<F: Future>(f: F) -> F::Output {
    use std::task::{Context, Poll, Waker};
    match std::pin::pin!(f).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(v) => v,
        Poll::Pending => panic!("the fake server never waits"),
    }
}

fn named(name: &str) -> Payload {
    let mut row = taxi(SERVED);
    row.insert("name".into(), json!(name));
    row
}

fn sealed_under(key: &[u8; 32], payload: &Payload) -> EncryptedPair {
    encrypt_padded_json(key, payload).unwrap()
}

fn edit_under(key: &[u8; 32], base: &Payload, intent: &Payload) -> serde_json::Value {
    json!({ "id": ENTRY, "label": "", "op": { "type": "write", "project_id": PROJECT, "slot": "expense", "eid": SERVED, "row": ROW, "base_rev": 1, "base": sealed_under(key, base), "intent": sealed_under(key, intent) } })
}

fn edit_raw(base: &Payload, intent: &Payload) -> serde_json::Value {
    edit_under(&TEST_KEY, base, intent)
}

fn remove_raw(base: &Payload) -> serde_json::Value {
    json!({ "id": ENTRY, "label": "", "op": { "type": "remove", "project_id": PROJECT, "slot": "expense", "eid": SERVED, "row": ROW, "base_rev": 1, "base": sealed_under(&TEST_KEY, base) } })
}

fn creation_raw(intent: &Payload) -> serde_json::Value {
    json!({ "id": ENTRY, "label": "", "op": { "type": "write", "project_id": PROJECT, "slot": "expense", "eid": ENTRY, "row": null, "base_rev": null, "base": null, "intent": sealed_under(&TEST_KEY, intent) } })
}

/// A `write` of row 41 with no `base`, which 3.4.1 holds parked until its user chooses.
fn unbased_raw(intent: &Payload) -> serde_json::Value {
    json!({ "id": ENTRY, "label": "", "op": { "type": "write", "project_id": PROJECT, "slot": "expense", "eid": SERVED, "row": ROW, "base_rev": null, "base": null, "intent": sealed_under(&TEST_KEY, intent) } })
}

fn live(store: &mut MemStore) -> Entry {
    Snapshot::read_as(Build::V341, store).queue().into_iter().find(|e| e.id == Some(ENTRY)).expect("the entry is queued")
}

fn stored(raw: serde_json::Value) -> (MemStore, Entry) {
    let mut store = MemStore::new();
    assert!(write_entries(&mut store, &[raw]));
    let entry = live(&mut store);
    (store, entry)
}

fn sending(server: &mut Server, entry: &Entry) -> Step {
    let sent = entry.op.clone().unwrap();
    now(send(server, &sealer(), Build::V341, entry, &sent, &acting(), || Recheck::Send))
}

/// The choice "keep mine" on a parked write of row 41: its next version, with `base` and `ends`
/// as `write_version` writes them from the read `snap`.
fn chosen(store: &mut MemStore, parked: &Entry, rid: Uuid) -> Entry {
    let snap = Snapshot::read_as(Build::V341, store);
    let base = Some(sealed_under(&TEST_KEY, &named("Taxi")));
    let keep = match &parked.op.as_ref().unwrap().op {
        OpKind::Write(own) => OpKind::Write(WriteOp { base, base_rev: Some(1), ..own.clone() }),
        OpKind::Remove(own) => OpKind::Remove(RemoveOp { base, base_rev: Some(1), ..own.clone() }),
        other => panic!("neither a write nor a remove: {other:?}"),
    };
    assert!(write_version(store, &snap, parked, &keep, None, rid), "the choice is written");
    live(store)
}

fn left_at(store: &mut MemStore, gen: i64) {
    assert!(store.set(&format!("{PREFIX}x.{ENTRY}.{gen}"), &json!({ "seq": 5 }).to_string()));
}

/// Each outcome of `write_fresh`, and each answer to a creation, as the step the drain settles.
#[test]
fn each_write_fresh_outcome_becomes_its_step() {
    let (base, mine) = (named("Taxi"), named("Taxi de nuit"));
    let (_, edit) = stored(edit_raw(&base, &mine));
    let mut server = Server::holding(&base);
    assert_eq!(sending(&mut server, &edit), Step::Landed { sent: true, created: None });
    assert_eq!((server.name(), server.history.len(), server.requests.clone()), ("Taxi de nuit".to_string(), 1, vec!["read", "write"]));
    let mut server = Server::holding(&mine);
    assert_eq!(sending(&mut server, &edit), Step::Landed { sent: false, created: None });
    assert_eq!(server.requests, ["read"], "the row holds the change already");
    let mut server = Server::holding(&named("Cab"));
    assert!(matches!(sending(&mut server, &edit), Step::Parked(Parked::Fresh(Park::Conflict(_)))));
    assert!(matches!(sending(&mut Server::default(), &edit), Step::Parked(Parked::Fresh(Park::Gone { .. }))));
    let mut server = Server { stale: 3, ..Server::holding(&base) };
    assert_eq!(sending(&mut server, &edit), Step::Later(Later::Stale));
    assert_eq!(server.requests, ["read", "write", "read", "write", "read", "write"]);
    let refused = |status: u16, code: &str| Some(Answer::Refused { status, code: code.into() });
    let mut server = Server { forced: refused(503, "busy"), ..Server::holding(&base) };
    assert_eq!(sending(&mut server, &edit), Step::Later(Later::Server(503)));
    let mut server = Server { forced: refused(403, shared::errors::PROJECT_KEY_ROTATED), ..Server::holding(&base) };
    assert_eq!(sending(&mut server, &edit), Step::Refused(Refusal::Server { status: 403, code: shared::errors::PROJECT_KEY_ROTATED.into() }));

    let (_, remove) = stored(remove_raw(&base));
    let mut server = Server::holding(&base);
    assert_eq!(sending(&mut server, &remove), Step::Landed { sent: true, created: None });
    assert!(server.row.is_none() && server.requests == ["read", "delete"]);
    assert_eq!(sending(&mut Server::default(), &remove), Step::Landed { sent: false, created: None }, "its row is gone: done");
    assert!(matches!(sending(&mut Server::holding(&mine), &remove), Step::Parked(Parked::Fresh(Park::ChangedSinceRemoved(_)))));

    let (_, creation) = stored(creation_raw(&taxi(ENTRY)));
    let mut server = Server::default();
    match sending(&mut server, &creation) {
        Step::Landed { sent: true, created: Some(c) } => assert_eq!((c.expense.id, c.expense.eid), (100, Some(ENTRY))),
        other => panic!("not landed: {other:?}"),
    }
    assert_eq!((server.requests.clone(), server.history.len()), (vec!["create"], 1));
    assert_eq!(sending(&mut Server { project_gone: true, ..Default::default() }, &creation), Step::Parked(Parked::CreationGone));
    let answered = |created: Created| sending(&mut Server { forced_create: Some(created), ..Default::default() }, &creation);
    assert_eq!(answered(Created::DeletedSince), Step::DeletedSince);
    assert_eq!(answered(Created::Unreachable), Step::Later(Later::Unreachable));
    assert_eq!(answered(Created::Rotating), Step::Later(Later::Rotating));
    assert_eq!(answered(Created::Refused { status: 500, code: "boom".into() }), Step::Later(Later::Server(500)));
    assert_eq!(answered(Created::Refused { status: 429, code: "slow".into() }), Step::Later(Later::Server(429)));
    assert_eq!(answered(Created::Refused { status: 400, code: "bad".into() }), Step::Refused(Refusal::Server { status: 400, code: "bad".into() }));
}

#[test]
fn a_build_of_3_4_0_sends_nothing() {
    let (_, edit) = stored(edit_raw(&named("Taxi"), &named("Taxi de nuit")));
    let sent = edit.op.clone().unwrap();
    let mut server = Server::holding(&named("Taxi"));
    assert_eq!(now(send(&mut server, &sealer(), Build::V340, &edit, &sent, &acting(), || Recheck::Send)), Step::Refused(Refusal::EntryUnreadable));
    let other = QueuedOp { id: Uuid::from_u128(0xd1), ..sent };
    assert_eq!(now(send(&mut server, &sealer(), Build::V341, &edit, &other, &acting(), || Recheck::Send)), Step::Refused(Refusal::EntryUnreadable), "another entry's op");
    assert!(server.requests.is_empty());
    let mut store = MemStore::new();
    assert!(write_entries(&mut store, &[edit_raw(&named("Taxi"), &named("Taxi de nuit"))]));
    assert_eq!(before_attempt(&mut store, Build::V340, &edit), Recheck::Moot);
}

/// The Q rules for a version without `ends`: it is sent while it is the live version, under the
/// same key, and ready; a landing, a discard at its generation, a forget of its project or a later
/// version ends that.
#[test]
fn a_version_is_sent_only_while_it_is_the_live_one_and_ready() {
    let raw = edit_raw(&named("Taxi"), &named("Taxi de nuit"));
    let (mut store, entry) = stored(raw.clone());
    assert_eq!(entry.ends(), None);
    assert_eq!(before_attempt(&mut store, Build::V341, &entry), Recheck::Send);
    let snap = Snapshot::read_as(Build::V341, &mut store);
    assert!(land(&mut store, &snap, &entry, None));
    assert_eq!(before_attempt(&mut store, Build::V341, &entry), Recheck::Moot, "landed");

    let (mut store, entry) = stored(raw.clone());
    left_at(&mut store, 0);
    assert_eq!(before_attempt(&mut store, Build::V341, &entry), Recheck::Moot, "discarded");

    let (mut store, entry) = stored(raw.clone());
    let snap = Snapshot::read_as(Build::V341, &mut store);
    assert!(forget(&mut store, &snap, PROJECT));
    assert_eq!(before_attempt(&mut store, Build::V341, &entry), Recheck::Moot, "its project forgotten");

    let (mut store, entry) = stored(raw);
    let snap = Snapshot::read_as(Build::V341, &mut store);
    let own = entry.op.as_ref().unwrap().op.clone();
    assert!(write_version(&mut store, &snap, &entry, &own, Some(NEEDS_CHOICE), Uuid::from_u128(1)));
    assert_eq!(before_attempt(&mut store, Build::V341, &entry), Recheck::Moot, "parked at the next generation");
    let parked = live(&mut store);
    assert_eq!(before_attempt(&mut store, Build::V341, &parked), Recheck::Moot, "parked: not ready");
}

/// The latest choice wins: a chosen version is sent while its `ends` names every `l`, `x` or `s`
/// key of its id in storage. A 3.4.0 tab's discard of the generation it showed, below the
/// choice, parks it again; once parked again and chosen on a read that holds that key, it is sent.
#[test]
fn a_chosen_version_is_parked_again_when_a_key_its_ends_does_not_name_arrives() {
    let (mut store, parked) = stored(unbased_raw(&named("Taxi de nuit")));
    assert_eq!(parked.status, Status::Parked);
    let choice = chosen(&mut store, &parked, Uuid::from_u128(1));
    assert_eq!((choice.gen, choice.status, choice.ends().map(|e| e.len())), (1, Status::Ready, Some(0)));
    assert_eq!(before_attempt(&mut store, Build::V341, &choice), Recheck::Send);
    left_at(&mut store, 0);
    assert_eq!(before_attempt(&mut store, Build::V341, &choice), Recheck::Overtaken);

    let snap = Snapshot::read_as(Build::V341, &mut store);
    let own = choice.op.as_ref().unwrap().op.clone();
    assert!(write_version(&mut store, &snap, &choice, &own, Some(NEEDS_CHOICE), Uuid::from_u128(2)), "parked again");
    let again = live(&mut store);
    assert_eq!((again.gen, again.status), (2, Status::Parked));
    let choice = chosen(&mut store, &again, Uuid::from_u128(3));
    assert!(choice.ends().unwrap().contains(&format!("x.{ENTRY}.0")));
    assert_eq!(before_attempt(&mut store, Build::V341, &choice), Recheck::Send, "chosen on a read that holds it");
}

/// Q2a: of two versions of one generation, the live one is that of the greater key; the other is
/// never sent.
#[test]
fn a_version_under_a_lesser_key_of_the_same_generation_is_moot() {
    let (mut store, parked) = stored(unbased_raw(&named("Taxi de nuit")));
    let choice = chosen(&mut store, &parked, Uuid::from_u128(1));
    let value = store.get(&choice.key).unwrap();
    assert!(store.set(&version_key(ENTRY, Uuid::from_u128(u128::MAX)), &value));
    assert_eq!(before_attempt(&mut store, Build::V341, &choice), Recheck::Moot);
    let greater = live(&mut store);
    assert_eq!(before_attempt(&mut store, Build::V341, &greater), Recheck::Send);
}

/// The check runs before each request, not only before the first: a discard reaching storage
/// after an attempt answered stale stops the next one, and nothing more is sent.
#[test]
fn a_discard_arriving_between_two_attempts_stops_the_second() {
    let base = named("Taxi");
    let (store, entry) = stored(edit_raw(&base, &named("Taxi de nuit")));
    let store = std::cell::RefCell::new(store);
    let mut calls = 0;
    let recheck = || {
        calls += 1;
        if calls == 2 {
            left_at(&mut store.borrow_mut(), 0);
        }
        before_attempt(&mut *store.borrow_mut(), Build::V341, &entry)
    };
    let mut server = Server { stale: 1, ..Server::holding(&base) };
    let sent = entry.op.clone().unwrap();
    assert_eq!(now(send(&mut server, &sealer(), Build::V341, &entry, &sent, &acting(), recheck)), Step::Moot);
    assert_eq!((server.requests.clone(), server.writes.len()), (vec!["read", "write", "read"], 1));
    assert_eq!(server.name(), "Taxi", "nothing landed");
}

#[test]
fn a_choice_overtaken_between_two_attempts_is_parked_again_and_not_sent() {
    let base = named("Taxi");
    let (mut store, parked) = stored(unbased_raw(&named("Taxi de nuit")));
    let choice = chosen(&mut store, &parked, Uuid::from_u128(1));
    let store = std::cell::RefCell::new(store);
    let mut calls = 0;
    let recheck = || {
        calls += 1;
        if calls == 2 {
            left_at(&mut store.borrow_mut(), 0);
        }
        before_attempt(&mut *store.borrow_mut(), Build::V341, &choice)
    };
    let mut server = Server { stale: 1, ..Server::holding(&base) };
    let sent = choice.op.clone().unwrap();
    assert_eq!(now(send(&mut server, &sealer(), Build::V341, &choice, &sent, &acting(), recheck)), Step::Parked(Parked::Overtaken));
    assert_eq!(server.writes.len(), 1);
}

/// The check runs before a remove's delete too: a discard reaching storage after the read, or a
/// key its choice's `ends` does not name, and the delete is not sent; the row stays.
#[test]
fn a_remove_discarded_or_overtaken_before_its_delete_is_not_sent() {
    let base = named("Taxi");
    let unbased = json!({ "id": ENTRY, "label": "", "op": { "type": "remove", "project_id": PROJECT, "slot": "expense", "eid": SERVED, "row": ROW, "base_rev": null, "base": null } });
    let (store, remove) = stored(remove_raw(&base));
    let (mut parked_store, parked) = stored(unbased);
    let choice = chosen(&mut parked_store, &parked, Uuid::from_u128(1));
    assert!(matches!(choice.op.as_ref().unwrap().op, OpKind::Remove(_)) && choice.ends().is_some());
    for (store, entry, want) in [(store, remove, Step::Moot), (parked_store, choice, Step::Parked(Parked::Overtaken))] {
        let store = std::cell::RefCell::new(store);
        let recheck = || {
            left_at(&mut store.borrow_mut(), 0);
            before_attempt(&mut *store.borrow_mut(), Build::V341, &entry)
        };
        let mut server = Server::holding(&base);
        let sent = entry.op.clone().unwrap();
        assert_eq!(now(send(&mut server, &sealer(), Build::V341, &entry, &sent, &acting(), recheck)), want);
        assert_eq!(server.requests, ["read"], "{want:?}: no delete");
        assert!(server.row.is_some() && server.history.is_empty());
    }
}

/// 15.9.1, 15.9.4: an edit and a remove, as `ServerRows` puts them on the wire, carry the queue
/// entry's id nowhere, in clear or sealed; in clear only the row, its served `eid` and `rev`, and
/// the derived history id; the actor only inside the sealed history, no author, payer or share.
#[test]
fn an_edit_and_a_remove_carry_no_entry_id_and_nothing_in_clear_beside_the_row() {
    use crate::common::write_fresh_rows::{expense_delete, expense_edit};
    let base = named("Taxi");
    let (_, edit) = stored(edit_raw(&base, &named("Taxi de nuit")));
    let mut server = Server::holding(&base);
    assert_eq!(sending(&mut server, &edit), Step::Landed { sent: true, created: None });
    let edited = serde_json::to_value(expense_edit(PROJECT, ROW as i32, server.writes.pop().unwrap())).unwrap();
    let (_, remove) = stored(remove_raw(&base));
    let mut server = Server::holding(&base);
    assert_eq!(sending(&mut server, &remove), Step::Landed { sent: true, created: None });
    let removed = serde_json::to_value(expense_delete(PROJECT, ROW as i32, server.deletes.pop().unwrap())).unwrap();
    let derived = write_fresh::history_id(&fresh_entry(ENTRY, 0, &edit.op.as_ref().unwrap().op).unwrap()).unwrap();
    for wire in [&edited, &removed] {
        assert!(!wire.to_string().contains(&ENTRY.to_string()), "{wire}");
        assert_eq!((wire["id"].clone(), wire["eid"].clone(), wire["expectedRev"].clone()), (json!(ROW), json!(SERVED), json!(1)), "{wire}");
        assert!(wire["authorId"].is_null(), "{wire}");
        for side in ["payers", "debtors"] {
            assert!(wire.get(side).is_none_or(|s| s == &json!([])), "{wire}");
        }
        let history = &wire["history"];
        assert!(history["actorUserId"].is_null() && history["eid"] == json!(derived), "{wire}");
        let sealed: EncryptedPair = serde_json::from_value(history["payload"].clone()).unwrap();
        let recorded = opened(&sealed);
        assert_eq!((recorded["actorUserId"].clone(), recorded["eid"].clone()), (json!(3), json!(derived)));
        assert!(!recorded.to_string().contains(&ENTRY.to_string()));
    }
    let payload: EncryptedPair = serde_json::from_value(edited["payload"].clone()).unwrap();
    assert!(!opened(&payload).to_string().contains(&ENTRY.to_string()), "the sealed row names its own eid only");
}

#[test]
fn a_creation_discarded_before_its_send_is_not_sent() {
    let (store, creation) = stored(creation_raw(&taxi(ENTRY)));
    let store = std::cell::RefCell::new(store);
    let recheck = || {
        left_at(&mut store.borrow_mut(), 0);
        before_attempt(&mut *store.borrow_mut(), Build::V341, &creation)
    };
    let mut server = Server::default();
    let sent = creation.op.clone().unwrap();
    assert_eq!(now(send(&mut server, &sealer(), Build::V341, &creation, &sent, &acting(), recheck)), Step::Moot);
    assert!(server.requests.is_empty() && server.created.is_empty());
}

/// A write applied whose answer was lost: the replay reads the row, finds the change there and
/// sends nothing; a creation sent again gets the row its first send stored, and no second history
/// entry.
#[test]
fn a_lost_answer_then_a_replay_lands_without_a_second_request() {
    let base = named("Taxi");
    let (_, edit) = stored(edit_raw(&base, &named("Taxi de nuit")));
    let mut server = Server { lose: true, ..Server::holding(&base) };
    assert_eq!(sending(&mut server, &edit), Step::Later(Later::Unreachable));
    assert_eq!(sending(&mut server, &edit), Step::Landed { sent: false, created: None });
    assert_eq!((server.writes.len(), server.history.len(), server.name()), (1, 1, "Taxi de nuit".to_string()));

    let (_, creation) = stored(creation_raw(&taxi(ENTRY)));
    let mut server = Server { lose: true, ..Default::default() };
    assert_eq!(sending(&mut server, &creation), Step::Later(Later::Unreachable));
    match sending(&mut server, &creation) {
        Step::Landed { sent: true, created: Some(c) } => assert_eq!(c.expense.id, 100),
        other => panic!("not landed: {other:?}"),
    }
    assert_eq!((server.created.len(), server.history.len()), (1, 1));
}

/// Q5, 15.9.1: an entry queued under K1 and sent after a switch to K2 goes out under K2, through
/// the real `prepare`, with the history id it would have had under K1; not prepared, it is refused
/// and nothing is sent under the old key.
#[test]
fn a_key_switch_between_queueing_and_sending_sends_under_the_current_key_with_the_same_history_id() {
    use crate::common::local_storage::{LocalStorageProject, LocalStorageState};
    use crate::common::queue_replay::prepare;
    use crate::crypto::{generate_key, key_to_fragment};
    let (k1, k2) = (generate_key(), generate_key());
    let base = named("Taxi");
    let (_, entry) = stored(edit_under(&k1, &base, &named("Taxi de nuit")));
    let holding = |current: &[u8; 32], previous: &[[u8; 32]]| LocalStorageState {
        projects: vec![LocalStorageProject {
            project_id: PROJECT,
            encryption_key: Some(key_to_fragment(current)),
            previous_keys: previous.iter().enumerate().map(|(epoch, k)| (epoch as i32, key_to_fragment(k))).collect(),
            ..Default::default()
        }],
        ..Default::default()
    };
    let sent_under = |state: LocalStorageState, row_key: &[u8; 32]| {
        let (sent, current) = prepare(&entry, &state).unwrap();
        assert_eq!(&current, row_key);
        let mut server = Server::under(row_key, &base);
        let step = now(send(&mut server, &KeySealer(&current), Build::V341, &entry, &sent, &acting(), || Recheck::Send));
        assert_eq!(step, Step::Landed { sent: true, created: None });
        server.writes.pop().unwrap()
    };
    let before = sent_under(holding(&k1, &[]), &k1);
    let after = sent_under(holding(&k2, &[k1]), &k2);
    assert!(decrypt(&k2, &after.payload).is_ok() && decrypt(&k1, &after.payload).is_err());
    let history = after.history.unwrap();
    assert!(decrypt(&k2, &history.payload).is_ok());
    let derived = write_fresh::history_id(&fresh_entry(ENTRY, 0, &entry.op.as_ref().unwrap().op).unwrap());
    assert_eq!((before.history.unwrap().eid, history.eid), (derived, derived));

    let mut server = Server::under(&k2, &base);
    let unprepared = entry.op.clone().unwrap();
    assert_eq!(now(send(&mut server, &KeySealer(&k2), Build::V341, &entry, &unprepared, &acting(), || Recheck::Send)), Step::Refused(Refusal::EntryDoesNotOpen));
    assert!(server.requests.is_empty());
}

fn settled(store: &mut MemStore, entry: &Entry, step: &Step) -> Settled {
    settle(store, Build::V341, entry, step, Uuid::from_u128(0x5e))
}

fn has_key(store: &MemStore, kind: &str) -> bool {
    store.keys().iter().any(|k| k.starts_with(&format!("{PREFIX}{kind}.{ENTRY}")))
}

/// Q2b: a creation lands at the generation sent, its `l` key naming the row it landed as; an edit
/// sent lands with no row.
#[test]
fn settle_lands_at_the_generation_sent_with_the_creation_s_row() {
    let (mut store, creation) = stored(creation_raw(&taxi(ENTRY)));
    let step = sending(&mut Server::default(), &creation);
    assert_eq!(settled(&mut store, &creation, &step), Settled::Landed);
    let snap = Snapshot::read_as(Build::V341, &mut store);
    assert_eq!((snap.landed_row(ENTRY), snap.queue().len()), (Some(100), 0));
    assert!(store.get(&format!("{PREFIX}l.{ENTRY}.0")).is_some_and(|l| l.contains("\"row\":100")));

    let (mut store, edit) = stored(edit_raw(&named("Taxi"), &named("Taxi de nuit")));
    let step = sending(&mut Server::holding(&named("Taxi")), &edit);
    assert_eq!(settled(&mut store, &edit, &step), Settled::Landed);
    assert!(store.get(&format!("{PREFIX}l.{ENTRY}.0")).is_some_and(|l| !l.contains("row")));
    assert!(!has_key(&store, "e"), "the entry's keys go once it landed");
}

const MOVED_FROM: Uuid = Uuid::from_u128(0x5e1f0000_0000_4000_8000_000000000003);
const DEPENDENT: Uuid = Uuid::from_u128(0x9a2b0000_0000_4000_8000_0000000000d1);

/// The two shapes of a move's delete, each naming the creation `ENTRY` in `after`: the
/// `delete_expense` 3.4.0 writes and the `remove` 3.4.1 writes, each addressing its own row in the
/// project the expense leaves.
fn moves_delete() -> [serde_json::Value; 2] {
    let old = QueuedOp {
        id: DEPENDENT,
        label: String::new(),
        sealed_label: None,
        op: OpKind::DeleteExpense(DeleteExpenseRequest { id: 41, project_id: MOVED_FROM, history: None, eid: None, expected_rev: None }),
        after: Some(ENTRY),
        queued_at: None,
    };
    let new = json!({ "id": DEPENDENT, "label": "", "after": ENTRY, "op": { "type": "remove", "project_id": MOVED_FROM, "slot": "expense", "eid": SERVED, "row": 41, "base_rev": 1, "base": sealed_under(&TEST_KEY, &taxi(SERVED)) } });
    [serde_json::to_value(old).unwrap(), new]
}

fn the_creations() -> [serde_json::Value; 2] {
    let add = shared::CreatableExpense { project_id: PROJECT, author_id: None, payload: sealed_under(&TEST_KEY, &taxi(ENTRY)), payers: vec![], debtors: vec![], history: None, client_op_id: Some(ENTRY) };
    [old_raw(OpKind::AddExpense(add)), creation_raw(&taxi(ENTRY))]
}

fn status_of(store: &mut MemStore, build: Build, id: Uuid) -> Option<Status> {
    Snapshot::read_as(build, store).entries().into_iter().find(|e| e.id == Some(id)).map(|e| e.status)
}

/// Step A, owner's decision of 2026-11-26: a creation answered 404 `EXPENSE_NOT_FOUND`, stored
/// once and deleted since, ends as landed. Its `l` key, at the generation sent, names no row, its
/// keys go, and a move's delete waiting on it, of either build, is replayed (Q3 step 2) on its own
/// row; a read as 3.4.0 replays it too. Nothing addresses a row through that creation. A discard
/// that reached storage first stands: nothing is written, and the move's delete leaves with it.
#[test]
fn a_creation_whose_row_was_deleted_since_ends_as_landed_and_its_move_s_delete_goes_on() {
    for creation in the_creations() {
        for delete in moves_delete() {
            let mut store = MemStore::new();
            assert!(write_entries(&mut store, &[delete.clone(), creation.clone()]));
            let entry = live(&mut store);
            assert_eq!(status_of(&mut store, Build::V341, DEPENDENT), Some(Status::Waits));
            assert_eq!(settled(&mut store, &entry, &Step::DeletedSince), Settled::Landed);
            let marker: serde_json::Value = serde_json::from_str(&store.get(&format!("{PREFIX}l.{ENTRY}.0")).unwrap()).unwrap();
            assert_eq!(marker.as_object().unwrap().keys().collect::<Vec<_>>(), ["seq"], "{marker}");
            assert!(!has_key(&store, "e") && !has_key(&store, "x"));
            let snap = Snapshot::read_as(Build::V341, &mut store);
            assert_eq!(snap.landed_row(ENTRY), None);
            let waiting = snap.entries().into_iter().find(|e| e.id == Some(DEPENDENT)).unwrap();
            assert_eq!((waiting.status, waiting.row(), snap.addressed(&waiting)), (Status::Ready, Some(41), None), "{delete}");
            if delete["op"]["type"] == "delete_expense" {
                assert_eq!(status_of(&mut store, Build::V340, DEPENDENT), Some(Status::Ready), "a 3.4.0 tab replays it too");
            }

            let mut store = MemStore::new();
            assert!(write_entries(&mut store, &[delete.clone(), creation.clone()]));
            let entry = live(&mut store);
            left_at(&mut store, 0);
            assert_eq!(settled(&mut store, &entry, &Step::DeletedSince), Settled::Moot);
            assert!(!has_key(&store, "l"));
            assert_eq!(status_of(&mut store, Build::V341, DEPENDENT), Some(Status::Leaves), "{delete}");
        }
    }
}

/// Review fix 4: a creation the server says it stored and deleted since has landed, whatever
/// reached storage meanwhile but its leaving: a version of it overtaken by a key its `ends` does not
/// name lands at the generation sent, rather than being parked again, which `write_version` never
/// takes for a creation, and then refused. A discard, a forget or an erase that reached storage
/// first stands (tested above): landing over it would send the move's delete its user cancelled.
#[test]
fn a_creation_deleted_since_lands_though_a_key_overtook_it() {
    let mut store = MemStore::new();
    let mut version = creation_raw(&taxi(ENTRY));
    version["gen"] = json!(1);
    version["seq"] = json!(10);
    version["ends"] = json!([]);
    assert!(store.set(&version_key(ENTRY, Uuid::from_u128(0xaa)), &version.to_string()));
    left_at(&mut store, 0);
    let entry = live(&mut store);
    assert_eq!((entry.gen, entry.status, before_attempt(&mut store, Build::V341, &entry)), (1, Status::Ready, Recheck::Overtaken));
    assert_eq!(settled(&mut store, &entry, &Step::DeletedSince), Settled::Landed);
    assert!(store.get(&format!("{PREFIX}l.{ENTRY}.1")).is_some_and(|l| !l.contains("row")));
    assert!(Snapshot::read_as(Build::V341, &mut store).queue().is_empty());

    for ended in ["x", "p", "z"] {
        let mut store = MemStore::new();
        assert!(write_entries(&mut store, &[creation_raw(&taxi(ENTRY))]));
        let entry = live(&mut store);
        let key = match ended {
            "x" => format!("{PREFIX}x.{ENTRY}.0"),
            "p" => format!("{PREFIX}p.{PROJECT}.{}", i64::MAX - 1),
            _ => format!("{PREFIX}z.{}", i64::MAX - 1),
        };
        assert!(store.set(&key, &json!({ "seq": 5 }).to_string()));
        assert_eq!(settled(&mut store, &entry, &Step::DeletedSince), Settled::Moot, "{ended}");
        assert!(!has_key(&store, "l"), "{ended}");
    }
}

/// Q5: a park writes the entry's own `op`, its pairs as stored under K1, never the copy `prepare`
/// resealed under K2 for the request.
#[test]
fn a_park_writes_the_stored_op_not_the_resealed_one() {
    use crate::common::local_storage::{LocalStorageProject, LocalStorageState};
    use crate::common::queue_replay::prepare;
    use crate::crypto::{generate_key, key_to_fragment};
    let (k1, k2) = (generate_key(), generate_key());
    let (mut store, entry) = stored(edit_under(&k1, &named("Taxi"), &named("Taxi de nuit")));
    let state = LocalStorageState {
        projects: vec![LocalStorageProject { project_id: PROJECT, encryption_key: Some(key_to_fragment(&k2)), previous_keys: vec![(0, key_to_fragment(&k1))], ..Default::default() }],
        ..Default::default()
    };
    let (sent, key) = prepare(&entry, &state).unwrap();
    let step = now(send(&mut Server::under(&k2, &named("Cab")), &KeySealer(&key), Build::V341, &entry, &sent, &acting(), || Recheck::Send));
    assert!(matches!(step, Step::Parked(Parked::Fresh(Park::Conflict(_)))), "{step:?}");
    assert_eq!(settled(&mut store, &entry, &step), Settled::Parked);
    let parked = live(&mut store);
    assert_eq!((parked.gen, parked.status, parked.raw()["state"].clone()), (1, Status::Parked, json!(NEEDS_CHOICE)));
    let (OpKind::Write(own), OpKind::Write(kept)) = (&entry.op.as_ref().unwrap().op, &parked.op.as_ref().unwrap().op) else { panic!("not a write") };
    assert_eq!(own, kept);
    assert!(decrypt(&k1, &kept.intent).is_ok() && decrypt(&k2, &kept.intent).is_err());
}

/// Review F4: a landing with nothing sent and a park check storage first, since `land` does not:
/// a discard that reached storage meanwhile stands, and nothing is written beside it. A request the
/// server took lands even then, its `l` key next to the `x` key, which `end_of` puts first.
#[test]
fn a_version_gone_meanwhile_is_moot_not_a_storage_failure() {
    let (base, mine) = (named("Taxi"), named("Taxi de nuit"));
    let (mut store, edit) = stored(edit_raw(&base, &mine));
    let unsent = sending(&mut Server::holding(&mine), &edit);
    assert_eq!(unsent, Step::Landed { sent: false, created: None });
    let conflict = sending(&mut Server::holding(&named("Cab")), &edit);
    left_at(&mut store, 0);
    for step in [&unsent, &conflict, &Step::Parked(Parked::Overtaken), &Step::Moot] {
        assert_eq!(settled(&mut store, &edit, step), Settled::Moot, "{step:?}");
        assert!(!has_key(&store, "l") && !has_key(&store, "v"), "{step:?}");
    }
    let sent = Step::Landed { sent: true, created: None };
    assert_eq!(settled(&mut store, &edit, &sent), Settled::Landed);
    assert!(has_key(&store, "l") && has_key(&store, "x"));

    let (mut store, edit) = stored(edit_raw(&base, &mine));
    store.refuse = Some(format!("{PREFIX}v."));
    assert_eq!(settled(&mut store, &edit, &conflict), Settled::Storage, "live, and the version could not be written");
    assert_eq!(settled(&mut store, &edit, &Step::Later(Later::Stale)), Settled::Kept);
    assert_eq!(settled(&mut store, &edit, &Step::Refused(Refusal::Unaddressed)), Settled::Kept);
}

/// The latest choice wins: a choice overtaken by a key that reached storage after the drain read
/// it is parked again from storage read when it is settled, so its `ends` names that key; a landing
/// with nothing sent of such a choice parks it again too.
#[test]
fn a_version_overtaken_since_the_drain_read_is_parked_from_a_fresh_read() {
    for step in [Step::Parked(Parked::Overtaken), Step::Landed { sent: false, created: None }] {
        let (mut store, parked) = stored(unbased_raw(&named("Taxi de nuit")));
        let choice = chosen(&mut store, &parked, Uuid::from_u128(1));
        assert_eq!(choice.ends().map(|e| e.len()), Some(0));
        left_at(&mut store, 0);
        assert_eq!(settled(&mut store, &choice, &step), Settled::Parked, "{step:?}");
        let again = live(&mut store);
        assert_eq!((again.gen, again.status), (2, Status::Parked));
        assert!(again.ends().unwrap().contains(&format!("x.{ENTRY}.0")), "{step:?}");
        assert!(!has_key(&store, "l"));
    }
}

/// A park reads storage before it writes: a version still live but no longer ready, here parked by
/// another tab already, is moot, and no version is written over it.
#[test]
fn a_live_version_that_is_not_ready_is_not_parked_again() {
    let (mut store, parked) = stored(unbased_raw(&named("Taxi de nuit")));
    assert_eq!(parked.status, Status::Parked);
    let own = parked.op.as_ref().unwrap().op.clone();
    assert_eq!(park(&mut store, Build::V341, &parked, &own, Uuid::from_u128(1)), Settled::Moot);
    assert!(!has_key(&store, "v"));
    assert_eq!(live(&mut store).key, parked.key);
}

/// Review MEDIUM-2: a version `write_version` would never take, here a park of an `edit_expense`
/// onto another row, is told apart from storage that refuses a write: it is rejected, and nothing
/// is written; storage refusing a version it takes is still a storage failure.
#[test]
fn a_conversion_write_version_rejects_is_rejected_not_a_storage_failure() {
    use shared::EditableExpense;
    let edit = OpKind::EditExpense(EditableExpense { id: 41, project_id: PROJECT, author_id: None, payload: sealed_under(&TEST_KEY, &taxi(SERVED)), payers: vec![], debtors: vec![], history: None, eid: None, expected_rev: None });
    let (mut store, entry) = stored(old_raw(edit));
    let OpKind::Write(converted) = parked_conversion(&entry, entry.op.as_ref().unwrap(), None, &TEST_KEY).unwrap() else { panic!("not a write") };
    let elsewhere = OpKind::Write(WriteOp { row: Some(42), ..converted.clone() });
    assert_eq!(park(&mut store, Build::V341, &entry, &elsewhere, Uuid::from_u128(1)), Settled::Rejected);
    assert!(!has_key(&store, "v"));
    store.refuse = Some(format!("{PREFIX}v."));
    assert_eq!(park(&mut store, Build::V341, &entry, &OpKind::Write(converted), Uuid::from_u128(1)), Settled::Storage);
}

fn old_raw(op: OpKind) -> serde_json::Value {
    serde_json::to_value(QueuedOp { id: ENTRY, label: String::new(), sealed_label: None, op, after: None, queued_at: None }).unwrap()
}

fn project_payload(sealed: &EncryptedPair) -> serde_json::Value {
    opened(sealed)
}

fn project_of(name: &str) -> ProjectDto {
    crate::common::test_fixtures::make_project(&TEST_KEY, PROJECT, name, "EUR")
}

/// SPEC 15.9.5: each type up to 3.4.0, refused with `REV_REQUIRED` or a 404, is parked as the
/// `write` or `remove` the spec names, with `"state": "needs_choice"` and no `base`, and
/// `write_version` accepts it. A project row's `intent` is the edit applied to the row read, or to
/// the copy this device keeps, else only the fields it edits; 3.4.0 parks nothing.
#[test]
fn each_old_type_parks_as_spec_15_9_5_names_and_write_version_accepts_it() {
    use crate::crypto::encrypt_json;
    use shared::{CreatableExpense, EditableExpense, EditableProject, ProjectStatus};
    let payload = sealed_under(&TEST_KEY, &taxi(SERVED));
    let add = OpKind::AddExpense(CreatableExpense { project_id: PROJECT, author_id: Some(1), payload: payload.clone(), payers: vec![], debtors: vec![], history: None, client_op_id: None });
    let edit = OpKind::EditExpense(EditableExpense { id: 41, project_id: PROJECT, author_id: Some(1), payload: payload.clone(), payers: vec![], debtors: vec![], history: None, eid: None, expected_rev: None });
    let delete = OpKind::DeleteExpense(DeleteExpenseRequest { id: 41, project_id: PROJECT, history: None, eid: None, expected_rev: None });
    let status = OpKind::UpdateProject(EditableProject { claim_secret_hash: None, id: PROJECT, payload: None, status: Some(ProjectStatus::Closed), history: None, expected_iv: None, notify_closed: true, expected_rev: None });
    let whole = sealed_under(&TEST_KEY, &p(json!({ "name": "Corse", "currency": "EUR" })));
    let legacy = OpKind::UpdateProject(EditableProject { claim_secret_hash: None, id: PROJECT, payload: Some(whole.clone()), status: None, history: None, expected_iv: None, notify_closed: false, expected_rev: None });
    let renamed = ProjectEdit { project_id: PROJECT, name_description: Some(encrypt_json(&TEST_KEY, &("Corsica", None::<String>)).unwrap()), status: None, history: None, emoji: None };
    let project_edit = OpKind::EditProject(renamed);
    let read = project_of("Corse");
    let foreign = crate::common::test_fixtures::make_project(&OTHER_KEY, PROJECT, "Corse", "EUR");
    let expense = |eid, row| (PROJECT, Slot::Expense, eid, row);
    let cases = vec![
        (add, None, expense(Some(ENTRY), None), None),
        (edit, None, expense(None, Some(41)), None),
        (delete, None, expense(None, Some(41)), None),
        (status.clone(), Some(&read), (PROJECT, Slot::Project, None, None), Some(json!({ "name": "Corse", "currency": "EUR", "status": "closed" }))),
        (status, None, (PROJECT, Slot::Project, None, None), Some(json!({ "status": "closed" }))),
        (legacy, Some(&read), (PROJECT, Slot::Project, None, None), Some(json!({ "name": "Corse", "currency": "EUR" }))),
        (project_edit.clone(), Some(&read), (PROJECT, Slot::Project, None, None), Some(json!({ "name": "Corsica", "currency": "EUR" }))),
        (project_edit.clone(), None, (PROJECT, Slot::Project, None, None), Some(json!({ "name": "Corsica" }))),
        (project_edit, Some(&foreign), (PROJECT, Slot::Project, None, None), Some(json!({ "name": "Corsica" }))),
    ];
    for (old, row, target, intent) in cases {
        let (mut store, entry) = stored(old_raw(old.clone()));
        assert_eq!(entry.status, Status::Ready, "{old:?}");
        let converted = parked_conversion(&entry, entry.op.as_ref().unwrap(), row, &TEST_KEY).unwrap();
        assert_eq!(park(&mut store, Build::V340, &entry, &converted, Uuid::from_u128(1)), Settled::Moot, "3.4.0 parks nothing");
        assert_eq!(park(&mut store, Build::V341, &entry, &converted, Uuid::from_u128(1)), Settled::Parked, "{old:?}");
        let parked = live(&mut store);
        assert_eq!((parked.gen, parked.status, parked.raw()["state"].clone()), (1, Status::Parked, json!(NEEDS_CHOICE)), "{old:?}");
        let (found, sealed) = match &parked.op.as_ref().unwrap().op {
            OpKind::Write(w) => {
                assert!(w.base.is_none() && w.base_rev.is_none());
                ((w.project_id, w.slot, w.eid, w.row), Some(w.intent.clone()))
            }
            OpKind::Remove(r) => {
                assert!(r.base.is_none() && r.base_rev.is_none());
                ((r.project_id, r.slot, r.eid, r.row), None)
            }
            other => panic!("not converted: {other:?}"),
        };
        assert_eq!(found, target, "{old:?}");
        match (target.1, intent) {
            (Slot::Project, Some(want)) => assert_eq!(project_payload(&sealed.unwrap()), want, "{old:?}"),
            (Slot::Expense, None) if matches!(old, OpKind::DeleteExpense(_)) => assert!(sealed.is_none()),
            (Slot::Expense, None) => assert_eq!(sealed, Some(payload.clone()), "the stored payload as intent"),
            other => panic!("{other:?}"),
        }
        assert_eq!(parked.discard_only(), matches!(old, OpKind::AddExpense(_)), "{old:?}");
    }
}

/// 15.9.1, 15.9.4 for an `edit_expense` parked by 3.4.1, chosen, then sent: no entry id on the
/// wire, the served `eid` and `rev` in clear, nothing else beside the row.
#[test]
fn an_old_edit_parked_then_chosen_carries_no_entry_id_on_the_wire() {
    use crate::common::write_fresh_rows::expense_edit;
    use shared::EditableExpense;
    let mine = sealed_under(&TEST_KEY, &named("Taxi de nuit"));
    let old = OpKind::EditExpense(EditableExpense { id: ROW as i32, project_id: PROJECT, author_id: Some(1), payload: mine, payers: vec![], debtors: vec![], history: None, eid: None, expected_rev: None });
    let (mut store, entry) = stored(old_raw(old));
    let converted = parked_conversion(&entry, entry.op.as_ref().unwrap(), None, &TEST_KEY).unwrap();
    assert_eq!(park(&mut store, Build::V341, &entry, &converted, Uuid::from_u128(1)), Settled::Parked);
    let parked = live(&mut store);
    let choice = chosen(&mut store, &parked, Uuid::from_u128(2));
    let mut server = Server::holding(&named("Taxi"));
    assert_eq!(sending(&mut server, &choice), Step::Landed { sent: true, created: None });
    let wire = serde_json::to_value(expense_edit(PROJECT, ROW as i32, server.writes.pop().unwrap())).unwrap();
    assert!(!wire.to_string().contains(&ENTRY.to_string()), "{wire}");
    assert_eq!((wire["id"].clone(), wire["eid"].clone(), wire["expectedRev"].clone()), (json!(ROW), json!(SERVED), json!(1)), "{wire}");
    assert!(wire["authorId"].is_null() && wire["history"]["actorUserId"].is_null(), "{wire}");
    let payload: EncryptedPair = serde_json::from_value(wire["payload"].clone()).unwrap();
    assert!(!opened(&payload).to_string().contains(&ENTRY.to_string()));
}

/// Review F6: the app's `summary`, `tid!` and all, run where the drain runs it: inside a task
/// spawned in a component under the i18n provider, after an `await`, as dioxus polls a task with
/// its scope on the stack.
#[test]
fn the_app_s_summary_resolves_inside_a_task_of_a_dioxus_scope() {
    use dioxus::dioxus_core::VirtualDom;
    use dioxus::prelude::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    struct YieldOnce(bool);
    impl Future for YieldOnce {
        type Output = ();
        fn poll(mut self: std::pin::Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> std::task::Poll<()> {
            if std::mem::replace(&mut self.0, true) {
                return std::task::Poll::Ready(());
            }
            cx.waker().wake_by_ref();
            std::task::Poll::Pending
        }
    }

    #[component]
    fn Harness(out: Rc<RefCell<Vec<String>>>) -> Element {
        crate::i18n::use_test_i18n();
        use_hook(move || {
            spawn(async move {
                YieldOnce(false).await;
                let (before, after) = (named("Taxi"), named("Taxi de nuit"));
                let history = crate::common::queue_send::History { actor: Some(3), summary };
                let recorded = replay_history(&landing(ROW_41, &before, Some(&after)), false, &history).unwrap();
                out.borrow_mut().push(recorded.summary);
                out.borrow_mut().push(summary(Line::Moved("Taxi".into())));
            })
        });
        rsx! {}
    }

    let out = Rc::new(RefCell::new(Vec::new()));
    let mut dom = VirtualDom::new_with_props(Harness, HarnessProps { out: out.clone() });
    dom.rebuild_in_place();
    dom.process_events();
    assert_eq!(*out.borrow(), ["Expense edited: \u{2068}Taxi de nuit\u{2069}", "Expense moved to another project: \u{2068}Taxi\u{2069}"]);
}

/// The row a form opened, as the server served it: row 41 named "Taxi", `rev` 1, its clear id.
fn opened_row() -> shared::Expense {
    shared::Expense { chain: None, id: ROW as i32, author_id: None, project_id: PROJECT, created_at: shared::time::DateTime::from_unix_millis(0).unwrap(), payload: sealed_under(&TEST_KEY, &named("Taxi")), rev: Some(1), eid: Some(SERVED) }
}

/// What `queue_intent` builds, written as a handler writes it under 3.4.1 (R0), read back live.
fn written(ops: &[QueuedOp]) -> MemStore {
    let mut store = MemStore::new();
    let raws: Vec<serde_json::Value> = ops.iter().map(|op| serde_json::to_value(op).unwrap()).collect();
    assert!(crate::common::queue_store::write_change_as(Build::V341, &mut store, &raws));
    store
}

fn form_entry(id: Uuid, op: OpKind, after: Option<Uuid>) -> QueuedOp {
    QueuedOp { id, label: String::new(), sealed_label: None, op, after, queued_at: None }
}

/// Proof (3): the edit and the delete the forms queue from 3.4.1 replay through the real sender:
/// read the row, build the request on it, and send it naming the `rev` and the clear id served,
/// the history entry built then, the edit carrying the form's name.
#[test]
fn a_form_s_edit_and_delete_replay_through_the_sender() {
    use crate::common::queue_intent::{edit_of, removal_of};
    use shared::EditableExpense;
    let edit = EditableExpense { id: ROW as i32, project_id: PROJECT, author_id: None, payload: sealed_under(&TEST_KEY, &named("Taxi de nuit")), payers: vec![], debtors: vec![], history: None, eid: None, expected_rev: None };
    let mut store = written(&[form_entry(ENTRY, edit_of(Build::V341, edit, &opened_row()), None)]);
    let entry = live(&mut store);
    let mut server = Server::holding(&named("Taxi"));
    assert_eq!(sending(&mut server, &entry), Step::Landed { sent: true, created: None });
    let out = server.writes.pop().unwrap();
    assert_eq!((out.expected_rev, out.eid, server.name()), (Some(1), Some(SERVED), "Taxi de nuit".to_string()));
    let recorded: HistoryPayload = serde_json::from_value(opened(&out.history.unwrap().payload)).unwrap();
    assert_eq!((recorded.summary.as_str(), recorded.entity_id), ("Edited: Taxi de nuit", Some(ROW as i32)));

    let delete = DeleteExpenseRequest { id: ROW as i32, project_id: PROJECT, history: None, eid: None, expected_rev: None };
    let mut store = written(&[form_entry(ENTRY, removal_of(Build::V341, delete, Some(&opened_row())), None)]);
    let entry = live(&mut store);
    let mut server = Server::holding(&named("Taxi"));
    assert_eq!(sending(&mut server, &entry), Step::Landed { sent: true, created: None });
    let out = server.deletes.pop().unwrap();
    assert_eq!((out.expected_rev, out.eid, server.row.is_none()), (Some(1), Some(SERVED), true));
    let recorded: HistoryPayload = serde_json::from_value(opened(&out.history.unwrap().payload)).unwrap();
    assert_eq!(recorded.summary, "Deleted: Taxi");
}

/// Proof (3): a move queued from 3.4.1, its `remove` written first naming its `add_expense`, waits
/// for the add, then replays through the sender on its own row, recorded as a move.
#[test]
fn a_form_s_move_replays_its_remove_through_the_sender_once_its_add_landed() {
    use crate::common::queue_intent::removal_of;
    let add_id = Uuid::from_u128(0x9a2b0000_0000_4000_8000_0000000000a2);
    let add = shared::CreatableExpense { project_id: MOVED_FROM, author_id: None, payload: sealed_under(&TEST_KEY, &taxi(add_id)), payers: vec![], debtors: vec![], history: None, client_op_id: Some(add_id) };
    let delete = DeleteExpenseRequest { id: ROW as i32, project_id: PROJECT, history: None, eid: None, expected_rev: None };
    let mut store = written(&[form_entry(ENTRY, removal_of(Build::V341, delete, Some(&opened_row())), Some(add_id)), form_entry(add_id, OpKind::AddExpense(add), None)]);
    assert_eq!(status_of(&mut store, Build::V341, ENTRY), Some(Status::Waits));
    let snap = Snapshot::read_as(Build::V341, &mut store);
    let landed = snap.queue().into_iter().find(|e| e.id == Some(add_id)).unwrap();
    assert!(land(&mut store, &snap, &landed, Some(100)));
    let entry = live(&mut store);
    assert_eq!(entry.status, Status::Ready);
    let mut server = Server::holding(&named("Taxi"));
    assert_eq!(sending(&mut server, &entry), Step::Landed { sent: true, created: None });
    let out = server.deletes.pop().unwrap();
    assert_eq!((out.expected_rev, out.eid), (Some(1), Some(SERVED)));
    let recorded: HistoryPayload = serde_json::from_value(opened(&out.history.unwrap().payload)).unwrap();
    assert_eq!(recorded.summary, "Moved: Taxi");
}

/// Proof (3): the project fields the modal queues from 3.4.1 replay through the sender onto the
/// project row read then, naming its `rev`, the status it holds kept.
#[test]
fn a_form_s_project_fields_replay_through_the_sender() {
    use crate::common::queue_intent::project_fields_of;
    use crate::crypto::encrypt_json;
    let opened_project = p(json!({ "name": "Corse", "currency": "EUR", "status": "closed" }));
    let pair = sealed_under(&TEST_KEY, &opened_project);
    let served = ProjectDto { payload: pair.clone(), rev: Some(1), ..project_of("Corse") };
    let rename = ProjectEdit { project_id: PROJECT, name_description: Some(encrypt_json(&TEST_KEY, &("Corsica", None::<String>)).unwrap()), status: None, history: None, emoji: None };
    let mut store = written(&[form_entry(ENTRY, project_fields_of(Build::V341, rename, &served, &TEST_KEY).unwrap(), None)]);
    let entry = live(&mut store);
    let mut server = Server { row: Some(Stored { pair, rev: 1, eid: None }), ..Default::default() };
    assert_eq!(sending(&mut server, &entry), Step::Landed { sent: true, created: None });
    let out = server.writes.pop().unwrap();
    assert_eq!((out.expected_rev, out.eid), (Some(1), None));
    let now = opened(&server.row.as_ref().unwrap().pair);
    assert_eq!((now["name"].clone(), now["currency"].clone(), now["status"].clone()), (json!("Corsica"), json!("EUR"), json!("closed")));
}

fn costing(name: &str, amount: f64) -> Payload {
    let mut row = named(name);
    row.insert("amount".into(), json!(amount));
    row.insert("shares".into(), json!([{"userId": 1, "amount": amount, "isDebt": false}, {"userId": 2, "amount": amount, "isDebt": true}]));
    row
}

/// The row as a server before 3.4.1 serves it (v1.24.14), or as cached before the server upgrade.
fn served_without_a_rev(payload: &Payload) -> shared::Expense {
    shared::Expense { payload: sealed_under(&TEST_KEY, payload), rev: None, ..opened_row() }
}

fn without_revs(payload: &Payload) -> Server {
    Server { no_rev: true, ..Server::holding(payload) }
}

fn edited(payload: &Payload) -> shared::EditableExpense {
    shared::EditableExpense { id: ROW as i32, project_id: PROJECT, author_id: None, payload: sealed_under(&TEST_KEY, payload), payers: vec![], debtors: vec![], history: None, eid: None, expected_rev: None }
}

fn row_now(server: &Server) -> Payload {
    p(opened(&server.row.as_ref().unwrap().pair))
}

/// The browser report: one offline edit (40 to 44) of a row served with no `rev` raised a toast, a
/// badge and a sheet asking 40 against 44. It is ready: nothing parked, badged or newly parked, and
/// it replays through the real sender onto the row read then, merged with what another device
/// changed, with no `expected_rev`, as 3.4.0 sends.
#[test]
fn an_offline_edit_of_a_row_served_without_a_rev_is_ready_and_replays_merged() {
    use crate::common::queue_choice::{badged_rows, newly_parked, sendable};
    use crate::common::queue_intent::edit_of;
    let opened_row = served_without_a_rev(&costing("Taxi", 40.0));
    let mut store = written(&[form_entry(ENTRY, edit_of(Build::V341, edited(&costing("Taxi", 44.0)), &opened_row), None)]);
    let queue = Snapshot::read_as(Build::V341, &mut store).queue();
    assert_eq!((queue[0].status, queue[0].parked()), (Status::Ready, false));
    assert!(badged_rows(&queue, PROJECT).is_empty());
    assert_eq!(sendable(&queue), 1);
    let mut told = None;
    newly_parked(&mut told, &[]);
    assert!(newly_parked(&mut told, &queue).is_empty(), "no toast");

    let mut server = without_revs(&costing("Taxi de nuit", 40.0));
    let step = sending(&mut server, &queue[0]);
    assert_eq!(step, Step::Landed { sent: true, created: None });
    assert_eq!(server.writes.pop().unwrap().expected_rev, None);
    assert_eq!(row_now(&server), costing("Taxi de nuit", 44.0), "the other device's name kept, the user's amount written");
    assert_eq!(settle(&mut store, Build::V341, &queue[0], &step, Uuid::from_u128(1)), Settled::Landed);
}

/// A real conflict on a row served with no `rev` still parks: the row and the user changed the
/// amount differently.
#[test]
fn a_real_conflict_on_a_row_served_without_a_rev_still_parks() {
    use crate::common::queue_intent::edit_of;
    let opened_row = served_without_a_rev(&costing("Taxi", 40.0));
    let mut store = written(&[form_entry(ENTRY, edit_of(Build::V341, edited(&costing("Taxi", 44.0)), &opened_row), None)]);
    let entry = live(&mut store);
    let mut server = without_revs(&costing("Taxi", 41.0));
    let step = sending(&mut server, &entry);
    assert!(matches!(step, Step::Parked(Parked::Fresh(Park::Conflict(_)))), "{step:?}");
    assert!(server.writes.is_empty());
    assert_eq!(settle(&mut store, Build::V341, &entry, &step, Uuid::from_u128(1)), Settled::Parked);
    assert_eq!(live(&mut store).status, Status::Parked);
}

/// A move of a row served with no `rev` is not half-parked: its `remove` waits for its add only,
/// then is ready and deletes the row it saw with no `expected_rev`.
#[test]
fn a_move_of_a_row_served_without_a_rev_is_not_half_parked() {
    use crate::common::queue_intent::removal_of;
    let add_id = Uuid::from_u128(0x9a2b0000_0000_4000_8000_0000000000a2);
    let add = shared::CreatableExpense { project_id: MOVED_FROM, author_id: None, payload: sealed_under(&TEST_KEY, &taxi(add_id)), payers: vec![], debtors: vec![], history: None, client_op_id: Some(add_id) };
    let delete = DeleteExpenseRequest { id: ROW as i32, project_id: PROJECT, history: None, eid: None, expected_rev: None };
    let opened_row = served_without_a_rev(&named("Taxi"));
    let mut store = written(&[form_entry(ENTRY, removal_of(Build::V341, delete, Some(&opened_row)), Some(add_id)), form_entry(add_id, OpKind::AddExpense(add), None)]);
    assert_eq!(status_of(&mut store, Build::V341, ENTRY), Some(Status::Waits));
    let snap = Snapshot::read_as(Build::V341, &mut store);
    let landed = snap.queue().into_iter().find(|e| e.id == Some(add_id)).unwrap();
    assert!(land(&mut store, &snap, &landed, Some(100)));
    let entry = live(&mut store);
    assert_eq!(entry.status, Status::Ready);
    let mut server = without_revs(&named("Taxi"));
    assert_eq!(sending(&mut server, &entry), Step::Landed { sent: true, created: None });
    assert_eq!((server.deletes.pop().unwrap().expected_rev, server.row.is_none()), (None, true));
}

/// A project write of a project served with no `rev` is ready and stops nothing behind it in its
/// project (Q4); it replays onto the project row read then, with no `expected_rev`.
#[test]
fn a_project_write_of_a_project_served_without_a_rev_does_not_stop_its_project() {
    use crate::common::queue_intent::{edit_of, project_fields_of};
    use crate::common::queue_store::next_to_send;
    use crate::crypto::encrypt_json;
    let pair = sealed_under(&TEST_KEY, &p(json!({ "name": "Corse", "currency": "EUR" })));
    let served = ProjectDto { payload: pair.clone(), rev: None, ..project_of("Corse") };
    let rename = ProjectEdit { project_id: PROJECT, name_description: Some(encrypt_json(&TEST_KEY, &("Corsica", None::<String>)).unwrap()), status: None, history: None, emoji: None };
    let behind = Uuid::from_u128(0x9a2b0000_0000_4000_8000_0000000000e9);
    let mut store = written(&[
        form_entry(ENTRY, project_fields_of(Build::V341, rename, &served, &TEST_KEY).unwrap(), None),
        form_entry(behind, edit_of(Build::V341, edited(&named("Cab")), &served_without_a_rev(&named("Taxi"))), None),
    ]);
    let queue = Snapshot::read_as(Build::V341, &mut store).queue();
    assert_eq!(queue.iter().map(|e| e.status).collect::<Vec<_>>(), vec![Status::Ready, Status::Ready]);
    assert_eq!(next_to_send(&queue, |_| false), Some(0));
    let mut server = Server { row: Some(Stored { pair, rev: 1, eid: None }), no_rev: true, ..Default::default() };
    assert_eq!(sending(&mut server, &queue[0]), Step::Landed { sent: true, created: None });
    assert_eq!(server.writes.pop().unwrap().expected_rev, None);
    assert_eq!(row_now(&server).get("name"), Some(&json!("Corsica")));
}

/// A server that demands a `rev` (409 REV_REQUIRED) after serving the row with none: the entry is
/// kept for a later replay, neither parked nor refused, for a write and a remove.
#[test]
fn rev_required_on_a_row_served_without_a_rev_keeps_the_entry_for_later() {
    use crate::common::queue_intent::{edit_of, removal_of};
    let opened_row = served_without_a_rev(&named("Taxi"));
    let delete = DeleteExpenseRequest { id: ROW as i32, project_id: PROJECT, history: None, eid: None, expected_rev: None };
    for op in [edit_of(Build::V341, edited(&named("Cab")), &opened_row), removal_of(Build::V341, delete, Some(&opened_row))] {
        let mut store = written(&[form_entry(ENTRY, op, None)]);
        let entry = live(&mut store);
        let forced = Some(Answer::Refused { status: 409, code: shared::errors::REV_REQUIRED.into() });
        let mut server = Server { forced, ..without_revs(&named("Taxi")) };
        let step = sending(&mut server, &entry);
        assert_eq!(step, Step::Later(Later::RevRequired));
        assert_eq!(settle(&mut store, Build::V341, &entry, &step, Uuid::from_u128(1)), Settled::Kept);
        assert_eq!(live(&mut store).status, Status::Ready);
    }
}

fn old_format() -> Payload {
    let mut legacy = named("Taxi");
    legacy.remove("shares");
    legacy
}

/// The server holding `pair` as the row, serving no `rev` when `no_rev`.
fn serving(pair: &EncryptedPair, no_rev: bool) -> Server {
    Server { row: Some(Stored { pair: pair.clone(), rev: 1, eid: Some(SERVED) }), no_rev, ..Default::default() }
}

/// Review F2: a row of the old format cached without a `rev` (a project not written since the
/// server served one keeps its cache) and not written since on the server, served under the pair
/// the form opened: the edit is sent through the real sender, whole, with no sheet; so is a delete,
/// with the fresh read's `rev` when the server serves one.
#[test]
fn an_edit_and_a_delete_of_an_old_format_row_not_written_since_are_sent() {
    use crate::common::queue_intent::{edit_of, removal_of};
    let opened_row = served_without_a_rev(&old_format());
    let delete = DeleteExpenseRequest { id: ROW as i32, project_id: PROJECT, history: None, eid: None, expected_rev: None };
    for no_rev in [true, false] {
        let mut store = written(&[form_entry(ENTRY, edit_of(Build::V341, edited(&named("Cab")), &opened_row), None)]);
        let entry = live(&mut store);
        let mut server = serving(&opened_row.payload, no_rev);
        let step = sending(&mut server, &entry);
        assert_eq!(step, Step::Landed { sent: true, created: None }, "no rev {no_rev}");
        assert_eq!(server.writes.pop().unwrap().expected_rev, (!no_rev).then_some(1));
        assert_eq!(row_now(&server), named("Cab"), "the intent written whole, its shares in the payload");
        assert_eq!(settle(&mut store, Build::V341, &entry, &step, Uuid::from_u128(1)), Settled::Landed);

        let mut store = written(&[form_entry(ENTRY, removal_of(Build::V341, delete.clone(), Some(&opened_row)), None)]);
        let entry = live(&mut store);
        let mut server = serving(&opened_row.payload, no_rev);
        assert_eq!(sending(&mut server, &entry), Step::Landed { sent: true, created: None }, "no rev {no_rev}");
        assert_eq!((server.deletes.pop().unwrap().expected_rev, server.row.is_none()), ((!no_rev).then_some(1), true));
    }
}

/// Review F1: a move of an old-format row cached without a `rev` and not written since is done
/// whole: its `remove` is sent once its add landed, never parked.
#[test]
fn a_move_of_an_old_format_row_not_written_since_is_not_half_done() {
    use crate::common::queue_intent::removal_of;
    let add_id = Uuid::from_u128(0x9a2b0000_0000_4000_8000_0000000000a2);
    let add = shared::CreatableExpense { project_id: MOVED_FROM, author_id: None, payload: sealed_under(&TEST_KEY, &taxi(add_id)), payers: vec![], debtors: vec![], history: None, client_op_id: Some(add_id) };
    let delete = DeleteExpenseRequest { id: ROW as i32, project_id: PROJECT, history: None, eid: None, expected_rev: None };
    let opened_row = served_without_a_rev(&old_format());
    let mut store = written(&[form_entry(ENTRY, removal_of(Build::V341, delete, Some(&opened_row)), Some(add_id)), form_entry(add_id, OpKind::AddExpense(add), None)]);
    let snap = Snapshot::read_as(Build::V341, &mut store);
    let landed = snap.queue().into_iter().find(|e| e.id == Some(add_id)).unwrap();
    assert!(land(&mut store, &snap, &landed, Some(100)));
    let entry = live(&mut store);
    assert_eq!(entry.status, Status::Ready);
    let mut server = serving(&opened_row.payload, true);
    let step = sending(&mut server, &entry);
    assert_eq!(step, Step::Landed { sent: true, created: None });
    assert!(server.row.is_none(), "deleted from the project it left");
    let recorded: HistoryPayload = serde_json::from_value(opened(&server.deletes.pop().unwrap().history.unwrap().payload)).unwrap();
    assert_eq!(recorded.summary, "Moved: Taxi");
    assert_eq!(settle(&mut store, Build::V341, &entry, &step, Uuid::from_u128(1)), Settled::Landed);
}

/// A row of the old format, its shares in the `payments` rows, served with no `rev` under another
/// pair than the one the form opened (written since): the edit cannot be merged by content and
/// waits for its user; nothing is sent.
#[test]
fn an_edit_of_an_old_format_row_served_without_a_rev_waits_for_its_user() {
    use crate::common::queue_intent::edit_of;
    let legacy = old_format();
    let mut store = written(&[form_entry(ENTRY, edit_of(Build::V341, edited(&named("Cab")), &served_without_a_rev(&legacy)), None)]);
    let entry = live(&mut store);
    assert_eq!(entry.status, Status::Ready);
    let mut server = without_revs(&legacy);
    let step = sending(&mut server, &entry);
    assert!(matches!(step, Step::Parked(Parked::Fresh(Park::NoBase { .. }))), "{step:?}");
    assert!(server.writes.is_empty());
    assert_eq!(settle(&mut store, Build::V341, &entry, &step, Uuid::from_u128(1)), Settled::Parked);
    assert_eq!(live(&mut store).status, Status::Parked);
}

const COPY: Uuid = Uuid::from_u128(0x9a2b0000_0000_4000_8000_0000000000c1);

/// A move queued from 3.5.0 (F1, F3): R, the `remove` of row 41 in `PROJECT` from `base`, naming
/// C in `after`; C, the `arrive` of the copy in `MOVED_FROM`, naming R in `of`.
fn move_raws(base: &Payload) -> [serde_json::Value; 2] {
    let remove = json!({ "id": ENTRY, "label": "", "after": COPY, "op": { "type": "remove", "project_id": PROJECT, "slot": "expense", "eid": SERVED, "row": ROW, "base_rev": 1, "base": sealed_under(&TEST_KEY, base) } });
    let arrive = json!({ "id": COPY, "label": "", "op": { "type": "arrive", "project_id": MOVED_FROM, "slot": "expense", "eid": COPY, "intent": sealed_under(&TEST_KEY, &taxi(COPY)), "of": ENTRY } });
    [remove, arrive]
}

fn moving_store(base: &Payload) -> MemStore {
    let mut store = MemStore::new();
    assert!(crate::common::queue_store::write_change_as(Build::V350, &mut store, &move_raws(base)));
    store
}

fn entry_of(store: &mut MemStore, id: Uuid) -> Option<Entry> {
    Snapshot::read_as(Build::V350, store).entries().into_iter().find(|e| e.id == Some(id))
}

fn commit_copy(store: &mut MemStore) {
    assert!(store.set(&crate::common::queue_store::arrived_key(COPY), &json!({ "seq": 3, "project": MOVED_FROM }).to_string()));
}

fn committed_now(store: &MemStore) -> bool {
    store.get(&crate::common::queue_store::arrived_key(COPY)).is_some()
}

/// One attempt of C as the drain makes it: the look on R in `origin`, the commit and the read
/// before the request in `store`, the copy and the look in B in `target`.
fn arriving_with(store: &mut MemStore, origin: &mut Server, target: &mut Server, after_commit: impl FnOnce(&mut MemStore)) -> Arrival {
    let copy = entry_of(store, COPY).unwrap();
    let remove = entry_of(store, ENTRY).filter(|_| copy.moving.unwrap().remove == MoveOf::Live);
    let fresh = remove.as_ref().map(|r| fresh_entry(ENTRY, r.gen, &r.op.as_ref().unwrap().op).unwrap());
    let sent = copy.op.clone().unwrap();
    let cell = std::cell::RefCell::new(store);
    let commit = || {
        let done = remove.as_ref().map_or(Committed::Moot, |r| crate::common::queue_store::commit(&mut **cell.borrow_mut(), Build::V350, &copy, r));
        after_commit(&mut cell.borrow_mut());
        done
    };
    let recheck = || before_arrive(&mut **cell.borrow_mut(), Build::V350, &copy);
    let sealer = sealer();
    now(send_arrive(fresh.as_ref().map(|f| (origin, &sealer, f)), target, &sealer, Build::V350, &copy, &sent, &acting(), commit, recheck))
}

fn arriving(store: &mut MemStore, origin: &mut Server, target: &mut Server) -> Arrival {
    arriving_with(store, origin, target, |_| {})
}

fn landed_copy(arrival: &Arrival) -> Option<(i32, Option<Uuid>)> {
    match arrival {
        Arrival::Sent(Step::Landed { sent: true, created: Some(c) }) => Some((c.expense.id, c.expense.eid)),
        _ => None,
    }
}

fn row_in_target(eid: Option<Uuid>, rev: Option<i64>) -> shared::Expense {
    shared::Expense { id: 77, eid, rev, project_id: MOVED_FROM, ..opened_row() }
}

/// M3, the column "C not committed", every cell: only a would-send look commits and sends; no
/// other sends anything or writes the `a` key.
#[test]
fn m3_before_the_commit_only_a_would_send_look_sends_the_copy() {
    let base = named("Taxi");
    let mut store = moving_store(&base);
    let (mut origin, mut target) = (Server::holding(&base), Server::default());
    let arrival = arriving(&mut store, &mut origin, &mut target);
    assert_eq!(landed_copy(&arrival), Some((100, Some(COPY))), "{arrival:?}");
    assert!(committed_now(&store), "committed before the request");
    assert_eq!((origin.requests.clone(), target.requests.clone()), (vec!["read"], vec!["create"]));
    let copy = entry_of(&mut store, COPY).unwrap();
    let Arrival::Sent(step) = arrival else { panic!() };
    assert_eq!(settle(&mut store, Build::V350, &copy, &step, Uuid::from_u128(1)), Settled::Landed);
    assert_eq!(entry_of(&mut store, ENTRY).unwrap().status, Status::Ready, "R replays as in 3.4.1 (M7)");

    let legacy = old_format();
    let resealed = sealed_under(&TEST_KEY, &legacy);
    let cells: Vec<(&str, Payload, Server, Arrival)> = vec![
        ("changed", base.clone(), Server::holding(&named("Taxi de nuit")), Arrival::ParkMove),
        ("gone", base.clone(), Server::default(), Arrival::ParkCopy(Gone::Row)),
        ("no base", legacy, serving(&resealed, true), Arrival::ParkMove),
        ("refused", base.clone(), Server { row: Some(Stored { pair: sealed_under(&TEST_KEY, &base), rev: 1, eid: Some(Uuid::from_u128(0xbad)) }), ..Default::default() }, Arrival::RemoveRefused(Refusal::OtherRow)),
        ("later", base.clone(), Server { read_unreachable: true, ..Server::holding(&base) }, Arrival::Later(Later::Unreachable)),
    ];
    for (name, base, mut origin, want) in cells {
        let mut store = moving_store(&base);
        let mut target = Server::default();
        assert_eq!(arriving(&mut store, &mut origin, &mut target), want, "{name}");
        assert!(target.requests.is_empty() && !committed_now(&store), "{name}: no request, no commit");
    }
}

/// M3: the park writer takes R on a changed look, the park of C on a gone one, each from storage.
#[test]
fn m3_parks_written_from_the_check() {
    let base = named("Taxi");
    let mut store = moving_store(&base);
    assert_eq!(arriving(&mut store, &mut Server::holding(&named("Taxi de nuit")), &mut Server::default()), Arrival::ParkMove);
    let remove = entry_of(&mut store, ENTRY).unwrap();
    assert_eq!(park_move(&mut store, Build::V350, &remove, Uuid::from_u128(1)), Settled::Parked);
    let parked = entry_of(&mut store, ENTRY).unwrap();
    assert_eq!((parked.status, parked.gen), (Status::Parked, 1));
    assert_eq!(entry_of(&mut store, COPY).unwrap().status, Status::Ready, "C waits, unsent and unlisted: R explains it");

    let mut store = moving_store(&base);
    assert_eq!(arriving(&mut store, &mut Server::default(), &mut Server::default()), Arrival::ParkCopy(Gone::Row));
    let copy = entry_of(&mut store, COPY).unwrap();
    assert_eq!(park_copy(&mut store, Build::V350, &copy, Gone::Row, Uuid::from_u128(1)), Settled::Parked);
    let parked = entry_of(&mut store, COPY).unwrap();
    assert_eq!((parked.status, parked.gone(), parked.discard_only()), (Status::Parked, Some(Gone::Row), true));
}

/// M3, the column "C committed", every cell: every look but gone or later sends the copy; gone
/// looks in B, and each outcome of M5 is its own.
#[test]
fn m3_after_the_commit_the_copy_is_sent_whatever_the_original_became() {
    let base = named("Taxi");
    let legacy = old_format();
    let resealed = sealed_under(&TEST_KEY, &legacy);
    let sends: Vec<(&str, Payload, Server)> = vec![
        ("would send", base.clone(), Server::holding(&base)),
        ("changed", base.clone(), Server::holding(&named("Taxi de nuit"))),
        ("no base", legacy, serving(&resealed, true)),
        ("refused", base.clone(), Server { row: Some(Stored { pair: sealed_under(&TEST_KEY, &base), rev: 1, eid: Some(Uuid::from_u128(0xbad)) }), ..Default::default() }),
    ];
    for (name, base, mut origin) in sends {
        let mut store = moving_store(&base);
        commit_copy(&mut store);
        let mut target = Server::default();
        assert_eq!(landed_copy(&arriving(&mut store, &mut origin, &mut target)), Some((100, Some(COPY))), "{name}");
        assert_eq!(target.requests, ["create"], "{name}");
    }
    let mut store = moving_store(&base);
    commit_copy(&mut store);
    let mut target = Server::default();
    assert_eq!(arriving(&mut store, &mut Server { read_unreachable: true, ..Server::holding(&base) }, &mut target), Arrival::Later(Later::Unreachable));
    assert!(target.requests.is_empty());

    let refused = |status: u16, code: &str| Listed::Refused { status, code: code.into() };
    let gone_cells: Vec<(&str, Listed, Arrival)> = vec![
        ("not found", Listed::Rows(vec![row_in_target(Some(SERVED), Some(1)), row_in_target(None, Some(1))]), Arrival::ParkCopy(Gone::Row)),
        ("an empty project", Listed::Rows(Vec::new()), Arrival::ParkCopy(Gone::Row)),
        ("a row with no rev", Listed::Rows(vec![row_in_target(None, None)]), Arrival::Unknown),
        ("B gone", Listed::Gone, Arrival::ParkCopy(Gone::Row)),
        ("403", refused(403, shared::errors::PROJECT_KEY_ROTATED), Arrival::CopyRefused(Refusal::Server { status: 403, code: shared::errors::PROJECT_KEY_ROTATED.into() })),
        ("503", refused(503, "busy"), Arrival::Later(Later::Server(503))),
        ("429", refused(429, "slow"), Arrival::Later(Later::Server(429))),
        ("426", refused(426, shared::errors::CLIENT_OUTDATED), Arrival::Later(Later::Server(426))),
        ("rotating", Listed::Rotating, Arrival::Later(Later::Rotating)),
        ("unreachable", Listed::Unreachable, Arrival::Later(Later::Unreachable)),
    ];
    for (name, listed, want) in gone_cells {
        let mut store = moving_store(&base);
        commit_copy(&mut store);
        let mut target = Server { listed: Some(listed), ..Default::default() };
        assert_eq!(arriving(&mut store, &mut Server::default(), &mut target), want, "{name}");
        assert_eq!(target.requests, ["list"], "{name}: a list of B, never a read by C's id, never a create");
    }
    let mut store = moving_store(&base);
    commit_copy(&mut store);
    let mut target = Server { listed: Some(Listed::Rows(vec![row_in_target(Some(COPY), Some(1))])), ..Default::default() };
    assert_eq!(landed_copy(&arriving(&mut store, &mut Server::default(), &mut target)), Some((77, Some(COPY))), "found: C lands as that row");
}

/// M5 after R ended: a committed C is only looked for in B; a C not committed leaves by rule and
/// is never sent.
#[test]
fn m5_once_the_remove_ended_a_committed_copy_is_only_looked_for() {
    let base = named("Taxi");
    let mut store = moving_store(&base);
    commit_copy(&mut store);
    left_at(&mut store, 0);
    let mut target = Server { listed: Some(Listed::Rows(vec![row_in_target(Some(COPY), Some(1))])), ..Default::default() };
    let mut origin = Server::holding(&base);
    assert_eq!(landed_copy(&arriving(&mut store, &mut origin, &mut target)), Some((77, Some(COPY))));
    assert!(origin.requests.is_empty() && target.requests == ["list"]);

    let mut store = moving_store(&base);
    commit_copy(&mut store);
    left_at(&mut store, 0);
    let mut target = Server { listed: Some(Listed::Rows(Vec::new())), ..Default::default() };
    assert_eq!(arriving(&mut store, &mut Server::default(), &mut target), Arrival::NotFound);
    let copy = entry_of(&mut store, COPY).unwrap();
    assert!(leave_unsent(&mut store, Build::V350, &copy));
    assert!(store.get(&format!("{PREFIX}x.{COPY}.0")).is_some());
    assert_eq!(entry_of(&mut store, COPY), None);

    let mut store = moving_store(&base);
    left_at(&mut store, 0);
    let copy = entry_of(&mut store, COPY).unwrap();
    assert_eq!(copy.status, Status::Leaves);
    let mut target = Server::default();
    let sent = copy.op.clone().unwrap();
    let arrival = now(send_arrive(None::<(&mut Server, &KeySealer, &write_fresh::Entry)>, &mut target, &sealer(), Build::V350, &copy, &sent, &acting(), || Committed::Done, || Recheck::Send));
    assert_eq!(arrival, Arrival::Moot);
    assert!(target.requests.is_empty());
}

/// M5's decision on its own: found on the clear id; not found only when every row has a `rev`.
#[test]
fn m5_judges_not_found_on_rev_and_never_takes_a_row_with_no_clear_id() {
    let before_3_4_0 = row_in_target(None, Some(1));
    assert_eq!(look_in(Listed::Rows(vec![before_3_4_0.clone()]), COPY), InTarget::NotFound);
    let copy = row_in_target(Some(COPY), Some(1));
    assert_eq!(look_in(Listed::Rows(vec![before_3_4_0.clone(), copy.clone()]), COPY), InTarget::Found(copy));
    assert_eq!(look_in(Listed::Rows(vec![row_in_target(None, None)]), COPY), InTarget::Unknown);
    assert_eq!(look_in(Listed::Gone, COPY), InTarget::NotFound);
    assert_eq!(look_in(Listed::Refused { status: 403, code: "x".into() }, COPY), InTarget::Refused(Refusal::Server { status: 403, code: "x".into() }));
}

/// A lost answer: the copy stored, its answer lost. The next attempt is committed, checks again,
/// and gets the stored row: one copy, one history entry.
#[test]
fn a_copy_whose_answer_was_lost_lands_once_on_the_next_attempt() {
    let base = named("Taxi");
    let mut store = moving_store(&base);
    let mut target = Server { lose: true, ..Default::default() };
    assert_eq!(arriving(&mut store, &mut Server::holding(&base), &mut target), Arrival::Sent(Step::Later(Later::Unreachable)));
    assert!(committed_now(&store));
    let mut origin = Server::holding(&named("Taxi de nuit"));
    assert_eq!(landed_copy(&arriving(&mut store, &mut origin, &mut target)), Some((100, Some(COPY))), "committed: sent though the original changed since");
    assert_eq!((target.created.len(), target.history.len()), (1, 1));
}

/// A kill between the two storage writes of an attempt: the `a` key written, no request. The next
/// attempt sends the copy once.
#[test]
fn a_kill_after_the_commit_sends_the_copy_once_on_the_next_attempt() {
    let base = named("Taxi");
    let mut store = moving_store(&base);
    let (copy, remove) = (entry_of(&mut store, COPY).unwrap(), entry_of(&mut store, ENTRY).unwrap());
    assert_eq!(crate::common::queue_store::commit(&mut store, Build::V350, &copy, &remove), Committed::Done);
    let mut target = Server::default();
    assert_eq!(landed_copy(&arriving(&mut store, &mut Server::holding(&base), &mut target)), Some((100, Some(COPY))));
    assert_eq!((target.requests.clone(), target.created.len()), (vec!["create"], 1));
}

/// M4: the read before the request runs after the commit. R discarded in between (an older tab's
/// discard) and nothing goes out.
#[test]
fn a_remove_ended_between_the_commit_and_the_request_stops_the_request() {
    let base = named("Taxi");
    let mut store = moving_store(&base);
    let mut target = Server::default();
    let arrival = arriving_with(&mut store, &mut Server::holding(&base), &mut target, |store| left_at(store, 0));
    assert_eq!(arrival, Arrival::Sent(Step::Moot));
    assert!(target.requests.is_empty());
}

/// The history lines: the copy is recorded as added in B, built when it is sent; R, after C
/// landed, as moved in A.
#[test]
fn the_copy_is_recorded_as_added_and_its_remove_as_moved() {
    let base = named("Taxi");
    let mut store = moving_store(&base);
    let mut target = Server::default();
    let Arrival::Sent(step) = arriving(&mut store, &mut Server::holding(&base), &mut target) else { panic!() };
    let copy = entry_of(&mut store, COPY).unwrap();
    assert_eq!(settle(&mut store, Build::V350, &copy, &step, Uuid::from_u128(1)), Settled::Landed);
    let remove = entry_of(&mut store, ENTRY).unwrap();
    let mut origin = Server::holding(&base);
    let sent = remove.op.clone().unwrap();
    assert_eq!(now(send(&mut origin, &sealer(), Build::V350, &remove, &sent, &acting(), || Recheck::Send)), Step::Landed { sent: true, created: None });
    let moved: HistoryPayload = serde_json::from_value(opened(&origin.deletes.pop().unwrap().history.unwrap().payload)).unwrap();
    assert_eq!(moved.summary, "Moved: Taxi");
    assert_eq!(target.history.len(), 1, "the copy's history entry, sealed under a fresh id");
}

/// Queueing a move: from 3.5.0, R then an `arrive` of the form's add, which R0 writes; before,
/// the add, which R0 from 3.5.0 refuses beside a `remove`.
#[test]
fn a_move_is_queued_as_its_remove_then_an_arrive_from_3_5_0() {
    use crate::common::offline_queue::queued_expenses;
    use crate::common::queue_intent::{move_of, removal_of};
    let add = shared::CreatableExpense { project_id: MOVED_FROM, author_id: None, payload: sealed_under(&TEST_KEY, &taxi(COPY)), payers: vec![], debtors: vec![], history: None, client_op_id: Some(COPY) };
    let delete = DeleteExpenseRequest { id: ROW as i32, project_id: PROJECT, history: None, eid: None, expected_rev: None };
    let remove = |build| form_entry(ENTRY, removal_of(build, delete.clone(), Some(&opened_row())), None);
    let ops = move_of(Build::V350, remove(Build::V350), form_entry(COPY, OpKind::AddExpense(add.clone()), None));
    assert_eq!(ops.iter().map(|o| o.id).collect::<Vec<_>>(), [ENTRY, COPY]);
    assert_eq!(ops[0].after, Some(COPY));
    let OpKind::Arrive(arrive) = &ops[1].op else { panic!("{:?}", ops[1].op) };
    assert_eq!((arrive.project_id, arrive.eid, arrive.of, &arrive.intent), (MOVED_FROM, COPY, ENTRY, &add.payload));
    let raws: Vec<serde_json::Value> = ops.iter().map(|o| serde_json::to_value(o).unwrap()).collect();
    let mut store = MemStore::new();
    assert!(crate::common::queue_store::write_change_as(Build::V350, &mut store, &raws));
    assert!(!crate::common::queue_store::write_change_as(Build::V341, &mut MemStore::new(), &raws), "3.4.1 writes no arrive");
    let queue = Snapshot::read_as(Build::V350, &mut store).queue();
    let rows = queued_expenses(&queue, MOVED_FROM, shared::time::DateTime::default());
    assert_eq!((rows.len(), rows[0].payload.clone()), (1, add.payload.clone()), "C is a pending row in B");
    assert!(crate::common::offline_queue::is_pending_expense(rows[0].id));

    let old = move_of(Build::V341, remove(Build::V341), form_entry(COPY, OpKind::AddExpense(add), None));
    assert!(matches!(old[1].op, OpKind::AddExpense(_)) && old[0].after == Some(COPY));
    let raws: Vec<serde_json::Value> = old.iter().map(|o| serde_json::to_value(o).unwrap()).collect();
    assert!(crate::common::queue_store::write_change_as(Build::V341, &mut MemStore::new(), &raws));
    assert!(!crate::common::queue_store::write_change_as(Build::V350, &mut MemStore::new(), &raws), "a 3.4.1 move shape is not written by 3.5.0");
}

/// Attack B3: the edit form patches the row the move's draft takes as `served` with its own
/// intent (`local_edit`, `apply_mutation`), so R's `base` is the user's queued edit W. Once W has
/// landed, the look on R would send, never "changed on the project".
#[test]
fn a_move_after_an_unsent_edit_of_the_original_looks_unchanged_once_the_edit_landed() {
    use crate::common::queue_intent::edit_of;
    let (base, mine) = (named("Taxi"), named("Taxi de nuit"));
    let mut edit_store = written(&[form_entry(Uuid::from_u128(0xed), edit_of(Build::V350, edited(&mine), &opened_row()), None)]);
    let edit = Snapshot::read_as(Build::V350, &mut edit_store).queue().remove(0);
    let mut origin = Server::holding(&base);
    let sent = edit.op.clone().unwrap();
    assert_eq!(now(send(&mut origin, &sealer(), Build::V350, &edit, &sent, &acting(), || Recheck::Send)), Step::Landed { sent: true, created: None });
    let OpKind::Write(w) = &sent.op else { panic!() };
    let mut store = MemStore::new();
    let mut raws = move_raws(&mine);
    raws[0]["op"]["base"] = serde_json::to_value(&w.intent).unwrap();
    assert!(crate::common::queue_store::write_change_as(Build::V350, &mut store, &raws));
    let mut target = Server::default();
    assert_eq!(landed_copy(&arriving(&mut store, &mut origin, &mut target)), Some((100, Some(COPY))));
}

const LEA: i32 = 21;
const HUGO: i32 = 22;

fn shares_project(counts: &[(i32, u32)]) -> Payload {
    let mut project: shared::ProjectPayload = serde_json::from_value(json!({ "name": "Lisbonne", "currency": "EUR" })).unwrap();
    for (row, count) in counts {
        project.set_default_shares(*row, *count);
    }
    p(serde_json::to_value(project).unwrap())
}

/// Backlog 16.23, invariant 4: a default share count set offline is queued as a whole project
/// `write` on the row the sheet stood on, replayed onto the row read then: Hugo's count, set on
/// another device meanwhile, is kept with Léa's.
#[test]
fn a_default_share_count_set_offline_replays_merged_with_another_device_s() {
    use crate::common::queue_intent::project_write_of;
    let opened_pair = sealed_under(&TEST_KEY, &shares_project(&[]));
    let served = ProjectDto { payload: opened_pair.clone(), rev: Some(1), ..project_of("Lisbonne") };
    let op = project_write_of(crate::common::offline_queue::BUILD, &served, &TEST_KEY, |p| p.set_default_shares(LEA, 2)).unwrap();
    let mut store = written(&[form_entry(ENTRY, op, None)]);
    let entry = live(&mut store);
    assert_eq!(entry.status, Status::Ready);

    let mut server = Server { row: Some(Stored { pair: sealed_under(&TEST_KEY, &shares_project(&[(HUGO, 3)])), rev: 2, eid: None }), ..Default::default() };
    assert_eq!(sending(&mut server, &entry), Step::Landed { sent: true, created: None });
    assert_eq!(server.writes.pop().unwrap().expected_rev, Some(2));
    let now: shared::ProjectPayload = serde_json::from_value(opened(&server.row.as_ref().unwrap().pair)).unwrap();
    assert_eq!(now.default_shares_map(), [(LEA, 2), (HUGO, 3)].into_iter().collect());
    assert_eq!(now.name, "Lisbonne");
}

/// The same person's count changed on both devices asks the user, as a part they can pick.
#[test]
fn the_same_person_s_count_changed_on_two_devices_asks() {
    use crate::common::queue_choice::{part_kind, PartKind};
    use crate::common::queue_intent::project_write_of;
    use shared::merge::Reason;
    let served = ProjectDto { payload: sealed_under(&TEST_KEY, &shares_project(&[])), rev: Some(1), ..project_of("Lisbonne") };
    let op = project_write_of(crate::common::offline_queue::BUILD, &served, &TEST_KEY, |p| p.set_default_shares(LEA, 2)).unwrap();
    let mut store = written(&[form_entry(ENTRY, op, None)]);
    let entry = live(&mut store);
    let mut server = Server { row: Some(Stored { pair: sealed_under(&TEST_KEY, &shares_project(&[(LEA, 3)])), rev: 2, eid: None }), ..Default::default() };
    let Step::Parked(Parked::Fresh(Park::Conflict(pending))) = sending(&mut server, &entry) else { panic!("not asked") };
    let conflict = &pending.choice.conflicts[..];
    assert_eq!(conflict.len(), 1);
    assert_eq!((conflict[0].group.clone(), conflict[0].reason), (Group::Unknown(shared::default_shares_key(LEA)), Reason::BothChanged));
    assert_eq!(part_kind(Slot::Project, &conflict[0].group), PartKind::DefaultShares(LEA));
    assert!(server.writes.is_empty());
}

#[test]
fn a_project_write_is_never_queued_under_3_4_1() {
    use crate::common::queue_intent::project_write_of;
    let served = project_of("Lisbonne");
    assert!(project_write_of(Build::V340, &served, &TEST_KEY, |p| p.set_default_shares(LEA, 2)).is_err());
    assert!(project_write_of(Build::V341, &served, &OTHER_KEY, |p| p.set_default_shares(LEA, 2)).is_err(), "a row that does not open");
}
