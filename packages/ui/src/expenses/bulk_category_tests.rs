use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use proptest::prelude::*;
use serde_json::json;

use super::*;
use crate::common::queue_send::fresh_entry;
use crate::common::test_fixtures::{make_expense, test_key};
use crate::common::write_fresh::{expense_check, write_fresh, Address, Answer, Deletion, KeySealer, Outcome, Outgoing, Read, Rows, Served};
use crate::ids::ParticipantId;

fn now<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("nothing here waits"),
    }
}

struct Server {
    pair: EncryptedPair,
    rev: i64,
}

impl Rows for Server {
    async fn read(&mut self, _: Address) -> Read {
        Read::Row(Served { payload: self.pair.clone(), rev: Some(self.rev), eid: None })
    }
    async fn write(&mut self, _: Address, out: Outgoing) -> Answer {
        self.pair = out.payload;
        self.rev += 1;
        Answer::Landed { rev: Some(self.rev) }
    }
    async fn delete(&mut self, _: Address, _: Deletion) -> Answer {
        panic!("a category change deletes nothing")
    }
}

impl Server {
    fn send(&mut self, op: &OpKind) -> Outcome {
        let entry = fresh_entry(Uuid::new_v4(), 0, op).expect("a write of a row");
        now(write_fresh(self, &KeySealer(&test_key()), &entry, expense_check, |_| None))
    }

    fn payload(&self) -> Payload {
        decrypt_json(&test_key(), &self.pair).unwrap()
    }

    fn set(&mut self, key: &str, value: Value) {
        let mut payload = self.payload();
        payload.insert(key.into(), value);
        self.pair = seal(&payload);
        self.rev += 1;
    }
}

fn seal(payload: &Payload) -> EncryptedPair {
    encrypt_padded_json_from(&test_key(), payload, 256, usize::MAX).unwrap()
}

fn object(value: Value) -> Payload {
    value.as_object().unwrap().clone()
}

fn whole() -> Payload {
    object(json!({
        "name": "Carrefour", "amount": 42.0, "expenseType": "expense", "date": "2026-12-27",
        "category": "Nourriture", "estimate": true, "authorId": 1, "aNewerField": { "kept": 1 },
        "shares": [{ "userId": 1, "amount": 42.0, "isDebt": false }, { "userId": 2, "amount": 42.0, "isDebt": true, "own": true }],
    }))
}

fn served(payload: &Payload) -> Expense {
    Expense { payload: seal(payload), rev: Some(3), eid: None, ..make_expense(&test_key(), 7, "x", 1.0, ExpenseType::Expense, "2026-12-27") }
}

fn server(row: &Expense) -> Server {
    Server { pair: row.payload.clone(), rev: 3 }
}

fn changed(row: &Expense, payments: &[&DecryptedPayment], category: &str) -> Change {
    change(&test_key(), row, payments, category, 256).unwrap().expect("a change")
}

fn landed(outcome: Outcome) -> bool {
    matches!(outcome, Outcome::Landed { .. })
}

fn payment(user: i32, is_debt: bool, amount: f64) -> DecryptedPayment {
    DecryptedPayment { id: 0, expense_id: ExpenseId::from_row(7), user_id: ParticipantId::from_row(user), is_debt, amount, created_at: Default::default() }
}

#[test]
fn only_the_category_changes_and_undo_gives_the_row_back() {
    let row = served(&whole());
    let mut rows = server(&row);
    let change = changed(&row, &[], "c-00000001");
    assert!(landed(rows.send(&change.op())));
    let mut expected = whole();
    expected.insert("category".into(), "c-00000001".into());
    assert_eq!(rows.payload(), expected, "the estimate and the fields of a newer build stay");
    assert!(landed(rows.send(&change.undo_op())));
    assert_eq!(rows.payload(), whole());
}

