use super::*;
use crate::common::queue_send::{park, Settled};
use crate::common::queue_store::tests::MemStore;
use crate::common::queue_store::write_entries;
use crate::common::test_fixtures::TEST_KEY;
use crate::common::write_fresh::{check_for, expense_check, project_check, KeySealer, Later, Refusal, Slot as FreshSlot};
use crate::crypto::{decrypt, encrypt_padded_json};
use serde_json::json;
use shared::EncryptedPair;

const PROJECT: Uuid = Uuid::from_u128(0x5e1f0000_0000_4000_8000_000000000001);
const ENTRY: Uuid = Uuid::from_u128(0x9a2b0000_0000_4000_8000_000000000002);
const SERVED: Uuid = Uuid::from_u128(0x0f8e2c4a_6b1d_4e3f_9a7b_5c2d1e0f3a4b);
const ROW: i64 = 41;

fn sealer() -> KeySealer<'static> {
    KeySealer(&TEST_KEY)
}

fn p(v: Value) -> Payload {
    match v {
        Value::Object(m) => m,
        other => panic!("not an object: {other}"),
    }
}

fn taxi() -> Payload {
    p(json!({
        "name": "Taxi", "amount": 30.0, "expenseType": "expense", "date": "2026-11-23",
        "shares": [{"userId": 1, "amount": 30.0, "isDebt": false},
                   {"userId": 1, "amount": 15.0, "isDebt": true}, {"userId": 2, "amount": 15.0, "isDebt": true}],
        "authorId": 1, "eid": SERVED.to_string(), "slot": "expense"
    }))
}

fn with(from: &Payload, set: Value) -> Payload {
    let mut out = from.clone();
    out.extend(p(set));
    out
}

fn priced(amount: f64) -> Value {
    let half = amount / 2.0;
    json!({"amount": amount, "shares": [{"userId": 1, "amount": amount, "isDebt": false},
        {"userId": 1, "amount": half, "isDebt": true}, {"userId": 2, "amount": half, "isDebt": true}]})
}

fn seal(payload: &Payload) -> EncryptedPair {
    encrypt_padded_json(&TEST_KEY, payload).unwrap()
}

fn open(pair: &EncryptedPair) -> Payload {
    p(serde_json::from_str(&decrypt(&TEST_KEY, pair).unwrap()).unwrap())
}

fn unbased_raw(intent: &Payload) -> Value {
    json!({ "id": ENTRY, "label": "", "op": { "type": "write", "project_id": PROJECT, "slot": "expense", "eid": null, "row": ROW, "base_rev": null, "base": null, "intent": seal(intent) } })
}

fn based_raw(base: &Payload, intent: &Payload) -> Value {
    json!({ "id": ENTRY, "label": "", "op": { "type": "write", "project_id": PROJECT, "slot": "expense", "eid": SERVED, "row": ROW, "base_rev": 1, "base": seal(base), "intent": seal(intent) } })
}

fn creation_raw(intent: &Payload) -> Value {
    json!({ "id": ENTRY, "label": "", "state": "needs_choice", "op": { "type": "write", "project_id": PROJECT, "slot": "expense", "eid": ENTRY, "row": null, "base_rev": null, "base": null, "intent": seal(intent) } })
}

fn remove_raw() -> Value {
    json!({ "id": ENTRY, "label": "", "op": { "type": "remove", "project_id": PROJECT, "slot": "expense", "eid": null, "row": ROW, "base_rev": null, "base": null } })
}

fn project_raw(intent: &Payload) -> Value {
    json!({ "id": ENTRY, "label": "", "op": { "type": "write", "project_id": PROJECT, "slot": "project", "eid": null, "row": null, "base_rev": null, "base": null, "intent": seal(intent) } })
}

fn stored(raw: Value) -> MemStore {
    let mut store = MemStore::new();
    assert!(write_entries(&mut store, &[raw]));
    store
}

fn queue_as(build: Build, store: &mut MemStore) -> Vec<Entry> {
    Snapshot::read_as(build, store).queue()
}

fn live(store: &mut MemStore) -> Entry {
    queue_as(Build::V341, store).into_iter().find(|e| e.id == Some(ENTRY)).expect("the entry is queued")
}

fn seen(payload: &Payload, rev: i64) -> Seen {
    Seen { pair: seal(payload), payload: payload.clone(), rev: Some(rev), eid: Some(SERVED) }
}

fn own(entry: &Entry) -> OpKind {
    entry.op.as_ref().unwrap().op.clone()
}

fn no_base(theirs: &Payload, mine: &Payload) -> Material {
    Material::Looked(Looked::Now(Outcome::Parked(Park::NoBase { seen: seen(theirs, 3), mine: Some(mine.clone()) })))
}

fn asked(view: View) -> Asked {
    match view {
        View::Conflict(asked) => *asked,
        other => panic!("not a conflict: {other:?}"),
    }
}

fn groups(asked: &Asked) -> Vec<Group> {
    match &asked.basis {
        Basis::Pick(pending) => pending.choice.conflicts.iter().map(|c| c.group.clone()).collect(),
        Basis::Ready(_) => Vec::new(),
    }
}

/// The row now: renamed and repriced by someone else; mine: the user's own price and name.
fn both_changed() -> (Payload, Payload) {
    let theirs = with(&with(&taxi(), json!({"name": "Time Out Market"})), priced(92.4));
    let mine = with(&with(&taxi(), json!({"name": "Dîner du samedi"})), priced(86.4));
    (theirs, mine)
}

#[test]
fn each_kind_of_parked_entry_is_named_by_its_op() {
    let cases = [(unbased_raw(&taxi()), Kind::Edit), (creation_raw(&taxi()), Kind::Add), (remove_raw(), Kind::Delete), (project_raw(&p(json!({"name": "Lyon"}))), Kind::Project)];
    for (raw, kind) in cases {
        let mut store = stored(raw);
        assert_eq!(kind_of(&live(&mut store)), Some(kind));
    }
}

#[test]
fn a_parked_entry_has_a_line_and_one_that_can_only_be_discarded_says_so() {
    let gone = HashSet::new();
    let mut edit = stored(unbased_raw(&taxi()));
    let edit = live(&mut edit);
    assert!(edit.parked());
    assert_eq!(unsent_line(&edit, &gone), Some(Line::Waiting));
    assert_eq!(unsent_line(&edit, &HashSet::from([edit.key.clone()])), Some(Line::DiscardOnly), "its sheet found the row deleted");
    let mut creation = stored(creation_raw(&taxi()));
    assert_eq!(unsent_line(&live(&mut creation), &gone), Some(Line::DiscardOnly));
    let mut remove = stored(remove_raw());
    assert_eq!(unsent_line(&live(&mut remove), &gone), Some(Line::Waiting), "a deletion that met a change waits for its choice");
}

#[test]
fn an_entry_ready_to_send_has_no_line_no_badge_and_no_toast() {
    let mut store = stored(based_raw(&taxi(), &with(&taxi(), json!({"name": "Cab"}))));
    let queue = queue_as(Build::V341, &mut store);
    assert!(!queue[0].parked());
    assert_eq!(unsent_line(&queue[0], &HashSet::new()), None);
    assert!(badged_rows(&queue, PROJECT).is_empty());
    let mut seen = None;
    newly_parked(&mut seen, &[]);
    assert!(newly_parked(&mut seen, &queue).is_empty());
}

