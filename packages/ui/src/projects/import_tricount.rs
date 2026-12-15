//! The Tricount import (DOCUMENTATION.md §7): the registry the apps fetch themselves and the server
//! proxies for the web, planned as an [`ImportPlan`] and written by the JSON import's writer,
//! resume included.

use api::tricount::tricount_controller::fetch_tricount_registry;
use api::tricount::tricount_models::{TricountImportRequest, TricountRegistry};
use dioxus::fullstack::Json;
use dioxus::prelude::*;
use shared::time::DateTime;
use shared::{round_currency, sums_to_total, ExpenseType};
use std::collections::HashSet;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, OnceLock};
use uuid::Uuid;

use crate::common::{error_message, ImportResume, LocalStorageState};
use crate::projects::import_json::{Dialect, ImportPlan, PlannedEntry as PlanEntry};
use crate::projects::import_write::{create_from_plan, finish_import, new_resume, prime_cache, source_digest, ImportFailure};
use crate::tid;

/// One Tricount entry, resolved to member uuids and validated, before any participant exists.
#[derive(Debug, PartialEq)]
struct PlannedEntry<'a> {
    name: &'a str,
    date: String,
    total: f64,
    kind: ExpenseType,
    payer: &'a str,
    debtors: Vec<(&'a str, f64)>,
}

/// The entries to import, or how many cannot be imported faithfully. Checked before the project
/// is created, so a refusal leaves nothing behind. An income is a gain received by its
/// `membership_owned`, its allocations the people it belongs to (issue #3, SPEC 15.9.6).
///
/// Only plain members (`RegistryMembershipNonUser`) become participants. An entry paid by, or
/// owed by, anyone else used to be imported without them - its debts landed on the last remaining
/// debtor, a wrong balance from day one with no warning. Entries without a description or an
/// amount are not expenses and are skipped, as before.
fn plan_entries<'a>(
    entries: impl Iterator<Item = &'a serde_json::Value>,
    members: &HashSet<&str>,
    to_local: impl Fn(DateTime) -> DateTime,
) -> Result<Vec<PlannedEntry<'a>>, usize> {
    let member = |membership: &'a serde_json::Value| {
        membership["RegistryMembershipNonUser"]["uuid"].as_str().filter(|u| members.contains(u))
    };
    let mut planned = Vec::new();
    let mut refused = 0;
    for entry in entries {
        let Some(name) = entry["description"].as_str().filter(|s| !s.is_empty()) else { continue };
        let Some(total) = entry["amount"]["value"].as_str().and_then(|s| s.parse::<f64>().ok())
        else {
            continue;
        };
        let kind = match entry["type_transaction"].as_str() {
            Some("BALANCE") => ExpenseType::Transfer,
            Some("NORMAL") | None => ExpenseType::Expense,
            Some("INCOME") => ExpenseType::Gain,
            Some(_) => {
                refused += 1;
                continue;
            }
        };
        let total = round_currency(total.abs());
        let date = entry_date(entry, &to_local);

        let Some(payer) = member(&entry["membership_owned"]) else {
            refused += 1;
            continue;
        };
        let mut debtors = Vec::new();
        let mut mapped = true;
        for alloc in entry["allocations"].as_array().into_iter().flatten() {
            let amount = alloc["amount"]["value"].as_str().and_then(|s| s.parse::<f64>().ok());
            let amount = round_currency(amount.unwrap_or(0.0).abs());
            if amount == 0.0 {
                continue;
            }
            match member(&alloc["membership"]) {
                Some(uuid) => debtors.push((uuid, amount)),
                None => mapped = false,
            }
        }
        // Tricount's allocations can round off against its own total, and imports bypass the form -
        // nothing else would catch it before the expense lands permanently flagged inconsistent.
        if !mapped || !balance_allocations(total, &mut debtors) {
            refused += 1;
            continue;
        }
        planned.push(PlannedEntry { name, date, total, kind, payer, debtors });
    }
    if refused > 0 {
        Err(refused)
    } else {
        Ok(planned)
    }
}

