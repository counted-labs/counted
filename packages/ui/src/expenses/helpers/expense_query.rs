//! Search over the expenses tab. Runs on the page's one decrypted list, so the server never sees a
//! query: it is kept in the app-wide store, not the URL, because a reload sends the URL to the server.

use std::collections::{HashMap, HashSet};

use crate::categories::{normalize, ShownCategory};
use crate::expenses::helpers::project_data::{ProjectData, RowExpense};
use crate::ids::{ExpenseId, ParticipantId};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum ExpenseFilter {
    #[default]
    All,
    MyPayments,
    MyDebts,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct ExpenseQuery {
    pub scope: ExpenseFilter,
    /// The search field is open.
    pub searching: bool,
    pub text: String,
}

impl ExpenseQuery {
    /// The typed words, folded as [`normalize`] folds them. Empty while the field is closed.
    pub fn words(&self) -> Vec<String> {
        if self.searching { normalize(&self.text) } else { Vec::new() }
    }

    /// `user_id` is the viewer's participant, `None` before they picked one, when the scope chips
    /// filter nothing. `label` names a row's category, which the search also matches.
    pub fn select<'a>(
        &self,
        data: &'a ProjectData,
        user_id: Option<ParticipantId>,
        label: impl Fn(&ShownCategory) -> String,
    ) -> Vec<&'a RowExpense> {
        let scoped: Option<HashSet<ExpenseId>> = match (self.scope, user_id) {
            (ExpenseFilter::All, _) | (_, None) => None,
            (scope, Some(uid)) => {
                let want_debt = scope == ExpenseFilter::MyDebts;
                Some(
                    data.payments
                        .iter()
                        .filter(|p| p.user_id == uid && (p.is_debt != data.reversed_gains.contains(&p.expense_id)) == want_debt)
                        .map(|p| p.expense_id)
                        .collect(),
                )
            }
        };
        self.search(
            data.expenses.iter().filter(|r| scoped.as_ref().is_none_or(|ids| ids.contains(&r.expense.id))),
            label,
        )
    }

    /// The rows the typed words match, whatever project they come from.
    pub fn search<'a>(
        &self,
        rows: impl Iterator<Item = &'a RowExpense>,
        label: impl Fn(&ShownCategory) -> String,
    ) -> Vec<&'a RowExpense> {
        let words = self.words();
        let mut labels: HashMap<ShownCategory, Vec<String>> = HashMap::new();
        rows.filter(|r| {
                words.is_empty()
                    || r.counted.iter().any(|(c, _)| {
                        let category = labels.entry(c.clone()).or_insert_with(|| normalize(&label(c)));
                        matches(&words, r, category)
                    })
            })
            .collect()
    }

    /// What a matched row counts for: each of its categories the words still match, so "shopping"
    /// totals a supermarket receipt's Shopping part and "carrefour" the whole of it.
    pub fn matched_amount(&self, row: &RowExpense, label: impl Fn(&ShownCategory) -> String) -> f64 {
        let words = self.words();
        row.counted.iter().filter(|(c, _)| words.is_empty() || matches(&words, row, &normalize(&label(c)))).map(|(_, a)| a).sum()
    }
}

fn matches(words: &[String], row: &RowExpense, category: &[String]) -> bool {
    let mut haystack = normalize(&row.expense.name);
    if let Some(d) = &row.expense.description {
        haystack.extend(normalize(d));
    }
    haystack.extend(category.iter().cloned());
    if let Some(wallet) = &row.wallet_name {
        haystack.extend(normalize(wallet));
    }
    words.iter().all(|w| haystack.iter().any(|h| h.starts_with(w.as_str())))
}

/// `text` cut into runs, `true` for the start of a word that a typed word matches: "piz" marks
/// "Piz" in "Pizza", and "aero" marks "aéro" in "Taxi aéroport". The original characters are kept.
pub fn mark_segments(text: &str, words: &[String]) -> Vec<(String, bool)> {
    let mut segments: Vec<(String, bool)> = Vec::new();
    let mut push = |s: String, marked: bool| {
        if s.is_empty() {
            return;
        }
        match segments.last_mut() {
            Some((last, m)) if *m == marked => last.push_str(&s),
            _ => segments.push((s, marked)),
        }
    };
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_alphanumeric() {
            push(chars[i].to_string(), false);
            i += 1;
            continue;
        }
        let end = (i..chars.len()).find(|&j| !chars[j].is_alphanumeric()).unwrap_or(chars.len());
        let word = &chars[i..end];
        let folded: Vec<String> = word.iter().map(|c| normalize(&c.to_string()).concat()).collect();
        let whole = folded.concat();
        let marked_chars = words
            .iter()
            .filter(|w| whole.starts_with(w.as_str()))
            .map(|w| {
                let mut len = 0;
                folded.iter().take_while(|f| {
                    let before = len;
                    len += f.len();
                    before < w.len()
                }).count()
            })
            .max()
            .unwrap_or(0);
        push(word[..marked_chars].iter().collect(), true);
        push(word[marked_chars..].iter().collect(), false);
        i = end;
    }
    segments
}

