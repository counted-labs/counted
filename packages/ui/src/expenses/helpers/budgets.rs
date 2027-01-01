//! The personal project's monthly budgets (designs P2, P3, R3): what each category's share of the
//! month comes to, measured against its ceiling. Everything here runs on the device.
use shared::{Budgets, ExpenseType};
use shared::time::Date;
use std::collections::{BTreeMap, HashMap};

use crate::categories::{ProjectCategories, ShownCategory};
use crate::expenses::helpers::my_spending::{in_month, month_totals, shift_month, ShareRow};
use crate::expenses::helpers::project_data::RowExpense;

/// My spending per category id in `month`: own expenses, plus counted shares in the personal
/// currency. A custom category counts for itself and for its parent; a group's share counts for the
/// parent alone, its custom categories being that group's. A share with no rate is left out, as it is
/// from the month's total.
pub fn spent_by_category(own: &[RowExpense], shares: &[ShareRow], month: Date, start: u32) -> HashMap<String, f64> {
    let mut spent: HashMap<String, f64> = HashMap::new();
    for r in own.iter().filter(|r| r.expense.expense_type == ExpenseType::Expense && !r.expense.off_budget && in_month(r.date, month, start)) {
        for (category, amount) in &r.counted {
            *spent.entry(category.parent.to_string()).or_default() += amount;
            if category.is_custom() {
                *spent.entry(category.id.clone()).or_default() += amount;
            }
        }
    }
    for s in shares.iter().filter(|s| s.counted && in_month(s.row.date, month, start)) {
        if let Some(amount) = s.converted {
            *spent.entry(s.row.category.parent.to_string()).or_default() += amount;
        }
    }
    spent
}