/// The day the user gave the entry (`date`; `created` is when it was saved). Tricount writes both
/// in UTC with the time of day kept, so an entry dated just after midnight in France reads as the
/// day before until it is moved into the importing device's zone. Only that exact format is read:
/// a day kept from any other would skip the move into the zone.
fn entry_date(entry: &serde_json::Value, to_local: impl Fn(DateTime) -> DateTime) -> String {
    ["date", "created"]
        .into_iter()
        .filter_map(|field| entry[field].as_str())
        .find_map(|s| tricount_day(s, &to_local))
        .unwrap_or_else(|| "2000-01-01".to_string())
}

fn tricount_day(s: &str, to_local: impl Fn(DateTime) -> DateTime) -> Option<String> {
    let utc = serde_json::from_value::<DateTime>(serde_json::Value::String(s.replacen(' ', "T", 1))).ok()?;
    let day = to_local(utc).date();
    (utc != DateTime::MAX && day.year() >= 1).then(|| day.ymd())
}

/// The registry as the JSON import's plan: one participant per plain member, in registry order,
/// and the entries of [`plan_entries`] in cents.
fn registry_plan(registry: &TricountRegistry, to_local: impl Fn(DateTime) -> DateTime) -> Result<ImportPlan, usize> {
    let members: Vec<_> = registry.memberships.iter().filter_map(|m| m.non_user.as_ref()).collect();
    let known: HashSet<&str> = members.iter().map(|m| m.uuid.as_str()).collect();
    let planned = plan_entries(registry.all_registry_entry.iter().filter_map(|w| w.entry.as_ref()), &known, to_local)?;
    let index = |uuid: &str| members.iter().position(|m| m.uuid == uuid).unwrap_or_default();
    let cents = |amount: f64| (amount * 100.0).round() as i64;
    let entries = planned
        .iter()
        .map(|p| PlanEntry {
            name: p.name.to_string(),
            date: p.date.clone(),
            kind: p.kind.clone(),
            total_cents: cents(p.total),
            payers: vec![(index(p.payer), cents(p.total))],
            debtors: p.debtors.iter().map(|(uuid, amount)| (index(uuid), cents(*amount))).collect(),
            category: None,
            description: None,
            conversion: None,
            estimate: false,
        })
        .collect();
    Ok(ImportPlan {
        dialect: Dialect::CountedImport,
        name: registry.title.clone(),
        currency: registry.currency.clone(),
        description: None,
        participants: members.iter().map(|m| m.alias.display_name.clone()).collect(),
        removed: vec![false; members.len()],
        entries,
        cents_adjusted: 0,
        inferred_categories: 0,
        legacy_negatives: 0,
        removed_unknown: false,
    })
}

/// What a resume checks it is sending again: every field a row is sealed from, in plan order.
/// A registry changed since the first try plans other rows under the same ids, and is refused.
pub fn plan_digest(plan: &ImportPlan) -> String {
    let entries: Vec<_> = plan
        .entries
        .iter()
        .map(|e| serde_json::json!([e.name, e.date, e.kind.as_str(), e.total_cents, e.payers, e.debtors]))
        .collect();
    let value = serde_json::json!([plan.name, plan.currency, plan.participants, entries]);
    source_digest(value.to_string().as_bytes())
}

pub type DeviceFetch = Arc<dyn Fn(String) -> Pin<Box<dyn Future<Output = Result<TricountRegistry, ServerFnError>> + Send>> + Send + Sync>;

static DEVICE_FETCH: OnceLock<DeviceFetch> = OnceLock::new();

/// Installed before launch by the Android and iOS entry point (backlog 25.20), like
/// `set_haptics_player`: the link then never reaches the server. The web leaves it unset.
pub fn set_device_fetch(fetch: DeviceFetch) {
    let _ = DEVICE_FETCH.set(fetch);
}