#[test]
fn the_parked_row_is_badged_with_its_entry_in_its_project_only() {
    for raw in [unbased_raw(&taxi()), remove_raw()] {
        let mut store = stored(raw);
        let queue = queue_as(Build::V341, &mut store);
        assert_eq!(badged_rows(&queue, PROJECT), HashMap::from([(ROW as i32, ENTRY)]));
        assert!(badged_rows(&queue, Uuid::from_u128(9)).is_empty());
    }
    let mut store = stored(creation_raw(&taxi()));
    assert!(badged_rows(&queue_as(Build::V341, &mut store), PROJECT).is_empty(), "a creation has no row to badge");
}

/// Under the build production runs, the same storage gives no parked entry: no line, no badge,
/// no toast, nothing that waits on a choice, and the entry still counts as pending.
#[test]
fn read_as_3_4_0_nothing_is_parked_and_nothing_new_shows() {
    for raw in [unbased_raw(&taxi()), creation_raw(&taxi()), remove_raw(), project_raw(&p(json!({"name": "Lyon"})))] {
        let mut store = stored(raw);
        let queue = queue_as(Build::V340, &mut store);
        assert_eq!(queue.len(), 1);
        assert!(!queue[0].parked());
        assert_eq!(unsent_line(&queue[0], &HashSet::from([queue[0].key.clone()])), None);
        assert!(badged_rows(&queue, PROJECT).is_empty());
        assert!(!asked_again(&queue[0]));
        assert_eq!(sendable(&queue), queue.len(), "every entry counts as before");
        let mut seen = None;
        newly_parked(&mut seen, &[]);
        assert!(newly_parked(&mut seen, &queue).is_empty());
    }
}

#[test]
fn the_toast_is_raised_for_a_park_after_the_first_read_and_for_a_park_again() {
    let mut store = stored(unbased_raw(&taxi()));
    let mut seen = None;
    let first = queue_as(Build::V341, &mut store);
    assert!(newly_parked(&mut seen, &first).is_empty(), "what was parked at start was told then");
    assert!(newly_parked(&mut seen, &first).is_empty(), "nothing new");

    let mut empty = MemStore::new();
    let mut seen = None;
    newly_parked(&mut seen, &queue_as(Build::V341, &mut empty));
    let parked = queue_as(Build::V341, &mut store);
    let fresh = newly_parked(&mut seen, &parked);
    assert_eq!(fresh.iter().map(|e| e.id).collect::<Vec<_>>(), vec![Some(ENTRY)]);

    let shown = live(&mut store);
    let (theirs, _) = both_changed();
    let chosen = chosen_op(&own(&shown), &NextVersion { base: seal(&theirs), base_rev: Some(3), intent: Some(seal(&theirs)) }).unwrap();
    assert_eq!(write_choice(&mut store, Build::V341, &shown, &chosen, Uuid::from_u128(1)), Written::Done);
    assert!(newly_parked(&mut seen, &queue_as(Build::V341, &mut store)).is_empty(), "chosen on: ready");
    let ready = live(&mut store);
    assert_eq!(park(&mut store, Build::V341, &ready, &own(&ready), Uuid::from_u128(2)), Settled::Parked);
    let again = queue_as(Build::V341, &mut store);
    assert_eq!(newly_parked(&mut seen, &again).len(), 1, "parked again: told again");
    assert!(asked_again(&again[0]));
}

#[test]
fn the_toast_names_one_entry_and_none_for_several() {
    let mut a = stored(unbased_raw(&taxi()));
    let entry = live(&mut a);
    assert_eq!(toast_name(&[], |_| "x".into()), None);
    assert_eq!(toast_name(&[&entry], |_| "Taxi".into()), Some("Taxi".into()));
    assert_eq!(toast_name(&[&entry, &entry], |_| "Taxi".into()), Some(String::new()));
}

#[test]
fn a_first_park_is_not_asked_again() {
    let mut store = stored(unbased_raw(&taxi()));
    assert!(!asked_again(&live(&mut store)));
    let mut store = stored(based_raw(&taxi(), &with(&taxi(), json!({"name": "Cab"}))));
    let ready = live(&mut store);
    assert_eq!(park(&mut store, Build::V341, &ready, &own(&ready), Uuid::from_u128(2)), Settled::Parked);
    let parked = live(&mut store);
    assert_eq!((parked.gen, asked_again(&parked)), (1, false));
}

#[test]
fn a_discard_ends_the_entry_and_a_second_finds_nothing_left() {
    let mut store = stored(unbased_raw(&taxi()));
    let shown = live(&mut store);
    assert_eq!(discard_choice(&mut store, Build::V341, &shown), Discarded::Done);
    assert!(queue_as(Build::V341, &mut store).is_empty());
    assert_eq!(discard_choice(&mut store, Build::V341, &shown), Discarded::NothingLeft);
}

#[test]
fn a_discard_storage_refuses_is_told_apart_from_nothing_left() {
    let mut store = stored(unbased_raw(&taxi()));
    let shown = live(&mut store);
    store.refuse = Some("counted_q.x.".into());
    assert_eq!(discard_choice(&mut store, Build::V341, &shown), Discarded::Failed);
    assert_eq!(queue_as(Build::V341, &mut store).len(), 1);
}

#[test]
fn a_choice_is_written_once_on_the_version_shown_and_never_on_another() {
    let mut store = stored(unbased_raw(&taxi()));
    let shown = live(&mut store);
    let (theirs, _) = both_changed();
    let chosen = chosen_op(&own(&shown), &NextVersion { base: seal(&theirs), base_rev: Some(3), intent: Some(seal(&taxi())) }).unwrap();
    assert_eq!(write_choice(&mut store, Build::V341, &shown, &chosen, Uuid::from_u128(1)), Written::Done);
    let ready = live(&mut store);
    assert_eq!((ready.gen, ready.parked()), (1, false));
    assert!(ready.ends().is_some(), "a choice carries ends");
    assert_eq!(write_choice(&mut store, Build::V341, &shown, &chosen, Uuid::from_u128(2)), Written::Moved, "the version shown is gone");
    assert_eq!(write_choice(&mut store, Build::V341, &ready, &chosen, Uuid::from_u128(3)), Written::Moved, "not parked");
    assert!(crate::common::queue_store::discard_live(&mut store, Build::V341, ENTRY), "discarded in another tab");
    assert_eq!(write_choice(&mut store, Build::V341, &ready, &chosen, Uuid::from_u128(4)), Written::Gone);
}

#[test]
fn no_choice_is_written_on_a_creation() {
    let mut store = stored(creation_raw(&taxi()));
    let shown = live(&mut store);
    assert!(shown.discard_only());
    assert_eq!(write_choice(&mut store, Build::V341, &shown, &own(&shown), Uuid::from_u128(1)), Written::Rejected);
}