pub fn mark_segments_hit(text: &str, words: &[String]) -> bool {
    mark_segments(text, words).iter().any(|(_, marked)| *marked)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_fixtures::{make_expense, make_payment, make_user, test_key};
    use crate::expenses::helpers::project_data::{build, LiveData};
    use shared::{Expense, ExpenseType, Payment};

    fn data(expenses: Vec<Expense>, payments: Vec<Payment>) -> ProjectData {
        let k = test_key();
        build(
            Some(k),
            Some(&LiveData {
                project_id: uuid::Uuid::nil(),
                project: None,
                users: vec![make_user(&k, 7, "Alice"), make_user(&k, 8, "Bob")],
                expenses,
                payments,
                version: None,
            }),
            None,
        )
    }

    fn sample() -> ProjectData {
        let k = test_key();
        data(
            vec![
                make_expense(&k, 1, "Pizza margherita", 24.0, ExpenseType::Expense, "2025-03-01"),
                make_expense(&k, 2, "Taxi aéroport", 60.0, ExpenseType::Expense, "2025-03-02"),
                make_expense(&k, 3, "Remboursement", 30.0, ExpenseType::Transfer, "2025-03-03"),
                make_expense(&k, 4, "Cadeau", 15.5, ExpenseType::Expense, "2025-03-04"),
            ],
            vec![
                make_payment(&k, 1, 1, 7, false, 24.0),
                make_payment(&k, 2, 1, 8, true, 24.0),
                make_payment(&k, 3, 2, 8, false, 60.0),
                make_payment(&k, 4, 2, 7, true, 60.0),
                make_payment(&k, 5, 3, 8, false, 30.0),
                make_payment(&k, 6, 3, 7, true, 30.0),
                make_payment(&k, 7, 4, 7, false, 15.5),
                make_payment(&k, 8, 4, 8, true, 15.5),
            ],
        )
    }

    fn english(category: &ShownCategory) -> String {
        if let Some(name) = &category.name {
            return name.clone();
        }
        match category.id.as_str() {
            "Transport" => "Transport".to_string(),
            "Nourriture" => "Food".to_string(),
            other => other.to_string(),
        }
    }

    fn ids(q: &ExpenseQuery, user_id: Option<i32>) -> Vec<i32> {
        let d = sample();
        let mut ids: Vec<i32> = q.select(&d, user_id.map(ParticipantId::from_row), english).iter().map(|r| r.expense.id.legacy_row().unwrap()).collect();
        ids.sort();
        ids
    }

    fn search(t: &str) -> ExpenseQuery {
        ExpenseQuery { searching: true, text: t.to_string(), ..Default::default() }
    }

    #[test]
    fn a_custom_category_is_found_by_its_name() {
        let k = test_key();
        let list = serde_json::json!([{ "id": "c-0000000a", "name": "Courses bio", "parent": "Nourriture" }]);
        let categories = crate::categories::ProjectCategories::from_value(Some(&list));
        let expense = crate::common::test_fixtures::make_expense_with_category(&k, 1, "Biocoop", "c-0000000a");
        let rows = [RowExpense::new(crate::decrypted::decrypt_expense(&k, &crate::ids::Directory::build(), &expense).unwrap(), &categories)];
        assert_eq!(search("courses").search(rows.iter(), english).len(), 1);
        assert_eq!(search("food").search(rows.iter(), english).len(), 0);
    }

    #[test]
    fn an_empty_query_keeps_everything() {
        assert_eq!(ids(&ExpenseQuery::default(), Some(7)), vec![1, 2, 3, 4]);
        assert!(search("  ").words().is_empty(), "blank text is no search");
    }

    #[test]
    fn a_closed_field_searches_nothing() {
        let closed = ExpenseQuery { text: "taxi".into(), ..Default::default() };
        assert_eq!(ids(&closed, None), vec![1, 2, 3, 4]);
        assert!(closed.words().is_empty());
    }

    #[test]
    fn text_matches_word_starts_ignoring_case_and_accents() {
        assert_eq!(ids(&search("PIZ"), None), vec![1]);
        assert_eq!(ids(&search("aero"), None), vec![2]);
        assert_eq!(ids(&search("taxi aér"), None), vec![2], "every word must match");
        assert!(ids(&search("eau"), None).is_empty(), "a word's middle is no match");
    }

    #[test]
    fn text_matches_the_category_in_the_viewers_language() {
        assert_eq!(ids(&search("transp"), None), vec![2]);
        assert_eq!(ids(&search("food"), None), vec![1]);
    }

    #[test]
    fn text_reads_the_description_too() {
        let k = test_key();
        let mut e = make_expense(&k, 1, "Courses", 10.0, ExpenseType::Expense, "2025-01-01");
        let mut p: shared::ExpensePayload = crate::crypto::decrypt_json(&k, &e.payload).unwrap();
        p.description = Some("lait et œufs".to_string());
        e.payload = crate::crypto::encrypt_json(&k, &p).unwrap();
        let d = data(vec![e], vec![]);
        assert_eq!(search("oeuf").select(&d, None, english).len(), 1);
    }

    #[test]
    fn the_scope_chips_follow_the_viewer() {
        let mine = ExpenseQuery { scope: ExpenseFilter::MyPayments, ..Default::default() };
        assert_eq!(ids(&mine, Some(7)), vec![1, 4]);
        let owed = ExpenseQuery { scope: ExpenseFilter::MyDebts, ..Default::default() };
        assert_eq!(ids(&owed, Some(7)), vec![2, 3]);
        assert_eq!(ids(&owed, None), vec![1, 2, 3, 4], "no viewer, nothing to scope to");
    }

    #[test]
    fn a_gain_i_received_is_one_i_owe_on_and_one_i_share_in_is_mine_with_or_without_the_key() {
        let k = test_key();
        let gift = || {
            (
                vec![make_expense(&k, 5, "Cadeau reçu", 10.0, ExpenseType::Gain, "2025-03-05")],
                vec![make_payment(&k, 1, 5, 7, false, 10.0), make_payment(&k, 2, 5, 8, true, 10.0)],
            )
        };
        let mine = ExpenseQuery { scope: ExpenseFilter::MyPayments, ..Default::default() };
        let owed = ExpenseQuery { scope: ExpenseFilter::MyDebts, ..Default::default() };
        let scoped = |d: &ProjectData, q: &ExpenseQuery, viewer: i32| q.select(d, Some(ParticipantId::from_row(viewer)), english).len();

        let (expenses, payments) = gift();
        let without = data(expenses, payments);
        assert_eq!((scoped(&without, &owed, 7), scoped(&without, &mine, 7)), (1, 0));
        assert_eq!((scoped(&without, &mine, 8), scoped(&without, &owed, 8)), (1, 0));

        let mut payload =
            shared::ProjectPayload { name: "p".into(), currency: "EUR".into(), description: None, status: None, extra: Default::default() };
        payload.extra.insert(shared::GAINS_DEBIT_RECEIVER.into(), true.into());
        let project = shared::ProjectDto {
            payload: crate::crypto::encrypt_json(&k, &payload).unwrap(),
            ..crate::common::test_fixtures::make_project(&k, uuid::Uuid::nil(), "p", "EUR")
        };
        let (expenses, payments) = gift();
        let ruled = build(
            Some(k),
            Some(&LiveData { project_id: uuid::Uuid::new_v4(), project: Some(project), users: vec![], expenses, payments, version: None }),
            None,
        );
        assert_eq!((scoped(&ruled, &owed, 7), scoped(&ruled, &mine, 7)), (1, 0));
        assert_eq!((scoped(&ruled, &mine, 8), scoped(&ruled, &owed, 8)), (1, 0));
    }

    #[test]
    fn search_and_scope_combine() {
        let q = ExpenseQuery { scope: ExpenseFilter::MyPayments, ..search("cad") };
        assert_eq!(ids(&q, Some(7)), vec![4]);
    }

    fn marked(text: &str, q: &str) -> Vec<(String, bool)> {
        mark_segments(text, &normalize(q))
    }

    #[test]
    fn marks_the_matched_start_of_each_word_keeping_the_original_letters() {
        assert_eq!(
            marked("Taxi aéroport", "aero"),
            vec![("Taxi ".into(), false), ("aéro".into(), true), ("port".into(), false)]
        );
        assert_eq!(marked("Resto U Fanale", "resto"), vec![("Resto".into(), true), (" U Fanale".into(), false)]);
    }

    #[test]
    fn marks_every_word_a_typed_word_starts() {
        assert_eq!(
            marked("Petit-déj resto gare", "resto g"),
            vec![
                ("Petit-déj ".into(), false),
                ("resto".into(), true),
                (" ".into(), false),
                ("g".into(), true),
                ("are".into(), false),
            ]
        );
    }

    #[test]
    fn a_ligature_counts_as_the_letters_it_folds_to() {
        assert_eq!(marked("Œufs", "oeu"), vec![("Œu".into(), true), ("fs".into(), false)]);
    }

    #[test]
    fn no_words_marks_nothing() {
        assert_eq!(mark_segments("Pizza", &[]), vec![("Pizza".into(), false)]);
        assert_eq!(marked("cadeau", "eau"), vec![("cadeau".into(), false)]);
        assert!(!mark_segments_hit("Dîner du port", &normalize("food")));
        assert!(mark_segments_hit("Food", &normalize("foo")));
    }

    #[test]
    fn a_search_on_a_card_s_name_finds_what_it_paid() {
        let k = crate::common::test_fixtures::test_key();
        let expense = crate::common::test_fixtures::make_expense(&k, 1, "Cinéma", 23.9, ExpenseType::Expense, "2026-12-16");
        let decrypted = crate::decrypted::decrypt_expense(&k, &crate::ids::Directory::build(), &expense).unwrap();
        let paid = RowExpense { wallet_name: Some("Visa Premier".into()), ..RowExpense::from(decrypted.clone()) };
        let other = RowExpense::from(decrypted);
        assert_eq!(search("visa").search([&paid, &other].into_iter(), english).len(), 1);
    }
}
