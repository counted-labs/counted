// Only the native branch reports a failure; the web path hands the blob to the browser.
#[cfg(not(target_arch = "wasm32"))]
use dioxus::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use crate::tid;
use shared::{Expense, Payment, ProjectDto, User};
use std::collections::HashMap;

use crate::categories::ProjectCategories;
use crate::decrypted::{decrypt_expense, decrypt_ledger, decrypt_project, decrypt_user, DecryptedExpense};
use crate::ids::{Directory, ParticipantId};

fn categories_of(key: &[u8; 32], project: &ProjectDto) -> ProjectCategories {
    crate::crypto::decrypt_json::<shared::ProjectPayload>(key, &project.payload)
        .map(|p| ProjectCategories::from_payload(&p))
        .unwrap_or_default()
}

fn category_label(categories: &ProjectCategories, e: &DecryptedExpense) -> String {
    categories.resolve(e.category.as_deref(), &e.name).export_label()
}

pub fn download_json(
    key: &[u8; 32],
    project: &ProjectDto,
    users: &[User],
    expenses: &[Expense],
    payments: &[Payment],
) {
    let name = decrypt_project(key, project).map(|p| p.name).unwrap_or_default();
    let filename = format!("{}.json", slug(&name));
    trigger_download(&to_json(key, project, users, expenses, payments), &filename, "application/json");
}

pub fn download_csv(
    key: &[u8; 32],
    project: &ProjectDto,
    users: &[User],
    expenses: &[Expense],
    payments: &[Payment],
) {
    let name = decrypt_project(key, project).map(|p| p.name).unwrap_or_default();
    let filename = format!("{}.csv", slug(&name));
    trigger_download(&to_csv(key, project, users, expenses, payments), &filename, "text/csv;charset=utf-8");
}

/// Excel opens a UTF-8 CSV without it as the system code page, so "Café" reads "CafÃ©".
pub(crate) const CSV_BOM: char = '\u{feff}';

/// `category` is the one the charts file the expense under - picked, or inferred from the name -
/// by its name in this project: a custom category or a rename by what members see, a built-in by
/// its stable id.
/// The `original_*` and `rate` columns are empty unless the expense was entered in another currency.
const CSV_HEADER: &str = "date,name,type,amount,currency,paid_by,owes,category,original_amount,original_currency,rate,description";

fn to_csv(
    key: &[u8; 32],
    project: &ProjectDto,
    users: &[User],
    expenses: &[Expense],
    payments: &[Payment],
) -> String {
    let currency = decrypt_project(key, project).map(|p| p.currency).unwrap_or_default();
    let categories = categories_of(key, project);
    let directory = Directory::build();

    let user_names: HashMap<ParticipantId, String> = users
        .iter()
        .map(|u| {
            let name = decrypt_user(key, &directory, u).map(|du| du.name).unwrap_or_default();
            (directory.participant(u.id), name)
        })
        .collect();

    // Machine-readable header, deliberately not translated: a CSV whose columns rename themselves
    // per UI language cannot be reimported or diffed against an older export. New columns go last,
    // so a reader that picks columns by position keeps working.
    let mut lines = vec![format!("{CSV_BOM}{CSV_HEADER}")];

    let mut sorted = expenses.to_vec();
    sorted.sort_by_key(|e| e.created_at);
    let (_, ledger) = decrypt_ledger(key, &directory, &sorted, payments);

    for expense in &sorted {
        let de = decrypt_expense(key, &directory, expense).ok();
        let name_owned = de.as_ref().map(|d| d.name.clone()).unwrap_or_default();
        let name = name_owned.as_str();
        let etype = de.as_ref().map(|d| format!("{:?}", d.expense_type)).unwrap_or_default();
        let date = de.as_ref().map(|d| d.date.as_str()).unwrap_or("");

        let decrypted_pmts: Vec<_> = ledger.iter().filter(|p| p.expense_id == directory.expense(expense.id)).collect();

        let payers = decrypted_pmts
            .iter()
            .filter(|dp| !dp.is_debt)
            .map(|dp| user_names.get(&dp.user_id).map(|s| s.as_str()).unwrap_or("?"))
            .collect::<Vec<_>>()
            .join("; ");

        let debtors = decrypted_pmts
            .iter()
            .filter(|dp| dp.is_debt)
            .map(|dp| user_names.get(&dp.user_id).map(|s| s.as_str()).unwrap_or("?"))
            .collect::<Vec<_>>()
            .join("; ");

        let pieces: Vec<(String, String)> = match de.as_ref() {
            Some(d) => crate::expenses::helpers::category_parts::split(d.category.as_deref(), d.amount, &d.parts)
                .into_iter()
                .map(|(c, a)| (categories.resolve(c, &d.name).export_label(), format!("{a:.2}")))
                .collect(),
            None => vec![(String::new(), String::new())],
        };
        let conversion = de.as_ref().and_then(|d| d.conversion());
        let original_amount = conversion.map(|(a, _, _)| format!("{a:.2}")).unwrap_or_default();
        let original_currency = conversion.map(|(_, c, _)| c).unwrap_or_default();
        let rate = conversion.map(|(_, _, r)| r.to_string()).unwrap_or_default();
        let description = de.as_ref().and_then(|d| d.description.as_deref()).unwrap_or_default();

        for (i, (category, amount)) in pieces.iter().enumerate() {
            let first = i == 0;
            lines.push(format!(
                "{},{},{},{},{},{},{},{},{},{},{},{}",
                csv_field(date),
                csv_field(name),
                csv_field(&etype),
                amount,
                csv_field(&currency),
                csv_field(&payers),
                csv_field(&debtors),
                csv_field(category),
                if first { original_amount.as_str() } else { "" },
                csv_field(if first { original_currency } else { "" }),
                if first { rate.as_str() } else { "" },
                csv_field(description),
            ));
        }
    }

    lines.join("\r\n")
}