#[test]
fn a_choice_keeps_the_entry_s_target_and_type() {
    let next = NextVersion { base: seal(&taxi()), base_rev: Some(7), intent: Some(seal(&taxi())) };
    let mut store = stored(unbased_raw(&taxi()));
    let Some(OpKind::Write(w)) = chosen_op(&own(&live(&mut store)), &next) else { panic!() };
    assert_eq!((w.project_id, w.slot, w.eid, w.row, w.base_rev), (PROJECT, Slot::Expense, None, Some(ROW), Some(7)));
    let mut store = stored(remove_raw());
    let remove = own(&live(&mut store));
    assert!(chosen_op(&remove, &next).is_none(), "a remove takes no intent");
    assert!(matches!(chosen_op(&remove, &NextVersion { intent: None, ..next }), Some(OpKind::Remove(r)) if r.row == Some(ROW) && r.base_rev == Some(7)));
}

#[test]
fn an_entry_with_no_base_asks_the_parts_the_user_can_edit_that_differ_and_names_the_row() {
    let mut store = stored(unbased_raw(&taxi()));
    let entry = live(&mut store);
    let (theirs, mine) = both_changed();
    let theirs = with(&theirs, json!({"authorId": 2, "date": "2026-11-23"}));
    let asked = asked(view_of(&entry, no_base(&theirs, &mine), "Dîner du samedi", expense_check, &sealer()));
    assert_eq!(groups(&asked), vec![Group::Known("money"), Group::Known("name")], "the author is not the form's: the row's is kept");
    assert_eq!(asked.name, "Time Out Market");
    assert!(!asked.again);
    let Basis::Pick(pending) = &asked.basis else { panic!() };
    let money = &pending.choice.conflicts[0];
    assert_eq!(card(PartKind::Money, &money.theirs), Card::Money(Money { amount: Some(92.4), expense_type: Some(ExpenseType::Expense), payers: vec![1], debts: vec![(1, 46.2), (2, 46.2)] }));
    assert_eq!(card(PartKind::Money, &money.mine), Card::Money(Money { amount: Some(86.4), expense_type: Some(ExpenseType::Expense), payers: vec![1], debts: vec![(1, 43.2), (2, 43.2)] }));
    assert_eq!(card(PartKind::Name, &pending.choice.conflicts[1].mine), Card::Text(Some("Dîner du samedi".into())));
}

fn served_without_a_rev(payload: &Payload) -> Seen {
    Seen { rev: None, eid: None, ..seen(payload, 3) }
}

/// A row served with no `rev`: the picks make a version with the row shown as `base` and no
/// `base_rev`, which storage takes and leaves ready to send.
#[test]
fn a_choice_on_a_row_served_without_a_rev_is_written_and_ready() {
    let mut store = stored(unbased_raw(&taxi()));
    let entry = live(&mut store);
    let (theirs, mine) = both_changed();
    let material = Material::Looked(Looked::Now(Outcome::Parked(Park::NoBase { seen: served_without_a_rev(&theirs), mine: Some(mine) })));
    let asked = asked(view_of(&entry, material, "", expense_check, &sealer()));
    let picks = Picks::from([(Group::Known("money"), Side::Mine), (Group::Known("name"), Side::Theirs)]);
    let Applied::Write(op) = apply_picks(&asked, &picks, &own(&entry), expense_check, &sealer()) else { panic!() };
    let OpKind::Write(w) = &op else { panic!() };
    assert_eq!((w.base_rev, open(w.base.as_ref().unwrap())), (None, theirs));
    assert_eq!(write_choice(&mut store, Build::V341, &entry, &op, Uuid::from_u128(1)), Written::Done);
    let ready = live(&mut store);
    assert_eq!((ready.status, ready.parked()), (crate::common::offline_queue::Status::Ready, false));
}

/// A row of the old format read at the sheet with no `rev` is asked like any other: the version its
/// picks make has that read's pair as `base` and no `base_rev`, which the replay writes while the
/// server still serves that pair (pair identity).
#[test]
fn a_row_of_the_old_format_served_without_a_rev_is_asked_and_its_choice_holds_the_pair_read() {
    let mut store = stored(unbased_raw(&taxi()));
    let entry = live(&mut store);
    let mut legacy = taxi();
    legacy.remove("shares");
    let mine = with(&taxi(), json!({"name": "Cab"}));
    let read = served_without_a_rev(&legacy);
    let no_rev = Material::Looked(Looked::Now(Outcome::Parked(Park::NoBase { seen: read.clone(), mine: Some(mine.clone()) })));
    let asked = asked(view_of(&entry, no_rev, "", expense_check, &sealer()));
    assert_eq!(groups(&asked), vec![Group::Known("money"), Group::Known("name")]);
    let picks = Picks::from([(Group::Known("money"), Side::Mine), (Group::Known("name"), Side::Mine)]);
    let Applied::Write(op) = apply_picks(&asked, &picks, &own(&entry), expense_check, &sealer()) else { panic!() };
    let OpKind::Write(w) = &op else { panic!() };
    assert_eq!((w.base.as_ref(), w.base_rev), (Some(&read.pair), None), "the pair read, byte for byte");
    assert_eq!(open(&w.intent).get("shares"), mine.get("shares"));
    assert_eq!(write_choice(&mut store, Build::V341, &entry, &op, Uuid::from_u128(1)), Written::Done);
    assert!(matches!(view_of(&entry, no_base(&legacy, &mine), "", expense_check, &sealer()), View::Conflict(_)));
}

/// Review F5: a project payload has no `shares`, so it reads as the old format; a project row read
/// with no `rev` is still asked, never discard-only.
#[test]
fn a_project_read_without_a_rev_is_asked() {
    let theirs = p(json!({"name": "Lyon", "description": "Mars", "currency": "EUR"}));
    let mine = p(json!({"name": "Week-end à Lyon", "description": "Mars", "currency": "EUR"}));
    let mut store = stored(project_raw(&mine));
    let entry = live(&mut store);
    let material = Material::Looked(Looked::Now(Outcome::Parked(Park::NoBase { seen: served_without_a_rev(&theirs), mine: Some(mine) })));
    let asked = asked(view_of(&entry, material, "", project_check, &sealer()));
    assert_eq!(groups(&asked), vec![Group::Known("name")]);
}

#[test]
fn the_confirm_is_on_only_once_every_part_is_picked() {
    let mut store = stored(unbased_raw(&taxi()));
    let entry = live(&mut store);
    let (theirs, mine) = both_changed();
    let asked = asked(view_of(&entry, no_base(&theirs, &mine), "", expense_check, &sealer()));
    let mut picks = Picks::new();
    assert!(!all_picked(&asked, &picks));
    assert!(matches!(apply_picks(&asked, &picks, &own(&entry), expense_check, &sealer()), Applied::Refused), "nothing is written before");
    picks.insert(Group::Known("money"), Side::Mine);
    assert!(!all_picked(&asked, &picks));
    picks.insert(Group::Known("name"), Side::Theirs);
    assert!(all_picked(&asked, &picks));
}

