use api::account_projects::account_projects_controller::upsert_account_project;
use api::tricount::tricount_controller::fetch_tricount_registry;
use api::tricount::tricount_models::TricountImportRequest;
use dioxus::fullstack::Json;
use dioxus::prelude::*;
use crate::tid;
use shared::time::DateTime;
use shared::{
    round_currency, sums_to_total, Account as AccountData, CreatableExpense, CreatableProject,
    CreatableUser, EncryptedPair, ExpensePayload, ExpenseType, ProjectPayload,
    UpsertAccountProject,
};

use crate::entity_ids::{add_participants, new_expense, new_participant};
use std::collections::HashSet;
use uuid::Uuid;

use crate::common::creator_proof::new_creator_proof;
use crate::common::{add_project_fresh, error_message, LocalStorageState, NativeClipboardReader, SheetBar, SheetFooter, SHEET_TITLE};
use crate::crypto::{
    claim_token, claim_verifier, encrypt_padded_json, generate_key,
    wrap_key, WrapUse,
};
use crate::expenses::helpers::expense_modal_helpers::with_shares;
use crate::projects::import_write::{expense_batches, ids_by_payload, prime_cache, send_expense_batches};
use crate::route::Route;

#[derive(Props, Clone, PartialEq)]
pub struct ImportTricountModalProps {
    pub on_close: EventHandler<()>,
}