pub(crate) fn to_json(
    key: &[u8; 32],
    project: &ProjectDto,
    users: &[User],
    expenses: &[Expense],
    payments: &[Payment],
) -> String {
    let dp = decrypt_project(key, project);
    let categories = categories_of(key, project);
    let wallets = crate::crypto::decrypt_json::<shared::ProjectPayload>(key, &project.payload)
        .map(|p| super::wallets::wallets(&p.extra))
        .unwrap_or_default();
    let directory = Directory::build();
    let proj_json = match &dp {
        Ok(p) => serde_json::json!({
            "id": p.id,
            "name": p.name,
            "description": p.description,
            "currency": p.currency,
            "status": format!("{:?}", p.status),
            "created_at": p.created_at.to_string(),
        }),
        Err(_) => serde_json::json!({ "id": project.id }),
    };

    let users_json: Vec<serde_json::Value> = users
        .iter()
        .map(|u| match decrypt_user(key, &directory, u) {
            Ok(du) => serde_json::json!({ "id": du.id.legacy_row(), "name": du.name, "removed": du.removed }),
            Err(_) => serde_json::json!({ "id": u.id }),
        })
        .collect();

    let expenses_json: Vec<serde_json::Value> = expenses
        .iter()
        .map(|e| match decrypt_expense(key, &directory, e) {
            Ok(de) => {
                let mut row = serde_json::json!({
                "id": de.id.legacy_row(),
                "name": de.name,
                "description": de.description,
                "amount": de.amount,
                "type": format!("{:?}", de.expense_type),
                "date": de.date,
                "category": category_label(&categories, &de),
                "source_amount": de.source_amount,
                "source_currency": de.source_currency,
                "rate": de.rate,
                "recurring_id": de.recurring_id,
                "estimate": de.estimate,
                "created_at": de.created_at.to_string(),
                });
                if !de.parts.is_empty() {
                    row["category_parts"] = de.parts.iter().map(|p| serde_json::json!({
                        "category": categories.resolve(Some(&p.category), "").export_label(),
                        "amount": p.amount,
                    })).collect();
                }
                if let Some(wallet) = de.wallet.as_deref().and_then(|id| wallets.iter().find(|w| w.id == id)) {
                    row["paid_with"] = serde_json::Value::String(wallet.name.clone());
                }
                row
            }
            Err(_) => serde_json::json!({ "id": e.id }),
        })
        .collect();

    let payments_json: Vec<serde_json::Value> = decrypt_ledger(key, &directory, expenses, payments)
        .1
        .iter()
        .map(|dp| {
            serde_json::json!({
                "id": dp.id,
                "expense_id": dp.expense_id.legacy_row(),
                "user_id": dp.user_id.legacy_row(),
                "is_debt": dp.is_debt,
                "amount": dp.amount,
            })
        })
        .collect();

    let data = serde_json::json!({
        "project": proj_json,
        "users": users_json,
        "expenses": expenses_json,
        "payments": payments_json,
    });
    serde_json::to_string_pretty(&data).unwrap_or_default()
}