#[test]
fn undo_takes_a_guessed_category_back_to_none() {
    let mut payload = whole();
    payload.remove("category");
    let row = served(&payload);
    let mut rows = server(&row);
    let change = changed(&row, &[], "Shopping");
    assert!(landed(rows.send(&change.op())) && landed(rows.send(&change.undo_op())));
    assert_eq!(rows.payload(), payload);
}

#[test]
fn someone_elses_edit_survives_the_change_and_its_undo() {
    let row = served(&whole());
    let mut rows = server(&row);
    let change = changed(&row, &[], "Shopping");
    rows.set("name", "Carrefour City".into());
    assert!(landed(rows.send(&change.op())));
    rows.set("description", "drive".into());
    assert!(landed(rows.send(&change.undo_op())));
    let mut expected = whole();
    expected.insert("name".into(), "Carrefour City".into());
    expected.insert("description".into(), "drive".into());
    assert_eq!(rows.payload(), expected);
}

#[test]
fn a_category_picked_since_by_someone_else_is_never_overwritten_in_silence() {
    let row = served(&whole());
    let change = changed(&row, &[], "Shopping");
    let mut rows = server(&row);
    rows.set("category", "Transport".into());
    assert!(matches!(rows.send(&change.op()), Outcome::Parked(_)));
    let mut rows = server(&row);
    assert!(landed(rows.send(&change.op())));
    rows.set("category", "Transport".into());
    assert!(matches!(rows.send(&change.undo_op()), Outcome::Parked(_)));
}

#[test]
fn an_undo_whose_change_never_landed_changes_nothing() {
    let row = served(&whole());
    let mut rows = server(&row);
    assert!(landed(rows.send(&changed(&row, &[], "Shopping").undo_op())));
    assert_eq!((rows.payload(), rows.rev), (whole(), 3));
}

#[test]
fn a_legacy_row_gets_its_shares_and_keeps_its_author() {
    let mut payload = whole();
    payload.remove("shares");
    payload.remove("authorId");
    let row = Expense { author_id: Some(2), ..served(&payload) };
    let (paid, owed) = (payment(1, false, 42.0), payment(2, true, 42.0));
    let mut rows = server(&row);
    let change = changed(&row, &[&paid, &owed], "Shopping");
    assert!(landed(rows.send(&change.op())), "a legacy intent would be refused");
    let after = rows.payload();
    assert_eq!((after["category"].as_str(), after["authorId"].as_i64()), (Some("Shopping"), Some(2)));
    assert_eq!(after["shares"].as_array().unwrap().len(), 2);
    assert_eq!(after["aNewerField"], json!({ "kept": 1 }));
    assert!(landed(rows.send(&change.undo_op())));
    assert_eq!(rows.payload()["category"], "Nourriture");
}

#[test]
fn an_expense_already_there_is_left_alone() {
    assert!(change(&test_key(), &served(&whole()), &[], "Nourriture", 256).unwrap().is_none());
}

#[test]
fn a_row_is_ticked_only_when_one_category_can_be_written() {
    let row = |expense_type, parts: Value| {
        let mut payload = whole();
        payload.insert("expenseType".into(), json!(expense_type));
        if !parts.is_null() {
            payload.insert("categoryParts".into(), parts);
        }
        let e = crate::decrypted::decrypt_expense(&test_key(), &crate::ids::Directory::build(), &served(&payload)).unwrap();
        RowExpense::new(e, &ProjectCategories::default())
    };
    let data = ProjectData::default();
    let none = HashSet::new();
    let plain = row("expense", Value::Null);
    assert!(can_tick(&plain, &data, &ProjectStatus::Ongoing, &none));
    assert!(!can_tick(&plain, &data, &ProjectStatus::Archived, &none));
    assert!(!can_tick(&plain, &data, &ProjectStatus::Ongoing, &HashSet::from([7])), "its last change has not landed");
    assert!(!can_tick(&row("gain", Value::Null), &data, &ProjectStatus::Ongoing, &none));
    let broken = ProjectData { inconsistent: HashSet::from([plain.expense.id]), ..Default::default() };
    assert!(!can_tick(&plain, &broken, &ProjectStatus::Ongoing, &none));
    let mut split = plain.clone();
    split.counted.push((ShownCategory::builtin("Shopping"), 2.0));
    assert!(!can_tick(&split, &data, &ProjectStatus::Ongoing, &none));
}