#[component]
pub fn ImportTricountModal(props: ImportTricountModalProps) -> Element {
    crate::common::use_modal_focus("import-tricount-modal");
    let mut tricount_key = use_signal(String::new);
    let mut error_msg: Signal<Option<String>> = use_signal(|| None);
    let mut loading = use_signal(|| false);
    // The creation a press left unknown, which the next press settles before anything else.
    let unsent: Signal<Option<uuid::Uuid>> = use_signal(|| None);

    // WebView only: a native paste (long-press → Coller) never reaches oninput there. On web
    // oninput already fires on paste, and this listener would need eval - CSP-blocked
    // (`common::web_dom`).
    #[cfg(not(target_arch = "wasm32"))]
    use_effect(move || {
        spawn(async move {
            let mut eval = document::eval(
                r#"(function(){var i=document.getElementById('tricount-link-input');if(!i)return;i.addEventListener('paste',function(e){var t=(e.clipboardData||window.clipboardData).getData('text/plain');if(t)dioxus.send(t);});})()"#,
            );
            while let Ok(val) = eval.recv::<serde_json::Value>().await {
                if let Some(text) = val.as_str() {
                    let text = text.trim().to_string();
                    if !text.is_empty() {
                        tricount_key.set(text);
                        error_msg.set(None);
                    }
                }
            }
        });
    });

    let clipboard_ctx = use_context::<Option<NativeClipboardReader>>();

    let nav = use_navigator();
    let auth_ctx = use_context::<Signal<Option<AccountData>>>();
    let account_key_ctx = use_context::<Signal<Option<[u8; 32]>>>();
    let ls_ctx = use_context::<Signal<LocalStorageState>>();

    let on_submit = move |e: FormEvent| {
        e.prevent_default();
        let key_input = tricount_key().trim().to_string();
        if key_input.is_empty() {
            error_msg.set(Some(tid!("import-tricount-key-required")));
            return;
        }
        loading.set(true);
        error_msg.set(None);

        let is_auth = auth_ctx().is_some();
        let account_key = account_key_ctx();

        spawn(async move {
    // Server-side HTTP proxy.
            let registry =
                match fetch_tricount_registry(Json(TricountImportRequest { tricount_key: key_input }))
                    .await
                {
                    Ok(r) => r,
                    Err(e) => {
                        error_msg.set(Some(error_message(&e)));
                        loading.set(false);
                        return;
                    }
                };

            let members: Vec<_> =
                registry.memberships.iter().filter_map(|m| m.non_user.as_ref()).collect();
            let known: HashSet<&str> = members.iter().map(|m| m.uuid.as_str()).collect();
            let planned = match plan_entries(
                registry.all_registry_entry.iter().filter_map(|w| w.entry.as_ref()),
                &known,
                crate::common::local_time::to_local,
            ) {
                Ok(p) => p,
                Err(refused) => {
                    error_msg.set(Some(if refused.income > 0 {
                        tid!("import-tricount-income", count: refused.income as i64)
                    } else {
                        tid!("import-tricount-unimportable", count: refused.other as i64)
                    }));
                    loading.set(false);
                    return;
                }
            };

            let fresh_key = generate_key();

            let demo = crate::common::persist::is_demo();
            let (creator_secret, creator_verifier) = new_creator_proof(!is_auth && !demo);
            let seal = |id, key: &[u8; 32]| {
                let payload = encrypt_padded_json(key, &ProjectPayload {
                    name: registry.title.clone(),
                    currency: registry.currency.clone(),
                    description: None,
                    status: Some(shared::ProjectStatus::Ongoing),
                    extra: Default::default(),
                })
                .map_err(|_| tid!("import-tricount-encryption-failed"))?;
                Ok(CreatableProject {
                    id: Some(id),
                    payload,
                    claim_verifier: Some(claim_verifier(key).to_vec()),
                    demo,
                    creator_verifier: creator_verifier.clone(),
                })
            };
            // Stored the moment the project exists (`add_project_fresh`), not after the last request:
            // a failure in the participants or expenses step used to leave a project nobody could
            // ever decrypt. A partial import now stays in the list, openable and leavable.
            let made = match add_project_fresh(ls_ctx, Some(unsent), &fresh_key, creator_secret, seal).await {
                Ok(made) => made,
                Err(e) => {
                    error_msg.set(Some(e.message()));
                    loading.set(false);
                    return;
                }
            };
            let (project, enc_key) = (made.project, made.key);

            let creatables: Vec<CreatableUser> = match members
                .iter()
                .map(|m| new_participant(&enc_key, project.id, m.alias.display_name.clone()))
                .collect::<Result<Vec<_>, String>>()
            {
                Ok(v) => v,
                Err(e) => {
                    error_msg.set(Some(e));
                    loading.set(false);
                    return;
                }
            };

            let sent: Vec<(String, EncryptedPair)> =
                members.iter().zip(&creatables).map(|(m, c)| (m.uuid.clone(), c.payload.clone())).collect();
            let created_users = if creatables.is_empty() {
                vec![]
            } else {
                match add_participants(&enc_key, creatables).await {
                    Ok(u) => u,
                    Err(e) => {
                        error_msg.set(Some(error_message(&e)));
                        loading.set(false);
                        return;
                    }
                }
            };

            let uuid_to_id = ids_by_payload(&sent, &created_users);

            let mut expenses_batch: Vec<CreatableExpense> = Vec::new();
            for entry in &planned {
                // Every uuid was checked against `known` by `plan_entries`, and `uuid_to_id` holds
                // one participant per member: a miss here means `add_user` returned fewer rows.
                let (Some(&payer_id), Some(debtor_ids)) = (
                    uuid_to_id.get(entry.payer),
                    entry.debtors.iter().map(|(u, a)| uuid_to_id.get(*u).map(|id| (*id, *a))).collect::<Option<Vec<_>>>(),
                ) else {
                    error_msg.set(Some(tid!("import-tricount-unimportable", count: 1i64)));
                    loading.set(false);
                    return;
                };

                let Ok(expense) = imported_expense(&enc_key, project.id, entry, payer_id, &debtor_ids) else {
                    error_msg.set(Some(tid!("import-tricount-encryption-failed")));
                    loading.set(false);
                    return;
                };
                expenses_batch.push(expense);
            }

            if let Err(e) = send_expense_batches(&enc_key, expense_batches(expenses_batch), |_| {}).await {
                error_msg.set(Some(error_message(&e)));
                loading.set(false);
                return;
            }

            // user_id is None - the user identifies themselves later via UserSelectionModal, which
            // is also what attaches the claim label. Nothing to claim here yet.
            if is_auth {
                let escrowed = upsert_account_project(Json(UpsertAccountProject {
                    key: account_key.and_then(|ak| wrap_key(&ak, WrapUse::Escrow(project.id), &enc_key)),
                    project_id: project.id,
                    user_id: None,
                    claim_label: None,
                    claim_token: Some(claim_token(&enc_key).to_vec()),
                    amk_epoch: crate::auth::account_key::held_amk_epoch(),
                }))
                .await;
                crate::auth::account_key::note(&escrowed);
            }

            crate::badges::award(crate::badges::DEMENAGEMENT);
            prime_cache(ls_ctx, project.id, enc_key, planned.len()).await;
            props.on_close.call(());
            nav.push(Route::ExpensesPage { project_id: project.id });
        });
    };

    let on_close = props.on_close;

    rsx! {
        div {
            id: "import-tricount-modal",
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "import-tricount-modal-title",
            tabindex: "-1",
            div { class: "modal-box max-w-sm p-0 flex flex-col",
                SheetBar { close_id: "import-tricount-close", task: true, on_close,
                    h2 { id: "import-tricount-modal-title", class: SHEET_TITLE, {tid!("projects-import-tricount")} }
                }
                form { class: "flex flex-col flex-1 overflow-hidden", onsubmit: on_submit,
                    div { class: "flex-1 overflow-y-auto px-5 pt-1 pb-4 flex flex-col gap-4",
                        if let Some(err) = error_msg() {
                            div { role: "alert", class: "alert alert-error text-sm", "{err}" }
                        }
                        fieldset { class: "fieldset",
                            label { class: "fieldset-legend", r#for: "tricount-link-input", {tid!("import-tricount-link-label")} }
                            div { class: "join w-full",
                                input {
                                    id: "tricount-link-input",
                                    class: "input join-item flex-1 min-w-0",
                                    r#type: "text",
                                    inputmode: "url",
                                    autocapitalize: "off",
                                    autocorrect: "off",
                                    spellcheck: "false",
                                    placeholder: "https://tricount.com/AbCdEf123",
                                    value: "{tricount_key}",
                                    oninput: move |e| tricount_key.set(e.value()),
                                }
                                button {
                                    id: "paste-btn",
                                    r#type: "button",
                                    class: "btn btn-outline join-item shrink-0",
                                    onclick: move |_| {
                                        match &clipboard_ctx {
                                            Some(reader) => {
                                                if let crate::common::ClipboardRead::Text(text) = reader() {
                                                    let text = text.trim().to_string();
                                                    if !text.is_empty() {
                                                        tricount_key.set(text);
                                                        error_msg.set(None);
                                                    }
                                                }
                                            }
                                            None => {
                                                spawn(async move {
                                                    #[cfg(target_arch = "wasm32")]
                                                    let pasted = crate::common::web_dom::read_clipboard()
                                                        .await;
                                                    #[cfg(not(target_arch = "wasm32"))]
                                                    let pasted = document::eval(
                                                            crate::common::READ_CLIPBOARD_JS,
                                                        )
                                                        .await
                                                        .ok()
                                                        .and_then(|v| v.as_str().map(str::to_string));
                                                    if let Some(text) = pasted {
                                                        let text = text.trim().to_string();
                                                        if !text.is_empty() {
                                                            tricount_key.set(text);
                                                            error_msg.set(None);
                                                        }
                                                    }
                                                });
                                            }
                                        }
                                    },
                                    {tid!("paste")}
                                }
                            }
                        }
                    }
                    SheetFooter {
                        on_cancel: props.on_close,
                        button {
                            id: "import-tricount-submit",
                            r#type: "submit",
                            class: "btn btn-primary",
                            disabled: loading(),
                            if loading() { {tid!("importing")} } else { {tid!("import")} }
                        }
                    }
                }
            }
            div { class: "modal-backdrop", onclick: move |_| props.on_close.call(()) }
        }
    }
}

/// One Tricount entry, resolved to member uuids and validated, before any participant exists.
#[derive(Debug, PartialEq)]
struct PlannedEntry<'a> {
    name: &'a str,
    date: String,
    total: f64,
    transfer: bool,
    payer: &'a str,
    debtors: Vec<(&'a str, f64)>,
}

/// How many entries cannot be imported faithfully. Incomes are counted apart: a Counted gain
/// credits whoever received the money, where Tricount has them owe it (issue #3).
#[derive(Debug, PartialEq)]
struct Refused {
    income: usize,
    other: usize,
}

/// The entries to import, or how many cannot be imported faithfully. Checked before the project
/// is created, so a refusal leaves nothing behind.
///
/// Only plain members (`RegistryMembershipNonUser`) become participants. An entry paid by, or
/// owed by, anyone else used to be imported without them - its debts landed on the last remaining
/// debtor, a wrong balance from day one with no warning. Entries without a description or an
/// amount are not expenses and are skipped, as before.
fn plan_entries<'a>(
    entries: impl Iterator<Item = &'a serde_json::Value>,
    members: &HashSet<&str>,
    to_local: impl Fn(DateTime) -> DateTime,
) -> Result<Vec<PlannedEntry<'a>>, Refused> {
    let member = |membership: &'a serde_json::Value| {
        membership["RegistryMembershipNonUser"]["uuid"].as_str().filter(|u| members.contains(u))
    };
    let mut planned = Vec::new();
    let mut refused = Refused { income: 0, other: 0 };
    for entry in entries {
        let Some(name) = entry["description"].as_str().filter(|s| !s.is_empty()) else { continue };
        let Some(total) = entry["amount"]["value"].as_str().and_then(|s| s.parse::<f64>().ok())
        else {
            continue;
        };
        let transfer = match entry["type_transaction"].as_str() {
            Some("BALANCE") => true,
            Some("NORMAL") | None => false,
            Some("INCOME") => {
                refused.income += 1;
                continue;
            }
            Some(_) => {
                refused.other += 1;
                continue;
            }
        };
        let total = round_currency(total.abs());
        let date = entry_date(entry, &to_local);

        let Some(payer) = member(&entry["membership_owned"]) else {
            refused.other += 1;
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
            refused.other += 1;
            continue;
        }
        planned.push(PlannedEntry { name, date, total, transfer, payer, debtors });
    }
    if refused.income + refused.other > 0 {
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

/// No conversion: the imported project adopts the Tricount registry's own currency, so every amount
/// is already in the project currency.
fn imported_expense(
    key: &[u8; 32],
    project_id: Uuid,
    entry: &PlannedEntry,
    payer_id: i32,
    debtor_ids: &[(i32, f64)],
) -> Result<CreatableExpense, String> {
    let expense_type = if entry.transfer { ExpenseType::Transfer } else { ExpenseType::Expense };
    let payload = ExpensePayload {
        name: entry.name.to_string(),
        amount: entry.total,
        expense_type: expense_type.as_str().to_string(),
        date: entry.date.clone(),
        description: None,
        category: None,
        source_currency: None,
        source_amount: None,
        rate: None,
        recurring_id: None,
        estimate: false,
        author_id: None,
        shares: None,
        extra: Default::default(),
    };
    let payload = with_shares(payload, Some(payer_id), &[(payer_id, entry.total)], debtor_ids);
    new_expense(key, project_id, Uuid::new_v4(), payload, None)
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
    use super::{balance_allocations, entry_date, imported_expense, plan_entries, PlannedEntry, Refused};
    use serde_json::{json, Value};
    use shared::time::DateTime;
    use shared::{sums_to_total, EncryptedPair, User};
    use std::collections::HashSet;

    fn utc(at: DateTime) -> DateTime {
        at
    }

    #[test]
    fn every_imported_expense_seals_the_id_it_sends_in_clear() {
        use crate::common::test_fixtures::TEST_KEY;
        use shared::entity::{read, Slot};
        let entry = PlannedEntry { name: "Dinner", date: "2026-09-01".to_string(), total: 30.0, transfer: false, payer: "a", debtors: vec![] };
        let created = imported_expense(&TEST_KEY, uuid::Uuid::nil(), &entry, 1, &[(1, 15.0), (2, 15.0)]).unwrap();
        let eid = created.client_op_id.expect("an id in clear");
        assert_eq!(read(&crate::crypto::decrypt(&TEST_KEY, &created.payload).unwrap(), Slot::Expense), Ok(Some(eid)));
        let again = imported_expense(&TEST_KEY, uuid::Uuid::nil(), &entry, 1, &[(1, 15.0), (2, 15.0)]).unwrap();
        assert_ne!(again.client_op_id, Some(eid), "one id per row");
    }

    fn pair(iv: &str) -> EncryptedPair {
        EncryptedPair { ct: "same-alias".into(), iv: iv.into() }
    }

    #[test]
    fn members_get_their_own_row_whatever_order_the_server_returns() {
        let sent = vec![("alice-1".to_string(), pair("iv-1")), ("alice-2".to_string(), pair("iv-2"))];
        let created = vec![
            User { id: 20, payload: pair("iv-2"), ..Default::default() },
            User { id: 10, payload: pair("iv-1"), ..Default::default() },
        ];
        let ids = crate::projects::import_write::ids_by_payload(&sent, &created);
        assert_eq!(ids.get("alice-1"), Some(&10));
        assert_eq!(ids.get("alice-2"), Some(&20));
    }

    #[test]
    fn a_member_without_its_row_gets_no_id() {
        let sent = vec![("a".to_string(), pair("iv-1")), ("b".to_string(), pair("iv-2"))];
        let created = vec![User { id: 10, payload: pair("iv-3"), ..Default::default() }];
        assert!(crate::projects::import_write::ids_by_payload(&sent, &created).is_empty());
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
                transfer: false,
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
        assert_eq!(plan_entries(entries.iter(), &members(), utc), Err(Refused { income: 0, other: 1 }));
    }

    #[test]
    fn an_unknown_payer_refuses_the_import() {
        let entries = [entry(non_user("z"), &[(non_user("a"), "-30.00")])];
        assert_eq!(plan_entries(entries.iter(), &members(), utc), Err(Refused { income: 0, other: 1 }));
    }

    #[test]
    fn allocations_far_from_the_total_refuse_the_import() {
        let entries = [entry(non_user("a"), &[(non_user("a"), "-10.00"), (non_user("b"), "-10.00")])];
        assert_eq!(plan_entries(entries.iter(), &members(), utc), Err(Refused { income: 0, other: 1 }));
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
    fn an_income_refuses_the_import() {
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
        assert_eq!(plan_entries(entries.iter(), &members(), utc), Err(Refused { income: 1, other: 0 }));
    }

    #[test]
    fn an_entry_type_this_build_does_not_know_refuses_the_import() {
        let mut unknown = entry(non_user("a"), &[(non_user("a"), "-30.00")]);
        unknown["type_transaction"] = json!("SOMETHING_NEW");
        let entries = [unknown];
        assert_eq!(plan_entries(entries.iter(), &members(), utc), Err(Refused { income: 0, other: 1 }));
    }

    #[test]
    fn a_balance_is_planned_as_a_transfer() {
        let mut balance = entry(non_user("a"), &[(non_user("b"), "-30.00"), (non_user("a"), "0.00")]);
        balance["type_transaction"] = json!("BALANCE");
        let entries = [balance];
        let planned = plan_entries(entries.iter(), &members(), utc).unwrap();
        assert!(planned[0].transfer);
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
    fn the_reporters_tricount_is_refused_for_its_incomes_and_keeps_its_dates_without_them() {
        let fixture: Value = serde_json::from_str(include_str!("../../../tests/fixtures/tricount-income-and-dates.json")).unwrap();
        let members: HashSet<&str> = fixture["members"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
        let entries = fixture["entries"].as_array().unwrap();
        assert_eq!(plan_entries(entries.iter(), &members, utc), Err(Refused { income: 3, other: 0 }));

        let expenses: Vec<&Value> = entries.iter().filter(|e| e["type_transaction"] == "NORMAL").collect();
        let planned = plan_entries(expenses.into_iter(), &members, utc).unwrap();
        let dates: Vec<(&str, &str)> = planned.iter().map(|p| (p.name, p.date.as_str())).collect();
        assert_eq!(
            dates,
            [
                ("Expense P2 for P1&P2", "2026-11-21"),
                ("Expense P1 for P2", "2026-11-22"),
                ("Expense P2 for P1&P2", "2026-11-26"),
                ("Expenses P1 for P1&P2", "2026-11-24"),
            ]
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
}
