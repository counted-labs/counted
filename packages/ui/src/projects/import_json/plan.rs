//! The one door of the import (docs/plans/json-import-security.md I1): bytes in, a checked plan or
//! the reasons it was refused out. Pure: no I/O, no key, no clock.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing, clippy::panic)]

use super::json::{self, Json, ReadError};
use super::money;
use crate::common::text_rules::{self, TextIssue, TextKind};
use shared::{convert_to_project, is_valid_rate, to_cents, ExpenseType, CURRENCIES, MAX_AMOUNT};
use std::collections::HashMap;

pub const MAX_BYTES: usize = 5 * 1024 * 1024;
pub const MAX_ENTRIES: usize = 5000;
pub const MAX_PEOPLE: usize = 100;
pub const MAX_PROBLEMS: usize = 50;
pub const ECHO_CHARS: usize = 40;
const MAX_NAME: usize = 200;
const MAX_PERSON: usize = 100;
const MAX_NOTE: usize = 2000;
const MAX_PARTS: f64 = 1_000_000.0;
const MAX_FILE_TOTAL_CENTS: i64 = 1_000_000_000_000_000;

pub const PROMPT_FIRST_LINE: &str = "Convert my expenses into a JSON file for the Counted app";
/// What "Copy the prompt for an AI assistant" copies: IMPORT.md's prompt, word for word.
pub const PROMPT: &str = include_str!("prompt.txt");
pub const PROBLEMS_MARKER: &str = "[counted-import problems]";

/// The 8 category ids of the format and the stored chart category each stands for.
pub const CATEGORY_IDS: &[(&str, &str)] = &[
    ("food", "Nourriture"),
    ("transport", "Transport"),
    ("accommodation", "Hébergement"),
    ("leisure", "Loisirs"),
    ("shopping", "Shopping"),
    ("services", "Services"),
    ("celebrations", "Fêtes & Cadeaux"),
    ("other", "Autres"),
];

