use shared::time::{Date, DateTime};
use crate::expenses::helpers::category_parts::{read_parts, validated, write_parts, CategoryPart};
use crate::expenses::helpers::wallets::{last_used, live, set_wallet, wallet_of, Wallet};
use crate::expenses::helpers::off_budget::{is_off_budget, set_off_budget};
use dioxus::prelude::*;
use crate::tid;
use shared::{
    CreatableExpense, Expense, ExpensePayload, ExpenseType, HistoryAction,
    HistoryEntity, HistoryPayload, User,
};
use crate::entity_ids::{add_rule, sealed_history};
use uuid::Uuid;

use crate::common::{
    enqueue_all, error_message, fx_cache, queued_expense, today_iso, OpKind, ProjectKey, Queue, QueuedOp,
};

use super::expense_form::{ExpenseForm, RepeatSlot};
use crate::expenses::hooks::use_project_store::ProjectStore;
use crate::recurring::requests::{create_request, history};
use crate::recurring::split::side_from_entries;
use crate::recurring::view::{new_payload, template_from_form, Repeat};
use super::super::helpers::expense_form_helpers::{debtor_defaults, late_seed, late_seed_debtors, seed_debtors, seed_entries, UserEntry};
use super::super::helpers::expense_modal_helpers::{
    conversion_matches_total, expense_payload, resolve_conversion, validate_expense_form,
    with_shares, Conversion, ValidatedExpense,
};
use crate::expenses::duplicate_expense::{duplicate_side, Duplicate};
use crate::icons::{DuplicateIcon, RightArrowIcon, WalletIcon};
use crate::ids::Directory;
use super::super::hooks::use_fx_rates::use_fx_rates;
use crate::decrypted::user_names;

/// An add as queued: listed under a pending id until the replay brings the server's row.
#[derive(Clone, PartialEq)]
pub struct QueuedAdd {
    pub op_id: Uuid,
    pub row: Expense,
}

#[derive(Props, Clone, PartialEq)]
pub struct AddExpenseModalProps {
    pub on_close: EventHandler<()>,
    /// `None` for a recurring rule, which is written at once rather than queued.
    pub on_created: EventHandler<Option<QueuedAdd>>,
    pub project_id: Uuid,
    pub users: Vec<User>,
    pub stored_user_id: Option<i32>,
    pub currency: String,
    // Optional pre-fill (used when opening from a reimbursement suggestion)
    pub initial_name: Option<String>,
    pub initial_amount: Option<f64>,
    pub initial_expense_type: Option<ExpenseType>,
    pub initial_payer_id: Option<i32>,
    pub initial_debtor_id: Option<i32>,
    // When true: type is locked to Transfer and title changes
    #[props(default = false)]
    pub restrict_to_transfer: bool,
    /// `%Y-%m-%d`. Defaults to today. Set by a receipt scan, which reads the printed date.
    pub initial_date: Option<String>,
    /// A `CHART_CATEGORIES` id. Left unset, the form infers one from the name on submit as before.
    pub initial_category: Option<String>,
    /// A message key shown above the amount, or `None`. A scan sets it when the total was not
    /// clearly printed.
    pub amount_hint: Option<&'static str>,
    /// The key to encrypt with, when the modal is opened outside the project's own page: the
    /// `ProjectKey` context holds whichever project the store last followed.
    #[props(default)]
    pub project_key: Option<[u8; 32]>,
    /// "Mes dépenses": no payer or beneficiary sections, and no transfer.
    #[props(default)]
    pub personal: bool,
    /// Opened away from the personal project's page: the banner says where the expense goes.
    #[props(default)]
    pub personal_banner: bool,
    /// The currency `initial_amount` is in, when not the project's: the form converts it.
    #[props(default)]
    pub initial_currency: Option<String>,
    /// Fields the form does not show, kept from the expense this one replaces (a move).
    #[props(default)]
    pub carried: Option<ExpensePayload>,
    /// "From A to B": the form is moving an expense here, so it says so and offers no repeat.
    #[props(default)]
    pub move_banner: Option<String>,
    /// A move: given the add, the entries to write in its place, the delete at the source first, in
    /// the same handler (SPEC §15.9.5 Q2d).
    #[props(default)]
    pub move_ops: Option<Callback<QueuedOp, Vec<QueuedOp>>>,
    /// The project's default share counts by participant row, given only for a plain new expense
    /// (backlog 16.23).
    #[props(default)]
    pub default_shares: std::collections::BTreeMap<i32, u32>,
    /// A copy of a row (backlog 16.38): its fields and its split, dated today. Wins over the
    /// `initial_*` props.
    #[props(default)]
    pub duplicate: Option<Duplicate>,
}