#[test]
fn a_child_is_listed_behind_its_parent_and_none_is_lost() {
    let list = json!([
        { "id": "c-00000001", "name": "Courses", "parent": "Nourriture" },
        { "id": "c-00000002", "name": "Crèche", "parent": "Services" },
        { "id": "Services", "hidden": true },
    ]);
    let categories = ProjectCategories::from_value(Some(&list));
    let rows = by_parent(&categories);
    let at = |id: &'static str| rows.iter().position(|(c, _)| c.id == id);
    assert_eq!(at("c-00000001"), at("Nourriture").map(|i| i + 1));
    assert!(!rows[at("c-00000002").unwrap()].1, "its parent is hidden, it is not");
    assert_eq!(at("Services"), None);
}

#[test]
fn an_undo_shows_the_old_category_on_the_row_as_it_is_now() {
    let row = served(&whole());
    let change = change(&test_key(), &row, &[], "Transport", 256).unwrap().unwrap();
    let mut edited: Payload = decrypt_json(&test_key(), &change.changed_row().expense.payload).unwrap();
    edited.insert("name".into(), "Edited since".into());
    let live = Expense { payload: seal(&edited), ..row.clone() };
    let shown: Payload = decrypt_json(&test_key(), &change.restored(&test_key(), &live).unwrap().payload).unwrap();
    let mut expected = whole();
    expected.insert("name".into(), "Edited since".into());
    assert_eq!(shown, expected);
    edited.remove("shares");
    assert!(change.restored(&test_key(), &Expense { payload: seal(&edited), ..row }).is_none(), "its payments would be lost");
}

#[test]
fn an_expense_deleted_since_is_known_by_its_absence() {
    let row = served(&whole());
    let change = change(&test_key(), &row, &[], "Transport", 256).unwrap().unwrap();
    let live = |expenses| LiveData { project_id: row.project_id, project: None, users: vec![], expenses, payments: vec![], version: None };
    assert!(!change.is_deleted(&Vec::new(), Some(&live(vec![row.clone()]))));
    assert!(change.is_deleted(&Vec::new(), Some(&live(vec![]))));
    assert!(!change.is_deleted(&Vec::new(), None), "another project is open: not known");
}

#[test]
fn an_expense_whose_write_would_be_refused_is_not_changed() {
    let mut payload = whole();
    payload.insert("amount".into(), json!(0.0));
    assert!(change(&test_key(), &served(&payload), &[], "Transport", 256).is_err());
}

proptest! {
    #[test]
    fn any_change_then_undo_leaves_every_other_field(name in "[a-z]{1,12}", cents in 1u32..99_999, extra in "[a-z]{0,8}", first in 0usize..3, second in 0usize..3) {
        let ids = ["Nourriture", "Shopping", "c-00000001"];
        let mut payload = whole();
        payload.insert("name".into(), name.into());
        payload.insert("later".into(), extra.into());
        payload.insert("category".into(), ids[first].into());
        let amount = cents as f64 / 100.0;
        payload.insert("amount".into(), json!(amount));
        payload.insert("shares".into(), json!([{ "userId": 1, "amount": amount, "isDebt": false }, { "userId": 1, "amount": amount, "isDebt": true }]));
        let row = served(&payload);
        let mut rows = server(&row);
        if let Some(change) = change(&test_key(), &row, &[], ids[second], 256).unwrap() {
            prop_assert!(landed(rows.send(&change.op())));
            let after = rows.payload();
            prop_assert_eq!(after["category"].as_str(), Some(ids[second]));
            prop_assert!(landed(rows.send(&change.undo_op())));
        }
        prop_assert_eq!(rows.payload(), payload);
    }
}
