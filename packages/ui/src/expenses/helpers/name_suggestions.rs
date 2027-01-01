use shared::time::Date;
use shared::ExpenseType;
use std::collections::HashSet;
use uuid::Uuid;

use crate::categories::{normalize, ShownCategory};
use crate::expenses::helpers::project_data::RowExpense;
use crate::ids::ExpenseId;

const SHOWN: usize = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct PastName {
    pub name: String,
    pub category: Option<String>,
    pub shown: ShownCategory,
    pub emoji: String,
    pub date: Date,
    pub expense_type: ExpenseType,
}

fn key(text: &str) -> String {
    normalize(text).join(" ")
}

pub fn past_names(rows: &[RowExpense], excluding: Option<ExpenseId>) -> Vec<PastName> {
    let mut sorted: Vec<&RowExpense> = rows
        .iter()
        .filter(|r| r.expense.expense_type != ExpenseType::Transfer && Some(r.expense.id) != excluding)
        .collect();
    sorted.sort_by(|a, b| b.date.cmp(&a.date).then(b.expense.created_at.cmp(&a.expense.created_at)));
    let mut seen = HashSet::new();
    sorted
        .into_iter()
        .filter(|r| {
            let k = key(&r.expense.name);
            !k.is_empty() && seen.insert((k, r.expense.expense_type == ExpenseType::Gain))
        })
        .map(|r| PastName {
            name: r.expense.name.trim().to_string(),
            category: r.expense.category.clone(),
            shown: r.category.clone(),
            emoji: r.emoji.clone(),
            date: r.date,
            expense_type: r.expense.expense_type.clone(),
        })
        .collect()
}

pub fn suggestions(past: &[PastName], typed: &str, expense_type: ExpenseType) -> Vec<PastName> {
    let typed = key(typed);
    if typed.is_empty() {
        return Vec::new();
    }
    let word_start = format!(" {typed}");
    past.iter()
        .filter(|p| p.expense_type == expense_type)
        .filter(|p| {
            let k = key(&p.name);
            k != typed && (k.starts_with(&typed) || k.contains(&word_start))
        })
        .take(SHOWN)
        .cloned()
        .collect()
}

pub fn project_past_names(project_id: Uuid, excluding: Option<ExpenseId>) -> Vec<PastName> {
    dioxus::prelude::try_consume_context::<crate::expenses::hooks::use_project_store::ProjectStore>()
        .and_then(|s| s.data_for(project_id))
        .map(|d| past_names(&d.expenses, excluding))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::categories::ProjectCategories;
    use crate::decrypted::DecryptedExpense;
    use shared::time::DateTime;

    fn row(id: i32, name: &str, date: &str, category: Option<&str>, expense_type: ExpenseType) -> RowExpense {
        RowExpense::new(
            DecryptedExpense {
                id: ExpenseId::from_row(id),
                author_id: None,
                project_id: Uuid::nil(),
                created_at: DateTime::default(),
                name: name.to_string(),
                description: None,
                amount: 4.2,
                expense_type,
                date: date.to_string(),
                category: category.map(str::to_string),
                source_currency: None,
                source_amount: None,
                rate: None,
                recurring_id: None,
                estimate: false,
                copyable: true,
                parts: Vec::new(), wallet: None, off_budget: false,
            },
            &ProjectCategories::default(),
        )
    }

    fn names(list: &[PastName]) -> Vec<&str> {
        list.iter().map(|p| p.name.as_str()).collect()
    }

    fn rows() -> Vec<RowExpense> {
        vec![
            row(1, "Cafétéria", "2026-12-04", None, ExpenseType::Expense),
            row(2, "café", "2026-12-01", Some("Loisirs"), ExpenseType::Expense),
            row(3, "Café Lomi", "2026-12-09", None, ExpenseType::Expense),
            row(4, "Café", "2026-12-15", Some("Nourriture"), ExpenseType::Expense),
            row(5, "Remboursement café", "2026-12-16", None, ExpenseType::Transfer),
            row(6, "Taxi", "2026-12-10", None, ExpenseType::Expense),
            row(7, "Petit café", "2026-11-02", None, ExpenseType::Expense),
            row(8, "Cafés vendus", "2026-12-12", None, ExpenseType::Gain),
        ]
    }

    #[test]
    fn past_names_are_most_recent_first_once_each_keeping_the_latest_category() {
        let past = past_names(&rows(), None);
        assert_eq!(names(&past), ["Café", "Cafés vendus", "Taxi", "Café Lomi", "Cafétéria", "Petit café"]);
        assert_eq!(past[0].category.as_deref(), Some("Nourriture"));
    }

    #[test]
    fn the_entry_being_edited_is_never_its_own_suggestion() {
        let past = past_names(&rows(), Some(ExpenseId::from_row(4)));
        assert_eq!(past.iter().find(|p| p.name.to_lowercase() == "café").and_then(|p| p.category.as_deref()), Some("Loisirs"));
    }

    #[test]
    fn up_to_three_matches_of_the_typed_start_of_a_word_folded() {
        let past = past_names(&rows(), None);
        assert_eq!(names(&suggestions(&past, "caf", ExpenseType::Expense)), ["Café", "Café Lomi", "Cafétéria"]);
        assert_eq!(names(&suggestions(&past, "LOMI", ExpenseType::Expense)), ["Café Lomi"]);
        assert_eq!(names(&suggestions(&past, "caf", ExpenseType::Gain)), ["Cafés vendus"]);
        assert!(suggestions(&past, "afé", ExpenseType::Expense).is_empty());
    }

    #[test]
    fn nothing_before_a_letter_nor_the_name_already_typed() {
        let past = past_names(&rows(), None);
        assert!(suggestions(&past, "", ExpenseType::Expense).is_empty());
        assert!(suggestions(&past, "  ", ExpenseType::Expense).is_empty());
        assert_eq!(names(&suggestions(&past, "Cafe", ExpenseType::Expense)), ["Café Lomi", "Cafétéria", "Petit café"]);
    }
}