/// The average of the three months before `month`, shown next to each ceiling while it is set.
pub fn average_by_category(own: &[RowExpense], shares: &[ShareRow], month: Date, start: u32) -> HashMap<String, f64> {
    let mut sum: HashMap<String, f64> = HashMap::new();
    for back in 1..=3 {
        for (category, amount) in spent_by_category(own, shares, shift_month(month, -back), start) {
            *sum.entry(category).or_default() += amount;
        }
    }
    sum.into_iter().map(|(c, total)| (c, total / 3.0)).collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct BudgetLine {
    pub category: ShownCategory,
    pub spent: f64,
    pub limit: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Meter {
    Left(f64),
    /// From 80 % up to the ceiling itself, as a whole percentage.
    Near(u32),
    Over(f64),
}

impl BudgetLine {
    pub fn ratio(&self) -> f64 {
        self.spent / self.limit
    }

    pub fn meter(&self) -> Meter {
        let ratio = self.ratio();
        if ratio > 1.0 {
            Meter::Over(self.spent - self.limit)
        } else if ratio >= ALERT_RATIO {
            Meter::Near((ratio * 100.0).round() as u32)
        } else {
            Meter::Left(self.limit - self.spent)
        }
    }
}

pub const ALERT_RATIO: f64 = 0.8;

/// The month card's one bar once the month has a budget (plan personal-tracker-next.md B1): perso,
/// groupes, then what is still due, each as a percentage of the budget. `left` below zero is the
/// overspend, drawn as one full bar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MonthMeter {
    pub personal_pct: f64,
    pub groups_pct: f64,
    pub due_pct: f64,
    pub left: f64,
}

pub fn month_meter(personal: f64, groups: f64, due: f64, limit: f64) -> MonthMeter {
    let pct = |x: f64| if limit > 0.0 { (x.max(0.0) / limit * 100.0).min(100.0) } else { 0.0 };
    let personal_pct = pct(personal);
    let groups_pct = pct(groups).min(100.0 - personal_pct);
    let due_pct = pct(due).min(100.0 - personal_pct - groups_pct);
    MonthMeter { personal_pct, groups_pct, due_pct, left: limit - personal - groups - due }
}

/// One line per shown category with a ceiling, the largest ceilings first. A hidden built-in keeps
/// its ceiling stored but shows none, its expenses filing under "Autres".
pub fn budget_lines(
    budgets: &Budgets,
    custom: &BTreeMap<String, f64>,
    categories: &ProjectCategories,
    spent: &HashMap<String, f64>,
) -> Vec<BudgetLine> {
    let line = |category: ShownCategory, limit: Option<f64>| {
        let limit = limit.filter(|l| *l > 0.0)?;
        let spent = spent.get(&category.id).copied().unwrap_or(0.0);
        Some(BudgetLine { category, spent, limit })
    };
    let mut lines: Vec<BudgetLine> = categories
        .builtin_shown()
        .into_iter()
        .filter_map(|c| {
            let limit = budgets.monthly.get(&c.id).copied();
            line(c, limit)
        })
        .chain(categories.custom_shown().into_iter().filter_map(|c| {
            let limit = custom.get(&c.id).copied();
            line(c, limit)
        }))
        .collect();
    lines.sort_by(|a, b| b.limit.partial_cmp(&a.limit).unwrap_or(std::cmp::Ordering::Equal));
    lines
}

/// One row of Catégories (plan personal-tracker-next.md CAT): a category's month, with its ceiling
/// when it has one.
#[derive(Clone, Debug, PartialEq)]
pub struct CategoryLine {
    pub category: ShownCategory,
    pub spent: f64,
    pub budget: Option<BudgetLine>,
}

/// Every ceiling, largest first, then every other built-in category spent on this month, largest
/// first. A custom category without a ceiling is already in its parent.
pub fn category_lines(
    budgets: &Budgets,
    custom: &BTreeMap<String, f64>,
    categories: &ProjectCategories,
    spent: &HashMap<String, f64>,
) -> Vec<CategoryLine> {
    let ceilings = budget_lines(budgets, custom, categories, spent);
    let mut rest: Vec<CategoryLine> = categories
        .builtin_shown()
        .into_iter()
        .filter(|c| !ceilings.iter().any(|l| l.category.id == c.id))
        .filter_map(|category| {
            let spent = spent.get(&category.id).copied().filter(|s| *s > 0.0)?;
            Some(CategoryLine { category, spent, budget: None })
        })
        .collect();
    rest.sort_by(|a, b| b.spent.partial_cmp(&a.spent).unwrap_or(std::cmp::Ordering::Equal));
    ceilings
        .into_iter()
        .map(|line| CategoryLine { category: line.category.clone(), spent: line.spent, budget: Some(line) })
        .chain(rest)
        .collect()
}

/// The threshold an added amount crosses, if any: the ceiling outranks the 80 % mark.
pub fn crossed(spent: f64, added: f64, limit: f64) -> Option<Meter> {
    if limit <= 0.0 || added <= 0.0 {
        return None;
    }
    let after = BudgetLine { category: ShownCategory::builtin(crate::categories::custom::OTHER), spent: spent + added, limit };
    match after.meter() {
        Meter::Over(by) if spent <= limit => Some(Meter::Over(by)),
        Meter::Near(pct) if spent < limit * ALERT_RATIO => Some(Meter::Near(pct)),
        _ => None,
    }
}

/// B4: what a sync of the groups took past 80 % or past a ceiling, the ceiling crossed first, then a
/// category before the month's budget (`total` is its limit, spent before and after). One per sync.
pub fn sync_crossing(before: &[BudgetLine], after: &[BudgetLine], total: Option<(f64, f64, f64)>) -> Option<(Option<ShownCategory>, Meter)> {
    let lines = after.iter().filter_map(|a| {
        let was = before.iter().find(|b| b.category.id == a.category.id).map_or(a.spent, |b| b.spent);
        crossed(was, a.spent - was, a.limit).map(|m| (Some(a.category.clone()), m))
    });
    let month = total.and_then(|(limit, was, now)| crossed(was, now - was, limit)).map(|m| (None, m));
    lines.chain(month).min_by_key(|(_, m)| !matches!(m, Meter::Over(_)))
}

/// One month the carry adds up (F5): what the budget measured, and what it leaves to the next.
#[derive(Clone, Debug, PartialEq)]
pub struct CarriedMonth {
    pub month: Date,
    pub spent: f64,
    pub carried: f64,
}

/// The first month the server holds a rate table for (0b): a carry never starts before it.
const FIRST_RATES: (i32, u32) = (2026, 9);

/// Every month from `from` to the one before `month` with a budget of its own, recomputed from the
/// rows as they are now: a late share or an edit moves its month's line, never a stored close. An
/// overspend carries too.
pub fn carried_months(own: &[RowExpense], shares: &[ShareRow], totals: &[shared::DatedBudget], from: Option<Date>, month: Date, start: u32) -> Vec<CarriedMonth> {
    let Some(from) = from else { return Vec::new() };
    let first = Date::from_ymd_opt(FIRST_RATES.0, FIRST_RATES.1, 1).unwrap_or(from);
    let mut m = from.max(first);
    let mut out = Vec::new();
    while m < month {
        if let Some(budget) = shared::budget_total_in(totals, m) {
            let spent = month_totals(own, shares, m, start).in_budget();
            out.push(CarriedMonth { month: m, spent, carried: budget - spent });
        }
        let next = shift_month(m, 1);
        if next <= m {
            break;
        }
        m = next;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_fixtures::{make_expense, test_key};
    use crate::decrypted::decrypt_expense;

    fn own_rows(rows: &[(i32, &str, f64, &str)]) -> Vec<RowExpense> {
        let k = test_key();
        rows.iter()
            .map(|(id, name, amount, date)| RowExpense::from(decrypt_expense(&k, &crate::ids::Directory::build(), &make_expense(&k, *id, name, *amount, ExpenseType::Expense, date)).unwrap()))
            .collect()
    }

    fn budget(from: &str, amount: f64) -> shared::DatedBudget {
        shared::DatedBudget { from: from.to_string(), amount }
    }

    /// The mock-up: November spent 1 158 of 1 200, so December starts 42 richer.
    #[test]
    fn a_month_carries_what_its_budget_left_and_an_overspend_carries_too() {
        let own = own_rows(&[(1, "Courses", 1158.0, "2026-11-10"), (2, "Courses", 1250.0, "2026-12-08")]);
        let totals = [budget("2026-10", 1200.0)];
        let carried = carried_months(&own, &[], &totals, Some(day("2026-11-01")), day("2027-01-01"), 1);
        assert_eq!(carried, vec![
            CarriedMonth { month: day("2026-11-01"), spent: 1158.0, carried: 42.0 },
            CarriedMonth { month: day("2026-12-01"), spent: 1250.0, carried: -50.0 },
        ]);
        assert!(carried_months(&own, &[], &totals, None, day("2027-01-01"), 1).is_empty(), "off, nothing carries");
        assert!(carried_months(&own, &[], &totals, Some(day("2027-01-01")), day("2027-01-01"), 1).is_empty(), "the month switched on carries into the next");
    }

    #[test]
    fn a_budget_edit_in_january_leaves_december_s_carry() {
        let own = own_rows(&[(1, "Courses", 900.0, "2026-12-10")]);
        let before = [budget("2026-12", 1000.0)];
        let after = [budget("2026-12", 1000.0), budget("2027-01", 600.0)];
        let carry = |totals: &[shared::DatedBudget]| carried_months(&own, &[], totals, Some(day("2026-12-01")), day("2027-01-01"), 1);
        assert_eq!(carry(&before), carry(&after));
    }

    #[test]
    fn hors_budget_leaves_the_carry_and_the_month_s_spending_keeps_it() {
        let mut own = own_rows(&[(1, "Courses", 300.0, "2026-12-10"), (2, "Ordinateur", 1299.0, "2026-12-12")]);
        own[1].expense.off_budget = true;
        let carried = carried_months(&own, &[], &[budget("2026-12", 1000.0)], Some(day("2026-12-01")), day("2027-01-01"), 1);
        assert_eq!(carried[0].carried, 700.0);
        assert_eq!(month_totals(&own, &[], day("2026-12-01"), 1).spent(), 1599.0);
    }

    #[test]
    fn a_carry_never_starts_before_the_first_rate_table_nor_loops_on_a_far_date() {
        let own = own_rows(&[(1, "Courses", 10.0, "2026-08-10")]);
        let totals = [budget("2000-01", 100.0)];
        let carried = carried_months(&own, &[], &totals, Some(day("0001-01-01")), day("2026-11-01"), 1);
        assert_eq!(carried.iter().map(|c| c.month).collect::<Vec<_>>(), vec![day("2026-09-01"), day("2026-10-01")]);
    }

    mod sync_order {
        use super::*;
        use proptest::prelude::*;

        proptest! {
            #![proptest_config(ProptestConfig::with_cases(64))]
            /// Rows land in any order, across devices and syncs: the carry is one number.
            #[test]
            fn any_order_of_the_rows_gives_one_carry(order in Just((0..12usize).collect::<Vec<_>>()).prop_shuffle(), start in 1u32..=31) {
                let dates = ["2026-10-03", "2026-10-28", "2026-11-01", "2026-11-15", "2026-11-30", "2026-12-01", "2026-12-24", "2026-12-25", "2027-01-02", "2026-10-31", "2026-11-24", "2026-12-31"];
                let rows: Vec<(i32, &str, f64, &str)> = (0..12).map(|i| (i as i32 + 1, "x", 10.0 + i as f64 * 7.5, dates[i])).collect();
                let mut own = own_rows(&rows);
                own[3].expense.off_budget = true;
                let totals = [budget("2026-10", 120.0), budget("2026-12", 90.0)];
                let carry = |own: &[RowExpense]| carried_months(own, &[], &totals, Some(day("2026-10-01")), day("2027-02-01"), start);
                let reference = carry(&own);
                let shuffled: Vec<RowExpense> = order.iter().map(|i| own[*i].clone()).collect();
                prop_assert_eq!(carry(&shuffled), reference);
            }
        }
    }

    /// The mock-up's card (plan personal-tracker-next.md B1): 512 perso, 276 groupes, 30 due against
    /// 1 200 leave 382; R1's 868 + 372 against 1 200 is 40 over, the bar full.
    #[test]
    fn the_month_meter_leaves_the_budget_less_spent_and_due_and_never_overflows() {
        let m = month_meter(512.0, 276.0, 30.0, 1200.0);
        assert!((m.left - 382.0).abs() < 1e-9);
        assert!((m.personal_pct - 42.666).abs() < 0.01 && (m.groups_pct - 23.0).abs() < 1e-9 && (m.due_pct - 2.5).abs() < 1e-9);

        let over = month_meter(868.0, 372.0, 0.0, 1200.0);
        assert!((over.left + 40.0).abs() < 1e-9);
        assert!((over.personal_pct + over.groups_pct + over.due_pct - 100.0).abs() < 1e-9);
    }

    fn day(s: &str) -> Date {
        Date::parse_ymd(s).unwrap()
    }

    fn line(id: &'static str, spent: f64, limit: f64) -> BudgetLine {
        BudgetLine { category: ShownCategory::builtin(id), spent, limit }
    }

    #[test]
    fn a_sync_names_the_ceiling_it_crossed_first_and_nothing_already_crossed() {
        let before = [line("Nourriture", 70.0, 100.0), line("Loisirs", 40.0, 50.0), line("Transport", 10.0, 100.0)];
        let after = [line("Nourriture", 85.0, 100.0), line("Loisirs", 55.0, 50.0), line("Transport", 10.0, 100.0)];
        let (category, meter) = sync_crossing(&before, &after, None).unwrap();
        assert_eq!(category.map(|c| c.id), Some("Loisirs".to_string()));
        assert!(matches!(meter, Meter::Over(_)));

        let near = [line("Nourriture", 85.0, 100.0), line("Loisirs", 45.0, 50.0), line("Transport", 10.0, 100.0)];
        assert_eq!(sync_crossing(&before, &near, None).map(|(c, _)| c.map(|c| c.id)), Some(Some("Nourriture".to_string())));
        assert_eq!(sync_crossing(&near, &near, None), None, "already past 80 % before the sync");
        assert_eq!(sync_crossing(&[], &near, None), None, "a ceiling set since says nothing");
    }

    #[test]
    fn a_sync_that_crosses_only_the_month_budget_names_the_month() {
        let same = [line("Nourriture", 10.0, 100.0)];
        assert_eq!(sync_crossing(&same, &same, Some((1000.0, 700.0, 850.0))).map(|(c, m)| (c, matches!(m, Meter::Near(85)))), Some((None, true)));
        assert_eq!(sync_crossing(&same, &same, Some((1000.0, 850.0, 900.0))), None);
    }

    fn own(id: i32, name: &str, amount: f64, kind: ExpenseType, date: &str) -> RowExpense {
        let k = test_key();
        RowExpense::from(decrypt_expense(&k, &crate::ids::Directory::build(), &make_expense(&k, id, name, amount, kind, date)).unwrap())
    }

    fn share(id: i32, name: &str, converted: Option<f64>, counted: bool, date: &str) -> ShareRow {
        ShareRow {
            row: own(id, name, 100.0, ExpenseType::Expense, date),
            project_id: uuid::Uuid::nil(),
            group: "Corsica".to_string(),
            currency: "EUR".to_string(),
            share: 25.0,
            converted,
            payer: None,
            counted,
        }
    }

    #[test]
    fn a_category_adds_own_expenses_and_counted_converted_shares() {
        let rows = [
            own(1, "Courses", 40.0, ExpenseType::Expense, "2026-10-02"),
            own(2, "Salaire", 2000.0, ExpenseType::Gain, "2026-10-01"),
            own(3, "Courses", 60.0, ExpenseType::Expense, "2026-09-30"),
        ];
        let shares = [
            share(10, "Courses", Some(25.0), true, "2026-10-05"),
            share(11, "Courses", Some(30.0), false, "2026-10-05"),
            share(12, "Courses", None, true, "2026-10-05"),
        ];
        let spent = spent_by_category(&rows, &shares, day("2026-10-01"), 1);
        assert_eq!(spent.get("Nourriture"), Some(&65.0));
        assert_eq!(spent.len(), 1, "a gain is not spending");
    }

    #[test]
    fn the_average_covers_the_three_months_before() {
        let rows = [
            own(1, "Taxi", 30.0, ExpenseType::Expense, "2026-09-10"),
            own(2, "Taxi", 60.0, ExpenseType::Expense, "2026-07-10"),
            own(3, "Taxi", 300.0, ExpenseType::Expense, "2026-06-10"),
            own(4, "Taxi", 900.0, ExpenseType::Expense, "2026-10-10"),
        ];
        let avg = average_by_category(&rows, &[], day("2026-10-01"), 1);
        assert_eq!(avg.get("Transport"), Some(&30.0));
    }

    #[test]
    fn the_meter_leaves_warns_then_overflows() {
        let line = |spent| BudgetLine { category: ShownCategory::builtin("Nourriture"), spent, limit: 400.0 };
        assert_eq!(line(312.0).meter(), Meter::Left(88.0));
        assert_eq!(line(380.0).meter(), Meter::Near(95));
        assert_eq!(line(400.0).meter(), Meter::Near(100));
        assert_eq!(line(422.0).meter(), Meter::Over(22.0));
    }

    #[test]
    fn lines_follow_the_set_ceilings_largest_first() {
        let budgets = Budgets {
            monthly: [("Loisirs", 120.0), ("Hébergement", 550.0), ("Nourriture", 400.0), ("Transport", 0.0), ("Inconnue", 50.0)]
                .into_iter()
                .map(|(c, l)| (c.to_string(), l))
                .collect(),
            alert: true,
        };
        let spent = HashMap::from([("Loisirs".to_string(), 142.0)]);
        let lines = budget_lines(&budgets, &BTreeMap::new(), &ProjectCategories::default(), &spent);
        let got: Vec<(&str, f64)> = lines.iter().map(|l| (l.category.id.as_str(), l.spent)).collect();
        assert_eq!(got, vec![("Hébergement", 0.0), ("Nourriture", 0.0), ("Loisirs", 142.0)]);
    }

    /// Plan personal-tracker-next.md CAT: the month's 788 € is on the page, not only what has a ceiling.
    #[test]
    fn categories_list_the_ceilings_then_every_other_category_spent_on() {
        let budgets = Budgets {
            monthly: [("Nourriture", 400.0), ("Loisirs", 150.0)].into_iter().map(|(c, l)| (c.to_string(), l)).collect(),
            alert: true,
        };
        let spent: HashMap<String, f64> =
            [("Nourriture", 336.0), ("Loisirs", 96.0), ("Services", 34.0), ("Shopping", 112.0), ("Transport", 0.0)]
                .into_iter()
                .map(|(c, s)| (c.to_string(), s))
                .collect();

        let lines = category_lines(&budgets, &BTreeMap::new(), &ProjectCategories::default(), &spent);

        let got: Vec<(&str, f64, Option<f64>)> = lines.iter().map(|l| (l.category.id.as_str(), l.spent, l.budget.as_ref().map(|b| b.limit))).collect();
        assert_eq!(got, vec![
            ("Nourriture", 336.0, Some(400.0)),
            ("Loisirs", 96.0, Some(150.0)),
            ("Shopping", 112.0, None),
            ("Services", 34.0, None),
        ]);
    }

    #[test]
    fn a_custom_category_has_its_own_line_and_counts_in_its_parent() {
        let list = serde_json::json!([
            { "id": "c-0000000a", "name": "Bio", "parent": "Nourriture" },
            { "id": "c-0000000b", "parent": "Nourriture", "deleted": true },
            { "id": "Loisirs", "hidden": true },
        ]);
        let categories = ProjectCategories::from_value(Some(&list));
        let k = test_key();
        let row = |id, name: &str, category: &str| {
            RowExpense::new(decrypt_expense(&k, &crate::ids::Directory::build(), &crate::common::test_fixtures::make_expense_with_category(&k, id, name, category)).unwrap(), &categories)
        };
        let own = [row(1, "Biocoop", "c-0000000a"), row(2, "Pizza", "Nourriture"), row(3, "Old", "c-0000000b"), row(4, "Cinema", "Loisirs")];
        let spent = spent_by_category(&own, &[], day("2025-01-01"), 1);
        assert_eq!(spent.get("Nourriture"), Some(&30.0));
        assert_eq!(spent.get("c-0000000a"), Some(&10.0));
        assert_eq!(spent.get("Autres"), Some(&10.0));
        let budgets = Budgets { monthly: [("Nourriture".to_string(), 100.0), ("Loisirs".to_string(), 50.0)].into(), alert: false };
        let custom = BTreeMap::from([("c-0000000a".to_string(), 40.0), ("c-0000000b".to_string(), 9.0)]);
        let lines = budget_lines(&budgets, &custom, &categories, &spent);
        let got: Vec<(&str, f64, f64)> = lines.iter().map(|l| (l.category.id.as_str(), l.spent, l.limit)).collect();
        assert_eq!(got, vec![("Nourriture", 30.0, 100.0), ("c-0000000a", 10.0, 40.0)]);
    }

    #[test]
    fn only_the_crossing_itself_warns() {
        assert_eq!(crossed(300.0, 30.0, 400.0), Some(Meter::Near(83)));
        assert_eq!(crossed(330.0, 10.0, 400.0), None, "already past 80 %");
        assert_eq!(crossed(390.0, 20.0, 400.0), Some(Meter::Over(10.0)));
        assert_eq!(crossed(300.0, 200.0, 400.0), Some(Meter::Over(100.0)), "both at once: the ceiling wins");
        assert_eq!(crossed(410.0, 5.0, 400.0), None, "already over");
        assert_eq!(crossed(0.0, 50.0, 0.0), None);
    }
}
