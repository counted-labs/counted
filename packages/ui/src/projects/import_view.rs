//! What the import sheets show of a plan or a refusal (docs/research/json-import-mockups.html R2-R5).

use shared::ExpenseType;

use crate::projects::import_json::{balances, Field, ImportPlan, Problem, ProblemKind, Refusal, PROBLEMS_MARKER};
use crate::tid;

/// The copied problem list holds at most this many characters taken from the file (security I10).
const COPIED_FILE_CHARS: usize = 2000;

#[derive(Debug, Clone, PartialEq)]
pub struct KindTotal {
    pub kind: ExpenseType,
    pub count: usize,
    pub cents: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub kinds: Vec<KindTotal>,
    pub first_date: Option<String>,
    pub last_date: Option<String>,
    pub balances: Vec<(String, i64)>,
    pub converted: Vec<String>,
}

pub fn summary(plan: &ImportPlan) -> Summary {
    let mut kinds: Vec<KindTotal> = Vec::new();
    for kind in [ExpenseType::Expense, ExpenseType::Transfer, ExpenseType::Gain] {
        let (count, cents) = plan.entries.iter().filter(|e| e.kind == kind).fold((0, 0), |(n, c), e| (n + 1, c + e.total_cents));
        if count > 0 {
            kinds.push(KindTotal { kind, count, cents });
        }
    }
    let mut converted: Vec<String> = plan.entries.iter().filter_map(|e| e.conversion.as_ref().map(|c| c.source_currency.clone())).collect();
    converted.sort();
    converted.dedup();
    Summary {
        kinds,
        first_date: plan.entries.iter().map(|e| e.date.clone()).min(),
        last_date: plan.entries.iter().map(|e| e.date.clone()).max(),
        balances: plan.participants.iter().cloned().zip(balances(plan)).collect(),
        converted,
    }
}

fn field_label(field: Field) -> String {
    match field {
        Field::Project => tid!("import-field-project"),
        Field::Participants => tid!("import-field-participants"),
        Field::Name => tid!("import-field-name"),
        Field::Date => tid!("import-field-date"),
        Field::Amount => tid!("import-field-amount"),
        Field::PaidBy => tid!("import-field-paid-by"),
        Field::Split => tid!("import-field-split"),
        Field::Type => tid!("import-field-type"),
        Field::Currency => tid!("import-field-currency"),
        Field::Rate => tid!("import-field-rate"),
        Field::Category => tid!("import-field-category"),
        Field::Description => tid!("import-field-description"),
    }
}

fn plain_number(cents: i64) -> String {
    crate::common::amount(cents as f64 / 100.0, "")
}

fn kind_message(kind: &ProblemKind, field: Option<Field>) -> String {
    match kind {
        ProblemKind::UnknownField(Some(key)) => tid!("import-problem-unknown-field", key: key.as_str()),
        ProblemKind::UnknownField(None) => tid!("import-problem-unknown-field-unnamed"),
        ProblemKind::MissingField(key) => tid!("import-problem-missing-field", key: *key),
        ProblemKind::NullField(key) => tid!("import-problem-null-field", key: *key),
        ProblemKind::DuplicateKey(key) => tid!("import-problem-duplicate-key", key: key.as_str()),
        ProblemKind::WrongShape => match field {
            Some(Field::PaidBy) => tid!("import-problem-shape-paid-by"),
            Some(Field::Split) => tid!("import-problem-shape-split"),
            Some(Field::Amount) => tid!("import-problem-not-positive"),
            _ => tid!("import-problem-wrong-shape"),
        },
        ProblemKind::NotAParticipant(name) => tid!("import-problem-not-a-participant", name: name.as_str()),
        ProblemKind::AppearsTwice(name) => tid!("import-problem-appears-twice", name: name.as_str()),
        ProblemKind::Twins(a, b) => tid!("import-problem-twins", first: a.as_str(), second: b.as_str()),
        ProblemKind::Hidden(c) => tid!("import-problem-hidden", char: c.as_str()),
        ProblemKind::TooManyMarks => tid!("import-problem-too-many-marks"),
        ProblemKind::Empty => tid!("import-problem-empty"),
        ProblemKind::TooLong(max) => tid!("import-problem-too-long", max: *max as i64),
        ProblemKind::NotPositive => tid!("import-problem-not-positive"),
        ProblemKind::AmountOutOfRange => tid!("import-problem-amount-out-of-range"),
        ProblemKind::TooManyDecimals => tid!("import-problem-too-many-decimals"),
        ProblemKind::BadDate(value) => tid!("import-problem-bad-date", value: value.as_str()),
        ProblemKind::DateOutOfRange(value) => tid!("import-problem-date-out-of-range", value: value.as_str()),
        ProblemKind::SumMismatch { total, expected } => {
            tid!("import-problem-sum-mismatch", total: plain_number(*total), expected: plain_number(*expected))
        }
        ProblemKind::BadParts => tid!("import-problem-bad-parts"),
        ProblemKind::TransferNeedsSplit => tid!("import-problem-transfer-needs-split"),
        ProblemKind::SendsAndReceives(name) => tid!("import-problem-sends-and-receives", name: name.as_str()),
        ProblemKind::CurrencyNeedsRate => tid!("import-problem-currency-needs-rate"),
        ProblemKind::SameCurrency(code) => tid!("import-problem-same-currency", code: code.as_str()),
        ProblemKind::UnknownCurrency(code) => tid!("import-problem-unknown-currency", code: code.as_str()),
        ProblemKind::BadRate => tid!("import-problem-bad-rate"),
        ProblemKind::ConvertedOutOfRange => tid!("import-problem-converted-out-of-range"),
        ProblemKind::ConversionMismatch => tid!("import-problem-conversion-mismatch"),
        ProblemKind::UnknownCategory(id) => tid!("import-problem-unknown-category", id: id.as_str()),
        ProblemKind::UnknownType(value) => tid!("import-problem-unknown-type", value: value.as_str()),
        ProblemKind::TooManyEntries(count) => tid!("import-problem-too-many-entries", count: *count as i64),
        ProblemKind::TooManyPeople(count) => tid!("import-problem-too-many-people", count: *count as i64),
        ProblemKind::NoPeople => tid!("import-problem-no-people"),
        ProblemKind::FileTotalTooLarge => tid!("import-problem-file-total"),
        ProblemKind::RowUnreadable => tid!("import-problem-row-unreadable"),
    }
}