async fn fetch_registry<S, F>(device: Option<&DeviceFetch>, link: String, server: S) -> Result<TricountRegistry, ServerFnError>
where
    S: FnOnce(String) -> F,
    F: Future<Output = Result<TricountRegistry, ServerFnError>>,
{
    match device {
        Some(fetch) => fetch(link).await,
        None => server(link).await,
    }
}

/// The registry behind `link`, fetched by this device on the apps and through the server's proxy
/// on the web, then planned on this device.
pub async fn fetch_plan(link: String) -> Result<ImportPlan, String> {
    let registry = fetch_registry(DEVICE_FETCH.get(), link, |link| fetch_tricount_registry(Json(TricountImportRequest { tricount_key: link })))
        .await
        .map_err(|e| error_message(&e))?;
    registry_plan(&registry, crate::common::local_time::to_local).map_err(|refused| tid!("import-tricount-unimportable", count: refused as i64))
}

/// The first try: the project, its rows, the escrow and the badge. `Ok` carries the project and,
/// when the rows did not all land, the message to show over its page, where "Resume" waits.
/// `Err` means nothing exists on the server.
pub async fn import_tricount(
    ls_ctx: Signal<LocalStorageState>,
    unsent: Signal<Option<Uuid>>,
    link: String,
    signed_in: bool,
    account_key: Option<[u8; 32]>,
) -> Result<(Uuid, Option<String>), String> {
    let plan = fetch_plan(link.clone()).await?;
    let record = ImportResume { tricount: Some(link), ..new_resume(plan_digest(&plan), false) };
    match create_from_plan(ls_ctx, unsent, &plan, record, signed_in, |_| {}).await {
        Ok((key, project_id)) => {
            finish_import(project_id, key, signed_in, account_key).await;
            prime_cache(ls_ctx, project_id, key, plan.entries.len()).await;
            Ok((project_id, None))
        }
        Err(ImportFailure::NotCreated(message)) => Err(message),
        Err(ImportFailure::Unfinished { project_id, message }) => {
            if let Some(key) = crate::common::project_key(project_id) {
                prime_cache(ls_ctx, project_id, key, plan.entries.len()).await;
            }
            Ok((project_id, Some(message)))
        }
    }
}

/// Makes the debtors sum to the total exactly. A lone debtor owes the whole total whatever its
/// allocation says. Several absorb at most a cent each of rounding, pushed onto the last one; a
/// larger gap is bad data, and absorbing it silently moved someone's debt onto someone else.
fn balance_allocations<T>(total: f64, allocations: &mut [(T, f64)]) -> bool {
    let sum: f64 = allocations.iter().map(|(_, a)| a).sum();
    if sums_to_total(total, [sum]) {
        return true;
    }
    let count = allocations.len();
    let Some(last) = allocations.last_mut() else {
        return false;
    };
    if count > 1 && (total - sum).abs() > 0.01 * count as f64 + 1e-9 {
        return false;
    }
    let fixed = round_currency(last.1 + total - sum);
    if fixed < 0.0 {
        return false;
    }
    last.1 = fixed;
    true
}

#[cfg(test)]
mod tests {
    use super::{balance_allocations, entry_date, plan_digest, plan_entries, registry_plan, PlannedEntry};
    use api::tricount::tricount_models::TricountRegistry;
    use serde_json::{json, Value};
    use shared::time::DateTime;
    use shared::{sums_to_total, ExpensePayload, ExpenseType};
    use std::collections::HashSet;

    fn utc(at: DateTime) -> DateTime {
        at
    }