#[component]
pub fn AddExpenseModal(props: AddExpenseModalProps) -> Element {
    let followed_key = use_context::<ProjectKey>().0;
    let own_key = props.project_key;
    let key_ctx = move || own_key.or_else(&*followed_key);

    let duplicate = props.duplicate.clone();
    let init_name = duplicate.as_ref().map(|d| d.name.clone()).or_else(|| props.initial_name.clone()).unwrap_or_default();
    let init_amount = duplicate.as_ref().map(|d| d.total).or(props.initial_amount).unwrap_or(0.0);
    let init_type = duplicate.as_ref().map(|d| d.expense_type.clone()).or_else(|| props.initial_expense_type.clone()).unwrap_or(ExpenseType::Expense);
    let typed = duplicate.as_ref().and_then(|d| d.typed.clone());
    let only_participant = match props.users.as_slice() {
        [only] if props.personal => Some(only.id),
        _ => None,
    };
    let initial_payer_id = props.initial_payer_id.or(props.stored_user_id).or(only_participant);
    let initial_debtor_id = props.initial_debtor_id;

    let expense_name = use_signal(move || init_name);
    let init_date = props.initial_date.clone().unwrap_or_else(today_iso);
    let mut date_str = use_signal(move || init_date);
    let follows_today = props.initial_date.is_none();
    let mut seen_day = use_signal(today_iso);
    crate::common::returned::use_returned(0, move || {
        let now = today_iso();
        if follows_today && *date_str.peek() == *seen_day.peek() && *date_str.peek() != now {
            date_str.set(now.clone());
        }
        seen_day.set(now);
    });
    let total_amount = use_signal(move || init_amount);
    let expense_type = use_signal(move || init_type);
    // Starts as the project's currency, so a single-currency project behaves exactly as before -
    // no rate field, and `use_fx_rates` stays disabled, so nothing is fetched.
    // A copy of a foreign row opens at the rate it was booked at, as the edit form does: blank would
    // take this month's and re-split the copy on opening.
    let init_currency = match &typed {
        Some((_, currency, _)) => currency.clone(),
        None => props.initial_currency.clone().unwrap_or_else(|| props.currency.clone()),
    };
    let expense_currency = use_signal(move || init_currency);
    let init_source = typed.as_ref().map_or(init_amount, |(amount, _, _)| *amount);
    let source_amount = use_signal(move || init_source);
    let init_rate = typed.as_ref().map(|(_, _, rate)| rate.to_string()).unwrap_or_default();
    let rate_input: Signal<String> = use_signal(move || init_rate);
    let init_category = match &duplicate {
        Some(d) => d.category.clone(),
        None => props.initial_category.clone(),
    };
    let category: Signal<Option<String>> = use_signal(move || init_category);
    let init_parts = match (&duplicate, &props.carried) {
        (Some(d), _) => d.parts.clone(),
        (None, Some(c)) => read_parts(&c.extra, init_amount),
        (None, None) => Vec::new(),
    };
    let parts: Signal<Vec<CategoryPart>> = use_signal(move || init_parts);
    let floor_reached = try_use_context::<Signal<crate::common::LocalStorageState>>().is_some_and(|ls| ls.read().f2a_floor);
    let parts_door = props.personal && floor_reached;
    let carried_wallet = match (&duplicate, &props.carried) {
        (Some(d), _) => d.wallet.clone(),
        (None, Some(c)) => wallet_of(&c.extra),
        (None, None) => None,
    };
    let carried_off_budget = match (&duplicate, &props.carried) {
        (Some(d), _) => d.off_budget,
        (None, Some(c)) => is_off_budget(&c.extra),
        (None, None) => false,
    };
    let payers_share_mode = use_signal(|| false);

    // Names for display - blank when the key is unavailable.
    let names = user_names(key_ctx().as_ref(), &props.users);

    let init_payers = props.users.clone();
    let init_payer_names = names.clone();
    let payer_seed = duplicate.clone();
    let payers: Signal<Vec<UserEntry>> = use_signal(move || match payer_seed {
        Some(d) => duplicate_side(&init_payers, &Directory::build(), &init_payer_names, &d.payments, d.total, false),
        None => seed_entries(&init_payers, &init_payer_names, initial_payer_id, init_amount, false),
    });

    let (seeded_debtors, by_shares) = use_hook(|| match &duplicate {
        Some(d) => (duplicate_side(&props.users, &Directory::build(), &names, &d.payments, d.total, true), false),
        None => seed_debtors(&props.users, &names, initial_debtor_id, init_amount, &props.default_shares),
    });
    let debtors: Signal<Vec<UserEntry>> = use_signal(move || seeded_debtors);
    let debtors_share_mode = use_signal(move || by_shares);

    // A project just created or joined shows its page before its first sync has answered.
    let late_users = props.users.clone();
    let late_names = names.clone();
    let late_defaults = props.default_shares.clone();
    use_effect(use_reactive!(|(late_users, late_names, initial_payer_id, initial_debtor_id, late_defaults)| {
        let (mut payers, mut debtors, mut debtors_share_mode) = (payers, debtors, debtors_share_mode);
        let amount = *total_amount.peek();
        let late_payers = late_seed(&payers.peek(), &late_users, &late_names, initial_payer_id, amount, false);
        let late_debtors = late_seed_debtors(&debtors.peek(), &late_users, &late_names, initial_debtor_id, amount, &late_defaults);
        if let Some(seeded) = late_payers {
            payers.set(seeded);
        }
        if let Some((seeded, by_shares)) = late_debtors {
            debtors.set(seeded);
            debtors_share_mode.set(by_shares);
        }
    }));

    let mut error_msg: Signal<Option<String>> = use_signal(|| None);
    let mut loading = use_signal(|| false);
    let is_online = use_context::<Signal<bool>>();
    let pending_ops = use_context::<Signal<Queue>>();
    let repeat: Signal<Option<Repeat>> = use_signal(|| None);
    let store = use_context::<ProjectStore>();
    let live_wallets: Vec<Wallet> = store.data_for(props.project_id).filter(|_| parts_door).map(|d| live(&d.wallets).cloned().collect()).unwrap_or_default();
    let wallet_door = live_wallets.len() >= 2;
    let wallet: Signal<Option<String>> = use_signal({
        let live_wallets = live_wallets.clone();
        move || {
            let picked = carried_wallet.or_else(|| store.data_for(props.project_id).and_then(|d| last_used(&d.expenses, &d.wallets)));
            picked.filter(|id| live_wallets.iter().any(|w| &w.id == id))
        }
    });
    let today = store
        .recurring_for(props.project_id)
        .map(|r| r.today())
        .unwrap_or_else(crate::common::local_today);

    // Only ever true once the user picks a different currency, so a single-currency project never
    // reaches `use_fx_rates`' resource body and never hits the server.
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
    let personal = props.personal;
    let stored_user_id = props.stored_user_id;
    let users_for_author = props.users.clone();
    let currency_for_submit = props.currency.clone();
    let on_created = props.on_created;
    let move_ops = props.move_ops;
    let on_close_submit = props.on_close;
    let carried = props.carried.clone();

    let mut held_press = use_signal(|| false);
    let submit = use_callback(move |()| {
        let key = match key_ctx() {
            Some(k) => k,
            None => {
                error_msg.set(Some(tid!("missing-encryption-key")));
                return;
            }
        };

        if personal && payers.peek().is_empty() {
            held_press.set(true);
            loading.set(true);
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
            Err(e) => {
                error_msg.set(Some(e.message()));
                return;
            }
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
        let kept_wallet = if wallet_door && expense_type() == ExpenseType::Expense { wallet() } else { None };
        let kept_off_budget = parts_door && carried_off_budget && expense_type() == ExpenseType::Expense;
        let conversion = match resolve_conversion(
            &expense_currency(),
            &currency_for_submit,
            source_amount(),
            &rate_input(),
            auto_rate(),
        ) {
            Ok(c) => c,
            Err(e) => {
                error_msg.set(Some(e.message()));
                return;
            }
        };
        if let Err(e) = conversion_matches_total(form.total, conversion.as_ref()) {
            error_msg.set(Some(e.message()));
            return;
        }
        let foreign = conversion.is_some();

        let name_val = form.name.clone();
        let author_id =
            stored_user_id.unwrap_or_else(|| users_for_author.first().map(|u| u.id).unwrap_or(0));

        if let Some(r) = repeat() {
            if !is_online() {
                error_msg.set(Some(tid!("repeat-offline")));
                return;
            }
            let Some(anchor) = Date::parse_ymd(&form.date) else {
                error_msg.set(Some(tid!("expense-invalid-date")));
                return;
            };
            let mut template = template_from_form(
                &form,
                &expense_type(),
                category(),
                conversion.as_ref(),
                side_from_entries(&payers(), payers_share_mode()),
                side_from_entries(&debtors(), debtors_share_mode()),
                r.variable,
            );
            write_parts(&mut template.extra, kept_parts.as_deref().unwrap_or_default());
            set_wallet(&mut template.extra, kept_wallet.as_deref());
            set_off_budget(&mut template.extra, kept_off_budget);
            let summary = tid!("history-recurring-created", name: name_val.clone());
            let history = history(&key, Some(author_id), summary, HistoryAction::Created);
            let req = match create_request(&key, project_id, author_id, &new_payload(template, r, anchor), history) {
                Ok(req) => req,
                Err(e) => {
                    error_msg.set(Some(e));
                    return;
                }
            };
            loading.set(true);
            error_msg.set(None);
            spawn(async move {
                match add_rule(&key, req).await {
                    Ok(_) => {
                        // The rule is the server's to list: the sync brings it, and the materializer
                        // writes its due occurrences from there.
                        crate::badges::award(crate::badges::RECURRENT);
                        if foreign {
                            crate::badges::award(crate::badges::TOURISTE);
                        }
                        let mut sync = store.sync;
                        sync.restart();
                        on_created.call(None);
                        on_close_submit.call(());
                    }
                    Err(e) => {
                        error_msg.set(Some(error_message(&e)));
                        loading.set(false);
                    }
                }
            });
            return;
        }

        // Online or not, the add goes through the queue and the sheet closes now: the row is listed
        // as pending until the replay lands it. The op's id is the expense's entity id, sealed in
        // the payload and sent as `client_op_id`, so every replay of it names the same write.
        let op_id = Uuid::new_v4();
        let payload = match build_creatable_expense(
            &key,
            op_id,
            &form,
            &expense_type(),
            category(),
            project_id,
            author_id,
            tid!("history-expense-added", name: name_val.clone()),
            conversion.as_ref(),
            carried.as_ref(),
            kept_parts.as_deref(),
            kept_wallet.as_deref(),
            kept_off_budget,
            if personal { crate::entity_ids::PERSONAL_ROW_PAD } else { crate::entity_ids::ROW_PAD },
        ) {
            Ok(p) => p,
            Err(e) => {
                error_msg.set(Some(e));
                return;
            }
        };
        let add = QueuedOp::new(op_id, &name_val, OpKind::AddExpense(payload));
        let ops = match move_ops {
            Some(moving) => moving.call(add),
            None => vec![add],
        };
        if !enqueue_all(pending_ops, ops) {
            return;
        }
        crate::common::note_saved(crate::common::SavedRow::Added(op_id));
        if personal {
            crate::evening_reminder::note_entry(crate::common::local_time::today());
        }
        if foreign {
            crate::badges::award(crate::badges::TOURISTE);
        }
        let row = queued_expense(&pending_ops.read(), op_id, DateTime::now_utc());
        on_created.call(row.map(|row| QueuedAdd { op_id, row }));
        on_close_submit.call(());
    });
    use_effect(move || {
        if !payers.read().is_empty() && *held_press.peek() {
            held_press.set(false);
            loading.set(false);
            submit.call(());
        }
    });
    let on_submit = move |e: FormEvent| {
        e.prevent_default();
        submit.call(());
    };

    let title =
        if props.restrict_to_transfer { tid!("transfer-add") } else { tid!("expense-add") };
    let moving = props.move_banner.is_some();
    let submit_label = if moving {
        tid!("move-submit")
    } else if repeat().is_some() {
        tid!("add-and-repeat")
    } else {
        tid!("add")
    };
    let past_names = use_hook(|| crate::expenses::helpers::name_suggestions::project_past_names(props.project_id, None));
    let (banner, banner_icon) = match props.move_banner.clone() {
        Some(b) => (Some(b), Some(rsx! { RightArrowIcon { size: 18 } })),
        None if props.duplicate.is_some() => (Some(tid!("duplicate")), Some(rsx! { DuplicateIcon { size: 18 } })),
        None if props.personal_banner => (Some(tid!("personal-default-name")), Some(rsx! { WalletIcon { size: 18 } })),
        None => (None, None),
    };

    rsx! {
        ExpenseForm {
            categories: categories_of(props.project_id),
            past_names: past_names.clone(),
            parts: parts_door.then_some(parts),
            wallet: wallet_door.then(|| super::paid_with::WalletSlot { value: wallet, wallets: live_wallets.clone() }),
            manage_categories: Some(props.project_id),
            title,
            submit_label,
            repeat: (!props.restrict_to_transfer && !moving).then_some(RepeatSlot { value: repeat, today, backfill: true }),
            loading_label: tid!("adding"),
            currency: props.currency.clone(),
            show_type_selector: !props.restrict_to_transfer,
            personal: props.personal,
            focus_amount: props.duplicate.is_none(),
            banner,
            banner_icon,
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
            amount_hint: props.amount_hint,
            default_shares: debtor_defaults(initial_debtor_id, &props.default_shares),
        }
    }
}

// ---- pure helpers ----

#[allow(clippy::too_many_arguments)]
fn build_creatable_expense(
    key: &[u8; 32],
    eid: Uuid,
    form: &ValidatedExpense,
    expense_type: &ExpenseType,
    category: Option<String>,
    project_id: Uuid,
    author_id: i32,
    // Already translated by the caller: this stays pure so it is testable without a runtime.
    history_summary: String,
    conversion: Option<&Conversion>,
    carried: Option<&ExpensePayload>,
    parts: Option<&[CategoryPart]>,
    wallet: Option<&str>,
    off_budget: bool,
    pad: usize,
) -> Result<CreatableExpense, String> {
    // `form.total` is already in the project currency - the form converts before validating, so
    // the payers and debtors below split the same number the payload records.
    let mut payload = expense_payload(&form.name, form.total, &form.date, expense_type, category, conversion);
    if let Some(c) = carried {
        payload.description = c.description.clone();
        payload.estimate = c.estimate;
        payload.extra = c.extra.clone();
    }
    write_parts(&mut payload.extra, parts.unwrap_or_default());
    set_wallet(&mut payload.extra, wallet);
    set_off_budget(&mut payload.extra, off_budget);
    let payload = with_shares(payload, Some(author_id), &form.payers, &form.debtors);
    let history = sealed_history(
        key,
        HistoryPayload {
            summary: history_summary,
            actor_user_id: Some(author_id),
            action: Some(HistoryAction::Created),
            entity: Some(HistoryEntity::Expense),
            entity_id: None,
            extra: Default::default(),
        },
    )?;
    crate::entity_ids::new_expense_padded(key, project_id, eid, payload, Some(history), pad)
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
    use crate::crypto::decrypt_json;
    use shared::ExpensePayload;

    // Payload-level assertions (amount, date, type, description, wrong key) live in
    // expense_modal_helpers; these cover what building a CreatableExpense adds on top.

    use crate::common::test_fixtures::test_key;

    fn validated(
        name: &str,
        amount: f64,
        payers: &[(i32, f64)],
        debtors: &[(i32, f64)],
    ) -> ValidatedExpense {
        ValidatedExpense {
            name: name.to_string(),
            total: amount,
            date: "2025-06-15".to_string(),
            payers: payers.to_vec(),
            debtors: debtors.to_vec(),
        }
    }

    fn build(
        name: &str,
        amount: f64,
        payers: &[(i32, f64)],
        debtors: &[(i32, f64)],
    ) -> CreatableExpense {
        build_with_conversion(name, amount, payers, debtors, None)
    }

    fn build_with_conversion(
        name: &str,
        amount: f64,
        payers: &[(i32, f64)],
        debtors: &[(i32, f64)],
        conversion: Option<&Conversion>,
    ) -> CreatableExpense {
        build_creatable_expense(
            &test_key(),
            Uuid::new_v4(),
            &validated(name, amount, payers, debtors),
            &ExpenseType::Expense,
            None,
            Uuid::nil(),
            1,
            format!("added: {name}"),
            conversion,
            None,
         None, None, false, 256,)
        .unwrap()
    }

    #[test]
    fn a_moved_expense_keeps_what_the_form_does_not_show() {
        let mut carried: ExpensePayload = decrypt_json(&test_key(), &build("x", 1.0, &[(1, 1.0)], &[(1, 1.0)]).payload).unwrap();
        carried.description = Some("two nights".into());
        carried.estimate = true;
        carried.recurring_id = Some(Uuid::new_v4());
        carried.extra.insert("tags".into(), serde_json::json!(["work"]));
        let ce = build_creatable_expense(
            &test_key(),
            Uuid::new_v4(),
            &validated("Hotel", 92.0, &[(1, 92.0)], &[(1, 92.0)]),
            &ExpenseType::Expense,
            None,
            Uuid::nil(),
            1,
            "added".into(),
            None,
            Some(&carried),
         None, None, false, 256,)
        .unwrap();
        let ep: ExpensePayload = decrypt_json(&test_key(), &ce.payload).unwrap();
        assert_eq!(ep.name, "Hotel");
        assert_eq!(ep.amount, 92.0);
        assert_eq!(ep.description.as_deref(), Some("two nights"));
        assert!(ep.estimate);
        assert_eq!(ep.extra["tags"], serde_json::json!(["work"]));
        assert_eq!(ep.recurring_id, None, "a moved occurrence leaves its rule behind");
    }

    #[test]
    fn a_split_receipt_moved_to_a_group_folds_its_parts_into_the_first_and_leaves_its_card() {
        let mut carried: ExpensePayload = decrypt_json(&test_key(), &build("x", 1.0, &[(1, 1.0)], &[(1, 1.0)]).payload).unwrap();
        write_parts(&mut carried.extra, &crate::expenses::helpers::category_parts::tests::receipt().parts);
        set_wallet(&mut carried.extra, Some("w-00000001"));
        let ce = build_creatable_expense(
            &test_key(),
            Uuid::new_v4(),
            &validated("Carrefour", 84.6, &[(1, 84.6)], &[(1, 84.6)]),
            &ExpenseType::Expense,
            Some("Nourriture".into()),
            Uuid::nil(),
            1,
            "added".into(),
            None,
            Some(&carried),
            None,
            None,
            false,
            256,
        )
        .unwrap();
        let ep: ExpensePayload = decrypt_json(&test_key(), &ce.payload).unwrap();
        assert!(read_parts(&ep.extra, ep.amount).is_empty());
        assert!(!ep.extra.contains_key(crate::expenses::helpers::category_parts::PARTS_KEY));
        assert_eq!(wallet_of(&ep.extra), None, "a group expense never names a card: every member could read it");
    }

    #[test]
    fn a_copy_out_of_the_budget_stays_out_and_a_group_add_never_says_so() {
        let form = validated("Ordinateur", 1299.0, &[(1, 1299.0)], &[(1, 1299.0)]);
        let add = |off| build_creatable_expense(&test_key(), Uuid::new_v4(), &form, &ExpenseType::Expense, None, Uuid::nil(), 1, "added".into(), None, None, Some(&[]), None, off, crate::entity_ids::PERSONAL_ROW_PAD).unwrap();
        assert!(is_off_budget(&decrypt_json::<ExpensePayload>(&test_key(), &add(true).payload).unwrap().extra));
        assert!(!decrypt_json::<ExpensePayload>(&test_key(), &add(false).payload).unwrap().extra.contains_key(crate::expenses::helpers::off_budget::KEY));
    }

    #[test]
    fn a_personal_add_names_the_card_it_was_paid_with() {
        let form = validated("Cinéma", 23.9, &[(1, 23.9)], &[(1, 23.9)]);
        let ce = build_creatable_expense(&test_key(), Uuid::new_v4(), &form, &ExpenseType::Expense, None, Uuid::nil(), 1, "added".into(), None, None, Some(&[]), Some("w-00000001"), false, crate::entity_ids::PERSONAL_ROW_PAD).unwrap();
        let ep: ExpensePayload = decrypt_json(&test_key(), &ce.payload).unwrap();
        assert_eq!(wallet_of(&ep.extra).as_deref(), Some("w-00000001"));
    }

    #[test]
    fn a_moved_expense_takes_its_own_eid_never_the_sources() {
        use shared::entity::{self, Slot};
        let source_eid = Uuid::new_v4();
        let mut carried: ExpensePayload = decrypt_json(&test_key(), &build("x", 1.0, &[(1, 1.0)], &[(1, 1.0)]).payload).unwrap();
        entity::bind(&mut carried.extra, Slot::Expense, source_eid);
        let eid = Uuid::new_v4();
        let ce = build_creatable_expense(
            &test_key(),
            eid,
            &validated("Hotel", 92.0, &[(1, 92.0)], &[(1, 92.0)]),
            &ExpenseType::Expense,
            None,
            Uuid::nil(),
            1,
            "added".into(),
            None,
            Some(&carried),
         None, None, false, 256,)
        .unwrap();
        let plain = crate::crypto::decrypt(&test_key(), &ce.payload).unwrap();
        assert_eq!(entity::read(&plain, Slot::Expense), Ok(Some(eid)));
        assert_ne!(eid, source_eid);
        assert_eq!(ce.client_op_id, Some(eid), "the id sealed is the id sent in clear");
        assert!(!plain.contains(&source_eid.to_string()));
    }

    /// SPEC 15.9.2 W3 and 5.2: a copy seals its form's fields, its own entity id and nothing of
    /// its source's payload, not even the fields the form does not show (backlog 16.38 D10, D11).
    #[test]
    fn a_copy_seals_its_form_alone_under_its_own_id() {
        use crate::common::test_fixtures::make_user;
        use crate::decrypted::DecryptedPayment;
        use crate::expenses::duplicate_expense::duplicate_side;
        use crate::ids::ExpenseId;
        use shared::entity::{self, Slot};
        let pay = |user: i32, is_debt: bool, amount: f64| DecryptedPayment {
            id: 0,
            expense_id: ExpenseId::from_row(7),
            user_id: Directory::build().participant(user),
            is_debt,
            amount,
            created_at: DateTime::default(),
        };
        let source = [pay(2, false, 60.0), pay(1, true, 30.0), pay(2, true, 15.0), pay(3, true, 15.0)];
        let users: Vec<User> = (1..=3).map(|id| make_user(&test_key(), id, "x")).collect();
        let names = vec![String::new(); 3];
        let side = |is_debt| duplicate_side(&users, &Directory::build(), &names, &source, 60.0, is_debt);
        let form = super::validate_expense_form("Courses", 60.0, "2026-12-18", &side(false), &side(true)).unwrap();
        let eid = Uuid::new_v4();
        let ce = build_creatable_expense(&test_key(), eid, &form, &ExpenseType::Expense, None, Uuid::nil(), 1, "added".into(), None, None, None, None, false, 256).unwrap();
        let plain = crate::crypto::decrypt(&test_key(), &ce.payload).unwrap();
        let ep: ExpensePayload = serde_json::from_str(&plain).unwrap();
        assert_eq!(ep.extra.keys().collect::<Vec<_>>(), vec![entity::EID, entity::SLOT]);
        assert_eq!(entity::read(&plain, Slot::Expense), Ok(Some(eid)));
        assert_eq!((ep.description, ep.recurring_id, ep.estimate), (None, None, false));
        let shares: Vec<(i32, bool, f64)> = ep.shares.unwrap().into_iter().map(|s| (s.user_id, s.is_debt, s.amount)).collect();
        assert_eq!(shares, vec![(2, false, 60.0), (1, true, 30.0), (2, true, 15.0), (3, true, 15.0)]);
        assert!(plain.len() >= 256 && plain.len().is_power_of_two(), "the size classes of a typed add");
    }

    #[test]
    fn a_personal_add_writes_its_parts_and_pads_from_512_whatever_it_holds() {
        let form = validated("Carrefour", 84.6, &[(1, 84.6)], &[(1, 84.6)]);
        let sealed = |parts: Option<&[CategoryPart]>, pad| {
            let ce = build_creatable_expense(&test_key(), Uuid::new_v4(), &form, &ExpenseType::Expense, Some("Nourriture".into()), Uuid::nil(), 1, "added".into(), None, None, parts, None, false, pad).unwrap();
            crate::crypto::decrypt(&test_key(), &ce.payload).unwrap()
        };
        let parts = [CategoryPart { category: "Shopping".into(), amount: 22.5 }];
        let split = sealed(Some(&parts), crate::entity_ids::PERSONAL_ROW_PAD);
        let single = sealed(Some(&[]), crate::entity_ids::PERSONAL_ROW_PAD);
        assert_eq!((split.len(), single.len()), (512, 512), "one length, split or not");
        let ep: ExpensePayload = serde_json::from_str(&split).unwrap();
        assert_eq!(read_parts(&ep.extra, ep.amount), parts);
        let ep: ExpensePayload = serde_json::from_str(&single).unwrap();
        assert!(!ep.extra.contains_key("p"));
        assert!(sealed(None, crate::entity_ids::ROW_PAD).len().is_power_of_two(), "a group row keeps its size classes");
    }

    #[test]
    fn a_new_expense_seals_the_id_it_sends_in_clear_and_its_history_has_its_own() {
        use shared::entity::{self, Slot};
        let ce = build("Dîner", 45.0, &[(1, 45.0)], &[(2, 45.0)]);
        let eid = ce.client_op_id.expect("an id in clear");
        let plain = crate::crypto::decrypt(&test_key(), &ce.payload).unwrap();
        assert_eq!(entity::read(&plain, Slot::Expense), Ok(Some(eid)));
        assert!(plain.len() >= 256 && plain.len().is_power_of_two(), "padded");
        let history = ce.history.unwrap();
        assert!(history.eid.is_some() && history.eid != Some(eid));
        let plain = crate::crypto::decrypt(&test_key(), &history.payload).unwrap();
        assert_eq!(entity::read(&plain, Slot::History), Ok(history.eid));
    }

    #[test]
    fn expense_name_roundtrip() {
        let ce = build("Dîner", 45.0, &[(1, 45.0)], &[(2, 45.0)]);
        let ep: ExpensePayload = decrypt_json(&test_key(), &ce.payload).unwrap();
        assert_eq!(ep.name, "Dîner");
    }

    /// Who paid, who owes and who entered it travel inside the payload; nothing names a
    /// participant in clear.
    #[test]
    fn participants_and_author_are_only_in_the_ciphertext() {
        let ce = build("x", 30.0, &[(1, 20.0), (2, 10.0)], &[(3, 30.0)]);
        assert!(ce.payers.is_empty() && ce.debtors.is_empty());
        assert_eq!(ce.author_id, None);
        let ep: ExpensePayload = decrypt_json(&test_key(), &ce.payload).unwrap();
        assert_eq!(ep.author_id, Some(1));
        let shares = ep.shares.unwrap();
        assert_eq!(shares.iter().filter(|s| !s.is_debt).count(), 2);
        assert_eq!(shares.iter().filter(|s| s.is_debt).map(|s| s.user_id).collect::<Vec<_>>(), vec![3]);
    }

    #[test]
    fn the_history_actor_is_only_in_the_ciphertext() {
        let ctx = build("x", 30.0, &[(1, 30.0)], &[(2, 30.0)]).history.unwrap();
        assert_eq!(ctx.actor_user_id, None);
        let hp: HistoryPayload = decrypt_json(&test_key(), &ctx.payload).unwrap();
        assert_eq!(hp.actor_user_id, Some(1));
        assert_eq!((hp.action, hp.entity, hp.entity_id), (Some(HistoryAction::Created), Some(HistoryEntity::Expense), None));
    }

    #[test]
    fn expense_project_id_preserved() {
        let pid = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440000").unwrap();
        let ce = build_creatable_expense(
            &test_key(),
            Uuid::new_v4(),
            &validated("x", 10.0, &[(1, 10.0)], &[(2, 10.0)]),
            &ExpenseType::Expense,
            None,
            pid,
            1,
            "added: x".into(),
            None,
            None,
         None, None, false, 256,)
        .unwrap();
        assert_eq!(ce.project_id, pid);
    }

    #[test]
    fn expense_history_summary_names_the_expense() {
        let ce = build("Dîner", 45.0, &[(1, 45.0)], &[(2, 45.0)]);
        let ctx = ce.history.unwrap();
        let hp: HistoryPayload = decrypt_json(&test_key(), &ctx.payload).unwrap();
        assert!(hp.summary.contains("Dîner"), "the name must reach the history entry: {}", hp.summary);
    }
}
