use dioxus::fullstack::Json;
use crate::expenses::helpers::category_parts::{read_parts, validated, write_parts, CategoryPart};
use crate::expenses::helpers::wallets::{live, set_wallet, wallet_of, Wallet};
use dioxus::prelude::*;
use crate::tid;
use shared::{
    EditableExpense, Expense, ExpensePayload, ExpenseType, ExpenseWithPayments, HistoryAction,
    HistoryEntity, HistoryPayload, Payment, User,
};
use crate::entity_ids::{decrypt_row, edited_expense, sealed_history};
use crate::ids::Directory;
use uuid::Uuid;

use api::recurring::recurring_controller::edit_recurring_expense;

use crate::common::{
    enqueue, format_date, fx_cache, Flash, ProjectKey, Queue, QueuedOp,
};
use crate::common::offline_queue::BUILD;
use crate::common::queue_intent::edit_of;
use crate::expenses::hooks::use_project_store::ProjectStore;
use crate::recurring::model::{RecurringPayload, Template};
use crate::recurring::requests::{edit_request, history};
use crate::recurring::split::side_from_entries;
use crate::recurring::view::{next_date, state, template_from_form, RuleState};

use super::expense_form::ExpenseForm;
use super::super::helpers::expense_form_helpers::{init_entries_from_payments, UserEntry};
use super::super::helpers::expense_modal_helpers::{
    conversion_matches_total, expense_payload, resolve_conversion, validate_expense_form,
    with_shares, Conversion, ValidatedExpense,
};
use super::super::hooks::use_fx_rates::use_fx_rates;
use crate::decrypted::{decrypt_expense_payments, pickable_users, user_names};

#[derive(Props, Clone, PartialEq)]
pub struct EditExpenseModalProps {
    pub on_close: EventHandler<()>,
    /// The row as the queued edit will leave it, for the store to show before the replay lands.
    pub on_edited: EventHandler<ExpenseWithPayments>,
    pub expense: Expense,
    pub payments: Vec<Payment>,
    pub users: Vec<User>,
    pub project_id: Uuid,
    pub stored_user_id: Option<i32>,
    pub currency: String,
    /// The personal project's form: no participants, no transfer (backlog 29.2).
    pub personal: bool,
}