#[test]
fn the_picks_make_one_version_on_the_row_shown_with_each_part_from_its_side() {
    let mut store = stored(unbased_raw(&taxi()));
    let entry = live(&mut store);
    let (theirs, mine) = both_changed();
    let asked = asked(view_of(&entry, no_base(&theirs, &mine), "", expense_check, &sealer()));
    let picks = Picks::from([(Group::Known("money"), Side::Mine), (Group::Known("name"), Side::Theirs)]);
    let Applied::Write(op) = apply_picks(&asked, &picks, &own(&entry), expense_check, &sealer()) else { panic!() };
    let OpKind::Write(w) = &op else { panic!() };
    assert_eq!(w.base_rev, Some(3));
    assert_eq!(open(w.base.as_ref().unwrap()), theirs, "computed on the row shown");
    let written = open(&w.intent);
    assert_eq!(written.get("name"), Some(&json!("Time Out Market")));
    assert_eq!(written.get("amount"), Some(&json!(86.4)));
    assert_eq!(write_choice(&mut store, Build::V341, &entry, &op, Uuid::from_u128(1)), Written::Done);
    assert_eq!(queue_as(Build::V341, &mut store).iter().filter(|e| e.parked()).count(), 0);
}

#[test]
fn a_pick_the_form_refuses_asks_again_over_the_parts_it_names() {
    let mut store = stored(unbased_raw(&taxi()));
    let entry = live(&mut store);
    let (theirs, mine) = both_changed();
    let asked = asked(view_of(&entry, no_base(&theirs, &mine), "", expense_check, &sealer()));
    let picks = Picks::from([(Group::Known("money"), Side::Mine), (Group::Known("name"), Side::Mine)]);
    let refuse_mine_name = |p: &Payload| match p.get("name") == Some(&json!("Dîner du samedi")) {
        true => vec![Group::Known("name")],
        false => Vec::new(),
    };
    assert!(matches!(apply_picks(&asked, &picks, &own(&entry), refuse_mine_name, &sealer()), Applied::Again(_) | Applied::Refused));
}

#[test]
fn a_part_this_build_cannot_show_is_never_picked() {
    let mut store = stored(unbased_raw(&taxi()));
    let entry = live(&mut store);
    let base = taxi();
    let theirs = with(&base, json!({"later": 1}));
    let mine = with(&base, json!({"later": 2}));
    let choice = match merge::merge(merge::Kind::Expense, &base, &theirs, &mine, expense_check) {
        merge::Outcome::Choose(choice) => choice,
        other => panic!("{other:?}"),
    };
    let material = Material::Looked(Looked::Now(Outcome::Parked(Park::Conflict(Box::new(Pending { choice, seen: seen(&theirs, 2) })))));
    let asked = asked(view_of(&entry, material, "", expense_check, &sealer()));
    assert_eq!(groups(&asked), vec![Group::Unknown("later".into())]);
    assert_eq!(part_kind(Slot::Expense, &Group::Unknown("later".into())), PartKind::Newer);
    let picks = Picks::from([(Group::Unknown("later".into()), Side::Mine)]);
    assert!(!all_picked(&asked, &picks));
}

#[test]
fn asked_again_shows_only_the_parts_still_in_conflict() {
    let mut store = stored(unbased_raw(&taxi()));
    let first = live(&mut store);
    let (theirs, mine) = both_changed();
    let first_ask = asked(view_of(&first, no_base(&theirs, &mine), "", expense_check, &sealer()));
    let picks = Picks::from([(Group::Known("money"), Side::Mine), (Group::Known("name"), Side::Theirs)]);
    let Applied::Write(op) = apply_picks(&first_ask, &picks, &own(&first), expense_check, &sealer()) else { panic!() };
    assert_eq!(write_choice(&mut store, Build::V341, &first, &op, Uuid::from_u128(1)), Written::Done);
    let ready = live(&mut store);
    assert_eq!(park(&mut store, Build::V341, &ready, &own(&ready), Uuid::from_u128(2)), Settled::Parked);
    let parked = live(&mut store);
    let OpKind::Write(w) = own(&parked) else { panic!() };
    let base = open(w.base.as_ref().unwrap());
    let moved = with(&base, priced(90.0));
    let choice = match merge::merge(merge::Kind::Expense, &base, &moved, &open(&w.intent), expense_check) {
        merge::Outcome::Choose(choice) => choice,
        other => panic!("{other:?}"),
    };
    let material = Material::Looked(Looked::Now(Outcome::Parked(Park::Conflict(Box::new(Pending { choice, seen: seen(&moved, 4) })))));
    let again = asked(view_of(&parked, material, "", expense_check, &sealer()));
    assert!(again.again);
    assert_eq!(groups(&again), vec![Group::Known("money")], "the name was settled");
}

#[test]
fn a_row_gone_a_creation_whose_project_is_gone_and_a_project_gone_can_only_be_discarded() {
    let gone = |mine: &Payload| Material::Looked(Looked::Now(Outcome::Parked(Park::Gone { mine: mine.clone() })));
    let mut store = stored(unbased_raw(&taxi()));
    let view = view_of(&live(&mut store), gone(&taxi()), "", expense_check, &sealer());
    assert_eq!(view, View::GoneExpense(taxi()));
    assert!(view.discard_only());

    let mut store = stored(creation_raw(&taxi()));
    let view = view_of(&live(&mut store), Material::Creation(Some(taxi())), "", expense_check, &sealer());
    assert_eq!(view, View::NotAdded(taxi()));
    assert_eq!(view_of(&live(&mut store), Material::Creation(None), "", expense_check, &sealer()), View::DiscardOnly);

    let lyon = p(json!({"name": "Lyon", "description": "Mars", "currency": "EUR"}));
    let mut store = stored(project_raw(&lyon));
    let view = view_of(&live(&mut store), gone(&lyon), "", project_check, &sealer());
    assert_eq!(view, View::GoneProject(lyon.clone()));
    assert_eq!(entered(Slot::Project, &lyon), vec![Field::ProjectName("Lyon".into()), Field::Description("Mars".into())]);
}

#[test]
fn a_refusal_and_an_unopened_entry_can_only_be_discarded_and_a_failed_read_says_so() {
    let mut store = stored(remove_raw());
    let remove = live(&mut store);
    let later = Material::Looked(Looked::Now(Outcome::RetryLater(Later::Unreachable)));
    assert_eq!(view_of(&remove, later, "", expense_check, &sealer()), View::Unreachable(Later::Unreachable), "a deletion's row is read too");
    assert_eq!(view_of(&remove, Material::Unopened, "", expense_check, &sealer()), View::DiscardOnly);

    let mut store = stored(unbased_raw(&taxi()));
    let edit = live(&mut store);
    let refused = Material::Looked(Looked::Now(Outcome::Refused(Refusal::OtherRow)));
    assert_eq!(view_of(&edit, refused, "", expense_check, &sealer()), View::DiscardOnly);
    assert_eq!(view_of(&edit, Material::Unopened, "", expense_check, &sealer()), View::DiscardOnly);
    let later = Material::Looked(Looked::Now(Outcome::RetryLater(Later::Unreachable)));
    assert_eq!(view_of(&edit, later, "", expense_check, &sealer()), View::Unreachable(Later::Unreachable));
}