/// Quotes a CSV field when it contains a delimiter, quote or newline, and neutralises a leading
/// formula character. Shared with `charts`.
///
/// Quoting alone is not enough: Excel and LibreOffice evaluate `"=1+1"` after unquoting, so a field
/// opening with `= + - @` (or a tab/CR that a spreadsheet trims first) is prefixed with `'`. Never
/// pass a formatted number through this - `-30.00` would become `'-30.00` and stop parsing.
pub(crate) fn csv_field(s: &str) -> String {
    let guarded = if s.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{s}")
    } else {
        s.to_string()
    };

    if guarded.contains([',', ';', '"', '\n', '\r']) {
        format!("\"{}\"", guarded.replace('"', "\"\""))
    } else {
        guarded
    }
}

fn slug(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' { c.to_ascii_lowercase() } else { '_' })
        .collect();
    s.trim_matches('_').to_string()
}

// Web: blob + anchor click, built through web-sys - eval is CSP-blocked (see `common::web_dom`).
#[cfg(target_arch = "wasm32")]
pub(crate) fn trigger_download(content: &str, filename: &str, mime_type: &str) {
    crate::common::web_dom::download(content, filename, mime_type);
}

// Mobile: the share sheet, on the file itself. It used to be written into the app's private
// data directory and announced with `alert()` - a path no other app can open on Android, and no
// dialog at all on iOS, whose webview implements no alert panel.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn trigger_download(content: &str, filename: &str, mime_type: &str) {
    if let Err(reason) = crate::common::share_file(filename, content.as_bytes(), mime_type) {
        if let Some(mut flash) = try_consume_context::<Signal<Option<crate::common::Flash>>>() {
            flash.set(Some(crate::common::Flash::err(tid!("export-failed", reason: reason))));
        }
    }
}

