//! F3 and F2 (plan personal-tracker-next.md): the personal project's cards and accounts, stored in
//! its `ProjectPayload.extra["wallets"]`, and each expense's in `extra.w`. Every limit is applied
//! again on read, as for custom categories: any key holder writes the list.

use serde_json::{Map, Value};
use shared::time::Date;
use shared::{ExpenseType, Unknown};

use super::my_spending::{in_month, shift_month};
use super::project_data::RowExpense;
use crate::categories::custom::clean_name;

pub const KEY: &str = "wallets";
pub const EXPENSE_KEY: &str = "w";
pub const MAX_WALLETS: usize = 8;
const MAX_ENTRIES: usize = 24;

#[derive(Clone, Debug, PartialEq)]
pub struct Wallet {
    pub id: String,
    pub name: String,
    /// F2: the day of the next month a deferred-debit card takes the month's purchases.
    pub debit_day: Option<u32>,
    pub archived: bool,
}

impl Wallet {
    pub fn emoji(&self) -> &'static str {
        guess_emoji(&self.name)
    }
}

pub fn is_wallet_id(id: &str) -> bool {
    id.len() == 10 && id.starts_with("w-") && id.bytes().skip(2).all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

pub fn new_wallet_id() -> Option<String> {
    let mut bytes = [0u8; 4];
    getrandom::getrandom(&mut bytes).ok()?;
    Some(format!("w-{}", bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()))
}

fn debit_day(value: Option<&Value>) -> Option<u32> {
    value.and_then(Value::as_u64).filter(|d| (1..=31).contains(d)).map(|d| d as u32)
}

/// Every wallet the list names, archived ones included so old expenses keep their name; a live one
/// past [`MAX_WALLETS`] reads as archived.
pub fn wallets(extra: &Unknown) -> Vec<Wallet> {
    let Some(Value::Array(items)) = extra.get(KEY) else { return Vec::new() };
    let mut out: Vec<Wallet> = Vec::new();
    let mut live = 0;
    for item in items.iter().take(MAX_ENTRIES) {
        let Some(id) = item.get("id").and_then(Value::as_str).filter(|id| is_wallet_id(id)) else { continue };
        if out.iter().any(|w| w.id == id) {
            continue;
        }
        let Some(name) = item.get("name").and_then(Value::as_str).and_then(clean_name) else { continue };
        let archived = item.get("archived").and_then(Value::as_bool).unwrap_or(false) || live >= MAX_WALLETS;
        if !archived {
            live += 1;
        }
        out.push(Wallet { id: id.to_string(), name, debit_day: debit_day(item.get("debit")), archived });
    }
    out
}

pub fn live(wallets: &[Wallet]) -> impl Iterator<Item = &Wallet> {
    wallets.iter().filter(|w| !w.archived)
}

#[derive(Clone, Debug, PartialEq)]
pub enum WalletEdit {
    Add { id: String, name: String, debit_day: Option<u32> },
    Update { id: String, name: String, debit_day: Option<u32> },
    Archive { id: String },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WalletError {
    TooMany,
    NameRequired,
    Missing,
}

impl WalletError {
    pub fn key(self) -> &'static str {
        match self {
            WalletError::TooMany => "wallets-error-too-many",
            WalletError::NameRequired => "wallets-error-name",
            WalletError::Missing => "wallets-error-missing",
        }
    }
}

fn fields(object: &mut Map<String, Value>, name: &str, debit_day: Option<u32>) -> Result<(), WalletError> {
    let name = clean_name(name).ok_or(WalletError::NameRequired)?;
    object.insert("name".into(), Value::String(name));
    match debit_day.filter(|d| (1..=31).contains(d)) {
        Some(d) => object.insert("debit".into(), Value::from(d)),
        None => object.remove("debit"),
    };
    Ok(())
}

/// Applies one edit to the list as stored now, so another device's edit meanwhile survives the
/// retry; fields this build does not know are kept.
pub fn apply_edit(extra: &mut Unknown, edit: &WalletEdit) -> Result<(), WalletError> {
    let mut items: Vec<Value> = match extra.get(KEY) {
        Some(Value::Array(a)) => a.clone(),
        _ => Vec::new(),
    };
    let position = |items: &[Value], id: &str| items.iter().position(|item| item.get("id").and_then(Value::as_str) == Some(id));
    match edit {
        WalletEdit::Add { id, name, debit_day } => {
            if !is_wallet_id(id) || position(&items, id).is_some() {
                return Err(WalletError::Missing);
            }
            let shown = wallets(extra);
            if live(&shown).count() >= MAX_WALLETS || items.len() >= MAX_ENTRIES {
                return Err(WalletError::TooMany);
            }
            let mut object = Map::new();
            object.insert("id".into(), Value::String(id.clone()));
            fields(&mut object, name, *debit_day)?;
            items.push(Value::Object(object));
        }
        WalletEdit::Update { id, name, debit_day } => {
            let index = position(&items, id).ok_or(WalletError::Missing)?;
            let Value::Object(object) = &mut items[index] else { return Err(WalletError::Missing) };
            fields(object, name, *debit_day)?;
        }
        WalletEdit::Archive { id } => {
            let index = position(&items, id).ok_or(WalletError::Missing)?;
            let Value::Object(object) = &mut items[index] else { return Err(WalletError::Missing) };
            object.insert("archived".into(), Value::Bool(true));
        }
    }
    extra.insert(KEY.into(), Value::Array(items));
    Ok(())
}

pub fn guess_emoji(name: &str) -> &'static str {
    let name = name.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| name.contains(w));
    if has(&["espèce", "espece", "cash", "liquide", "monnaie", "bargeld", "efectivo", "contanti", "contant"]) {
        "💶"
    } else if has(&["paypal", "lydia", "wero", "apple pay", "google pay", "téléphone", "phone"]) {
        "📱"
    } else if has(&["compte", "account", "banque", "bank", "livret", "courant", "konto", "cuenta", "conto", "rekening"]) {
        "🏦"
    } else {
        "💳"
    }
}