#[test]
fn a_change_that_would_send_now_has_nothing_to_pick_and_is_written_as_it_stands() {
    let mut store = stored(based_raw(&taxi(), &with(&taxi(), json!({"name": "Cab"}))));
    let ready = live(&mut store);
    assert_eq!(park(&mut store, Build::V341, &ready, &own(&ready), Uuid::from_u128(2)), Settled::Parked);
    let parked = live(&mut store);
    let asked = asked(view_of(&parked, Material::Looked(Looked::WouldSend), "Cab", expense_check, &sealer()));
    assert_eq!(asked.basis, Basis::Ready(own(&parked)));
    assert_eq!(asked.name, "Cab");
    assert!(all_picked(&asked, &Picks::new()));
    assert_eq!(write_choice(&mut store, Build::V341, &parked, &own(&parked), Uuid::from_u128(3)), Written::Done);
}

#[test]
fn an_entry_with_no_base_equal_to_the_row_in_every_editable_part_is_ready() {
    let mut store = stored(unbased_raw(&taxi()));
    let entry = live(&mut store);
    let theirs = with(&taxi(), json!({"authorId": 2}));
    let asked = asked(view_of(&entry, no_base(&theirs, &taxi()), "", expense_check, &sealer()));
    let Basis::Ready(OpKind::Write(w)) = &asked.basis else { panic!("{:?}", asked.basis) };
    assert_eq!(open(&w.intent), theirs);
    assert_eq!(w.base_rev, Some(3));
}

#[test]
fn a_project_with_no_base_asks_its_name_and_keeps_the_row_s_other_parts() {
    let theirs = p(json!({"name": "Lyon", "description": "Mars", "currency": "EUR", "budgets": {"monthly": 1}}));
    let mine = p(json!({"name": "Week-end à Lyon", "description": "Mars", "currency": "EUR"}));
    let mut store = stored(project_raw(&mine));
    let entry = live(&mut store);
    let asked = asked(view_of(&entry, no_base(&theirs, &mine), "", project_check, &sealer()));
    assert_eq!(asked.slot, Slot::Project);
    assert_eq!(groups(&asked), vec![Group::Known("name")]);
    assert_eq!(part_kind(Slot::Project, &Group::Known("name")), PartKind::ProjectName);
    let Basis::Pick(pending) = &asked.basis else { panic!() };
    assert_eq!(card(PartKind::ProjectName, &pending.choice.conflicts[0].mine), Card::Project { name: "Week-end à Lyon".into(), description: Some("Mars".into()) });
    let Applied::Write(OpKind::Write(w)) = apply_picks(&asked, &Picks::from([(Group::Known("name"), Side::Mine)]), &own(&entry), check_for(FreshSlot::Project), &sealer()) else { panic!() };
    let written = open(&w.intent);
    assert_eq!(written.get("name"), Some(&json!("Week-end à Lyon")));
    assert_eq!(written.get("budgets"), Some(&json!({"monthly": 1})), "the row's budgets are kept");
}

#[test]
fn the_values_entered_are_listed_in_order_and_empty_ones_left_out() {
    let fields = entered(Slot::Expense, &with(&taxi(), json!({"category": "food"})));
    assert_eq!(
        fields,
        vec![
            Field::Name("Taxi".into()),
            Field::Amount(30.0),
            Field::Date("2026-11-23".into()),
            Field::PaidBy(vec![1]),
            Field::For(vec![1, 2]),
            Field::Category(Some("food".into()), "Taxi".into()),
        ]
    );
    let fields = entered(Slot::Expense, &with(&taxi(), json!({"description": "  ", "name": ""})));
    assert!(!fields.iter().any(|f| matches!(f, Field::Name(_) | Field::Description(_))), "{fields:?}");
}

#[test]
fn the_unsent_lines_follow_the_list() {
    let mut a = stored(unbased_raw(&taxi()));
    let parked = live(&mut a);
    let mut b = stored(based_raw(&taxi(), &taxi()));
    let ready = live(&mut b);
    let unsent = vec![(parked, "Taxi".to_string()), (ready, String::new())];
    assert_eq!(unsent_lines(&unsent, &HashSet::new()), vec![Some(Line::Waiting), None]);
}

#[test]
fn a_creation_s_own_values_open_without_a_request_and_a_foreign_pair_does_not() {
    let shown = opened(&sealer(), Slot::Expense, &seal(&taxi())).unwrap();
    assert_eq!(shown.get("name"), Some(&json!("Taxi")));
    assert_eq!(opened(&KeySealer(&[9u8; 32]), Slot::Expense, &seal(&taxi())), None);
}

#[test]
fn a_parked_entry_is_not_counted_as_sendable() {
    let mut store = stored(unbased_raw(&taxi()));
    let queue = queue_as(Build::V341, &mut store);
    assert_eq!(sendable(&queue), 0);
}

/// The unsent list a 3.4.0 read gives of these entries: each held and listed as before, with no
/// status line, so the hint to tap to discard stays and a tap still asks to discard.
#[test]
fn read_as_3_4_0_the_unsent_list_is_as_before() {
    for raw in [unbased_raw(&taxi()), creation_raw(&taxi()), remove_raw(), project_raw(&p(json!({"name": "Lyon"})))] {
        let mut store = stored(raw);
        let queue = queue_as(Build::V340, &mut store);
        let unsent = crate::common::unsent(&queue, &crate::common::LocalStorageState::default(), &BTreeMap::new());
        assert_eq!(unsent.len(), 1, "held, listed");
        assert_eq!(unsent_lines(&unsent, &HashSet::new()), vec![None]);
    }
}

#[test]
fn a_discard_from_a_sheet_whose_version_moved_discards_nothing() {
    let mut store = stored(unbased_raw(&taxi()));
    let shown = live(&mut store);
    let (theirs, _) = both_changed();
    let chosen = chosen_op(&own(&shown), &NextVersion { base: seal(&theirs), base_rev: Some(3), intent: Some(seal(&taxi())) }).unwrap();
    assert_eq!(write_choice(&mut store, Build::V341, &shown, &chosen, Uuid::from_u128(1)), Written::Done, "chosen in another tab");
    assert_eq!(discard_choice(&mut store, Build::V341, &shown), Discarded::Moved);
    assert_eq!(queue_as(Build::V341, &mut store).len(), 1, "the choice made elsewhere is kept");
}

#[test]
fn storage_s_answer_closes_the_sheet_only_when_the_change_is_done_or_gone() {
    assert_eq!(after_write(Some(Written::Done)), Then::Close);
    assert_eq!(after_write(Some(Written::Gone)), Then::Close);
    assert_eq!(after_write(Some(Written::Moved)), Then::Reload, "a version moved since it was shown is shown, not closed as done");
    assert_eq!(after_write(Some(Written::Rejected)), Then::Fail(Failure::NotSaved));
    assert_eq!(after_write(Some(Written::Failed)), Then::Fail(Failure::NotSaved));
    assert_eq!(after_write(None), Then::Fail(Failure::NotSaved));
    assert_eq!(after_discard(Some(Discarded::Done)), Then::Close);
    assert_eq!(after_discard(Some(Discarded::NothingLeft)), Then::CloseNothingLeft);
    assert_eq!(after_discard(Some(Discarded::Moved)), Then::Reload);
    assert_eq!(after_discard(Some(Discarded::Failed)), Then::Fail(Failure::NotDiscarded));
    assert_eq!(after_discard(None), Then::Fail(Failure::NotDiscarded));
}