/// "Entry 4 "Pizza"", or `None` for a problem outside the entries.
pub fn problem_heading(problem: &Problem) -> Option<String> {
    let place = problem.place.as_ref()?;
    Some(match &place.name {
        Some(name) => tid!("import-entry-named", number: place.number as i64, name: name.as_str()),
        None => tid!("import-entry", number: place.number as i64),
    })
}

/// "Paid by: "Bobb" is not a participant".
pub fn problem_message(problem: &Problem) -> String {
    let message = kind_message(&problem.kind, problem.field);
    match problem.field {
        Some(field) => tid!("import-field-line", field: field_label(field), message: message),
        None => message,
    }
}

fn from_the_file(problem: &Problem) -> usize {
    let echoed = match &problem.kind {
        ProblemKind::UnknownField(Some(s))
        | ProblemKind::DuplicateKey(s)
        | ProblemKind::NotAParticipant(s)
        | ProblemKind::AppearsTwice(s)
        | ProblemKind::Hidden(s)
        | ProblemKind::BadDate(s)
        | ProblemKind::DateOutOfRange(s)
        | ProblemKind::SendsAndReceives(s)
        | ProblemKind::SameCurrency(s)
        | ProblemKind::UnknownCurrency(s)
        | ProblemKind::UnknownCategory(s)
        | ProblemKind::UnknownType(s) => s.chars().count(),
        ProblemKind::Twins(a, b) => a.chars().count() + b.chars().count(),
        _ => 0,
    };
    let name = problem.place.as_ref().and_then(|p| p.name.as_ref()).map_or(0, |n| n.chars().count());
    echoed + name + problem.path.chars().count()
}

fn without_isolation(s: String) -> String {
    s.replace(['\u{2068}', '\u{2069}'], "")
}

/// The list "Copy the problems" puts on the clipboard: a fixed first line, then each problem with
/// its place in the file first, stopping before the characters taken from the file pass the budget.
pub fn problems_text(shown: &[Problem], total: usize) -> String {
    let mut lines = vec![PROBLEMS_MARKER.to_string()];
    let mut budget = COPIED_FILE_CHARS;
    let mut listed = 0;
    for problem in shown {
        let cost = from_the_file(problem);
        if cost > budget {
            break;
        }
        budget -= cost;
        listed += 1;
        let line = match problem_heading(problem) {
            Some(heading) => format!("{}: {heading} - {}", problem.path, problem_message(problem)),
            None => format!("{}: {}", problem.path, problem_message(problem)),
        };
        lines.push(without_isolation(line));
    }
    if total > listed {
        lines.push(without_isolation(tid!("import-more-problems", count: (total - listed) as i64)));
    }
    lines.join("\n")
}

