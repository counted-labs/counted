use shared::{to_cents, ExpenseType, ProjectStatus, User};

use crate::categories::ProjectCategories;
use crate::decrypted::{DecryptedExpense, DecryptedPayment};
use crate::expenses::helpers::expense_form_helpers::{distribute, init_entries_from_payments, UserEntry};
use crate::expenses::helpers::project_data::RowExpense;
use crate::expenses::move_expense::category_for;
use crate::ids::Directory;

/// What the form of a copy opens with (backlog 16.38). The date is not here: a copy is dated today.
#[derive(Clone, Debug, PartialEq)]
pub struct Duplicate {
    pub name: String,
    pub expense_type: ExpenseType,
    /// In the project's currency.
    pub total: f64,
    /// The amount as typed, its currency and the rate it was booked at, when not the project's.
    pub typed: Option<(f64, String, f64)>,
    pub category: Option<String>,
    pub payments: Vec<DecryptedPayment>,
    pub parts: Vec<crate::expenses::helpers::category_parts::CategoryPart>,
    pub wallet: Option<String>,
    pub off_budget: bool,
}

/// The add button's condition: a closed project takes new rows, an archived or read-only one does
/// not, nor one still importing.
pub fn adds_allowed(status: &ProjectStatus, read_only: bool, importing: bool) -> bool {
    !read_only && *status != ProjectStatus::Archived && !importing
}

/// `pending` covers a queued edit too: which version to copy would be a guess.
pub fn can_duplicate(expense: &DecryptedExpense, adds_allowed: bool, pending: bool, choice: bool, inconsistent: bool) -> bool {
    adds_allowed && expense.copyable && !pending && !choice && !inconsistent
}

pub fn duplicate_of(row: &RowExpense, payments: &[DecryptedPayment], categories: &ProjectCategories) -> Duplicate {
    let expense = &row.expense;
    Duplicate {
        name: expense.name.clone(),
        expense_type: expense.expense_type.clone(),
        total: expense.amount,
        typed: expense.conversion().map(|(amount, currency, rate)| (amount, currency.to_string(), rate)),
        category: category_for(expense.category.as_deref(), row.category.parent, categories),
        payments: payments.iter().filter(|p| p.expense_id == expense.id).cloned().collect(),
        parts: expense.parts.clone(),
        off_budget: expense.off_budget,
        wallet: expense.wallet.clone(),
    }
}