    fn registry(entries: &[Value]) -> TricountRegistry {
        let alias = |uuid: &str, name: &str| json!({ "RegistryMembershipNonUser": { "uuid": uuid, "alias": { "display_name": name } } });
        serde_json::from_value(json!({
            "title": "Ski",
            "currency": "EUR",
            "memberships": [alias("a", "Alice"), { "RegistryMembershipUser": {} }, alias("b", "Bob")],
            "all_registry_entry": entries.iter().map(|e| json!({ "RegistryEntry": e })).collect::<Vec<_>>(),
        }))
        .unwrap()
    }

    #[test]
    fn a_registry_seals_the_shares_the_modal_sealed_before_under_the_resume_ids() {
        use crate::common::test_fixtures::TEST_KEY;
        use crate::projects::import_write::sealed_expenses;
        let r = registry(&[entry(non_user("b"), &[(non_user("a"), "-20.00"), (non_user("b"), "-10.00")])]);
        let plan = registry_plan(&r, utc).unwrap();
        assert_eq!(plan.participants, ["Alice", "Bob"]);
        assert_eq!((plan.name.as_str(), plan.currency.as_str()), ("Ski", "EUR"));
        let seed = [7u8; 32];
        let rows = sealed_expenses(&TEST_KEY, uuid::Uuid::nil(), &plan, &[10, 20], &seed).unwrap();
        let payload: ExpensePayload = crate::crypto::decrypt_json(&TEST_KEY, &rows[0].payload).unwrap();
        assert_eq!((payload.name.as_str(), payload.amount, payload.date.as_str()), ("Dinner", 30.0, "2026-09-01"));
        let shares: Vec<_> = payload.shares.unwrap().iter().map(|s| (s.user_id, s.amount, s.is_debt)).collect();
        assert_eq!(shares, [(20, 30.0, false), (10, 20.0, true), (20, 10.0, true)]);
        let again = sealed_expenses(&TEST_KEY, uuid::Uuid::nil(), &registry_plan(&r, utc).unwrap(), &[10, 20], &seed).unwrap();
        assert_eq!(again[0].client_op_id, rows[0].client_op_id, "a resume sends the row under the id of the first try");
    }

    #[test]
    fn a_resume_refuses_a_registry_changed_since_the_first_try() {
        let dinner = entry(non_user("a"), &[(non_user("a"), "-15.00"), (non_user("b"), "-15.00")]);
        let first = plan_digest(&registry_plan(&registry(std::slice::from_ref(&dinner)), utc).unwrap());
        assert_eq!(plan_digest(&registry_plan(&registry(std::slice::from_ref(&dinner)), utc).unwrap()), first);
        let mut renamed = dinner.clone();
        renamed["description"] = json!("Lunch");
        let taxi = entry(non_user("b"), &[(non_user("a"), "-30.00")]);
        for changed in [vec![renamed], vec![taxi.clone(), dinner.clone()], vec![dinner, taxi]] {
            assert_ne!(plan_digest(&registry_plan(&registry(&changed), utc).unwrap()), first);
        }
    }

    #[test]
    fn a_refused_entry_refuses_the_registry_before_anything_is_planned() {
        let r = registry(&[entry(non_user("z"), &[(non_user("a"), "-30.00")])]);
        assert_eq!(registry_plan(&r, utc), Err(1));
    }

    fn non_user(uuid: &str) -> Value {
        json!({ "RegistryMembershipNonUser": { "uuid": uuid } })
    }

    fn entry(payer: Value, allocations: &[(Value, &str)]) -> Value {
        json!({
            "description": "Dinner",
            "created": "2026-09-01 20:00:00",
            "amount": { "value": "-30.00" },
            "membership_owned": payer,
            "allocations": allocations
                .iter()
                .map(|(m, a)| json!({ "membership": m, "amount": { "value": a } }))
                .collect::<Vec<_>>(),
        })
    }