pub fn wallet_of(extra: &Unknown) -> Option<String> {
    extra.get(EXPENSE_KEY).and_then(Value::as_str).filter(|id| is_wallet_id(id)).map(str::to_string)
}

pub fn set_wallet(extra: &mut Unknown, wallet: Option<&str>) {
    match wallet.filter(|id| is_wallet_id(id)) {
        Some(id) => extra.insert(EXPENSE_KEY.into(), Value::String(id.to_string())),
        None => extra.remove(EXPENSE_KEY),
    };
}

/// F2: the day after `month` the card takes its purchases, on the last day of a shorter month.
pub fn next_debit(debit_day: u32, month: Date) -> Date {
    let next = shift_month(month, 1);
    (1..=debit_day).rev().find_map(|d| next.with_day(d)).unwrap_or(next)
}

#[derive(Clone, Debug, PartialEq)]
pub struct WalletMonth {
    pub lines: Vec<(Wallet, f64)>,
    pub unspecified: f64,
}

/// The month's personal spending by wallet: every live one, an archived one only while it holds
/// some; an expense naming no wallet this list knows is "Non précisé".
pub fn wallet_month(own: &[RowExpense], wallets: &[Wallet], month: Date, start: u32) -> WalletMonth {
    let mut lines: Vec<(Wallet, f64)> = wallets.iter().map(|w| (w.clone(), 0.0)).collect();
    let mut unspecified = 0.0;
    for r in own.iter().filter(|r| r.expense.expense_type == ExpenseType::Expense && in_month(r.date, month, start)) {
        match r.expense.wallet.as_deref().and_then(|id| lines.iter_mut().find(|(w, _)| w.id == id)) {
            Some((_, total)) => *total += r.expense.amount,
            None => unspecified += r.expense.amount,
        }
    }
    lines.retain(|(w, total)| !w.archived || *total > 0.0);
    WalletMonth { lines, unspecified }
}