/// One side as the edit form seeds it. A participant who has left is not in `users`, so their row
/// is gone and the side is spread again over who is left; a side left with nobody opens empty.
pub fn duplicate_side(
    users: &[User],
    directory: &Directory,
    names: &[String],
    payments: &[DecryptedPayment],
    total: f64,
    is_debt: bool,
) -> Vec<UserEntry> {
    let mut entries = init_entries_from_payments(users, directory, names, payments, is_debt);
    let kept: i64 = entries.iter().filter(|e| e.checked).map(|e| to_cents(e.amount)).sum();
    if kept != to_cents(total) {
        distribute(total, &mut entries);
    }
    entries
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_fixtures::{make_user, test_key};
    use crate::ids::{ExpenseId, ParticipantId};
    use proptest::prelude::*;
    use shared::time::DateTime;

    fn source(expense_type: ExpenseType, category: Option<&str>) -> DecryptedExpense {
        DecryptedExpense {
            id: ExpenseId::from_row(7),
            author_id: Some(ParticipantId::from_row(1)),
            project_id: uuid::Uuid::nil(),
            created_at: DateTime::default(),
            name: "Courses".into(),
            description: Some("Lidl".into()),
            amount: 60.0,
            expense_type,
            date: "2026-11-02".into(),
            category: category.map(str::to_string),
            source_currency: None,
            source_amount: None,
            rate: None,
            recurring_id: Some(uuid::Uuid::from_u128(9)),
            estimate: true,
            copyable: true,
            parts: Vec::new(), wallet: None, off_budget: false,
        }
    }

    fn pay(expense: i32, user: i32, is_debt: bool, amount: f64) -> DecryptedPayment {
        DecryptedPayment {
            id: 0,
            expense_id: ExpenseId::from_row(expense),
            user_id: ParticipantId::from_row(user),
            is_debt,
            amount,
            created_at: DateTime::default(),
        }
    }

    fn users(ids: &[i32]) -> (Vec<User>, Vec<String>) {
        let users: Vec<User> = ids.iter().map(|id| make_user(&test_key(), *id, &format!("u{id}"))).collect();
        let names = ids.iter().map(|id| format!("u{id}")).collect();
        (users, names)
    }

    fn side(people: &[i32], payments: &[DecryptedPayment], total: f64, is_debt: bool) -> Vec<(i32, f64)> {
        let (users, names) = users(people);
        duplicate_side(&users, &Directory::build(), &names, payments, total, is_debt)
            .into_iter()
            .filter(|e| e.checked)
            .map(|e| (e.user.id, e.amount))
            .collect()
    }

    #[test]
    fn the_copy_keeps_name_type_total_and_category_and_only_its_own_payments() {
        let categories = ProjectCategories::default();
        for expense_type in [ExpenseType::Expense, ExpenseType::Gain, ExpenseType::Transfer] {
            let row = RowExpense::new(source(expense_type.clone(), Some("Nourriture")), &categories);
            let payments = [pay(7, 1, false, 60.0), pay(7, 2, true, 60.0), pay(8, 3, true, 5.0)];
            let copy = duplicate_of(&row, &payments, &categories);
            assert_eq!((copy.name.as_str(), copy.expense_type, copy.total), ("Courses", expense_type, 60.0));
            assert_eq!(copy.category.as_deref(), Some("Nourriture"));
            assert_eq!(copy.typed, None);
            assert_eq!(copy.payments, payments[..2].to_vec());
        }
    }

    #[test]
    fn a_custom_category_deleted_since_falls_back_to_its_parent() {
        let had = ProjectCategories::from_value(Some(&serde_json::json!([{ "id": "c-0000000a", "name": "Bio", "parent": "Nourriture" }])));
        let row = RowExpense::new(source(ExpenseType::Expense, Some("c-0000000a")), &had);
        assert_eq!(duplicate_of(&row, &[], &had).category.as_deref(), Some("c-0000000a"));
        assert_eq!(duplicate_of(&row, &[], &ProjectCategories::default()).category.as_deref(), Some("Nourriture"));
        let none = RowExpense::new(source(ExpenseType::Expense, None), &had);
        assert_eq!(duplicate_of(&none, &[], &had).category, None);
    }

    #[test]
    fn a_foreign_source_keeps_its_typed_amount_currency_and_rate() {
        let mut expense = source(ExpenseType::Expense, None);
        (expense.source_currency, expense.source_amount, expense.rate) = (Some("CHF".into()), Some(56.5), Some(1.0619));
        let copy = duplicate_of(&RowExpense::new(expense, &ProjectCategories::default()), &[], &ProjectCategories::default());
        assert_eq!(copy.typed, Some((56.5, "CHF".to_string(), 1.0619)));
        assert_eq!(copy.total, 60.0);
    }

    #[test]
    fn every_split_reopens_to_the_cent() {
        let even = [pay(7, 1, false, 60.0), pay(7, 1, true, 20.0), pay(7, 2, true, 20.0), pay(7, 3, true, 20.0)];
        let uneven = [pay(7, 2, false, 60.0), pay(7, 1, true, 30.0), pay(7, 2, true, 15.0), pay(7, 3, true, 15.0)];
        let typed = [pay(7, 1, false, 50.0), pay(7, 1, true, 12.73), pay(7, 2, true, 18.64), pay(7, 3, true, 18.63)];
        for (payments, total) in [(&even, 60.0), (&uneven, 60.0), (&typed, 50.0)] {
            let want = |is_debt: bool| -> Vec<(i32, f64)> {
                payments.iter().filter(|p| p.is_debt == is_debt).map(|p| (p.user_id.legacy_row().unwrap(), p.amount)).collect()
            };
            assert_eq!(side(&[1, 2, 3], payments, total, false), want(false));
            assert_eq!(side(&[1, 2, 3], payments, total, true), want(true));
        }
    }

    #[test]
    fn a_departed_participant_s_row_is_gone_and_the_side_still_sums_to_the_total() {
        let payments = [pay(7, 1, false, 60.0), pay(7, 1, true, 30.0), pay(7, 2, true, 15.0), pay(7, 3, true, 15.0)];
        let debtors = side(&[1, 2], &payments, 60.0, true);
        assert_eq!(debtors, vec![(1, 30.0), (2, 30.0)]);
        assert_eq!(side(&[1, 2], &payments, 60.0, false), vec![(1, 60.0)]);
    }

    #[test]
    fn a_side_with_nobody_left_opens_empty() {
        let payments = [pay(7, 3, false, 60.0), pay(7, 1, true, 60.0)];
        let (users, names) = users(&[1, 2]);
        let payers = duplicate_side(&users, &Directory::build(), &names, &payments, 60.0, false);
        assert_eq!(payers.len(), 2);
        assert!(payers.iter().all(|e| !e.checked && e.amount == 0.0), "never a silent \"you paid\"");
    }

    proptest! {
        #[test]
        fn the_seeded_sides_sum_to_the_source_total(cents in prop::collection::vec(1i64..100_000, 1..6), payer in 0usize..6) {
            let total: i64 = cents.iter().sum();
            let total = total as f64 / 100.0;
            let people: Vec<i32> = (1..=cents.len() as i32).collect();
            let mut payments: Vec<DecryptedPayment> =
                cents.iter().zip(&people).map(|(c, id)| pay(7, *id, true, *c as f64 / 100.0)).collect();
            payments.push(pay(7, people[payer % people.len()], false, total));
            for is_debt in [false, true] {
                let seeded = side(&people, &payments, total, is_debt);
                prop_assert_eq!(seeded.iter().map(|(_, a)| to_cents(*a)).sum::<i64>(), to_cents(total));
            }
        }
    }

    #[test]
    fn only_a_settled_row_this_build_fully_reads_offers_a_copy() {
        let row = source(ExpenseType::Expense, None);
        assert!(can_duplicate(&row, true, false, false, false));
        assert!(!can_duplicate(&row, false, false, false, false), "no add allowed");
        assert!(!can_duplicate(&row, true, true, false, false), "pending or a queued edit");
        assert!(!can_duplicate(&row, true, false, true, false), "a choice waits");
        assert!(!can_duplicate(&row, true, false, false, true), "inconsistent");
        let unread = DecryptedExpense { copyable: false, ..row };
        assert!(!can_duplicate(&unread, true, false, false, false), "fields this build does not write");
    }

    #[test]
    fn adds_are_allowed_where_the_add_button_shows() {
        assert!(adds_allowed(&ProjectStatus::Ongoing, false, false));
        assert!(adds_allowed(&ProjectStatus::Closed, false, false), "a closed project takes an add (D8)");
        assert!(!adds_allowed(&ProjectStatus::Archived, false, false));
        assert!(!adds_allowed(&ProjectStatus::Ongoing, true, false));
        assert!(!adds_allowed(&ProjectStatus::Ongoing, false, true));
    }
}