#[test]
fn a_haptic_plays_only_on_the_outcome_it_stands_for() {
    use crate::common::Haptic;
    assert_eq!(haptic_after_write(Some(Written::Done)), Some(Haptic::Success));
    assert_eq!(haptic_after_write(Some(Written::Gone)), None, "discarded elsewhere: nothing was applied here");
    assert_eq!(haptic_after_write(Some(Written::Moved)), None);
    assert_eq!(haptic_after_write(Some(Written::Failed)), Some(Haptic::Error));
    assert_eq!(haptic_after_write(None), Some(Haptic::Error));
    assert_eq!(haptic_after_discard(Some(Discarded::Done)), Some(Haptic::Warning));
    assert_eq!(haptic_after_discard(Some(Discarded::NothingLeft)), None);
    assert_eq!(haptic_after_discard(Some(Discarded::Moved)), None);
    assert_eq!(haptic_after_discard(Some(Discarded::Failed)), Some(Haptic::Error));
}

#[test]
fn a_choice_on_the_version_shown_before_a_park_again_is_not_written() {
    let mut store = stored(unbased_raw(&taxi()));
    let first = live(&mut store);
    let (theirs, _) = both_changed();
    let chosen = chosen_op(&own(&first), &NextVersion { base: seal(&theirs), base_rev: Some(3), intent: Some(seal(&taxi())) }).unwrap();
    assert_eq!(write_choice(&mut store, Build::V341, &first, &chosen, Uuid::from_u128(1)), Written::Done);
    let ready = live(&mut store);
    assert_eq!(park(&mut store, Build::V341, &ready, &own(&ready), Uuid::from_u128(2)), Settled::Parked);
    let again = live(&mut store);
    assert!(again.parked());
    assert_eq!(write_choice(&mut store, Build::V341, &first, &chosen, Uuid::from_u128(3)), Written::Moved, "parked again: the old sheet's choice is not the latest");
    assert_eq!(discard_choice(&mut store, Build::V341, &first), Discarded::Moved);
    assert_eq!(live(&mut store).key, again.key);
}

#[test]
fn a_choice_trips_the_retry_though_the_queue_keeps_its_length() {
    let mut store = stored(unbased_raw(&taxi()));
    let parked = queue_as(Build::V341, &mut store);
    let last = std::cell::Cell::new(sendable(&parked));
    assert!(!sendable_grew(&last, &parked));
    let shown = live(&mut store);
    let (theirs, _) = both_changed();
    let chosen = chosen_op(&own(&shown), &NextVersion { base: seal(&theirs), base_rev: Some(3), intent: Some(seal(&taxi())) }).unwrap();
    assert_eq!(write_choice(&mut store, Build::V341, &shown, &chosen, Uuid::from_u128(1)), Written::Done);
    let chosen_queue = queue_as(Build::V341, &mut store);
    assert_eq!(chosen_queue.len(), parked.len());
    assert!(sendable_grew(&last, &chosen_queue));
    assert!(!sendable_grew(&last, &chosen_queue), "once");
}

fn removal(view: View) -> Removal {
    match view {
        View::Remove(removal) => *removal,
        other => panic!("not a deletion that met a change: {other:?}"),
    }
}

fn changed_since_removed(row: &Payload) -> Material {
    Material::Looked(Looked::Now(Outcome::Parked(Park::ChangedSinceRemoved(seen(row, 3)))))
}

struct OneRow(crate::common::write_fresh::Read);

impl crate::common::write_fresh::Rows for OneRow {
    fn read(&mut self, _: crate::common::write_fresh::Address) -> impl std::future::Future<Output = crate::common::write_fresh::Read> {
        std::future::ready(self.0.clone())
    }

    fn write(&mut self, _: crate::common::write_fresh::Address, _: crate::common::write_fresh::Outgoing) -> impl std::future::Future<Output = crate::common::write_fresh::Answer> {
        std::future::ready(crate::common::write_fresh::Answer::Unreachable)
    }

    fn delete(&mut self, _: crate::common::write_fresh::Address, _: crate::common::write_fresh::Deletion) -> impl std::future::Future<Output = crate::common::write_fresh::Answer> {
        std::future::ready(crate::common::write_fresh::Answer::Unreachable)
    }
}

fn looked_on(entry: &Entry, row: &Payload) -> Looked {
    use std::future::Future;
    use std::task::{Context, Poll, Waker};
    let fresh = crate::common::queue_send::fresh_entry(ENTRY, entry.gen, &own(entry)).unwrap();
    let served = crate::common::write_fresh::Served { payload: seal(row), rev: Some(4), eid: Some(SERVED) };
    let mut rows = OneRow(crate::common::write_fresh::Read::Row(served));
    let sealer = sealer();
    let mut future = std::pin::pin!(crate::common::write_fresh::look(&mut rows, &sealer, &fresh, expense_check));
    match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(looked) => looked,
        Poll::Pending => panic!("the read is ready"),
    }
}

#[test]
fn a_deletion_that_met_a_change_shows_the_row_now_and_deletes_anyway_only_that_row() {
    let renamed = with(&taxi(), json!({"name": "Taxi aéroport"}));
    let mut store = stored(remove_raw());
    let shown = live(&mut store);
    let asked = removal(view_of(&shown, changed_since_removed(&renamed), "Taxi", expense_check, &sealer()));
    assert_eq!(asked.row, renamed);
    assert!(asked.changed && !asked.again);
    let OpKind::Remove(r) = &asked.op else { panic!("{:?}", asked.op) };
    assert_eq!((r.project_id, r.slot, r.eid, r.row, r.base_rev), (PROJECT, Slot::Expense, None, Some(ROW), Some(3)));
    assert_eq!(open(r.base.as_ref().unwrap()), renamed, "built on the row shown");

    assert_eq!(write_choice(&mut store, Build::V341, &shown, &asked.op, Uuid::from_u128(1)), Written::Done);
    let chosen = live(&mut store);
    assert_eq!((chosen.gen, chosen.parked(), kind_of(&chosen)), (1, false, Some(Kind::Delete)));
    assert!(chosen.ends().is_some(), "a choice carries ends");
    assert_eq!(looked_on(&chosen, &renamed), Looked::WouldSend, "the row still as shown: the replay deletes it");
    let again = with(&renamed, priced(40.0));
    assert!(matches!(looked_on(&chosen, &again), Looked::Now(Outcome::Parked(Park::ChangedSinceRemoved(_)))), "changed again: parked again");

    assert_eq!(park(&mut store, Build::V341, &chosen, &own(&chosen), Uuid::from_u128(2)), Settled::Parked);
    let parked = live(&mut store);
    let asked_again = removal(view_of(&parked, changed_since_removed(&again), "Taxi", expense_check, &sealer()));
    assert!(asked_again.changed && asked_again.again, "asked again");
}