    fn members() -> HashSet<&'static str> {
        ["a", "b"].into_iter().collect()
    }

    #[test]
    fn a_plain_split_is_planned() {
        let entries = [entry(non_user("a"), &[(non_user("a"), "-15.00"), (non_user("b"), "-15.00")])];
        let planned = plan_entries(entries.iter(), &members(), utc).unwrap();
        assert_eq!(
            planned,
            vec![PlannedEntry {
                name: "Dinner",
                date: "2026-09-01".to_string(),
                total: 30.0,
                kind: ExpenseType::Expense,
                payer: "a",
                debtors: vec![("a", 15.0), ("b", 15.0)],
            }]
        );
    }

    // The M11 case: a member with a Tricount account is another variant, and has no participant.
    #[test]
    fn a_debtor_who_is_not_a_plain_member_refuses_the_import() {
        let account_member = json!({ "RegistryMembershipUser": { "uuid": "c" } });
        let entries = [entry(non_user("a"), &[(non_user("a"), "-15.00"), (account_member, "-15.00")])];
        assert_eq!(plan_entries(entries.iter(), &members(), utc), Err(1));
    }

    #[test]
    fn an_unknown_payer_refuses_the_import() {
        let entries = [entry(non_user("z"), &[(non_user("a"), "-30.00")])];
        assert_eq!(plan_entries(entries.iter(), &members(), utc), Err(1));
    }

    #[test]
    fn allocations_far_from_the_total_refuse_the_import() {
        let entries = [entry(non_user("a"), &[(non_user("a"), "-10.00"), (non_user("b"), "-10.00")])];
        assert_eq!(plan_entries(entries.iter(), &members(), utc), Err(1));
    }

    #[test]
    fn entries_that_are_not_expenses_are_skipped_not_counted() {
        let entries = [json!({ "amount": { "value": "-5.00" } }), json!({ "description": "x" })];
        assert_eq!(plan_entries(entries.iter(), &members(), utc), Ok(vec![]));
    }

    #[test]
    fn the_date_the_user_entered_is_imported_not_the_creation_date() {
        let mut backdated = entry(non_user("a"), &[(non_user("a"), "-15.00"), (non_user("b"), "-15.00")]);
        backdated["created"] = json!("2026-11-26 08:45:58.670739");
        backdated["date"] = json!("2026-11-21 08:45:00.000000");
        let entries = [backdated];
        let planned = plan_entries(entries.iter(), &members(), utc).unwrap();
        assert_eq!(planned[0].date, "2026-11-21");
    }

    #[test]
    fn an_income_is_planned_as_a_gain_received_by_its_owner_for_its_allocations() {
        let income = json!({
            "description": "Refund",
            "type_transaction": "INCOME",
            "created": "2026-11-26 08:47:17.725938",
            "date": "2026-11-26 08:46:48.005000",
            "amount": { "value": "10.00" },
            "membership_owned": non_user("a"),
            "allocations": [
                { "membership": non_user("a"), "amount": { "value": "5.00" } },
                { "membership": non_user("b"), "amount": { "value": "5.00" } },
            ],
        });
        let entries = [income];
        let planned = plan_entries(entries.iter(), &members(), utc).unwrap();
        assert_eq!((planned[0].kind.clone(), planned[0].total, planned[0].payer), (ExpenseType::Gain, 10.0, "a"));
        assert_eq!(planned[0].debtors, vec![("a", 5.0), ("b", 5.0)]);
    }

    #[test]
    fn an_entry_type_this_build_does_not_know_refuses_the_import() {
        let mut unknown = entry(non_user("a"), &[(non_user("a"), "-30.00")]);
        unknown["type_transaction"] = json!("SOMETHING_NEW");
        let entries = [unknown];
        assert_eq!(plan_entries(entries.iter(), &members(), utc), Err(1));
    }

    #[test]
    fn a_balance_is_planned_as_a_transfer() {
        let mut balance = entry(non_user("a"), &[(non_user("b"), "-30.00"), (non_user("a"), "0.00")]);
        balance["type_transaction"] = json!("BALANCE");
        let entries = [balance];
        let planned = plan_entries(entries.iter(), &members(), utc).unwrap();
        assert_eq!(planned[0].kind, ExpenseType::Transfer);
        assert_eq!(planned[0].debtors, vec![("b", 30.0)]);
    }

    fn day(date: Option<&str>, created: Option<&str>, to_local: impl Fn(DateTime) -> DateTime) -> String {
        entry_date(&json!({ "date": date, "created": created }), to_local)
    }

    fn one_hour_east(utc: DateTime) -> DateTime {
        utc.checked_add_hours(1).unwrap()
    }

    #[test]
    fn a_utc_date_just_before_midnight_lands_on_the_local_day() {
        assert_eq!(day(Some("2026-11-20 23:30:00.000000"), None, one_hour_east), "2026-11-21");
        assert_eq!(day(Some("2026-11-20 23:30:00.000000"), None, utc), "2026-11-20");
    }

    #[test]
    fn a_missing_or_unreadable_date_falls_back_to_the_creation_then_a_fixed_day() {
        assert_eq!(day(None, Some("2026-11-26 08:45:58.670739"), utc), "2026-11-26");
        assert_eq!(day(Some("not a date"), Some("2026-11-26 08:45:58.670739"), utc), "2026-11-26");
        for other_format in ["2026-11-20", "2026-11-20T23:30:00Z", "2026-11-20 23:30:00+00:00", "2026-11-20 23:30", " 2026-11-21 08:00:00"] {
            assert_eq!(day(Some(other_format), Some("2026-11-26 08:45:58.670739"), one_hour_east), "2026-11-26", "{other_format}");
        }
        for out_of_range in ["-0001-01-01 00:00:00", "+10000-01-01 00:00:00"] {
            assert_eq!(day(Some(out_of_range), Some("2026-11-26 08:45:58"), utc), "2026-11-26", "{out_of_range}");
        }
        assert_eq!(day(Some("2026-02-30 10:00:00"), Some("2026-11-26 08:45:58"), utc), "2026-11-26");
        assert_eq!(day(Some("aéééééééé"), None, utc), "2000-01-01");
        assert_eq!(day(None, None, utc), "2000-01-01");
    }

    /// The registry behind issues #2 and #3, fetched from the reporter's public link on 2026-11-26.
    #[test]
    fn the_reporters_tricount_imports_its_incomes_as_gains_and_keeps_its_dates() {
        let fixture: Value = serde_json::from_str(include_str!("../../tests/fixtures/tricount-income-and-dates.json")).unwrap();
        let members: HashSet<&str> = fixture["members"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
        let entries = fixture["entries"].as_array().unwrap();
        let planned = plan_entries(entries.iter(), &members, utc).unwrap();
        let (p1, p2) = ("member-person1", "member-person2");
        let got: Vec<_> =
            planned.iter().map(|p| (p.name, p.date.as_str(), p.kind.clone(), p.total, p.payer, p.debtors.clone())).collect();
        assert_eq!(
            got,
            [
                ("Income P2 for P1&P2", "2026-11-26", ExpenseType::Gain, 10.0, p1, vec![(p1, 5.0), (p2, 5.0)]),
                ("Expense P2 for P1&P2", "2026-11-21", ExpenseType::Expense, 40.0, p2, vec![(p1, 20.0), (p2, 20.0)]),
                ("Expense P1 for P2", "2026-11-22", ExpenseType::Expense, 30.0, p1, vec![(p2, 30.0)]),
                ("Income P1 for P1&P2", "2026-11-26", ExpenseType::Gain, 20.0, p1, vec![(p1, 10.0), (p2, 10.0)]),
                ("Income P2 for P1", "2026-11-23", ExpenseType::Gain, 10.0, p2, vec![(p1, 10.0)]),
                ("Expense P2 for P1&P2", "2026-11-26", ExpenseType::Expense, 50.0, p2, vec![(p1, 25.0), (p2, 25.0)]),
                ("Expenses P1 for P1&P2", "2026-11-24", ExpenseType::Expense, 50.0, p1, vec![(p1, 25.0), (p2, 25.0)]),
            ],
            "the rows of project_data's the_reporters_ledger_balances_and_totals_as_tricount_shows_them"
        );
    }

    #[test]
    fn a_gap_beyond_a_cent_per_debtor_is_refused() {
        let mut allocations = vec![(1, 50.0), (2, 49.97)];
        assert!(!balance_allocations(100.0, &mut allocations));
    }

    #[test]
    fn absorbs_a_rounding_cent_on_the_last_allocation() {
        let mut allocations = vec![(1, 33.33), (2, 33.33), (3, 33.33)];
        assert!(balance_allocations(100.0, &mut allocations));
        assert_eq!(allocations[2].1, 33.34);
        assert!(sums_to_total(100.0, allocations.iter().map(|(_, a)| *a)));
    }

    #[test]
    fn leaves_an_exact_split_alone() {
        let mut allocations = vec![(1, 50.0), (2, 50.0)];
        assert!(balance_allocations(100.0, &mut allocations));
        assert_eq!(allocations, vec![(1, 50.0), (2, 50.0)]);
    }

    #[test]
    fn a_single_allocation_takes_the_whole_total() {
        let mut allocations = vec![(1, 9.99)];
        assert!(balance_allocations(10.0, &mut allocations));
        assert_eq!(allocations[0].1, 10.0);
    }

    #[test]
    fn an_over_allocation_is_trimmed() {
        let mut allocations = vec![(1, 50.0), (2, 50.01)];
        assert!(balance_allocations(100.0, &mut allocations));
        assert_eq!(allocations[1].1, 50.0);
    }

    #[test]
    fn an_empty_slice_is_refused_without_panicking() {
        assert!(!balance_allocations::<i32>(10.0, &mut []));
    }

    #[test]
    fn a_correction_that_would_go_negative_is_refused() {
        // 50.50 allocated against a 1.00 total is not a rounding artefact: absorbing it would owe
        // the last debtor −49.50. The entry is skipped instead.
        let mut allocations = vec![(1, 50.0), (2, 0.5)];
        assert!(!balance_allocations(1.0, &mut allocations));
        assert_eq!(allocations, vec![(1, 50.0), (2, 0.5)], "the slice must be left untouched");
    }

    #[test]
    fn a_lone_allocation_is_never_driven_negative() {
        // The only allocation always takes the whole total - it can't come out below zero.
        let mut allocations = vec![(1, 50.0)];
        assert!(balance_allocations(1.0, &mut allocations));
        assert_eq!(allocations[0].1, 1.0);
    }

    fn ready<T>(work: impl std::future::Future<Output = T>) -> T {
        use std::task::{Context, Poll, Waker};
        match std::pin::pin!(work).poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(out) => out,
            Poll::Pending => panic!("the fetch did not finish"),
        }
    }

    #[test]
    fn the_device_fetch_never_calls_the_server() {
        let device: super::DeviceFetch = std::sync::Arc::new(|link| {
            Box::pin(async move {
                assert_eq!(link, "https://tricount.com/AbC123");
                Ok(registry(&[]))
            })
        });
        let fetched = ready(super::fetch_registry(Some(&device), "https://tricount.com/AbC123".into(), |_| async {
            panic!("the server's fetch endpoint was called")
        }));
        assert_eq!(fetched.unwrap().title, "Ski");
    }

    #[test]
    fn without_a_device_fetch_the_server_fetches() {
        let mut asked = None;
        let fetched = ready(super::fetch_registry(None, "AbC123".into(), |link| {
            asked = Some(link);
            async { Ok(registry(&[])) }
        }));
        assert_eq!(fetched.unwrap().title, "Ski");
        assert_eq!(asked.as_deref(), Some("AbC123"));
    }
}
