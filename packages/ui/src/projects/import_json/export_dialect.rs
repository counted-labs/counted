//! Counted's own JSON export (`expenses/helpers/export.rs::to_json`) read back as a copy of the
//! project: the same text and currency rules as the import format, its own shape.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing, clippy::panic)]

use super::json::Json;
use super::money;
use super::plan::{
    check_file_total, check_keys, date, echo, is_known_currency, join, people, text, Conversion, Dialect, Field, ImportPlan,
    Place, PlannedEntry, ProblemKind, Problems, Refusal, MAX_ENTRIES, MAX_PEOPLE,
};
use crate::categories::CHART_CATEGORIES;
use crate::common::text_rules::TextKind;
use shared::{convert_to_project, is_valid_amount, is_valid_rate, to_cents, ExpenseType};
use std::collections::HashMap;

const MAX_PAYMENTS: usize = 100_000;
const MAX_LONG_TEXT: usize = 2000;

type Shares = Vec<(usize, i64)>;

fn get<'a>(obj: &'a [(String, Json)], key: &str) -> Option<&'a Json> {
    obj.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

fn present<'a>(obj: &'a [(String, Json)], key: &str) -> Option<&'a Json> {
    get(obj, key).filter(|v| **v != Json::Null)
}

fn only_id(obj: &[(String, Json)]) -> bool {
    obj.len() == 1 && get(obj, "id").is_some()
}

fn int(value: Option<&Json>) -> Option<i64> {
    match value {
        Some(Json::Num(n)) if n.fract() == 0.0 && n.abs() < 9e15 => Some(*n as i64),
        _ => None,
    }
}

/// An amount of the export: any valid amount but zero, with at most two decimals; a negative one is
/// a legacy row.
fn signed_cents(value: Option<&Json>) -> Option<i64> {
    match value {
        Some(Json::Num(a)) if is_valid_amount(*a) => {
            let cents = to_cents(*a);
            (cents != 0 && cents as f64 / 100.0 == *a).then_some(cents)
        }
        _ => None,
    }
}