/// A refusal before the rules ran, in words that echo nothing of the input. `None` for the
/// problem list, which has its own sheet.
pub fn refusal_text(refusal: &Refusal) -> Option<String> {
    Some(match refusal {
        Refusal::TooLarge => tid!("import-refused-too-large"),
        Refusal::NotText => tid!("import-refused-not-text"),
        Refusal::NoCode => tid!("import-refused-no-code"),
        Refusal::Prompt => tid!("import-refused-prompt"),
        Refusal::ProblemList => tid!("import-refused-problem-list"),
        Refusal::TricountLink => tid!("import-refused-tricount"),
        Refusal::CutOff => tid!("import-refused-cut-off"),
        Refusal::Malformed { line, column } => tid!("import-refused-malformed", line: *line as i64, column: *column as i64),
        Refusal::TooComplex { line, column } => tid!("import-refused-too-complex", line: *line as i64, column: *column as i64),
        Refusal::NotCounted => tid!("import-refused-not-counted"),
        Refusal::NewerVersion => tid!("import-refused-newer-version"),
        Refusal::Problems { .. } => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::projects::import_json::{plan, Place};
    use dioxus::prelude::*;

    const GROUP: &str = include_str!("import_json/fixtures/export_group.json");

    fn in_english(check: impl FnOnce() + 'static) {
        let mut dom = VirtualDom::new(|| {
            crate::i18n::use_test_i18n();
            rsx! {}
        });
        dom.rebuild_in_place();
        dom.in_scope(ScopeId::APP, check);
    }

    fn problem(number: usize, name: &str, kind: ProblemKind) -> Problem {
        Problem { place: Some(Place { number, name: Some(name.into()) }), path: format!("expenses[{}].paid_by", number - 1), field: Some(Field::PaidBy), kind }
    }

    #[test]
    fn the_summary_counts_each_kind_and_keeps_every_balance() {
        let p = plan(GROUP.as_bytes()).unwrap();
        let s = summary(&p);
        assert_eq!(s.kinds.iter().map(|k| k.count).sum::<usize>(), p.entries.len());
        assert_eq!(s.balances.len(), 13);
        assert_eq!(s.balances.iter().map(|(_, c)| c).sum::<i64>(), 0);
        assert!(s.first_date <= s.last_date);
    }

    #[test]
    fn a_problem_reads_with_its_entry_and_field() {
        in_english(|| {
            let p = problem(4, "Pizza", ProblemKind::NotAParticipant("Bobb".into()));
            assert_eq!(without_isolation(problem_heading(&p).unwrap()), "Entry 4 \"Pizza\"");
            assert_eq!(without_isolation(problem_message(&p)), "Paid by: \"Bobb\" is not a participant");
        });
    }

    #[test]
    fn the_copied_list_starts_with_the_marker_and_puts_the_path_first() {
        in_english(|| {
            let shown = vec![problem(4, "Pizza", ProblemKind::NotAParticipant("Bobb".into()))];
            let text = problems_text(&shown, 1);
            let mut lines = text.lines();
            assert_eq!(lines.next(), Some(PROBLEMS_MARKER));
            assert_eq!(lines.next(), Some("expenses[3].paid_by: Entry 4 \"Pizza\" - Paid by: \"Bobb\" is not a participant"));
            assert!(!text.contains(['\u{2068}', '\u{2069}']));
        });
    }

    #[test]
    fn the_copied_list_holds_at_most_two_thousand_characters_from_the_file() {
        in_english(|| {
            let long = "x".repeat(40);
            let shown: Vec<Problem> = (1..=50).map(|n| problem(n, &long, ProblemKind::Twins(long.clone(), long.clone()))).collect();
            let text = problems_text(&shown, 120);
            let listed = text.lines().count() - 2;
            assert!(listed < 50 && listed * (120 + "expenses[00].paid_by".len()) <= COPIED_FILE_CHARS + 200);
            assert!(text.lines().last().unwrap().contains(&(120 - listed).to_string()));
        });
    }

    #[test]
    fn a_refusal_echoes_nothing_and_the_problem_list_has_its_own_sheet() {
        in_english(|| {
            assert!(refusal_text(&Refusal::Malformed { line: 14, column: 3 }).unwrap().contains("14"));
            assert_eq!(refusal_text(&Refusal::Problems { shown: vec![], total: 0 }), None);
        });
    }

    #[test]
    fn a_sum_mismatch_shows_both_amounts() {
        in_english(|| {
            let p = problem(12, "Groceries", ProblemKind::SumMismatch { total: 8000, expected: 8430 });
            let message = without_isolation(problem_message(&p));
            assert!(message.contains("80") && message.contains("84.30"), "{message}");
        });
    }
}