#[test]
fn a_deletion_with_no_base_gets_the_neutral_sheet_over_its_row_as_it_is_now() {
    let mut store = stored(remove_raw());
    let shown = live(&mut store);
    let looked = looked_on(&shown, &taxi());
    assert!(matches!(&looked, Looked::Now(Outcome::Parked(Park::NoBase { mine: None, .. }))), "{looked:?}");
    let asked = removal(view_of(&shown, Material::Looked(looked), "", expense_check, &sealer()));
    assert_eq!((asked.row.clone(), asked.changed, asked.again), (taxi(), false, false), "no change is known");
    assert!(matches!(&asked.op, OpKind::Remove(r) if r.base_rev == Some(4) && r.row == Some(ROW)));
    assert_eq!(write_choice(&mut store, Build::V341, &shown, &asked.op, Uuid::from_u128(1)), Written::Done);
    assert_eq!(looked_on(&live(&mut store), &taxi()), Looked::WouldSend, "confirmed: the replay deletes it");
}

#[test]
fn a_chosen_deletion_parked_again_over_its_row_unchanged_is_confirmed_on_the_neutral_sheet() {
    let mut store = stored(remove_raw());
    let shown = live(&mut store);
    let asked = removal(view_of(&shown, Material::Looked(looked_on(&shown, &taxi())), "", expense_check, &sealer()));
    assert_eq!(write_choice(&mut store, Build::V341, &shown, &asked.op, Uuid::from_u128(1)), Written::Done);
    let chosen = live(&mut store);
    assert_eq!(park(&mut store, Build::V341, &chosen, &own(&chosen), Uuid::from_u128(2)), Settled::Parked);
    let parked = live(&mut store);
    assert!(asked_again(&parked));
    let looked = looked_on(&parked, &taxi());
    assert_eq!(looked, Looked::WouldSend);
    let confirm = removal(view_of(&parked, Material::Looked(looked), "", expense_check, &sealer()));
    assert_eq!((confirm.row.clone(), confirm.changed, confirm.again), (taxi(), false, false), "no change known: no changed-again banner");
    let (OpKind::Remove(mine), OpKind::Remove(chosen_now)) = (own(&parked), &confirm.op) else { panic!() };
    assert_eq!((&mine.base, mine.base_rev), (&chosen_now.base, chosen_now.base_rev), "its own remove, on the row as its base");
    assert_eq!(write_choice(&mut store, Build::V341, &parked, &confirm.op, Uuid::from_u128(3)), Written::Done);
    assert!(!live(&mut store).parked());
}

#[test]
fn delete_anyway_on_an_old_format_row_edited_since_parks_again_and_asks_again() {
    let mut legacy = taxi();
    legacy.remove("shares");
    let mut store = stored(remove_raw());
    let shown = live(&mut store);
    let asked = removal(view_of(&shown, Material::Looked(looked_on(&shown, &legacy)), "", expense_check, &sealer()));
    assert_eq!(write_choice(&mut store, Build::V341, &shown, &asked.op, Uuid::from_u128(1)), Written::Done);
    let chosen = live(&mut store);
    assert_eq!(looked_on(&chosen, &legacy), Looked::WouldSend, "still as shown: deleted");
    let edited = with(&taxi(), json!({"name": "Taxi aéroport"}));
    let again = looked_on(&chosen, &edited);
    assert!(matches!(&again, Looked::Now(Outcome::Parked(Park::ChangedSinceRemoved(seen))) if seen.payload == edited), "parked again, not refused: {again:?}");
    assert_eq!(park(&mut store, Build::V341, &chosen, &own(&chosen), Uuid::from_u128(2)), Settled::Parked);
    let parked = live(&mut store);
    let asked_again = removal(view_of(&parked, Material::Looked(again), "", expense_check, &sealer()));
    assert!(asked_again.changed && asked_again.again, "the sheet asks again");
}

fn move_raw() -> Value {
    let mut raw = remove_raw();
    raw["after"] = json!(Uuid::from_u128(0x77));
    raw
}

#[test]
fn a_move_s_remove_can_only_be_discarded_whatever_its_park() {
    let mut store = stored(move_raw());
    let moving = queue_as(Build::V341, &mut store).into_iter().find(|e| e.id == Some(ENTRY)).unwrap();
    assert_eq!((kind_of(&moving), moving.parked()), (Some(Kind::Delete), true));
    assert!(!reads_row(&moving), "nothing is read for it");
    assert_eq!(unsent_line(&moving, &HashSet::new()), Some(Line::DiscardOnly));
    let no_base = Material::Looked(Looked::Now(Outcome::Parked(Park::NoBase { seen: seen(&taxi(), 4), mine: None })));
    for material in [changed_since_removed(&taxi()), no_base, Material::Looked(Looked::WouldSend), Material::Unopened] {
        assert_eq!(view_of(&moving, material, "", expense_check, &sealer()), View::DiscardOnly);
    }
}

#[test]
fn the_sheet_reads_the_row_of_an_edit_a_project_write_and_a_deletion_only() {
    for (raw, reads) in [(unbased_raw(&taxi()), true), (project_raw(&p(json!({"name": "Lyon"}))), true), (remove_raw(), true), (creation_raw(&taxi()), false)] {
        let mut store = stored(raw);
        assert_eq!(reads_row(&live(&mut store)), reads);
    }
    let mut store = stored(remove_raw());
    assert!(!reads_row(&queue_as(Build::V340, &mut store).remove(0)), "3.4.0 reads nothing");
}

#[test]
fn a_deletion_whose_row_is_gone_is_recorded_as_gone_and_only_discarded() {
    let mut store = stored(remove_raw());
    let remove = live(&mut store);
    let gone = Material::Looked(Looked::Now(Outcome::Landed { rev: None, sent: false }));
    let view = view_of(&remove, gone, "", expense_check, &sealer());
    assert_eq!(view, View::RemovedGone);
    assert!(view.discard_only() && found_gone(&view));
    assert!(found_gone(&View::GoneExpense(taxi())) && found_gone(&View::GoneProject(taxi())));
    assert!(!found_gone(&removal_of(&mut stored(remove_raw()))) && !found_gone(&View::DiscardOnly));
    assert_eq!(unsent_line(&remove, &HashSet::from([remove.key.clone()])), Some(Line::DiscardOnly));
}

fn removal_of(store: &mut MemStore) -> View {
    view_of(&live(store), changed_since_removed(&taxi()), "", expense_check, &sealer())
}

#[test]
fn only_a_read_with_no_answer_is_told_as_offline() {
    let mut store = stored(unbased_raw(&taxi()));
    let edit = live(&mut store);
    for later in [Later::Unreachable, Later::Rotating, Later::Server(503), Later::Server(426), Later::Server(429)] {
        let material = Material::Looked(Looked::Now(Outcome::RetryLater(later)));
        assert_eq!(view_of(&edit, material, "", expense_check, &sealer()), View::Unreachable(later));
    }
}