#[component]
pub fn EditExpenseModal(props: EditExpenseModalProps) -> Element {
    let key_ctx = use_context::<ProjectKey>().0;
    let key_snap = key_ctx();

    let expense_id = props.expense.id;
    let past_names = use_hook(|| crate::expenses::helpers::name_suggestions::project_past_names(props.project_id, Some(crate::ids::Directory::build().expense(expense_id))));

    // Decrypt initial expense values from single payload blob
    let decrypted_payload = key_snap
        .as_ref()
        .and_then(|k| decrypt_row::<ExpensePayload>(k, &props.expense.payload).ok());
    let expense_author_id =
        decrypted_payload.as_ref().and_then(|ep| ep.author_id).or(props.expense.author_id);

    let (initial_name, initial_date, initial_amount, initial_type, initial_category) =
        decrypted_payload
            .as_ref()
            .map(|ep| {
                let etype = ExpenseType::parse(&ep.expense_type).unwrap_or(ExpenseType::Expense);
                (ep.name.clone(), ep.date.clone(), ep.amount, etype, ep.category.clone())
            })
            .unwrap_or_else(|| {
                let today = crate::common::today_iso();
                (String::new(), today, 0.0, ExpenseType::Expense, None)
            });

    // The currency, amount and rate this expense was booked at, taken from the payload and **not
    // refetched**. Editing the name of a three-week-old expense must not silently reprice it at
    // today's rate; only deliberately changing the currency clears the stored rate.
    //
    // All three or none: a payload carrying only some of them is treated as project-currency, the
    // same reading `DecryptedExpense::conversion` applies.
    let stored_conversion = decrypted_payload.as_ref().and_then(|ep| {
        let currency = ep.source_currency.clone()?;
        let amount = ep.source_amount?;
        let rate = ep.rate?;
        (amount.is_finite() && shared::is_valid_rate(rate)).then_some((currency, amount, rate))
    });

    // Pre-decrypt all payments for payer/debtor initialization
    let directory = Directory::build();
    let decrypted_payments = key_snap
        .as_ref()
        .map(|k| decrypt_expense_payments(k, &directory, &props.expense, &props.payments))
        .unwrap_or_default();

    let involved: Vec<i32> = props
        .users
        .iter()
        .filter(|u| decrypted_payments.iter().any(|p| p.user_id == directory.participant(u.id)))
        .map(|u| u.id)
        .collect();
    let users = pickable_users(key_snap.as_ref(), &props.users, &involved);
    // Names for display - blank when the key is unavailable.
    let names = user_names(key_snap.as_ref(), &users);

    let expense_name = use_signal(|| initial_name.clone());
    let date_str = use_signal(|| initial_date.clone());
    let total_amount = use_signal(|| initial_amount);
    let expense_type = use_signal(|| initial_type.clone());

    // Prefilled from the payload: the form opens showing what was entered, at the rate it was
    // entered at. `rate_input` is seeded with the stored rate rather than left blank, because blank
    // means "use this month's InforEuro rate" - which is exactly the silent repricing to avoid.
    let init_currency = stored_conversion
        .as_ref()
        .map(|(c, _, _)| c.clone())
        .unwrap_or_else(|| props.currency.clone());
    let expense_currency = use_signal(move || init_currency);
    let init_source = stored_conversion.as_ref().map(|(_, a, _)| *a).unwrap_or(initial_amount);
    let source_amount = use_signal(move || init_source);
    let init_rate =
        stored_conversion.as_ref().map(|(_, _, r)| r.to_string()).unwrap_or_default();
    let rate_input: Signal<String> = use_signal(move || init_rate);
    let category: Signal<Option<String>> = use_signal(|| initial_category.clone());
    let init_parts = decrypted_payload.as_ref().map(|ep| read_parts(&ep.extra, ep.amount)).unwrap_or_default();
    let parts: Signal<Vec<CategoryPart>> = use_signal(move || init_parts);
    let floor_reached = try_use_context::<Signal<crate::common::LocalStorageState>>().is_some_and(|ls| ls.read().f2a_floor);
    let parts_door = props.personal && floor_reached;
    let init_wallet = decrypted_payload.as_ref().and_then(|ep| wallet_of(&ep.extra));
    let payers_share_mode = use_signal(|| false);
    let debtors_share_mode = use_signal(|| false);

    let init_payments_p = decrypted_payments.clone();
    let init_users_p = users.clone();
    let init_names_p = names.clone();
    let payers: Signal<Vec<UserEntry>> = use_signal(move || {
        init_entries_from_payments(&init_users_p, &directory, &init_names_p, &init_payments_p, false)
    });

    let init_payments_d = decrypted_payments.clone();
    let init_users_d = users.clone();
    let init_names_d = names.clone();
    let debtors: Signal<Vec<UserEntry>> = use_signal(move || {
        init_entries_from_payments(&init_users_d, &directory, &init_names_d, &init_payments_d, true)
    });

    let mut error_msg: Signal<Option<String>> = use_signal(|| None);
    let loading = use_signal(|| false);
    let is_online = use_context::<Signal<bool>>();
    let pending_ops = use_context::<Signal<Queue>>();

    // Same lazy gate as the add modal: an expense already in the project currency, staying there,
    // fetches nothing. An expense that *was* booked in a foreign currency does load the table, so
    // the hint can show today's rate next to the one it is stored at.
    let project_currency = props.currency.clone();
    let needs_fx = use_memo(move || expense_currency() != project_currency);
    let fx = use_fx_rates(needs_fx);

    let rate_currency = props.currency.clone();
    let auto_rate = use_memo(move || {
        let table = fx()?;
        fx_cache::cross_rate(&table, &expense_currency(), &rate_currency)
    });
    let rate_day = use_memo(move || fx().map(|t| t.day));

    let project_id = props.project_id;
    let store = use_context::<ProjectStore>();
    let live_wallets: Vec<Wallet> = store.data_for(props.project_id).filter(|_| parts_door).map(|d| live(&d.wallets).cloned().collect()).unwrap_or_default();
    let wallet_door = live_wallets.len() >= 2;
    let wallet: Signal<Option<String>> = use_signal(move || init_wallet);
    let mut flash = use_context::<Signal<Option<Flash>>>();
    let original = decrypted_payload.clone();
    let recurring_id = decrypted_payload.as_ref().and_then(|ep| ep.recurring_id);
    let estimate = decrypted_payload.as_ref().is_some_and(|ep| ep.estimate);
    let rule = recurring_id
        .and_then(|id| store.recurring_for(project_id).and_then(|r| r.rule(id).cloned()))
        .filter(|r| state(&r.payload) != RuleState::Finished);
    let apply_next = use_signal(|| false);
    let apply_choice = rule
        .as_ref()
        .filter(|_| !estimate)
        .and_then(|r| next_date(&r.payload))
        .map(|d| (apply_next, tid!("apply-and-next-hint", date: format_date(d))));
    let stored_user_id = props.stored_user_id;
    let on_edited = props.on_edited;
    let on_close_submit = props.on_close;
    let props_expense = props.expense.clone();
    let currency_for_submit = props.currency.clone();

    let on_submit = move |e: FormEvent| {
        e.prevent_default();

        let key = match key_ctx() {
            Some(k) => k,
            None => {
                error_msg.set(Some(tid!("missing-encryption-key")));
                return;
            }
        };
        if original.is_none() {
            error_msg.set(Some(tid!("error-generic")));
            return;
        }

        let form = match validate_expense_form(
            &expense_name(),
            total_amount(),
            &date_str(),
            &payers(),
            &debtors(),
        ) {
            Ok(v) => v,
            Err(e) => { error_msg.set(Some(e.message())); return; }
        };
        let kept_wallet = match (wallet_door, expense_type() == ExpenseType::Expense) {
            (false, _) => None,
            (true, false) => Some(None),
            (true, true) => Some(wallet()),
        };
        let kept_parts = match (parts_door, expense_type() == ExpenseType::Expense) {
            (false, _) => None,
            (true, false) => Some(Vec::new()),
            (true, true) => match validated(form.total, &parts()) {
                Ok(kept) => Some(kept),
                Err(()) => {
                    error_msg.set(Some(tid!("category-parts-too-much")));
                    return;
                }
            },
        };
        let conversion = match resolve_conversion(
            &expense_currency(),
            &currency_for_submit,
            source_amount(),
            &rate_input(),
            auto_rate(),
        ) {
            Ok(c) => c,
            Err(e) => { error_msg.set(Some(e.message())); return; }
        };
        if let Err(e) = conversion_matches_total(form.total, conversion.as_ref()) {
            error_msg.set(Some(e.message()));
            return;
        }
        let foreign = conversion.is_some();

        let name_val = form.name.clone();
        // The author is whoever entered the expense and never changes; the editor only signs the
        // history row.
        let actor_id = stored_user_id.or(expense_author_id);

        let payload = match build_editable_expense(
            &key,
            expense_id,
            &form,
            &expense_type(),
            category(),
            project_id,
            expense_author_id,
            actor_id,
            tid!("history-expense-edited", name: name_val.clone()),
            conversion.as_ref(),
            original.as_ref(),
            kept_parts.as_deref(),
            kept_wallet.as_ref().map(|w| w.as_deref()),
            if props.personal { crate::entity_ids::PERSONAL_ROW_PAD } else { crate::entity_ids::ROW_PAD },
        ) {
            Ok(p) => p,
            Err(e) => { error_msg.set(Some(e)); return; }
        };

        let rule_update = rule.clone().filter(|_| estimate || apply_next()).and_then(|rule| {
            let template = template_from_form(
                &form,
                &expense_type(),
                category(),
                conversion.as_ref(),
                side_from_entries(&payers(), payers_share_mode()),
                side_from_entries(&debtors(), debtors_share_mode()),
                rule.payload.template.variable,
            );
            let template = Template { extra: rule.payload.template.extra.clone(), ..template };
            let next = RecurringPayload { template, ..rule.payload.clone() };
            let summary = tid!("history-recurring-edited", name: next.template.name.clone());
            edit_request(&key, project_id, &rule, &next, history(&key, actor_id, summary, HistoryAction::Updated)).ok()
        });

        // Online or not, the edit goes through the queue and the sheet closes now, the row showing
        // the edit as pending until the replay answers with the server's row.
        let local = local_edit(&props_expense, &payload);
        if !enqueue(pending_ops, QueuedOp::new(Uuid::new_v4(), &name_val, edit_of(BUILD, payload, &props_expense))) {
            return;
        }
        crate::common::note_saved(crate::common::SavedRow::Edited(props_expense.id));
        if foreign {
            crate::badges::award(crate::badges::TOURISTE);
        }
        match rule_update {
            Some(_) if !is_online() => flash.set(Some(Flash::err(tid!("apply-rule-failed")))),
            Some(req) => {
                // Forever: the sheet closes below, which would cancel a task scoped to it.
                dioxus::core::spawn_forever(async move {
                    crate::common::project_token::scope(req.project_id);
                    let sent = edit_recurring_expense(Json(req)).await;
                    crate::common::recent::forget_all();
                    if sent.is_err() {
                        flash.set(Some(Flash::err(tid!("apply-rule-failed"))));
                    }
                    let mut sync = store.sync;
                    sync.restart();
                });
            }
            None => {}
        }
        on_edited.call(local);
        on_close_submit.call(());
    };

    rsx! {
        ExpenseForm {
            categories: categories_of(props.project_id),
            past_names: past_names.clone(),
            parts: parts_door.then_some(parts),
            wallet: wallet_door.then(|| super::paid_with::WalletSlot { value: wallet, wallets: live_wallets.clone() }),
            manage_categories: Some(props.project_id),
            title: tid!("expense-edit-title"),
            submit_label: tid!("save"),
            loading_label: tid!("saving"),
            currency: props.currency.clone(),
            show_type_selector: true,
            personal: props.personal,
            expense_name,
            date_str,
            total_amount,
            expense_type,
            category,
            payers,
            debtors,
            payers_share_mode,
            debtors_share_mode,
            error_msg,
            loading,
            expense_currency,
            source_amount,
            rate_input,
            auto_rate: auto_rate(),
            rate_day: rate_day(),
            on_submit,
            on_close: props.on_close,
            apply_to_next: apply_choice,
        }
    }
}

