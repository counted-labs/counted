use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub const PARTS_KEY: &str = "p";
pub const MAX_PARTS: usize = 5;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CategoryPart {
    #[serde(rename = "c")]
    pub category: String,
    #[serde(rename = "a")]
    pub amount: f64,
}

/// The secondary parts as written, or none when they cannot stand: more than four, one not above
/// zero, or together the whole amount or more (an older build changed the amount and kept them).
pub fn read_parts(extra: &Map<String, Value>, amount: f64) -> Vec<CategoryPart> {
    let Some(parts) = extra.get(PARTS_KEY).and_then(|v| serde_json::from_value::<Vec<CategoryPart>>(v.clone()).ok()) else {
        return Vec::new();
    };
    let sound = !parts.is_empty()
        && parts.len() < MAX_PARTS
        && parts.iter().all(|p| p.amount.is_finite() && p.amount > 0.0 && !p.category.is_empty())
        && parts.iter().map(|p| p.amount).sum::<f64>() < amount;
    if sound { parts } else { Vec::new() }
}

pub fn write_parts(extra: &mut Map<String, Value>, parts: &[CategoryPart]) {
    if parts.is_empty() {
        extra.remove(PARTS_KEY);
    } else {
        extra.insert(PARTS_KEY.into(), serde_json::to_value(parts).unwrap_or_default());
    }
}

pub fn rest(total: f64, parts: &[CategoryPart]) -> f64 {
    total - parts.iter().map(|p| p.amount).sum::<f64>()
}

/// What the form saves: lines left at zero dropped, and none when they take the whole amount.
pub fn validated(total: f64, parts: &[CategoryPart]) -> Result<Vec<CategoryPart>, ()> {
    let kept: Vec<CategoryPart> = parts.iter().filter(|p| p.amount > 0.0).cloned().collect();
    if rest(total, &kept) > 0.0 { Ok(kept) } else { Err(()) }
}

/// The category a new line starts on: the first of `choices` no line uses yet.
pub fn next_category(first: &str, parts: &[CategoryPart], choices: &[String]) -> Option<String> {
    choices.iter().find(|c| c.as_str() != first && parts.iter().all(|p| &p.category != *c)).cloned()
}