#[test]
fn the_sheet_shows_the_project_s_status_column() {
    let mut project = crate::common::test_fixtures::make_project(&TEST_KEY, PROJECT, "Lyon", "EUR");
    project.status = shared::ProjectStatus::Closed;
    let shown = crate::common::use_choice::shown_for(&holding_rows(Vec::new(), Some(project)), Some(PROJECT));
    assert_eq!(shown.status, Some(shared::ProjectStatus::Closed));
    assert_eq!(crate::common::use_choice::shown_for(&holding_rows(Vec::new(), None), Some(PROJECT)).status, None);
}

#[test]
fn keeping_the_expense_discards_the_deletion_only_while_it_is_the_version_shown() {
    let mut store = stored(remove_raw());
    let shown = live(&mut store);
    let asked = removal(view_of(&shown, changed_since_removed(&taxi()), "", expense_check, &sealer()));
    assert_eq!(write_choice(&mut store, Build::V341, &shown, &asked.op, Uuid::from_u128(1)), Written::Done, "deleted anyway in another tab");
    assert_eq!(discard_choice(&mut store, Build::V341, &shown), Discarded::Moved);
    assert_eq!(queue_as(Build::V341, &mut store).len(), 1);

    let mut store = stored(remove_raw());
    let shown = live(&mut store);
    assert_eq!(discard_choice(&mut store, Build::V341, &shown), Discarded::Done);
    assert!(queue_as(Build::V341, &mut store).is_empty());
}

#[test]
fn read_as_3_4_0_no_deletion_is_chosen_on() {
    let mut store = stored(remove_raw());
    let held = queue_as(Build::V340, &mut store).remove(0);
    assert_eq!(view_of(&held, changed_since_removed(&taxi()), "", expense_check, &sealer()), View::DiscardOnly);
    let mut v341 = stored(remove_raw());
    let asked = removal(view_of(&live(&mut v341), changed_since_removed(&taxi()), "", expense_check, &sealer()));
    let before = store.map.clone();
    assert_eq!(write_choice(&mut store, Build::V340, &held, &asked.op, Uuid::from_u128(1)), Written::Moved);
    assert_eq!(store.map, before, "nothing written");
}

fn project(status: &str) -> Payload {
    p(json!({"name": "Lyon", "currency": "EUR", "status": status}))
}

#[test]
fn a_project_status_is_a_part_its_user_can_pick() {
    let (theirs, mine) = (project("ongoing"), project("closed"));
    let mut store = stored(project_raw(&mine));
    let entry = live(&mut store);
    let asked = asked(view_of(&entry, no_base(&theirs, &mine), "", project_check, &sealer()));
    let status = Group::Known("status");
    assert_eq!(groups(&asked), vec![status.clone()]);
    assert_eq!(part_kind(Slot::Project, &status), PartKind::Status);
    let Basis::Pick(pending) = &asked.basis else { panic!() };
    assert_eq!(card(PartKind::Status, &pending.choice.conflicts[0].theirs), Card::Status(Some(shared::ProjectStatus::Ongoing)));
    assert_eq!(card(PartKind::Status, &pending.choice.conflicts[0].mine), Card::Status(Some(shared::ProjectStatus::Closed)));
    assert_eq!(card(PartKind::Status, &p(json!({"name": "Lyon"}))), Card::Status(None), "the column still holds it");
    let picks = Picks::from([(status, Side::Mine)]);
    assert!(all_picked(&asked, &picks));
    let Applied::Write(OpKind::Write(w)) = apply_picks(&asked, &picks, &own(&entry), project_check, &sealer()) else { panic!() };
    assert_eq!(open(&w.intent).get("status"), Some(&json!("closed")));
}

#[test]
fn only_an_entry_with_no_base_shows_its_side_as_on_this_device() {
    let mut store = stored(unbased_raw(&taxi()));
    let entry = live(&mut store);
    let (theirs, mine) = both_changed();
    assert!(asked(view_of(&entry, no_base(&theirs, &mine), "", expense_check, &sealer())).on_device);

    let choice = match merge::merge(merge::Kind::Expense, &taxi(), &theirs, &mine, expense_check) {
        merge::Outcome::Choose(choice) => choice,
        other => panic!("{other:?}"),
    };
    let conflict = Material::Looked(Looked::Now(Outcome::Parked(Park::Conflict(Box::new(Pending { choice, seen: seen(&theirs, 2) })))));
    assert!(!asked(view_of(&entry, conflict, "", expense_check, &sealer())).on_device);
}

fn holding_rows(expenses: Vec<shared::Expense>, project: Option<shared::ProjectDto>) -> crate::common::LocalStorageState {
    let held = crate::common::local_storage::LocalStorageProject {
        project_id: PROJECT,
        encryption_key: Some(crate::crypto::key_to_fragment(&TEST_KEY)),
        cached_expenses: Some(expenses),
        cached_project: project,
        ..Default::default()
    };
    crate::common::LocalStorageState { projects: vec![held], ..Default::default() }
}

fn labelled(mut raw: Value, label: &str) -> Value {
    raw["label"] = json!(label);
    raw
}

fn unsent_names(build: Build, raw: Value, state: &crate::common::LocalStorageState) -> Vec<String> {
    let mut store = stored(raw);
    crate::common::unsent(&queue_as(build, &mut store), state, &BTreeMap::new()).into_iter().map(|(_, name)| name).collect()
}

#[test]
fn a_line_is_named_by_its_row_on_the_project_and_by_its_own_value_when_the_row_cannot_be_read() {
    use crate::common::test_fixtures::{make_expense, make_project};
    let restaurant = make_expense(&TEST_KEY, ROW as i32, "Restaurant", 84.0, ExpenseType::Expense, "2026-11-23");
    let state = holding_rows(vec![restaurant], Some(make_project(&TEST_KEY, PROJECT, "Week-end à Lyon", "EUR")));
    for raw in [unbased_raw(&taxi()), remove_raw()] {
        assert_eq!(unsent_names(Build::V341, labelled(raw, "Dîner du samedi"), &state), ["Restaurant"]);
    }
    let project = labelled(project_raw(&p(json!({"name": "Lyon"}))), "Lyon");
    assert_eq!(unsent_names(Build::V341, project.clone(), &state), ["Week-end à Lyon"]);

    let uncached = holding_rows(Vec::new(), None);
    assert_eq!(unsent_names(Build::V341, labelled(unbased_raw(&taxi()), "Dîner du samedi"), &uncached), ["Dîner du samedi"]);
    assert_eq!(unsent_names(Build::V341, project, &uncached), ["Lyon"]);
    let foreign = holding_rows(vec![make_expense(&[9u8; 32], ROW as i32, "Restaurant", 84.0, ExpenseType::Expense, "2026-11-23")], None);
    assert_eq!(unsent_names(Build::V341, labelled(unbased_raw(&taxi()), "Dîner du samedi"), &foreign), ["Dîner du samedi"], "a row that does not open");
    assert_eq!(unsent_names(Build::V341, labelled(creation_raw(&taxi()), "Taxi"), &state), ["Taxi"], "a creation has no row");

    for raw in [unbased_raw(&taxi()), remove_raw()] {
        assert_eq!(unsent_names(Build::V340, labelled(raw, "Dîner du samedi"), &state), ["Dîner du samedi"], "3.4.0 names it as before");
    }
}