// ---- pure helpers ----

/// What the server writes for `edit`: the payload replaced, the author column cleared and no
/// payment rows, the shares riding in the payload (`expenses_repository::edit_expense`).
fn local_edit(stored: &Expense, edit: &EditableExpense) -> ExpenseWithPayments {
    ExpenseWithPayments {
        expense: Expense { payload: edit.payload.clone(), author_id: None, ..stored.clone() },
        payments: Vec::new(),
    }
}

// Ten arguments, and they stay ten: there is one production caller and one test, so a
// parameter struct would exist solely to satisfy the lint. Keeping them flat is what makes the
// helper callable from a test with no runtime, which is the whole reason it is split out.
#[allow(clippy::too_many_arguments)]
fn build_editable_expense(
    key: &[u8; 32],
    id: i32,
    form: &ValidatedExpense,
    expense_type: &ExpenseType,
    category: Option<String>,
    project_id: Uuid,
    author_id: Option<i32>,
    actor_id: Option<i32>,
    // Already translated by the caller: this stays pure so it is testable without a runtime.
    history_summary: String,
    conversion: Option<&Conversion>,
    original: Option<&ExpensePayload>,
    parts: Option<&[CategoryPart]>,
    wallet: Option<Option<&str>>,
    pad: usize,
) -> Result<EditableExpense, String> {
    // No actor, no history row: this device knows of no participant it is acting as, and an entry
    // signed by nobody records nothing.
    let history = match actor_id {
        Some(actor_user_id) => Some(sealed_history(
            key,
            HistoryPayload {
                summary: history_summary,
                actor_user_id: Some(actor_user_id),
                action: Some(HistoryAction::Updated),
                entity: Some(HistoryEntity::Expense),
                entity_id: Some(id),
                extra: Default::default(),
            },
        )?),
        None => None,
    };

    let payload = ExpensePayload {
        recurring_id: original.and_then(|o| o.recurring_id),
        description: original.and_then(|o| o.description.clone()),
        ..expense_payload(&form.name, form.total, &form.date, expense_type, category, conversion)
    };
    let payload = with_shares(payload, author_id, &form.payers, &form.debtors);
    let mut payload = match original {
        Some(original) => edited_expense(original, payload),
        None => payload,
    };
    if let Some(parts) = parts {
        write_parts(&mut payload.extra, parts);
    }
    if let Some(wallet) = wallet {
        set_wallet(&mut payload.extra, wallet);
    }
    Ok(EditableExpense {
        id,
        payload: crate::crypto::encrypt_padded_json_from(key, &payload, pad, usize::MAX)?,
        project_id,
        payers: Vec::new(),
        debtors: Vec::new(),
        author_id: None,
        history,
        eid: None,
        expected_rev: None,
    })
}