#[cfg(any(test, fuzzing))]
pub(crate) fn exercise_hostile(expenses: Vec<Expense>, payments: Vec<Payment>, users: Vec<User>, payload: shared::ProjectPayload) {
    use crate::common::test_fixtures::{make_project, TEST_KEY};

    let project = ProjectDto {
        payload: crate::crypto::encrypt_json(&TEST_KEY, &payload).unwrap(),
        ..make_project(&TEST_KEY, uuid::Uuid::nil(), "p", "EUR")
    };
    let _ = to_csv(&TEST_KEY, &project, &users, &expenses, &payments);
    let _ = to_json(&TEST_KEY, &project, &users, &expenses, &payments);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_fixtures::{make_expense, make_payment, make_user, test_key};
    use shared::ExpenseType;
    use uuid::Uuid;

    fn make_project(key: &[u8; 32], name: &str, currency: &str) -> ProjectDto {
        crate::common::test_fixtures::make_project(key, Uuid::nil(), name, currency)
    }

    // --- csv_field ---

    #[test]
    fn csv_field_plain() {
        assert_eq!(csv_field("hello"), "hello");
    }

    #[test]
    fn csv_field_with_comma() {
        assert_eq!(csv_field("a,b"), "\"a,b\"");
    }

    #[test]
    fn csv_field_with_quote() {
        assert_eq!(csv_field("say \"hi\""), "\"say \"\"hi\"\"\"");
    }

    #[test]
    fn csv_field_with_newline() {
        assert_eq!(csv_field("line1\nline2"), "\"line1\nline2\"");
    }

    #[test]
    fn csv_field_empty() {
        assert_eq!(csv_field(""), "");
    }

    #[test]
    fn csv_field_neutralises_formula_prefixes() {
        assert_eq!(csv_field("=1+1"), "'=1+1");
        assert_eq!(csv_field("+1"), "'+1");
        assert_eq!(csv_field("@SUM(A1)"), "'@SUM(A1)");
        assert_eq!(csv_field("-cmd"), "'-cmd");
    }

    #[test]
    fn csv_field_neutralises_whitespace_prefixes() {
        assert_eq!(csv_field("\t=1+1"), "'\t=1+1");
        assert_eq!(csv_field("\r=1+1"), "\"'\r=1+1\"");
    }

    #[test]
    fn csv_field_leaves_ordinary_text_alone() {
        assert_eq!(csv_field("Dinner"), "Dinner");
        assert_eq!(csv_field("1+1"), "1+1");
    }

    #[test]
    fn csv_field_guards_then_quotes() {
        assert_eq!(csv_field("=a,b"), "\"'=a,b\"");
    }

    #[test]
    fn csv_field_quotes_a_semicolon_so_a_semicolon_locale_keeps_one_cell() {
        assert_eq!(csv_field("x;=HYPERLINK(\"http://e.x\")"), "\"x;=HYPERLINK(\"\"http://e.x\"\")\"");
        assert_eq!(csv_field("a;b"), "\"a;b\"");
    }

    #[test]
    fn csv_amount_is_not_formula_guarded() {
        let k = test_key();
        let p = make_project(&k, "Trip", "EUR");
        let expenses = vec![make_expense(&k, 1, "Refund", -30.0, ExpenseType::Expense, "2024-06-01")];
        let csv = to_csv(&k, &p, &[], &expenses, &[]);
        assert!(csv.contains(",-30.00,"), "negative amount must stay numeric: {csv}");
        assert!(!csv.contains("'-30.00"));
    }

    #[test]
    fn csv_date_is_formula_guarded() {
        let k = test_key();
        let p = make_project(&k, "Trip", "EUR");
        let expenses =
            vec![make_expense(&k, 1, "Dinner", 10.0, ExpenseType::Expense, "=cmd|'/c calc'!A1")];
        let csv = to_csv(&k, &p, &[], &expenses, &[]);
        assert!(csv.contains("'=cmd"), "crafted date must be neutralised: {csv}");
    }

    // --- slug ---

    #[test]
    fn slug_lowercases() {
        assert_eq!(slug("Hello"), "hello");
    }

    #[test]
    fn slug_replaces_spaces() {
        assert_eq!(slug("My Project"), "my_project");
    }

    #[test]
    fn slug_keeps_hyphen() {
        assert_eq!(slug("my-project"), "my-project");
    }

    #[test]
    fn slug_trims_underscores() {
        assert_eq!(slug(" foo "), "foo");
    }

    #[test]
    fn slug_special_chars() {
        // '!' and trailing punctuation become '_', trimmed at ends
        assert_eq!(slug("!hello!"), "hello");
        // interior underscores stay
        assert_eq!(slug("My App!"), "my_app");
    }

    // --- to_csv ---

    #[test]
    fn csv_has_header() {
        let k = test_key();
        let p = make_project(&k, "Trip", "EUR");
        let csv = to_csv(&k, &p, &[], &[], &[]);
        assert!(csv.starts_with('\u{feff}'), "Excel needs the BOM to read UTF-8");
        assert!(csv.trim_start_matches('\u{feff}').starts_with("date,name,type,amount,currency,paid_by,owes,"));
    }

    fn columns(csv: &str) -> HashMap<String, String> {
        let mut lines = csv.trim_start_matches('\u{feff}').split("\r\n");
        let header: Vec<&str> = lines.next().unwrap().split(',').collect();
        let row: Vec<&str> = lines.next().unwrap().split(',').collect();
        assert_eq!(header.len(), row.len(), "{csv}");
        header.iter().map(|h| h.to_string()).zip(row.iter().map(|v| v.to_string())).collect()
    }

    #[test]
    fn csv_category_is_the_picked_one_or_the_inferred_one() {
        let k = test_key();
        let p = make_project(&k, "Trip", "EUR");
        let picked = vec![crate::common::test_fixtures::make_expense_with_category(&k, 1, "Pizza", "Loisirs")];
        assert_eq!(columns(&to_csv(&k, &p, &[], &picked, &[]))["category"], "Loisirs");
        let inferred = vec![make_expense(&k, 1, "Taxi", 10.0, ExpenseType::Expense, "2024-01-01")];
        assert_eq!(columns(&to_csv(&k, &p, &[], &inferred, &[]))["category"], "Transport");
    }

    fn converted(k: &[u8; 32]) -> Expense {
        let mut e = make_expense(k, 1, "Hotel", 92.0, ExpenseType::Expense, "2024-01-01");
        let mut payload: shared::ExpensePayload = crate::crypto::decrypt_json(k, &e.payload).unwrap();
        payload.source_currency = Some("CHF".into());
        payload.source_amount = Some(100.0);
        payload.rate = Some(0.92);
        payload.description = Some("two nights".into());
        e.payload = crate::crypto::encrypt_json(k, &payload).unwrap();
        e
    }

    fn converted_with_a_food_part(k: &[u8; 32]) -> Expense {
        let mut e = converted(k);
        let mut payload: shared::ExpensePayload = crate::crypto::decrypt_json(k, &e.payload).unwrap();
        payload.category = Some("Hébergement".into());
        payload.extra.insert("p".into(), serde_json::json!([{"c": "Nourriture", "a": 12.0}]));
        e.payload = crate::crypto::encrypt_json(k, &payload).unwrap();
        e
    }

    #[test]
    fn csv_writes_one_line_per_category_with_the_conversion_once() {
        let k = test_key();
        let p = make_project(&k, "Trip", "EUR");
        let csv = to_csv(&k, &p, &[], &[converted_with_a_food_part(&k)], &[]);
        let lines: Vec<Vec<&str>> = csv.split("\r\n").skip(1).map(|l| l.split(',').collect()).collect();
        assert_eq!(lines.len(), 2, "{csv}");
        assert_eq!((lines[0][3], lines[0][7], lines[0][8]), ("80.00", "Hébergement", "100.00"));
        assert_eq!((lines[1][3], lines[1][7], lines[1][8]), ("12.00", "Nourriture", ""));
    }

    #[test]
    fn csv_carries_the_original_currency_and_the_description() {
        let k = test_key();
        let p = make_project(&k, "Trip", "EUR");
        let c = columns(&to_csv(&k, &p, &[], &[converted(&k)], &[]));
        assert_eq!(c["amount"], "92.00");
        assert_eq!(c["original_amount"], "100.00");
        assert_eq!(c["original_currency"], "CHF");
        assert_eq!(c["rate"], "0.92");
        assert_eq!(c["description"], "two nights");
    }

    #[test]
    fn csv_leaves_the_conversion_empty_for_a_project_currency_expense() {
        let k = test_key();
        let p = make_project(&k, "Trip", "EUR");
        let expenses = vec![make_expense(&k, 1, "Dinner", 30.0, ExpenseType::Expense, "2024-06-01")];
        let c = columns(&to_csv(&k, &p, &[], &expenses, &[]));
        assert_eq!((c["original_amount"].as_str(), c["original_currency"].as_str(), c["rate"].as_str()), ("", "", ""));
    }

    #[test]
    fn json_carries_the_category_and_the_conversion() {
        let k = test_key();
        let p = make_project(&k, "Trip", "EUR");
        let json = to_json(&k, &p, &[], &[converted(&k)], &[]);
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        let e = &v["expenses"][0];
        assert_eq!(e["category"], "Hébergement");
        assert_eq!(e["source_currency"], "CHF");
        assert_eq!(e["source_amount"], 100.0);
        assert_eq!(e["rate"], 0.92);
        assert_eq!(e["estimate"], false);
        assert!(e.get("category_parts").is_none());
    }

    #[test]
    fn json_names_the_card_an_expense_was_paid_with() {
        let k = test_key();
        let mut p = make_project(&k, "Mes dépenses", "EUR");
        let mut project: shared::ProjectPayload = crate::crypto::decrypt_json(&k, &p.payload).unwrap();
        project.extra.insert("wallets".into(), serde_json::json!([{"id": "w-00000001", "name": "Visa"}]));
        p.payload = crate::crypto::encrypt_json(&k, &project).unwrap();
        let mut e = converted(&k);
        let mut payload: shared::ExpensePayload = crate::crypto::decrypt_json(&k, &e.payload).unwrap();
        payload.extra.insert("w".into(), serde_json::json!("w-00000001"));
        e.payload = crate::crypto::encrypt_json(&k, &payload).unwrap();
        let v: serde_json::Value = serde_json::from_str(&to_json(&k, &p, &[], &[e, converted(&k)], &[])).unwrap();
        assert_eq!(v["expenses"][0]["paid_with"], "Visa");
        assert!(v["expenses"][1].get("paid_with").is_none());
    }

    #[test]
    fn json_carries_the_category_parts() {
        let k = test_key();
        let p = make_project(&k, "Trip", "EUR");
        let v: serde_json::Value = serde_json::from_str(&to_json(&k, &p, &[], &[converted_with_a_food_part(&k)], &[])).unwrap();
        assert_eq!(v["expenses"][0]["category_parts"], serde_json::json!([{"category": "Nourriture", "amount": 12.0}]));
    }

    #[test]
    fn csv_one_expense_row() {
        let k = test_key();
        let p = make_project(&k, "Trip", "EUR");
        let users = vec![make_user(&k, 1, "Alice"), make_user(&k, 2, "Bob")];
        let expenses = vec![make_expense(&k, 1, "Dinner", 30.0, ExpenseType::Expense, "2024-06-01")];
        let payments = vec![
            make_payment(&k, 1, 1, 1, false, 30.0),
            make_payment(&k, 2, 1, 2, true, 15.0),
        ];
        let csv = to_csv(&k, &p, &users, &expenses, &payments);
        let rows: Vec<&str> = csv.split("\r\n").collect();
        assert_eq!(rows.len(), 2);
        let row = rows[1];
        assert!(row.contains("Dinner"));
        assert!(row.contains("EUR"));
    }

    #[test]
    fn csv_sorted_by_created_at() {
        let k = test_key();
        let p = make_project(&k, "Trip", "EUR");
        let expenses = vec![
            make_expense(&k, 1, "Later",   10.0, ExpenseType::Expense, "2024-06-10"),
            make_expense(&k, 2, "Earlier", 20.0, ExpenseType::Expense, "2024-06-01"),
        ];
        let csv = to_csv(&k, &p, &[], &expenses, &[]);
        let rows: Vec<&str> = csv.split("\r\n").collect();
        assert_eq!(rows.len(), 3); // header + 2 rows
    }

    #[test]
    fn csv_expense_name_with_comma_is_quoted() {
        let k = test_key();
        let p = make_project(&k, "Trip", "EUR");
        let expenses = vec![make_expense(&k, 1, "Food, drinks", 10.0, ExpenseType::Expense, "2024-01-01")];
        let csv = to_csv(&k, &p, &[], &expenses, &[]);
        assert!(csv.contains("\"Food, drinks\""));
    }

    #[test]
    fn csv_expense_row_contains_name() {
        let k = test_key();
        let p = make_project(&k, "Trip", "EUR");
        let expenses = vec![make_expense(&k, 1, "Reimb", 50.0, ExpenseType::Transfer, "2024-01-01")];
        let csv = to_csv(&k, &p, &[], &expenses, &[]);
        assert!(csv.contains("Reimb"));
    }

    // --- to_json ---

    #[test]
    fn json_contains_top_level_keys() {
        let k = test_key();
        let p = make_project(&k, "Trip", "EUR");
        let json = to_json(&k, &p, &[], &[], &[]);
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(v.get("project").is_some());
        assert!(v.get("users").is_some());
        assert!(v.get("expenses").is_some());
        assert!(v.get("payments").is_some());
    }

    #[test]
    fn json_project_name_matches() {
        let k = test_key();
        let p = make_project(&k, "Summer Trip", "USD");
        let json = to_json(&k, &p, &[], &[], &[]);
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["project"]["name"], "Summer Trip");
        assert_eq!(v["project"]["currency"], "USD");
    }

    #[test]
    fn json_users_and_expenses_serialized() {
        let k = test_key();
        let p = make_project(&k, "Trip", "EUR");
        let users = vec![make_user(&k, 1, "Alice"), make_user(&k, 2, "Bob")];
        let expenses = vec![make_expense(&k, 1, "Dinner", 60.0, ExpenseType::Expense, "2024-01-01")];
        let json = to_json(&k, &p, &users, &expenses, &[]);
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["users"].as_array().unwrap().len(), 2);
        assert_eq!(v["expenses"][0]["name"], "Dinner");
    }

    #[test]
    fn a_removed_participant_comes_back_removed_from_a_reimport() {
        let k = test_key();
        let p = make_project(&k, "Trip", "EUR");
        let gone = User {
            id: 2,
            payload: crate::crypto::encrypt_json(&k, &shared::UserPayload { name: "Bob".into(), removed: true, extra: Default::default() }).unwrap(),
            ..Default::default()
        };
        let json = to_json(&k, &p, &[make_user(&k, 1, "Alice"), gone], &[], &[]);
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!((v["users"][0]["removed"].clone(), v["users"][1]["removed"].clone()), (false.into(), true.into()));
        let plan = crate::projects::import_json::plan(json.as_bytes()).unwrap();
        assert_eq!(plan.removed, vec![false, true]);
        assert!(!plan.removed_unknown);
    }

    /// Byte for byte, BOM and CRLF included, so the fixtures are `-text` in `.gitattributes`.
    #[test]
    fn export_bytes_match_golden() {
        use crate::expenses::helpers::expense_modal_helpers::with_shares;
        use shared::time::Date;

        let k = test_key();
        let other = [0x11u8; 32];
        let p = make_project(&k, "Voyage, été", "EUR");
        let gone = User {
            id: 2,
            payload: crate::crypto::encrypt_json(&k, &shared::UserPayload { name: "Bob".into(), removed: true, extra: Default::default() }).unwrap(),
            ..Default::default()
        };
        let users = vec![make_user(&k, 1, "Alice"), gone, make_user(&other, 3, "Caché"), make_user(&k, 0, "Zoé"), make_user(&k, -4, "=Eve")];
        let at = |hours: i64| Date::from_ymd_opt(2026, 1, 1).unwrap().at_midnight().checked_add_seconds(hours * 3600).unwrap();
        let shared_payload = |e: &Expense, payers: &[(i32, f64)], debtors: &[(i32, f64)]| {
            let payload: shared::ExpensePayload = crate::crypto::decrypt_json(&k, &e.payload).unwrap();
            crate::crypto::encrypt_json(&k, &with_shares(payload, Some(1), payers, debtors)).unwrap()
        };
        let dinner = Expense { created_at: at(5), ..make_expense(&k, 1, "Dîner \"chez Zoé\"", 30.0, ExpenseType::Expense, "2024-06-01") };
        let mut hotel = Expense { id: 5, created_at: at(1), ..converted(&k) };
        hotel.payload = shared_payload(&hotel, &[(7, 92.0)], &[(1, 46.0), (3, 46.0)]);
        let gift = Expense { created_at: at(5), ..make_expense(&k, 6, "Cagnotte", 12.5, ExpenseType::Gain, "2024-06-02") };
        let hidden = Expense { created_at: at(2), ..make_expense(&other, 7, "Secret", 40.0, ExpenseType::Expense, "2024-06-03") };
        let mut refund = Expense { created_at: at(3), ..make_expense(&k, 8, "Remboursement", 20.0, ExpenseType::Transfer, "2024-06-04") };
        refund.payload = shared_payload(&refund, &[(2, 20.0)], &[(1, 20.0)]);
        let queued = Expense { created_at: at(0), ..make_expense(&k, -3, "-en attente", 9.99, ExpenseType::Expense, "2024-06-05") };
        let expenses = vec![dinner, hotel, gift, hidden, refund, queued];
        let payments = vec![
            make_payment(&k, 1, 1, 1, false, 30.0),
            make_payment(&k, 2, 1, 1, true, 15.0),
            make_payment(&k, 3, 1, 2, true, 15.0),
            make_payment(&k, 4, 6, 0, false, 12.5),
            make_payment(&k, 5, 6, -4, true, 6.25),
            make_payment(&k, 6, 6, 2, true, 6.25),
            make_payment(&k, 7, 7, 1, false, 40.0),
            make_payment(&k, 8, 7, 0, true, 40.0),
            make_payment(&k, 9, 5, 1, false, 92.0),
            make_payment(&k, 10, -3, 99, false, 9.99),
            make_payment(&k, 11, -3, 3, true, 9.99),
        ];
        for (name, actual) in [("export.csv", to_csv(&k, &p, &users, &expenses, &payments)), ("export.json", to_json(&k, &p, &users, &expenses, &payments))] {
            let path = crate::time_golden::fixture_path("ids", name);
            let expected = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            assert!(expected == actual.as_bytes(), "{name} differs from {}:\n{actual}", path.display());
        }
    }

    mod hostile_payloads {
        use crate::common::hostile;
        use proptest::prelude::*;

        proptest! {
            #![proptest_config(ProptestConfig::with_cases(300))]

            #[test]
            fn any_ledger_exports(expenses in hostile::expenses(), payments in hostile::payments(), users in hostile::users(), project in hostile::project_payload()) {
                crate::expenses::helpers::export::exercise_hostile(expenses, payments, users, project);
            }
        }
    }
}
