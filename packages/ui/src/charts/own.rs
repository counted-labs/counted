//! "Vos catégories": the spending of the user's own categories, one row per name or group of names.

use std::collections::{BTreeMap, HashMap};

use uuid::Uuid;

use super::model::{counted, spent, ChartCategories, GainRule};
use crate::categories::groups::{own_names, rows, CategoryGroups, CategoryRef, OwnName};
use crate::categories::{parent_emoji, ProjectCategories, ShownCategory};
use crate::decrypted::DecryptedExpense;

#[derive(Clone, PartialEq, Debug)]
pub struct OwnMember {
    pub key: String,
    pub name: String,
    pub total: f64,
    pub projects: Vec<Uuid>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct OwnRow {
    /// The key of the name the row goes by.
    pub key: String,
    pub shown: ShownCategory,
    pub total: f64,
    pub count: usize,
    /// Largest first.
    pub projects: Vec<(Uuid, f64)>,
    /// The name the row goes by, then the others, largest first.
    pub members: Vec<OwnMember>,
}

impl OwnRow {
    pub fn keys(&self) -> Vec<String> {
        self.members.iter().map(|m| m.key.clone()).collect()
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct OwnCategories {
    pub names: BTreeMap<String, OwnName>,
    rows: Vec<Vec<String>>,
    place: HashMap<CategoryRef, (usize, String)>,
}

impl OwnCategories {
    pub fn new(held: &HashMap<Uuid, ProjectCategories>, groups: &CategoryGroups) -> Self {
        let names = own_names(held);
        let rows = rows(&names, groups);
        let place = rows
            .iter()
            .enumerate()
            .flat_map(|(i, row)| row.iter().map(move |key| (i, key)))
            .flat_map(|(i, key)| names[key].refs.iter().map(move |r| (r.clone(), (i, key.clone()))))
            .collect();
        Self { names, rows, place }
    }

    fn place(&self, e: &DecryptedExpense, lens: &ChartCategories) -> Option<&(usize, String)> {
        self.place.get(&CategoryRef { project: e.project_id, id: lens.unrolled(e).id })
    }

    /// The key of the row an expense counts in, or `None` when its category is not the user's own.
    pub fn row_key(&self, e: &DecryptedExpense, lens: &ChartCategories) -> Option<&String> {
        self.place(e, lens).map(|(i, _)| &self.rows[*i][0])
    }

    /// Every row, spent on or not, largest first.
    pub fn rows(&self, expenses: &[DecryptedExpense], lens: &ChartCategories, rule: &GainRule) -> Vec<OwnRow> {
        #[derive(Clone, Default)]
        struct Tally<'a> {
            count: usize,
            projects: BTreeMap<Uuid, f64>,
            parents: BTreeMap<&'static str, f64>,
            members: BTreeMap<&'a str, f64>,
        }
        let mut tallies: Vec<Tally> = vec![Tally::default(); self.rows.len()];
        for e in expenses.iter().filter(|e| counted(e, rule)) {
            let Some((i, key)) = self.place(e, lens) else { continue };
            let amount = spent(e, rule);
            let tally = &mut tallies[*i];
            tally.count += 1;
            *tally.projects.entry(e.project_id).or_default() += amount;
            *tally.parents.entry(lens.unrolled(e).parent).or_default() += amount;
            *tally.members.entry(key).or_default() += amount;
        }
        let mut out: Vec<OwnRow> = self
            .rows
            .iter()
            .zip(tallies)
            .map(|(keys, tally)| {
                let head = &self.names[&keys[0]];
                let parent = tally.parents.iter().fold(None::<(&'static str, f64)>, |best, (p, v)| match best {
                    Some((_, top)) if top >= *v => best,
                    _ => Some((p, *v)),
                });
                let parent = parent.map_or(head.parent, |(p, _)| p);
                let mut projects: Vec<(Uuid, f64)> = tally.projects.into_iter().collect();
                projects.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
                let mut members: Vec<OwnMember> = keys
                    .iter()
                    .map(|key| {
                        let own = &self.names[key];
                        OwnMember { key: key.clone(), name: own.name.clone(), total: tally.members.get(key.as_str()).copied().unwrap_or(0.0), projects: own.projects() }
                    })
                    .collect();
                members[1..].sort_by(|a, b| b.total.total_cmp(&a.total).then_with(|| a.key.cmp(&b.key)));
                OwnRow {
                    key: head.key.clone(),
                    shown: ShownCategory {
                        id: format!("own:{}", head.key),
                        parent,
                        name: Some(head.name.clone()),
                        emoji: head.emoji.clone().unwrap_or_else(|| parent_emoji(parent).to_string()),
                        shade: 0,
                    },
                    total: members.iter().map(|m| m.total).sum(),
                    count: tally.count,
                    projects,
                    members,
                }
            })
            .collect();
        out.sort_by(|a, b| b.total.total_cmp(&a.total).then_with(|| a.key.cmp(&b.key)));
        out
    }

    /// Newest first.
    pub fn expenses(&self, expenses: &[DecryptedExpense], key: &str, lens: &ChartCategories, rule: &GainRule) -> Vec<DecryptedExpense> {
        let mut out: Vec<DecryptedExpense> =
            expenses.iter().filter(|e| counted(e, rule) && self.row_key(e, lens).is_some_and(|k| k == key)).cloned().collect();
        super::model::newest_first(&mut out);
        out
    }
}

/// `projects` cut to the three largest, and how many are left.
pub fn first_projects(projects: &[(Uuid, f64)], all: bool) -> (&[(Uuid, f64)], usize) {
    const SHOWN: usize = 3;
    let shown = if all { projects.len() } else { projects.len().min(SHOWN) };
    (&projects[..shown], projects.len() - shown)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::categories::groups::join;
    use proptest::prelude::*;
    use serde_json::json;
    use shared::time::DateTime;
    use shared::ExpenseType;

    fn p(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    fn expense(id: i32, project: u128, category: &str, amount: f64, expense_type: ExpenseType) -> DecryptedExpense {
        DecryptedExpense {
            id: crate::ids::ExpenseId::from_row(id),
            author_id: None,
            project_id: p(project),
            created_at: DateTime::default(),
            name: format!("e{id}"),
            description: None,
            amount,
            expense_type,
            date: format!("2026-12-{:02}", 1 + id % 28),
            category: Some(category.to_string()),
            source_currency: None,
            source_amount: None,
            rate: None,
            recurring_id: None,
            estimate: false,
            copyable: true,
            parts: Vec::new(),
            wallet: None,
            off_budget: false,
        }
    }

    fn held() -> HashMap<Uuid, ProjectCategories> {
        let list = |items| ProjectCategories::from_value(Some(&items));
        HashMap::from([
            (p(1), list(json!([
                { "id": "c-00000001", "name": "Courses", "emoji": "🥕", "parent": "Nourriture" },
                { "id": "c-00000002", "name": "Chat", "parent": "Autres" },
            ]))),
            (p(2), list(json!([
                { "id": "c-00000001", "name": "courses", "emoji": "🥕", "parent": "Autres" },
                { "id": "Services", "name": "Enfants" },
            ]))),
            (p(3), list(json!([{ "id": "c-00000001", "name": "Supermarché", "parent": "Shopping" }]))),
        ])
    }

    fn lens() -> ChartCategories {
        ChartCategories { projects: held(), roll_up: true }
    }

    fn figures(rows: &[OwnRow]) -> Vec<(&str, f64, usize)> {
        rows.iter().filter(|r| r.count > 0).map(|r| (r.shown.name.as_deref().unwrap(), r.total, r.projects.len())).collect()
    }

    #[test]
    fn a_name_shared_by_two_projects_under_two_parents_is_one_row() {
        let entries = [
            expense(1, 1, "c-00000001", 30.0, ExpenseType::Expense),
            expense(2, 2, "c-00000001", 12.0, ExpenseType::Expense),
            expense(3, 2, "Services", 20.0, ExpenseType::Expense),
            expense(4, 1, "Transport", 99.0, ExpenseType::Expense),
        ];
        let rows = OwnCategories::new(&held(), &vec![]).rows(&entries, &lens(), &GainRule::new());
        assert_eq!(figures(&rows), [("Courses", 42.0, 2), ("Enfants", 20.0, 1)]);
        assert_eq!((rows[0].shown.parent, rows[0].shown.emoji.as_str()), ("Nourriture", "🥕"));
        assert_eq!(rows.len(), 4, "a row without spending is still offered to group");
    }

    #[test]
    fn a_group_is_one_row_that_lists_its_names() {
        let own = OwnCategories::new(&held(), &vec![]);
        let groups = join(&own.names, &vec![], &["courses".into()], &["supermarche".into()]);
        let entries = [
            expense(1, 1, "c-00000001", 5.0, ExpenseType::Expense),
            expense(2, 3, "c-00000001", 50.0, ExpenseType::Expense),
            expense(3, 1, "c-00000002", 9.0, ExpenseType::Expense),
        ];
        let own = OwnCategories::new(&held(), &groups);
        let rows = own.rows(&entries, &lens(), &GainRule::new());
        assert_eq!(figures(&rows), [("Courses", 55.0, 2), ("Chat", 9.0, 1)]);
        assert_eq!(rows[0].members.iter().map(|m| (m.name.as_str(), m.total)).collect::<Vec<_>>(), [("Courses", 5.0), ("Supermarché", 50.0)]);
        assert_eq!(rows[0].shown.parent, "Shopping", "drawn in the colour of its largest parent");
        assert_eq!(own.expenses(&entries, "courses", &lens(), &GainRule::new()).len(), 2);
    }

    #[test]
    fn a_custom_category_counts_in_the_parent_it_declares_hidden_or_not() {
        let hidden = ProjectCategories::from_value(Some(&json!([
            { "id": "c-00000001", "name": "Crèche", "parent": "Services" },
            { "id": "Services", "hidden": true },
        ])));
        let lens = ChartCategories { projects: HashMap::from([(p(1), hidden)]), roll_up: true };
        let entries = [expense(1, 1, "c-00000001", 30.0, ExpenseType::Expense), expense(2, 1, "Services", 5.0, ExpenseType::Expense)];
        let slices = crate::charts::model::aggregate_by_category(&entries, &lens, &GainRule::new());
        assert_eq!(slices.iter().map(|(c, v)| (c.id.as_str(), *v)).collect::<Vec<_>>(), [("Services", 30.0), ("Autres", 5.0)]);
    }

    #[test]
    fn the_projects_of_a_row_are_cut_to_three() {
        let projects: Vec<(Uuid, f64)> = (0..20).map(|n| (p(n), 1.0)).collect();
        assert_eq!((first_projects(&projects, false).0.len(), first_projects(&projects, false).1), (3, 17));
        assert_eq!((first_projects(&projects, true).0.len(), first_projects(&projects, true).1), (20, 0));
        assert_eq!(first_projects(&projects[..2], false).1, 0);
    }

    proptest! {
        #[test]
        fn rows_hold_exactly_the_own_spending_once_and_split_by_project(
            entries in prop::collection::vec((1u128..5, 0usize..5, 1u32..9999, any::<bool>()), 0..40),
            grouped in any::<bool>(),
            ruled in any::<bool>(),
        ) {
            let ids = ["c-00000001", "c-00000002", "Services", "Transport", "c-000000ff"];
            let entries: Vec<_> = entries
                .into_iter()
                .enumerate()
                .map(|(i, (project, id, cents, gain))| {
                    expense(i as i32 + 1, project, ids[id], cents as f64 / 100.0, if gain { ExpenseType::Gain } else { ExpenseType::Expense })
                })
                .collect();
            let rule: GainRule = if ruled { (1..5).map(p).collect() } else { GainRule::new() };
            let alone = OwnCategories::new(&held(), &vec![]);
            let groups = if grouped { join(&alone.names, &vec![], &["chat".into()], &["courses".into()]) } else { vec![] };
            let own = OwnCategories::new(&held(), &groups);
            let rows = own.rows(&entries, &lens(), &rule);
            let is_own = |e: &&DecryptedExpense| lens().unrolled(e).name.is_some();
            let expected: f64 = entries.iter().filter(is_own).map(|e| spent(e, &rule)).sum();
            prop_assert!((rows.iter().map(|r| r.total).sum::<f64>() - expected).abs() < 1e-6);
            prop_assert_eq!(rows.iter().map(|r| r.count).sum::<usize>(), entries.iter().filter(is_own).filter(|e| counted(e, &rule)).count());
            for r in &rows {
                prop_assert!((r.projects.iter().map(|(_, v)| v).sum::<f64>() - r.total).abs() < 1e-6);
                prop_assert_eq!(own.expenses(&entries, &r.key, &lens(), &rule).len(), r.count);
            }
            prop_assert_eq!(&OwnCategories::new(&held(), &groups).rows(&entries, &lens(), &rule), &rows);
        }
    }
}