/// Every category the amount counts for, the first one taking what the others leave.
pub fn split<'a>(first: Option<&'a str>, amount: f64, parts: &'a [CategoryPart]) -> Vec<(Option<&'a str>, f64)> {
    let rest = amount - parts.iter().map(|p| p.amount).sum::<f64>();
    std::iter::once((first, rest)).chain(parts.iter().map(|p| (Some(p.category.as_str()), p.amount))).collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn extra(parts: Value) -> Map<String, Value> {
        let mut m = Map::new();
        m.insert(PARTS_KEY.into(), parts);
        m
    }

    #[test]
    fn the_first_category_takes_what_the_parts_leave() {
        let parts = read_parts(&extra(serde_json::json!([{"c": "Shopping", "a": 22.5}])), 84.6);
        let got = split(Some("Nourriture"), 84.6, &parts);
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].0, Some("Nourriture"));
        assert!((got[0].1 - 62.1).abs() < 1e-9);
        assert_eq!(got[1], (Some("Shopping"), 22.5));
    }

    #[test]
    fn parts_that_cannot_stand_are_ignored_and_the_expense_counts_whole() {
        for bad in [
            serde_json::json!([{"c": "Shopping", "a": 84.6}]),
            serde_json::json!([{"c": "Shopping", "a": 50.0}, {"c": "Loisirs", "a": 40.0}]),
            serde_json::json!([{"c": "Shopping", "a": 0.0}]),
            serde_json::json!([{"c": "Shopping", "a": -3.0}]),
            serde_json::json!([{"c": "", "a": 3.0}]),
            serde_json::json!([{"c": "a", "a": 1.0}, {"c": "b", "a": 1.0}, {"c": "c", "a": 1.0}, {"c": "d", "a": 1.0}, {"c": "e", "a": 1.0}]),
            serde_json::json!("garbage"),
            serde_json::json!([]),
        ] {
            assert!(read_parts(&extra(bad.clone()), 84.6).is_empty(), "{bad}");
        }
        assert_eq!(split(Some("Nourriture"), 84.6, &[]), vec![(Some("Nourriture"), 84.6)]);
    }

    pub(crate) fn receipt() -> crate::decrypted::DecryptedExpense {
        let k = crate::common::test_fixtures::test_key();
        let e = crate::common::test_fixtures::make_expense(&k, 1, "Carrefour", 84.6, shared::ExpenseType::Expense, "2026-12-16");
        let mut d = crate::decrypted::decrypt_expense(&k, &crate::ids::Directory::build(), &e).unwrap();
        d.category = Some("Nourriture".into());
        d.parts = vec![CategoryPart { category: "Shopping".into(), amount: 22.5 }];
        d
    }

    #[test]
    fn every_sum_counts_each_part_under_its_own_category() {
        use crate::categories::ShownCategory;
        use crate::expenses::helpers::expense_query::ExpenseQuery;
        use crate::expenses::helpers::project_data::RowExpense;
        let row = RowExpense::from(receipt());
        let month = shared::time::Date::parse_ymd("2026-12-01").unwrap();
        let spent = crate::expenses::helpers::budgets::spent_by_category(std::slice::from_ref(&row), &[], month, 1);
        assert!((spent["Nourriture"] - 62.1).abs() < 1e-9);
        assert_eq!(spent["Shopping"], 22.5);
        assert_eq!(row.counted.iter().map(|(c, _)| c.id.as_str()).collect::<Vec<_>>(), ["Nourriture", "Shopping"]);

        let query = |text: &str| ExpenseQuery { searching: true, text: text.into(), ..Default::default() };
        let label = |c: &ShownCategory| c.export_label();
        assert_eq!(query("shopping").search(std::iter::once(&row), label).len(), 1);
        assert_eq!(query("shopping").matched_amount(&row, label), 22.5);
        assert!((query("carrefour").matched_amount(&row, label) - 84.6).abs() < 1e-9);
        assert_eq!(query("loisirs").search(std::iter::once(&row), label).len(), 0);
    }

    #[test]
    fn the_form_saves_the_lines_typed_and_refuses_parts_that_leave_nothing() {
        let part = |c: &str, a: f64| CategoryPart { category: c.into(), amount: a };
        assert_eq!(validated(84.6, &[part("Shopping", 22.5), part("Loisirs", 0.0)]), Ok(vec![part("Shopping", 22.5)]));
        assert_eq!(validated(84.6, &[part("Loisirs", 0.0)]), Ok(vec![]));
        assert_eq!(validated(84.6, &[part("Shopping", 84.6)]), Err(()));
        assert_eq!(validated(84.6, &[part("Shopping", 50.0), part("Loisirs", 40.0)]), Err(()));
        let choices: Vec<String> = ["Nourriture", "Shopping", "Loisirs"].map(String::from).to_vec();
        assert_eq!(next_category("Nourriture", &[], &choices).as_deref(), Some("Shopping"));
        assert_eq!(next_category("Nourriture", &[part("Shopping", 1.0)], &choices).as_deref(), Some("Loisirs"));
    }

    #[test]
    fn four_parts_with_the_first_make_five_and_writing_none_removes_the_key() {
        let four = serde_json::json!([{"c": "a", "a": 1.0}, {"c": "b", "a": 1.0}, {"c": "c", "a": 1.0}, {"c": "d", "a": 1.0}]);
        let parts = read_parts(&extra(four), 10.0);
        assert_eq!(split(None, 10.0, &parts).len(), MAX_PARTS);
        let mut m = extra(serde_json::json!([]));
        write_parts(&mut m, &parts);
        assert_eq!(read_parts(&m, 10.0), parts);
        write_parts(&mut m, &[]);
        assert!(!m.contains_key(PARTS_KEY));
    }
}