#[derive(Debug, Clone, PartialEq)]
pub enum Dialect {
    CountedImport,
    CountedExport,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Conversion {
    pub source_amount: f64,
    pub source_currency: String,
    pub rate: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlannedEntry {
    pub name: String,
    pub date: String,
    pub kind: ExpenseType,
    pub total_cents: i64,
    pub payers: Vec<(usize, i64)>,
    pub debtors: Vec<(usize, i64)>,
    pub category: Option<&'static str>,
    pub description: Option<String>,
    pub conversion: Option<Conversion>,
    pub estimate: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImportPlan {
    pub dialect: Dialect,
    pub name: String,
    pub currency: String,
    pub description: Option<String>,
    pub participants: Vec<String>,
    pub removed: Vec<bool>,
    pub entries: Vec<PlannedEntry>,
    pub cents_adjusted: usize,
    pub inferred_categories: usize,
    pub legacy_negatives: usize,
    pub removed_unknown: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    pub number: usize,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Field {
    Project,
    Participants,
    Name,
    Date,
    Amount,
    PaidBy,
    Split,
    Type,
    Currency,
    Rate,
    Category,
    Description,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ProblemKind {
    UnknownField(Option<String>),
    MissingField(&'static str),
    NullField(&'static str),
    DuplicateKey(String),
    WrongShape,
    NotAParticipant(String),
    AppearsTwice(String),
    Twins(String, String),
    Hidden(String),
    TooManyMarks,
    Empty,
    TooLong(usize),
    NotPositive,
    AmountOutOfRange,
    TooManyDecimals,
    BadDate(String),
    DateOutOfRange(String),
    SumMismatch { total: i64, expected: i64 },
    BadParts,
    TransferNeedsSplit,
    SendsAndReceives(String),
    CurrencyNeedsRate,
    SameCurrency(String),
    UnknownCurrency(String),
    BadRate,
    ConvertedOutOfRange,
    ConversionMismatch,
    UnknownCategory(String),
    UnknownType(String),
    TooManyEntries(usize),
    TooManyPeople(usize),
    NoPeople,
    FileTotalTooLarge,
    RowUnreadable,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Problem {
    pub place: Option<Place>,
    pub path: String,
    pub field: Option<Field>,
    pub kind: ProblemKind,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Refusal {
    TooLarge,
    NotText,
    NoCode,
    Prompt,
    ProblemList,
    TricountLink,
    CutOff,
    Malformed { line: usize, column: usize },
    TooComplex { line: usize, column: usize },
    NotCounted,
    NewerVersion,
    Problems { shown: Vec<Problem>, total: usize },
}

#[derive(Default)]
pub(super) struct Problems {
    shown: Vec<Problem>,
    total: usize,
}

impl Problems {
    pub(super) fn push(&mut self, place: Option<&Place>, path: impl Into<String>, field: Option<Field>, kind: ProblemKind) {
        self.total = self.total.saturating_add(1);
        if self.shown.len() < MAX_PROBLEMS {
            self.shown.push(Problem { place: place.cloned(), path: path.into(), field, kind });
        }
    }

    pub(super) fn count(&self) -> usize {
        self.total
    }

    pub(super) fn into_refusal(self) -> Refusal {
        Refusal::Problems { shown: self.shown, total: self.total }
    }
}

pub(super) fn echo(s: &str) -> String {
    text_rules::echo(s, ECHO_CHARS)
}

fn plain_key(key: &str) -> Option<String> {
    (!key.is_empty() && key.len() <= 40 && key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')).then(|| key.to_string())
}

/// Every key of `obj` is in `allowed`, and none appears twice.
pub(super) fn check_keys(obj: &[(String, Json)], allowed: &[&str], place: Option<&Place>, path: &str, problems: &mut Problems) {
    for (i, (key, _)) in obj.iter().enumerate() {
        let field_path = join(path, key);
        if !allowed.contains(&key.as_str()) {
            problems.push(place, field_path.clone(), None, ProblemKind::UnknownField(plain_key(key)));
        }
        if obj.iter().take(i).any(|(earlier, _)| earlier == key) {
            problems.push(place, field_path, None, ProblemKind::DuplicateKey(echo(key)));
        }
    }
}

pub(super) fn join(path: &str, key: &str) -> String {
    let key = plain_key(key).unwrap_or_else(|| "?".to_string());
    if path.is_empty() { key } else { format!("{path}.{key}") }
}

/// A trimmed piece of text that passes the text rules and the length bound.
pub(super) fn text(
    value: &Json,
    kind: TextKind,
    max: usize,
    place: Option<&Place>,
    path: &str,
    field: Field,
    problems: &mut Problems,
) -> Option<String> {
    let Json::Str(raw) = value else {
        problems.push(place, path, Some(field), ProblemKind::WrongShape);
        return None;
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        problems.push(place, path, Some(field), ProblemKind::Empty);
        return None;
    }
    if trimmed.chars().count() > max {
        problems.push(place, path, Some(field), ProblemKind::TooLong(max));
        return None;
    }
    match text_rules::check(trimmed, kind) {
        Ok(()) => Some(trimmed.to_string()),
        Err(TextIssue::TooManyMarks) => {
            problems.push(place, path, Some(field), ProblemKind::TooManyMarks);
            None
        }
        Err(TextIssue::Hidden(_)) | Err(TextIssue::NothingVisible) => {
            problems.push(place, path, Some(field), ProblemKind::Hidden(echo(trimmed)));
            None
        }
    }
}

pub(super) fn is_known_currency(code: &str) -> bool {
    CURRENCIES.iter().any(|c| c.code == code)
}

/// A date written exactly `YYYY-MM-DD`, a real day from 1900 to 2100, in its canonical form.
pub(super) fn date(value: &Json, place: Option<&Place>, path: &str, problems: &mut Problems) -> Option<String> {
    let Json::Str(raw) = value else {
        problems.push(place, path, Some(Field::Date), ProblemKind::WrongShape);
        return None;
    };
    let shaped = raw.len() == 10
        && raw.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() });
    let Some(day) = shaped.then(|| shared::time::Date::parse_ymd(raw)).flatten() else {
        problems.push(place, path, Some(Field::Date), ProblemKind::BadDate(echo(raw)));
        return None;
    };
    if !(1900..=2100).contains(&day.year()) {
        problems.push(place, path, Some(Field::Date), ProblemKind::DateOutOfRange(day.ymd()));
        return None;
    }
    Some(day.ymd())
}

/// A positive amount, at most `MAX_AMOUNT`, with at most two decimals, in cents.
fn positive_cents(value: &Json, place: Option<&Place>, path: &str, field: Field, problems: &mut Problems) -> Option<i64> {
    let Json::Num(amount) = value else {
        problems.push(place, path, Some(field), ProblemKind::NotPositive);
        return None;
    };
    if !amount.is_finite() || *amount <= 0.0 {
        problems.push(place, path, Some(field), ProblemKind::NotPositive);
        return None;
    }
    if *amount > MAX_AMOUNT {
        problems.push(place, path, Some(field), ProblemKind::AmountOutOfRange);
        return None;
    }
    let cents = money::exact_cents(*amount).filter(|c| *c >= 1);
    if cents.is_none() {
        problems.push(place, path, Some(field), ProblemKind::TooManyDecimals);
    }
    cents
}

pub(super) struct People {
    pub names: Vec<String>,
    pub index: HashMap<String, usize>,
}

/// Participant names, refused when one could be taken for another (I7b).
pub(super) fn people(
    names: impl Iterator<Item = (String, Option<String>)>,
    problems: &mut Problems,
) -> People {
    let mut out = People { names: Vec::new(), index: HashMap::new() };
    let mut keys: HashMap<String, String> = HashMap::new();
    for (path, name) in names {
        let Some(name) = name else {
            out.names.push(String::new());
            continue;
        };
        if out.index.contains_key(&name) {
            problems.push(None, path, Some(Field::Participants), ProblemKind::AppearsTwice(echo(&name)));
        } else if let Some(other) = keys.get(&text_rules::twin_key(&name)) {
            problems.push(None, path, Some(Field::Participants), ProblemKind::Twins(echo(other), echo(&name)));
        } else {
            keys.insert(text_rules::twin_key(&name), name.clone());
            out.index.insert(name.clone(), out.names.len());
        }
        out.names.push(name);
    }
    out
}

/// Bytes in, plan or refusal out.
pub fn plan(bytes: &[u8]) -> Result<ImportPlan, Refusal> {
    if bytes.len() > MAX_BYTES {
        return Err(Refusal::TooLarge);
    }
    let text = std::str::from_utf8(bytes).map_err(|_| Refusal::NotText)?;
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    let head = text.trim_start();
    if head.starts_with(PROMPT_FIRST_LINE) {
        return Err(Refusal::Prompt);
    }
    if head.starts_with(PROBLEMS_MARKER) {
        return Err(Refusal::ProblemList);
    }
    let Some(start) = text.find('{') else {
        return Err(if text.to_ascii_lowercase().contains("tricount.com") { Refusal::TricountLink } else { Refusal::NoCode });
    };
    let Some(end) = text.rfind('}').filter(|e| *e > start) else {
        return Err(Refusal::CutOff);
    };
    let before = text.get(..start).unwrap_or("");
    let line_offset = before.matches('\n').count();
    let column_offset = before.rfind('\n').map_or(start, |nl| start.saturating_sub(nl).saturating_sub(1));
    let shift = |line: usize, column: usize| {
        if line == 1 { (line + line_offset, column + column_offset) } else { (line + line_offset, column) }
    };
    let code = text.get(start..=end).unwrap_or("");
    let tree = json::read(code).map_err(|e| match e {
        ReadError::CutOff => Refusal::CutOff,
        ReadError::Malformed { line, column } => {
            let (line, column) = shift(line, column);
            Refusal::Malformed { line, column }
        }
        ReadError::TooComplex { line, column } => {
            let (line, column) = shift(line, column);
            Refusal::TooComplex { line, column }
        }
    })?;
    let Json::Obj(top) = &tree else { return Err(Refusal::NotCounted) };
    match tree.get("format") {
        Some(Json::Str(f)) if f == "counted-import" => {}
        Some(_) => return Err(Refusal::NotCounted),
        None if ["project", "users", "expenses", "payments"].iter().all(|k| tree.get(k).is_some()) => {
            return super::export_dialect::plan(top);
        }
        None => return Err(Refusal::NotCounted),
    }
    match tree.get("version") {
        Some(Json::Num(v)) if *v == 1.0 => {}
        Some(Json::Num(v)) if v.fract() == 0.0 && *v > 1.0 => return Err(Refusal::NewerVersion),
        _ => return Err(Refusal::NotCounted),
    }
    counted_import(top)
}

fn counted_import(top: &[(String, Json)]) -> Result<ImportPlan, Refusal> {
    let mut problems = Problems::default();
    let get = |k: &str| top.iter().find(|(key, _)| key == k).map(|(_, v)| v);
    check_keys(top, &["format", "version", "project", "participants", "expenses"], None, "", &mut problems);

    let (mut name, mut currency, mut description) = (None, None, None);
    match get("project") {
        Some(Json::Obj(project)) => {
            check_keys(project, &["name", "currency", "description"], None, "project", &mut problems);
            let field = |k: &str| project.iter().find(|(key, _)| key == k).map(|(_, v)| v);
            match field("name") {
                Some(v) => name = text(v, TextKind::Name, MAX_NAME, None, "project.name", Field::Project, &mut problems),
                None => problems.push(None, "project", Some(Field::Project), ProblemKind::MissingField("name")),
            }
            match field("currency") {
                Some(Json::Str(c)) if is_known_currency(c) => currency = Some(c.clone()),
                Some(Json::Str(c)) => problems.push(None, "project.currency", Some(Field::Currency), ProblemKind::UnknownCurrency(echo(c))),
                Some(_) => problems.push(None, "project.currency", Some(Field::Currency), ProblemKind::WrongShape),
                None => problems.push(None, "project", Some(Field::Project), ProblemKind::MissingField("currency")),
            }
            if let Some(v) = field("description") {
                description = text(v, TextKind::Note, MAX_NOTE, None, "project.description", Field::Description, &mut problems);
            }
        }
        Some(_) => problems.push(None, "project", Some(Field::Project), ProblemKind::WrongShape),
        None => problems.push(None, "", None, ProblemKind::MissingField("project")),
    }

    let names: Vec<(String, Option<String>)> = match get("participants") {
        Some(Json::Arr(list)) if list.is_empty() => {
            problems.push(None, "participants", Some(Field::Participants), ProblemKind::NoPeople);
            Vec::new()
        }
        Some(Json::Arr(list)) if list.len() > MAX_PEOPLE => {
            problems.push(None, "participants", Some(Field::Participants), ProblemKind::TooManyPeople(list.len()));
            Vec::new()
        }
        Some(Json::Arr(list)) => list
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let path = format!("participants[{i}]");
                let name = text(v, TextKind::Name, MAX_PERSON, None, &path, Field::Participants, &mut problems);
                (path, name)
            })
            .collect(),
        Some(_) => {
            problems.push(None, "participants", Some(Field::Participants), ProblemKind::WrongShape);
            Vec::new()
        }
        None => {
            problems.push(None, "", None, ProblemKind::MissingField("participants"));
            Vec::new()
        }
    };
    let people = people(names.into_iter(), &mut problems);

    let mut entries = Vec::new();
    let mut cents_adjusted = 0;
    let mut inferred = 0;
    match get("expenses") {
        Some(Json::Arr(list)) if list.len() > MAX_ENTRIES => {
            problems.push(None, "expenses", None, ProblemKind::TooManyEntries(list.len()));
        }
        Some(Json::Arr(list)) => {
            for (i, value) in list.iter().enumerate() {
                let path = format!("expenses[{i}]");
                let ctx = EntryCtx { people: &people, currency: currency.as_deref(), path: &path, number: i.saturating_add(1) };
                if let Some((entry, adjusted)) = entry(value, &ctx, &mut problems) {
                    cents_adjusted += usize::from(adjusted);
                    inferred += usize::from(entry.category.is_none());
                    entries.push(entry);
                }
            }
        }
        Some(_) => problems.push(None, "expenses", None, ProblemKind::WrongShape),
        None => problems.push(None, "", None, ProblemKind::MissingField("expenses")),
    }
    check_file_total(&entries, &mut problems);

    match (problems.count(), name, currency) {
        (0, Some(name), Some(currency)) => Ok(ImportPlan {
            dialect: Dialect::CountedImport,
            name,
            currency,
            description,
            removed: vec![false; people.names.len()],
            participants: people.names,
            entries,
            cents_adjusted,
            inferred_categories: inferred,
            legacy_negatives: 0,
            removed_unknown: false,
        }),
        _ => Err(problems.into_refusal()),
    }
}

pub(super) fn check_file_total(entries: &[PlannedEntry], problems: &mut Problems) {
    let total = entries.iter().try_fold(0i64, |acc, e| acc.checked_add(e.total_cents.checked_abs()?));
    if total.is_none_or(|t| t > MAX_FILE_TOTAL_CENTS) {
        problems.push(None, "expenses", None, ProblemKind::FileTotalTooLarge);
    }
}

struct EntryCtx<'a> {
    people: &'a People,
    currency: Option<&'a str>,
    path: &'a str,
    number: usize,
}

enum Side {
    Equal(Vec<usize>),
    Amounts(Vec<(usize, i64)>),
    Parts(Vec<(usize, f64)>),
}

fn person(name: &str, ctx: &EntryCtx, place: &Place, path: &str, field: Field, problems: &mut Problems) -> Option<usize> {
    let found = ctx.people.index.get(name.trim()).copied();
    if found.is_none() {
        problems.push(Some(place), path, Some(field), ProblemKind::NotAParticipant(echo(name)));
    }
    found
}

fn amounts_by_person(
    map: &[(String, Json)],
    ctx: &EntryCtx,
    place: &Place,
    path: &str,
    field: Field,
    problems: &mut Problems,
) -> Option<Vec<(usize, i64)>> {
    if map.is_empty() || map.len() > MAX_PEOPLE {
        problems.push(Some(place), path, Some(field), ProblemKind::WrongShape);
        return None;
    }
    let mut out = Vec::new();
    let mut ok = true;
    for (i, (name, value)) in map.iter().enumerate() {
        if map.iter().take(i).any(|(earlier, _)| earlier.trim() == name.trim()) {
            problems.push(Some(place), path, Some(field), ProblemKind::AppearsTwice(echo(name)));
            ok = false;
            continue;
        }
        let who = person(name, ctx, place, path, field, problems);
        let cents = positive_cents(value, Some(place), path, field, problems);
        match (who, cents) {
            (Some(w), Some(c)) => out.push((w, c)),
            _ => ok = false,
        }
    }
    ok.then_some(out)
}

fn side(value: &Json, ctx: &EntryCtx, place: &Place, path: &str, field: Field, problems: &mut Problems) -> Option<Side> {
    match value {
        Json::Str(name) if field == Field::PaidBy => person(name, ctx, place, path, field, problems).map(|w| Side::Equal(vec![w])),
        Json::Obj(map) if field == Field::PaidBy => amounts_by_person(map, ctx, place, path, field, problems).map(Side::Amounts),
        Json::Arr(list) if field == Field::Split && !list.is_empty() && list.len() <= MAX_PEOPLE => {
            let mut who = Vec::new();
            let mut ok = true;
            for item in list {
                let Json::Str(name) = item else {
                    problems.push(Some(place), path, Some(field), ProblemKind::WrongShape);
                    return None;
                };
                match person(name, ctx, place, path, field, problems) {
                    Some(w) if who.contains(&w) => {
                        problems.push(Some(place), path, Some(field), ProblemKind::AppearsTwice(echo(name)));
                        ok = false;
                    }
                    Some(w) => who.push(w),
                    None => ok = false,
                }
            }
            ok.then_some(Side::Equal(who))
        }
        Json::Obj(shape) if field == Field::Split && shape.len() == 1 => match shape.first() {
            Some((key, Json::Obj(map))) if key == "amounts" => {
                amounts_by_person(map, ctx, place, path, field, problems).map(Side::Amounts)
            }
            Some((key, Json::Obj(map))) if key == "parts" => {
                if map.is_empty() || map.len() > MAX_PEOPLE {
                    problems.push(Some(place), path, Some(field), ProblemKind::WrongShape);
                    return None;
                }
                let mut out = Vec::new();
                let mut ok = true;
                for (i, (name, weight)) in map.iter().enumerate() {
                    if map.iter().take(i).any(|(earlier, _)| earlier.trim() == name.trim()) {
                        problems.push(Some(place), path, Some(field), ProblemKind::AppearsTwice(echo(name)));
                        ok = false;
                        continue;
                    }
                    let who = person(name, ctx, place, path, field, problems);
                    let weight = match weight {
                        Json::Num(w) if w.is_finite() && *w > 0.0 && *w <= MAX_PARTS => Some(*w),
                        _ => {
                            problems.push(Some(place), path, Some(field), ProblemKind::BadParts);
                            None
                        }
                    };
                    match (who, weight) {
                        (Some(p), Some(w)) => out.push((p, w)),
                        _ => ok = false,
                    }
                }
                ok.then_some(Side::Parts(out))
            }
            _ => {
                problems.push(Some(place), path, Some(field), ProblemKind::WrongShape);
                None
            }
        },
        _ => {
            problems.push(Some(place), path, Some(field), ProblemKind::WrongShape);
            None
        }
    }
}

/// Resolves a side to cents adding up to `total` (in the currency the side was written in) and,
/// when `converted` is given, re-shares the converted total in the same proportions.
fn resolve(side: Side, total: i64, converted: Option<i64>, adjusted: &mut bool) -> Option<Vec<(usize, i64)>> {
    let target = converted.unwrap_or(total);
    let shares: Vec<(usize, i64)> = match side {
        Side::Equal(who) => who.iter().copied().zip(money::equal(target, who.len())?).collect(),
        Side::Parts(weights) => {
            let w: Vec<f64> = weights.iter().map(|(_, w)| *w).collect();
            weights.iter().map(|(p, _)| *p).zip(money::proportional(target, &w)?).collect()
        }
        Side::Amounts(list) => {
            let mut cents: Vec<i64> = list.iter().map(|(_, c)| *c).collect();
            let before = cents.clone();
            if !money::absorb_gap(total, &mut cents) {
                return None;
            }
            *adjusted |= before != cents;
            let cents = match converted {
                Some(t) => money::proportional(t, &cents.iter().map(|c| *c as f64).collect::<Vec<_>>())?,
                None => cents,
            };
            list.iter().map(|(p, _)| *p).zip(cents).collect()
        }
    };
    Some(shares.into_iter().filter(|(_, c)| *c != 0).collect())
}

fn side_sum(side: &Side) -> Option<i64> {
    match side {
        Side::Amounts(list) => money::sum(list.iter().map(|(_, c)| *c)),
        _ => None,
    }
}

fn entry(value: &Json, ctx: &EntryCtx, problems: &mut Problems) -> Option<(PlannedEntry, bool)> {
    let path = ctx.path;
    let Json::Obj(obj) = value else {
        problems.push(Some(&Place { number: ctx.number, name: None }), path, None, ProblemKind::WrongShape);
        return None;
    };
    let field = |k: &str| obj.iter().find(|(key, _)| key == k).map(|(_, v)| v);
    let place = Place {
        number: ctx.number,
        name: match field("name") {
            Some(Json::Str(n)) => Some(echo(n.trim())),
            _ => None,
        },
    };
    let before = problems.count();
    check_keys(
        obj,
        &["date", "name", "amount", "paid_by", "split", "type", "currency", "rate", "category", "description"],
        Some(&place),
        path,
        problems,
    );
    for (key, v) in obj {
        if *v == Json::Null {
            let known = ["split", "type", "currency", "rate", "category", "description", "date", "name", "amount", "paid_by"];
            if let Some(k) = known.iter().find(|k| **k == key.as_str()) {
                problems.push(Some(&place), join(path, key), None, ProblemKind::NullField(k));
            }
        }
    }
    for required in ["date", "name", "amount", "paid_by"] {
        if field(required).is_none() {
            problems.push(Some(&place), path, None, ProblemKind::MissingField(required));
        }
    }
    if problems.count() > before {
        return None;
    }

    let name = field("name").and_then(|v| text(v, TextKind::Name, MAX_NAME, Some(&place), &join(path, "name"), Field::Name, problems));
    let date = field("date").and_then(|v| date(v, Some(&place), &join(path, "date"), problems));
    let kind = match field("type") {
        None => Some(ExpenseType::Expense),
        Some(Json::Str(t)) => {
            let parsed = ExpenseType::parse(t);
            if parsed.is_none() {
                problems.push(Some(&place), join(path, "type"), Some(Field::Type), ProblemKind::UnknownType(echo(t)));
            }
            parsed
        }
        Some(_) => {
            problems.push(Some(&place), join(path, "type"), Some(Field::Type), ProblemKind::WrongShape);
            None
        }
    };
    let total = field("amount").and_then(|v| positive_cents(v, Some(&place), &join(path, "amount"), Field::Amount, problems));

    let conversion = match (field("currency"), field("rate")) {
        (None, None) => Some(None),
        (Some(_), None) | (None, Some(_)) => {
            problems.push(Some(&place), path, Some(Field::Currency), ProblemKind::CurrencyNeedsRate);
            None
        }
        (Some(c), Some(r)) => {
            let code = match c {
                Json::Str(code) if !is_known_currency(code) => {
                    problems.push(Some(&place), join(path, "currency"), Some(Field::Currency), ProblemKind::UnknownCurrency(echo(code)));
                    None
                }
                Json::Str(code) => Some(code.clone()),
                _ => {
                    problems.push(Some(&place), join(path, "currency"), Some(Field::Currency), ProblemKind::WrongShape);
                    None
                }
            };
            let rate = match r {
                Json::Num(rate) if is_valid_rate(*rate) => Some(*rate),
                _ => {
                    problems.push(Some(&place), join(path, "rate"), Some(Field::Rate), ProblemKind::BadRate);
                    None
                }
            };
            match (code, rate) {
                (Some(code), Some(rate)) if Some(code.as_str()) == ctx.currency && rate == 1.0 => Some(None),
                (Some(code), Some(_)) if Some(code.as_str()) == ctx.currency => {
                    problems.push(Some(&place), join(path, "currency"), Some(Field::Currency), ProblemKind::SameCurrency(code));
                    None
                }
                (Some(code), Some(rate)) => Some(Some((code, rate))),
                _ => None,
            }
        }
    };

    let category = match field("category") {
        None => Some(None),
        Some(Json::Str(id)) => match CATEGORY_IDS.iter().find(|(k, _)| k == id) {
            Some((_, stored)) => Some(Some(*stored)),
            None => {
                problems.push(Some(&place), join(path, "category"), Some(Field::Category), ProblemKind::UnknownCategory(echo(id)));
                None
            }
        },
        Some(_) => {
            problems.push(Some(&place), join(path, "category"), Some(Field::Category), ProblemKind::WrongShape);
            None
        }
    };
    let description = match field("description") {
        None => Some(None),
        Some(v) => text(v, TextKind::Note, MAX_NOTE, Some(&place), &join(path, "description"), Field::Description, problems).map(Some),
    };

    let payers = field("paid_by").and_then(|v| side(v, ctx, &place, &join(path, "paid_by"), Field::PaidBy, problems));
    let debtors = match (field("split"), &kind) {
        (None, Some(ExpenseType::Transfer)) => {
            problems.push(Some(&place), path, Some(Field::Split), ProblemKind::TransferNeedsSplit);
            None
        }
        (None, _) => Some(Side::Equal((0..ctx.people.names.len()).collect())),
        (Some(v), _) => side(v, ctx, &place, &join(path, "split"), Field::Split, problems),
    };

    let (Some(name), Some(date), Some(kind), Some(total), Some(conversion), Some(category), Some(description), Some(payers), Some(debtors)) =
        (name, date, kind, total, conversion, category, description, payers, debtors)
    else {
        return None;
    };

    if kind == ExpenseType::Transfer {
        let senders: Vec<usize> = match &payers {
            Side::Equal(w) => w.clone(),
            Side::Amounts(l) => l.iter().map(|(p, _)| *p).collect(),
            Side::Parts(l) => l.iter().map(|(p, _)| *p).collect(),
        };
        let receivers: Vec<usize> = match &debtors {
            Side::Equal(w) => w.clone(),
            Side::Amounts(l) => l.iter().map(|(p, _)| *p).collect(),
            Side::Parts(l) => l.iter().map(|(p, _)| *p).collect(),
        };
        if let Some(both) = senders.iter().find(|s| receivers.contains(s)) {
            let who = ctx.people.names.get(*both).map(|n| echo(n)).unwrap_or_default();
            problems.push(Some(&place), join(path, "split"), Some(Field::Split), ProblemKind::SendsAndReceives(who));
            return None;
        }
    }

    let converted = match &conversion {
        None => None,
        Some((_, rate)) => {
            let cents = to_cents(convert_to_project(total as f64 / 100.0, *rate));
            if !(1..=to_cents(MAX_AMOUNT)).contains(&cents) {
                problems.push(Some(&place), path, Some(Field::Rate), ProblemKind::ConvertedOutOfRange);
                return None;
            }
            Some(cents)
        }
    };

    let mut adjusted = false;
    let payer_sum = side_sum(&payers);
    let Some(payers) = resolve(payers, total, converted, &mut adjusted) else {
        let expected = payer_sum.unwrap_or(0);
        problems.push(Some(&place), join(path, "paid_by"), Some(Field::PaidBy), ProblemKind::SumMismatch { total: expected, expected: total });
        return None;
    };
    let debtor_sum = side_sum(&debtors);
    let Some(debtors) = resolve(debtors, total, converted, &mut adjusted) else {
        let expected = debtor_sum.unwrap_or(0);
        problems.push(Some(&place), join(path, "split"), Some(Field::Split), ProblemKind::SumMismatch { total: expected, expected: total });
        return None;
    };

    let entry = PlannedEntry {
        name,
        date,
        kind,
        total_cents: converted.unwrap_or(total),
        payers,
        debtors,
        category,
        description,
        conversion: conversion.map(|(code, rate)| Conversion { source_amount: total as f64 / 100.0, source_currency: code, rate }),
        estimate: false,
    };
    Some((entry, adjusted))
}

/// Each participant's net balance once the plan is imported, in cents: a payer is owed, a debtor
/// owes, the other way round for a gain, which counts against whoever received it (SPEC 15.9.6).
pub fn balances(plan: &ImportPlan) -> Vec<i64> {
    let mut out = vec![0i64; plan.participants.len()];
    for entry in &plan.entries {
        let sign = if entry.kind == ExpenseType::Gain { -1 } else { 1 };
        for (who, cents) in &entry.payers {
            if let Some(b) = out.get_mut(*who) {
                *b = b.saturating_add(sign * cents);
            }
        }
        for (who, cents) in &entry.debtors {
            if let Some(b) = out.get_mut(*who) {
                *b = b.saturating_sub(sign * cents);
            }
        }
    }
    out
}