/// The project's own categories for the picker, when its data is the one loaded.
fn categories_of(project_id: Uuid) -> crate::categories::ProjectCategories {
    try_consume_context::<crate::expenses::hooks::use_project_store::ProjectStore>()
        .and_then(|s| s.data_for(project_id))
        .map(|d| d.categories.clone())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_fixtures::{make_payment, test_key};
    use crate::crypto::decrypt_json;
    use crate::decrypted::{decrypt_payment, DecryptedPayment};
    use shared::ExpensePayload;

    // Payload-level assertions live in expense_modal_helpers; these cover what building an
    // EditableExpense adds on top, plus the payment pre-fill decoding this modal relies on.

    fn validated(
        name: &str,
        amount: f64,
        payers: &[(i32, f64)],
        debtors: &[(i32, f64)],
    ) -> ValidatedExpense {
        ValidatedExpense {
            name: name.to_string(),
            total: amount,
            date: "2025-02-01".to_string(),
            payers: payers.to_vec(),
            debtors: debtors.to_vec(),
        }
    }

    fn build(
        id: i32,
        name: &str,
        amount: f64,
        payers: &[(i32, f64)],
        debtors: &[(i32, f64)],
    ) -> EditableExpense {
        build_editable_expense(
            &test_key(),
            id,
            &validated(name, amount, payers, debtors),
            &ExpenseType::Expense,
            None,
            Uuid::nil(),
            Some(1),
            Some(1),
            format!("edited: {name}"),
            None,
            None,
         None, None, 256,)
        .unwrap()
    }

    #[test]
    fn an_edit_keeps_the_card_unless_the_form_offered_it() {
        let mut original: ExpensePayload = decrypt_json(&test_key(), &build(7, "Cinéma", 23.9, &[(1, 23.9)], &[(1, 23.9)]).payload).unwrap();
        set_wallet(&mut original.extra, Some("w-00000001"));
        let edit = |wallet: Option<Option<&str>>| {
            let ee = build_editable_expense(&test_key(), 7, &validated("Cinéma", 23.9, &[(1, 23.9)], &[(1, 23.9)]), &ExpenseType::Expense, None, Uuid::nil(), Some(1), Some(1), "edited".into(), None, Some(&original), None, wallet, 256).unwrap();
            wallet_of(&decrypt_json::<ExpensePayload>(&test_key(), &ee.payload).unwrap().extra)
        };
        assert_eq!(edit(None).as_deref(), Some("w-00000001"), "no door: the card stays");
        assert_eq!(edit(Some(Some("w-00000002"))).as_deref(), Some("w-00000002"));
        assert_eq!(edit(Some(None)), None);
    }

    /// The row shown before the replay lands is the one the server will hand back, so the patch
    /// that follows changes nothing on screen.
    #[test]
    fn the_local_edit_is_the_row_the_server_writes() {
        let stored = crate::common::test_fixtures::make_expense(&test_key(), 7, "Taxi", 12.0, ExpenseType::Expense, "2025-02-01");
        let edit = build(7, "Pizza", 30.0, &[(1, 30.0)], &[(2, 30.0)]);
        let local = local_edit(&stored, &edit);
        assert_eq!(local.expense.payload, edit.payload);
        assert_eq!((local.expense.id, local.expense.project_id, local.expense.created_at), (7, stored.project_id, stored.created_at));
        assert_eq!(local.expense.author_id, None, "an edit in the payload format clears the column");
        assert!(local.payments.is_empty(), "and drops the payment rows");
    }

    #[test]
    fn editing_keeps_the_author_and_signs_history_as_the_editor() {
        let ee = build_editable_expense(
            &test_key(),
            1,
            &validated("x", 10.0, &[(1, 10.0)], &[(2, 10.0)]),
            &ExpenseType::Expense,
            None,
            Uuid::nil(),
            Some(1),
            Some(2),
            "edited".to_string(),
            None,
            None,
         None, None, 256,)
        .unwrap();
        let ep: ExpensePayload = decrypt_json(&test_key(), &ee.payload).unwrap();
        assert_eq!(ep.author_id, Some(1));
        assert_eq!(ee.author_id, None, "the author travels in the payload only");
        let history = ee.history.clone().unwrap();
        let plain = crate::crypto::decrypt(&test_key(), &history.payload).unwrap();
        assert!(history.eid.is_some());
        assert_eq!(shared::entity::read(&plain, shared::entity::Slot::History), Ok(history.eid));
        let hp: HistoryPayload = decrypt_json(&test_key(), &history.payload).unwrap();
        assert_eq!(hp.actor_user_id, Some(2));
        assert_eq!((hp.action, hp.entity, hp.entity_id), (Some(HistoryAction::Updated), Some(HistoryEntity::Expense), Some(ee.id)));
    }

    #[test]
    fn an_edited_occurrence_keeps_its_rule_and_is_no_longer_an_estimate() {
        let rule = Uuid::from_u128(5);
        let original: ExpensePayload = serde_json::from_value(serde_json::json!({
            "name": "Electricity", "amount": 70.0, "expenseType": "expense", "date": "2025-02-01",
            "recurringId": rule, "estimate": true,
        }))
        .unwrap();
        let ee = build_editable_expense(
            &test_key(),
            1,
            &validated("Electricity", 71.85, &[(1, 71.85)], &[(2, 71.85)]),
            &ExpenseType::Expense,
            None,
            Uuid::nil(),
            Some(1),
            Some(1),
            "edited".to_string(),
            None,
            Some(&original),
         None, None, 256,)
        .unwrap();
        let ep: ExpensePayload = decrypt_json(&test_key(), &ee.payload).unwrap();
        assert_eq!(ep.recurring_id, Some(rule));
        assert!(!ep.estimate, "saving a figure confirms it");
    }

    #[test]
    fn editing_keeps_the_description_and_fields_from_newer_builds() {
        let original: ExpensePayload = serde_json::from_value(serde_json::json!({
            "name": "Courses", "amount": 10.0, "expenseType": "expense", "date": "2025-02-01",
            "description": "from Tricount", "tags": ["home"], "accountId": "card",
        }))
        .unwrap();
        let ee = build_editable_expense(
            &test_key(),
            1,
            &validated("Groceries", 12.0, &[(1, 12.0)], &[(2, 12.0)]),
            &ExpenseType::Expense,
            None,
            Uuid::nil(),
            Some(1),
            Some(1),
            "edited".to_string(),
            None,
            Some(&original),
         None, None, 256,)
        .unwrap();
        let ep: serde_json::Value = decrypt_json(&test_key(), &ee.payload).unwrap();
        assert_eq!(ep["name"], "Groceries");
        assert_eq!(ep["amount"], 12.0);
        assert_eq!(ep["description"], "from Tricount");
        assert_eq!(ep["tags"], serde_json::json!(["home"]));
        assert_eq!(ep["accountId"], "card");
    }

    fn edit_of(original: &ExpensePayload, payers: &[(i32, f64)], debtors: &[(i32, f64)]) -> String {
        let ee = build_editable_expense(
            &test_key(),
            1,
            &validated("Groceries", 12.0, payers, debtors),
            &ExpenseType::Expense,
            None,
            Uuid::nil(),
            Some(1),
            Some(1),
            "edited".to_string(),
            None,
            Some(original),
         None, None, 256,)
        .unwrap();
        crate::crypto::decrypt(&test_key(), &ee.payload).unwrap()
    }

    #[test]
    fn an_edit_keeps_eid_slot_and_the_keys_it_does_not_know() {
        use shared::entity::{read, Slot};
        let eid = Uuid::new_v4();
        let original: ExpensePayload = serde_json::from_value(serde_json::json!({
            "name": "Courses", "amount": 10.0, "expenseType": "expense", "date": "2025-02-01",
            "eid": eid, "slot": "expense", "later": { "a": 1 },
        }))
        .unwrap();
        let plain = edit_of(&original, &[(1, 12.0)], &[(2, 12.0)]);
        assert_eq!(read(&plain, Slot::Expense), Ok(Some(eid)));
        assert!(plain.contains(r#""later":{"a":1}"#));
    }

    #[test]
    fn an_edit_of_an_expense_without_an_id_gives_it_none() {
        use shared::entity::{read, Slot};
        let original: ExpensePayload = serde_json::from_value(serde_json::json!({
            "name": "Courses", "amount": 10.0, "expenseType": "expense", "date": "2025-02-01",
        }))
        .unwrap();
        assert_eq!(read(&edit_of(&original, &[(1, 12.0)], &[(2, 12.0)]), Slot::Expense), Ok(None));
    }

    #[test]
    fn a_rebuilt_share_keeps_the_unknown_keys_of_the_share_it_replaces_and_an_added_one_has_none() {
        let original: ExpensePayload = serde_json::from_value(serde_json::json!({
            "name": "Courses", "amount": 10.0, "expenseType": "expense", "date": "2025-02-01",
            "shares": [
                { "userId": 1, "amount": 10.0, "isDebt": false, "k": "paid" },
                { "userId": 2, "amount": 10.0, "isDebt": true, "k": "owed" },
            ],
        }))
        .unwrap();
        let edited: ExpensePayload = serde_json::from_str(&edit_of(&original, &[(1, 12.0)], &[(2, 6.0), (3, 6.0)])).unwrap();
        let k = |user_id: i32, is_debt: bool| {
            let share = edited.shares.as_ref().unwrap().iter().find(|s| s.user_id == user_id && s.is_debt == is_debt).unwrap();
            share.extra.get("k").and_then(|v| v.as_str()).map(str::to_string)
        };
        assert_eq!(k(1, false).as_deref(), Some("paid"));
        assert_eq!(k(2, true).as_deref(), Some("owed"));
        assert_eq!(k(3, true), None, "a share the edit adds has none");
    }

    #[test]
    fn editable_name_and_id_roundtrip() {
        let ee = build(1, "Loyer", 500.0, &[(1, 500.0)], &[(2, 500.0)]);
        assert_eq!(ee.id, 1);
        let ep: ExpensePayload = decrypt_json(&test_key(), &ee.payload).unwrap();
        assert_eq!(ep.name, "Loyer");
    }

    /// An edit writes the payload format whatever the expense was, which is what converts it.
    #[test]
    fn an_edit_carries_its_shares_in_the_payload() {
        let ee = build(1, "x", 30.0, &[(1, 30.0)], &[(2, 15.0), (3, 15.0)]);
        assert!(ee.payers.is_empty() && ee.debtors.is_empty());
        let ep: ExpensePayload = decrypt_json(&test_key(), &ee.payload).unwrap();
        let shares = ep.shares.unwrap();
        assert_eq!(shares.iter().filter(|s| !s.is_debt).map(|s| s.user_id).collect::<Vec<_>>(), vec![1]);
        assert_eq!(shares.iter().filter(|s| s.is_debt).map(|s| s.user_id).collect::<Vec<_>>(), vec![2, 3]);
    }

    #[test]
    fn editable_history_summary_names_the_expense() {
        let ee = build(1, "Loyer", 500.0, &[(1, 500.0)], &[(2, 500.0)]);
        let ctx = ee.history.unwrap();
        let hp: HistoryPayload = decrypt_json(&test_key(), &ctx.payload).unwrap();
        assert!(hp.summary.contains("Loyer"), "the name must reach the history entry: {}", hp.summary);
    }

    // ---- decrypt_payment for pre-fill ----

    #[test]
    fn payer_payment_decoded_for_prefill() {
        let key = test_key();
        let p = make_payment(&key, 1, 10, 5, false, 40.0);
        let dp = decrypt_payment(&key, &Directory::build(), &p).unwrap();
        assert_eq!(dp.user_id, crate::ids::ParticipantId::from_row(5));
        assert!(!dp.is_debt);
        assert!((dp.amount - 40.0).abs() < 1e-9);
    }

    #[test]
    fn debtor_payment_decoded_for_prefill() {
        let key = test_key();
        let p = make_payment(&key, 2, 10, 7, true, 20.0);
        let dp = decrypt_payment(&key, &Directory::build(), &p).unwrap();
        assert_eq!(dp.user_id, crate::ids::ParticipantId::from_row(7));
        assert!(dp.is_debt);
    }

    #[test]
    fn wrong_key_skips_payment_in_prefill() {
        let key = test_key();
        let payments = [make_payment(&key, 1, 1, 1, false, 10.0)];
        let mut bad = key;
        bad[0] ^= 0xFF;
        let decrypted: Vec<DecryptedPayment> =
            payments.iter().filter_map(|p| decrypt_payment(&bad, &Directory::build(), p).ok()).collect();
        assert!(decrypted.is_empty());
    }

    #[test]
    fn payers_and_debtors_split_correctly() {
        let key = test_key();
        let payments = [make_payment(&key, 1, 10, 1, false, 30.0),
            make_payment(&key, 2, 10, 2, true, 15.0),
            make_payment(&key, 3, 10, 3, true, 15.0)];
        let decrypted: Vec<DecryptedPayment> =
            payments.iter().filter_map(|p| decrypt_payment(&key, &Directory::build(), p).ok()).collect();
        let payers: Vec<_> = decrypted.iter().filter(|p| !p.is_debt).collect();
        let debtors: Vec<_> = decrypted.iter().filter(|p| p.is_debt).collect();
        assert_eq!(payers.len(), 1);
        assert_eq!(debtors.len(), 2);
        assert_eq!(payers[0].user_id, crate::ids::ParticipantId::from_row(1));
    }
}