/// The wallet of the newest expense that names a live one.
pub fn last_used(own: &[RowExpense], wallets: &[Wallet]) -> Option<String> {
    own.iter()
        .filter(|r| r.expense.wallet.as_deref().is_some_and(|id| live(wallets).any(|w| w.id == id)))
        .max_by_key(|r| (r.date, r.expense.created_at))
        .and_then(|r| r.expense.wallet.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn extra(value: Value) -> Unknown {
        let mut extra = Unknown::new();
        extra.insert(KEY.into(), value);
        extra
    }

    fn id(n: u32) -> String {
        format!("w-{n:08x}")
    }

    #[test]
    fn a_list_is_read_with_its_limits_applied_again() {
        let mut items: Vec<Value> = (0..10).map(|n| json!({"id": id(n), "name": format!("Carte {n}")})).collect();
        items.insert(0, json!({"id": "c-0000000a", "name": "not a wallet"}));
        items.insert(1, json!({"id": id(99), "name": "\u{200B}"}));
        items.push(json!({"id": id(0), "name": "duplicate"}));
        items.push(json!({"id": id(50), "name": "Visa", "debit": 40}));
        let read = wallets(&extra(Value::Array(items)));
        assert_eq!(read[0].name, "Carte 0");
        assert_eq!(read.len(), 11, "the foreign id, the nameless one and the duplicate are dropped");
        assert_eq!(live(&read).count(), MAX_WALLETS);
        assert!(read[8].archived && read[9].archived, "past the cap reads as archived");
        assert_eq!(read.last().unwrap().debit_day, None, "a day past 31 is no day");
    }

    #[test]
    fn an_edit_applies_to_the_list_as_stored_and_keeps_unknown_fields() {
        let mut stored = extra(json!([{"id": id(1), "name": "Visa", "future": 1}]));
        apply_edit(&mut stored, &WalletEdit::Add { id: id(2), name: " Espèces ".into(), debit_day: None }).unwrap();
        apply_edit(&mut stored, &WalletEdit::Update { id: id(1), name: "Visa Premier".into(), debit_day: Some(5) }).unwrap();
        apply_edit(&mut stored, &WalletEdit::Archive { id: id(2) }).unwrap();
        assert_eq!(stored[KEY], json!([{"id": id(1), "name": "Visa Premier", "debit": 5, "future": 1}, {"id": id(2), "name": "Espèces", "archived": true}]));
        apply_edit(&mut stored, &WalletEdit::Update { id: id(1), name: "Visa".into(), debit_day: None }).unwrap();
        assert!(stored[KEY][0].get("debit").is_none());
        assert_eq!(apply_edit(&mut stored, &WalletEdit::Add { id: id(3), name: "\u{200B}".into(), debit_day: None }), Err(WalletError::NameRequired));
        assert_eq!(apply_edit(&mut stored, &WalletEdit::Add { id: id(1), name: "again".into(), debit_day: None }), Err(WalletError::Missing));
        assert_eq!(apply_edit(&mut stored, &WalletEdit::Archive { id: id(9) }), Err(WalletError::Missing));
    }

    #[test]
    fn a_ninth_live_wallet_is_refused_and_an_archived_one_frees_a_place() {
        let mut stored = extra(Value::Array((0..8).map(|n| json!({"id": id(n), "name": "Carte"})).collect()));
        assert_eq!(apply_edit(&mut stored, &WalletEdit::Add { id: id(8), name: "Carte".into(), debit_day: None }), Err(WalletError::TooMany));
        apply_edit(&mut stored, &WalletEdit::Archive { id: id(0) }).unwrap();
        apply_edit(&mut stored, &WalletEdit::Add { id: id(8), name: "Carte".into(), debit_day: None }).unwrap();
        assert_eq!(live(&wallets(&stored)).count(), MAX_WALLETS);
    }

    #[test]
    fn the_icon_is_guessed_from_the_name() {
        assert_eq!(guess_emoji("Visa"), "💳");
        assert_eq!(guess_emoji("Compte courant"), "🏦");
        assert_eq!(guess_emoji("Espèces"), "💶");
        assert_eq!(guess_emoji("PayPal"), "📱");
    }

    #[test]
    fn an_expense_names_its_wallet_only_by_a_wallet_id() {
        let mut e = Unknown::new();
        set_wallet(&mut e, Some(&id(1)));
        assert_eq!(wallet_of(&e), Some(id(1)));
        set_wallet(&mut e, None);
        assert!(!e.contains_key(EXPENSE_KEY));
        e.insert(EXPENSE_KEY.into(), json!("Visa"));
        assert_eq!(wallet_of(&e), None);
    }

    #[test]
    fn the_debit_falls_on_its_day_of_the_next_month_or_that_month_s_last() {
        let d = |y, m, day| Date::from_ymd_opt(y, m, day).unwrap();
        assert_eq!(next_debit(5, d(2026, 12, 1)), d(2027, 1, 5));
        assert_eq!(next_debit(31, d(2027, 1, 1)), d(2027, 2, 28));
        assert_eq!(next_debit(30, d(2027, 3, 1)), d(2027, 4, 30));
    }

    fn row(amount: f64, date: &str, wallet: Option<String>, expense_type: ExpenseType) -> RowExpense {
        let k = crate::common::test_fixtures::test_key();
        let e = crate::common::test_fixtures::make_expense(&k, 1, "x", amount, expense_type, date);
        let mut d = crate::decrypted::decrypt_expense(&k, &crate::ids::Directory::build(), &e).unwrap();
        d.wallet = wallet;
        RowExpense::from(d)
    }

    #[test]
    fn the_month_adds_up_by_wallet_and_the_rest_is_unspecified() {
        let list = vec![
            Wallet { id: id(1), name: "Visa".into(), debit_day: Some(5), archived: false },
            Wallet { id: id(2), name: "Espèces".into(), debit_day: None, archived: false },
            Wallet { id: id(3), name: "Ancienne".into(), debit_day: None, archived: true },
            Wallet { id: id(4), name: "Vieille".into(), debit_day: None, archived: true },
        ];
        let own = vec![
            row(300.0, "2026-12-03", Some(id(1)), ExpenseType::Expense),
            row(12.0, "2026-12-20", Some(id(1)), ExpenseType::Expense),
            row(20.0, "2026-12-04", Some(id(3)), ExpenseType::Expense),
            row(24.0, "2026-12-05", None, ExpenseType::Expense),
            row(8.0, "2026-12-06", Some(id(9)), ExpenseType::Expense),
            row(1000.0, "2026-12-06", Some(id(1)), ExpenseType::Gain),
            row(50.0, "2026-11-30", Some(id(2)), ExpenseType::Expense),
        ];
        let month = wallet_month(&own, &list, Date::from_ymd_opt(2026, 12, 1).unwrap(), 1);
        let lines: Vec<(&str, f64)> = month.lines.iter().map(|(w, t)| (w.name.as_str(), *t)).collect();
        assert_eq!(lines, vec![("Visa", 312.0), ("Espèces", 0.0), ("Ancienne", 20.0)]);
        assert_eq!(month.unspecified, 32.0);
        assert_eq!(last_used(&own, &list), Some(id(1)), "the archived one and the gone one are passed over");
    }
}