pub fn plan(top: &[(String, Json)]) -> Result<ImportPlan, Refusal> {
    let mut problems = Problems::default();
    check_keys(top, &["project", "users", "expenses", "payments"], None, "", &mut problems);

    let (mut name, mut currency, mut description) = (None, None, None);
    match get(top, "project") {
        Some(Json::Obj(p)) if only_id(p) => problems.push(None, "project", Some(Field::Project), ProblemKind::RowUnreadable),
        Some(Json::Obj(p)) => {
            check_keys(p, &["id", "name", "description", "currency", "status", "created_at"], None, "project", &mut problems);
            match get(p, "name") {
                Some(v) => name = text(v, TextKind::Name, MAX_LONG_TEXT, None, "project.name", Field::Project, &mut problems),
                None => problems.push(None, "project", Some(Field::Project), ProblemKind::MissingField("name")),
            }
            match get(p, "currency") {
                Some(Json::Str(c)) if is_known_currency(c) => currency = Some(c.clone()),
                Some(Json::Str(c)) => problems.push(None, "project.currency", Some(Field::Currency), ProblemKind::UnknownCurrency(echo(c))),
                _ => problems.push(None, "project", Some(Field::Project), ProblemKind::MissingField("currency")),
            }
            if let Some(v) = present(p, "description") {
                description = text(v, TextKind::Note, MAX_LONG_TEXT, None, "project.description", Field::Description, &mut problems);
            }
        }
        _ => problems.push(None, "project", Some(Field::Project), ProblemKind::WrongShape),
    }

    let mut user_ids: Vec<i64> = Vec::new();
    let mut removed: Vec<bool> = Vec::new();
    let mut removed_unknown = false;
    let names: Vec<(String, Option<String>)> = match get(top, "users") {
        Some(Json::Arr(list)) if list.is_empty() => {
            problems.push(None, "users", Some(Field::Participants), ProblemKind::NoPeople);
            Vec::new()
        }
        Some(Json::Arr(list)) if list.len() > MAX_PEOPLE => {
            problems.push(None, "users", Some(Field::Participants), ProblemKind::TooManyPeople(list.len()));
            Vec::new()
        }
        Some(Json::Arr(list)) => {
            let mut out = Vec::new();
            for (i, u) in list.iter().enumerate() {
                let path = format!("users[{i}]");
                let Json::Obj(user) = u else {
                    problems.push(None, path, Some(Field::Participants), ProblemKind::WrongShape);
                    continue;
                };
                if only_id(user) {
                    problems.push(None, path, Some(Field::Participants), ProblemKind::RowUnreadable);
                    continue;
                }
                check_keys(user, &["id", "name", "removed"], None, &path, &mut problems);
                let Some(id) = int(get(user, "id")).filter(|id| !user_ids.contains(id)) else {
                    problems.push(None, path, Some(Field::Participants), ProblemKind::WrongShape);
                    continue;
                };
                user_ids.push(id);
                match get(user, "removed") {
                    Some(Json::Bool(r)) => removed.push(*r),
                    _ => {
                        removed.push(false);
                        removed_unknown = true;
                    }
                }
                let name = get(user, "name").and_then(|v| text(v, TextKind::Name, MAX_LONG_TEXT, None, &join(&path, "name"), Field::Participants, &mut problems));
                out.push((path, name));
            }
            out
        }
        _ => {
            problems.push(None, "users", Some(Field::Participants), ProblemKind::WrongShape);
            Vec::new()
        }
    };
    let people = people(names.into_iter(), &mut problems);
    let index_of = |id: i64| user_ids.iter().position(|u| *u == id);

    let mut shares: HashMap<i64, (Shares, Shares)> = HashMap::new();
    match get(top, "payments") {
        Some(Json::Arr(list)) if list.len() > MAX_PAYMENTS => problems.push(None, "payments", None, ProblemKind::TooManyEntries(list.len())),
        Some(Json::Arr(list)) => {
            for (i, p) in list.iter().enumerate() {
                let path = format!("payments[{i}]");
                let Json::Obj(row) = p else {
                    problems.push(None, path, None, ProblemKind::WrongShape);
                    continue;
                };
                check_keys(row, &["id", "expense_id", "user_id", "is_debt", "amount"], None, &path, &mut problems);
                let (Some(expense), Some(who), Some(Json::Bool(is_debt)), Some(cents)) = (
                    int(get(row, "expense_id")),
                    int(get(row, "user_id")).and_then(index_of),
                    get(row, "is_debt"),
                    signed_cents(get(row, "amount")),
                ) else {
                    problems.push(None, path, None, ProblemKind::WrongShape);
                    continue;
                };
                let entry = shares.entry(expense).or_default();
                let side = if *is_debt { &mut entry.1 } else { &mut entry.0 };
                if side.iter().any(|(w, _)| *w == who) {
                    let n = people.names.get(who).map(|n| echo(n)).unwrap_or_default();
                    problems.push(None, path, Some(if *is_debt { Field::Split } else { Field::PaidBy }), ProblemKind::AppearsTwice(n));
                    continue;
                }
                side.push((who, cents));
            }
        }
        _ => problems.push(None, "payments", None, ProblemKind::WrongShape),
    }

    let mut entries = Vec::new();
    let mut inferred = 0;
    let mut legacy = 0;
    let mut adjusted_count = 0;
    match get(top, "expenses") {
        Some(Json::Arr(list)) if list.len() > MAX_ENTRIES => problems.push(None, "expenses", None, ProblemKind::TooManyEntries(list.len())),
        Some(Json::Arr(list)) => {
            for (i, e) in list.iter().enumerate() {
                let path = format!("expenses[{i}]");
                let Json::Obj(row) = e else {
                    problems.push(Some(&Place { number: i.saturating_add(1), name: None }), path, None, ProblemKind::WrongShape);
                    continue;
                };
                let place = Place {
                    number: i.saturating_add(1),
                    name: match get(row, "name") {
                        Some(Json::Str(n)) => Some(echo(n.trim())),
                        _ => None,
                    },
                };
                if only_id(row) {
                    problems.push(Some(&place), path, None, ProblemKind::RowUnreadable);
                    continue;
                }
                check_keys(
                    row,
                    &["id", "name", "description", "amount", "type", "date", "category", "source_amount", "source_currency", "rate", "recurring_id", "estimate", "created_at"],
                    Some(&place),
                    &path,
                    &mut problems,
                );
                let name = get(row, "name").and_then(|v| text(v, TextKind::Name, MAX_LONG_TEXT, Some(&place), &join(&path, "name"), Field::Name, &mut problems));
                let day = get(row, "date").and_then(|v| date(v, Some(&place), &join(&path, "date"), &mut problems));
                let kind = match get(row, "type") {
                    Some(Json::Str(t)) if t == "Expense" => Some(ExpenseType::Expense),
                    Some(Json::Str(t)) if t == "Transfer" => Some(ExpenseType::Transfer),
                    Some(Json::Str(t)) if t == "Gain" => Some(ExpenseType::Gain),
                    Some(Json::Str(t)) => {
                        problems.push(Some(&place), join(&path, "type"), Some(Field::Type), ProblemKind::UnknownType(echo(t)));
                        None
                    }
                    _ => {
                        problems.push(Some(&place), join(&path, "type"), Some(Field::Type), ProblemKind::WrongShape);
                        None
                    }
                };
                let total = signed_cents(get(row, "amount"));
                if total.is_none() {
                    problems.push(Some(&place), join(&path, "amount"), Some(Field::Amount), ProblemKind::NotPositive);
                }
                let description = match present(row, "description") {
                    None => Some(None),
                    Some(v) => text(v, TextKind::Note, MAX_LONG_TEXT, Some(&place), &join(&path, "description"), Field::Description, &mut problems).map(Some),
                };
                let category = match present(row, "category") {
                    Some(Json::Str(c)) => CHART_CATEGORIES.iter().find(|k| **k == c.as_str()).copied(),
                    _ => None,
                };
                let estimate = matches!(get(row, "estimate"), Some(Json::Bool(true)));
                let conversion = match (present(row, "source_amount"), present(row, "source_currency"), present(row, "rate")) {
                    (None, None, None) => Some(None),
                    (Some(Json::Num(src)), Some(Json::Str(code)), Some(Json::Num(rate)))
                        if is_valid_amount(*src) && is_known_currency(code) && is_valid_rate(*rate)
                            && total.is_some_and(|t| to_cents(convert_to_project(*src, *rate)) == t) =>
                    {
                        Some(Some(Conversion { source_amount: *src, source_currency: code.clone(), rate: *rate }))
                    }
                    _ => {
                        problems.push(Some(&place), &path, Some(Field::Rate), ProblemKind::ConversionMismatch);
                        None
                    }
                };
                let id = int(get(row, "id"));
                let (payers, debtors) = id.and_then(|id| shares.remove(&id)).unwrap_or_default();

                let (Some(name), Some(day), Some(kind), Some(total), Some(description), Some(conversion)) =
                    (name, day, kind, total, description, conversion)
                else {
                    continue;
                };
                let mut payers = payers;
                let mut debtors = debtors;
                let mut adjusted = false;
                let mut sums_hold = true;
                for (side, field) in [(&mut payers, Field::PaidBy), (&mut debtors, Field::Split)] {
                    let mut cents: Vec<i64> = side.iter().map(|(_, c)| *c).collect();
                    let before = cents.clone();
                    if side.is_empty() || !money::absorb_gap(total, &mut cents) {
                        let found = money::sum(before.iter().copied()).unwrap_or(0);
                        problems.push(Some(&place), &path, Some(field), ProblemKind::SumMismatch { total: found, expected: total });
                        sums_hold = false;
                        continue;
                    }
                    adjusted |= before != cents;
                    for (share, c) in side.iter_mut().zip(cents) {
                        share.1 = c;
                    }
                }
                if !sums_hold {
                    continue;
                }
                adjusted_count += usize::from(adjusted);
                legacy += usize::from(total < 0);
                inferred += usize::from(category.is_none());
                entries.push(PlannedEntry {
                    name,
                    date: day,
                    kind,
                    total_cents: total,
                    payers,
                    debtors,
                    category,
                    description,
                    conversion,
                    estimate,
                });
            }
        }
        _ => problems.push(None, "expenses", None, ProblemKind::WrongShape),
    }
    check_file_total(&entries, &mut problems);

    match (problems.count(), name, currency) {
        (0, Some(name), Some(currency)) => Ok(ImportPlan {
            dialect: Dialect::CountedExport,
            name,
            currency,
            description,
            participants: people.names,
            removed,
            entries,
            cents_adjusted: adjusted_count,
            inferred_categories: inferred,
            legacy_negatives: legacy,
            removed_unknown,
        }),
        _ => Err(problems.into_refusal()),
    }
}
