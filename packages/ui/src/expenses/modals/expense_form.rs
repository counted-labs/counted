use dioxus::prelude::*;
use shared::time::Date;
use crate::tid;
use shared::{sums_to_total, ExpenseType};

use super::super::helpers::expense_form_helpers::{
    debtors_label, effective_rate, parse_amount, participants_summary, payers_label, project_total,
    redistribute, UserEntry,
};
use super::super::helpers::expense_modal_helpers::FormError;
use super::super::helpers::name_suggestions::{suggestions, PastName};
use super::super::hooks::use_standing_refusal::use_standing_refusal;
use super::amount_input::{AmountInput, FocusedAmount, UnclearAmounts};
use super::category_parts_editor::CategoryPartsEditor;
use crate::expenses::helpers::category_parts::CategoryPart;
use super::amount_operator_bar::AmountOperatorBar;
use super::participants_fieldset::ParticipantsFieldset;
use crate::categories::ProjectCategories;
use crate::common::{format_month_str, haptic, use_error_haptic, SegmentThumb, today_iso, yesterday_iso, CurrencyPicker, DiscardConfirm, Haptic, SheetBar, SheetFooter, SHEET_TITLE};
use crate::recurring::repeat_picker::RepeatRow;
use crate::recurring::view::Repeat;

/// The three type options, as (wire value, translation key).
const TYPES: [(&str, &str); 3] = [
    ("Expense", "expense-type-expense"),
    ("Gain", "expense-type-gain"),
    ("Transfer", "expense-type-transfer"),
];

fn type_value(t: &ExpenseType) -> &'static str {
    match t {
        ExpenseType::Expense => "Expense",
        ExpenseType::Gain => "Gain",
        ExpenseType::Transfer => "Transfer",
    }
}

fn type_from_value(v: &str) -> ExpenseType {
    match v {
        "Gain" => ExpenseType::Gain,
        "Transfer" => ExpenseType::Transfer,
        _ => ExpenseType::Expense,
    }
}

/// Settled when the checked amounts add up to the total, quantised as the fieldset's counter and
/// `validate_expense_form` do.
fn side_balances(entries: &[UserEntry], total: f64) -> bool {
    sums_to_total(total, entries.iter().filter(|e| e.checked).map(|e| e.amount))
}

/// Recomputes the project-currency total and re-splits both sides.
///
/// The single place the three inputs that can change it - the amount, the currency and the rate -
/// converge, so they cannot drift apart. A `None` total means the form cannot convert yet (a blank
/// rate with no rate table, or one still being typed); the split is left alone rather than shown
/// wrong, exactly as the amount field already behaves mid-keystroke.
#[allow(clippy::too_many_arguments)]
fn apply_total(
    mut total_amount: Signal<f64>,
    mut payers: Signal<Vec<UserEntry>>,
    mut debtors: Signal<Vec<UserEntry>>,
    payers_share_mode: Signal<bool>,
    debtors_share_mode: Signal<bool>,
    source_amount: f64,
    foreign: bool,
    rate: Option<f64>,
) {
    let Some(total) = project_total(source_amount, foreign, rate) else { return };
    total_amount.set(total);
    redistribute(total, &mut payers.write(), payers_share_mode());
    redistribute(total, &mut debtors.write(), debtors_share_mode());
}

#[derive(Props, Clone, PartialEq)]
pub struct ExpenseFormProps {
    // Translated strings, not keys: each caller picks a different message per mode.
    pub title: String,
    pub submit_label: String,
    pub loading_label: String,
    pub currency: String,
    pub show_type_selector: bool,
    pub expense_name: Signal<String>,
    pub date_str: Signal<String>,
    pub total_amount: Signal<f64>,
    pub expense_type: Signal<ExpenseType>,
    pub payers: Signal<Vec<UserEntry>>,
    pub debtors: Signal<Vec<UserEntry>>,
    pub category: Signal<Option<String>>,
    pub payers_share_mode: Signal<bool>,
    pub debtors_share_mode: Signal<bool>,
    pub error_msg: Signal<Option<String>>,
    pub loading: Signal<bool>,
    /// The currency the amount is typed in. Starts as `currency`; when it differs, the rate field
    /// appears and `total_amount` holds the *converted* value while `source_amount` holds what was
    /// typed.
    pub expense_currency: Signal<String>,
    /// The amount as typed, in `expense_currency`. Equal to `total_amount` in the common case.
    pub source_amount: Signal<f64>,
    /// The rate field's raw contents. Blank means "use the InforEuro rate".
    pub rate_input: Signal<String>,
    /// The InforEuro rate from `expense_currency` into `currency`, and the first day of the month
    /// it is valid for. `None` when the table could not be obtained - the user must then type a
    /// rate.
    /// Resolved by the parent so this component stays free of fetching and caching.
    pub auto_rate: ReadSignal<Option<f64>>,
    pub rate_day: Option<String>,
    pub on_submit: EventHandler<FormEvent>,
    pub on_close: EventHandler<()>,
    /// A message key rendered above the amount field, or `None`. A receipt scan sets it when the
    /// total came from the fallback rather than a keyword anchor - the one place a low-confidence
    /// read is surfaced.
    pub amount_hint: Option<&'static str>,
    /// The Repeat row, shown only when set.
    #[props(default)]
    pub repeat: Option<RepeatSlot>,
    /// False for a recurring rule, whose date is its next occurrence rather than today or yesterday.
    #[props(default = true)]
    pub date_chips: bool,
    /// False for a copy: the usual path is to save it as is or tap "Hier", and the keyboard would
    /// cover the date chips. `use_modal_focus` then focuses the dialog.
    #[props(default = true)]
    pub focus_amount: bool,
    #[props(default)]
    pub banner: Option<String>,
    #[props(default)]
    pub banner_icon: Option<Element>,
    /// "Mes dépenses": one participant, so no payer or beneficiary sections, and no transfer.
    #[props(default)]
    pub personal: bool,
    /// On an occurrence of a rule: whether saving also changes the next ones, and the hint naming
    /// the date that change applies from.
    #[props(default)]
    pub apply_to_next: Option<(Signal<bool>, String)>,
    /// The project's own categories, offered in the picker.
    #[props(default)]
    pub categories: ProjectCategories,
    /// The project whose categories "Gérer les catégories" opens, stacked on the form.
    #[props(default)]
    pub manage_categories: Option<uuid::Uuid>,
    /// The share count a debtor ticked again takes back, by participant row: the project's defaults
    /// on a new expense they opened with (backlog 16.23), empty anywhere else.
    #[props(default)]
    pub default_shares: std::collections::BTreeMap<i32, u32>,
    /// Names already used in the project the expense goes to, most recent first.
    #[props(default)]
    pub past_names: Vec<PastName>,
    /// F1, "Plusieurs catégories": offered only when set.
    #[props(default)]
    pub parts: Option<Signal<Vec<CategoryPart>>>,
    /// F3, "Payé avec": offered only when set, and shown from two live wallets on.
    #[props(default)]
    pub wallet: Option<super::paid_with::WalletSlot>,
}

#[derive(Clone, Copy, PartialEq)]
pub struct RepeatSlot {
    pub value: Signal<Option<Repeat>>,
    pub today: Date,
    pub backfill: bool,
}

/// Everything the user can change, compared against its value on open: a form that differs asks
/// before it is thrown away.
#[derive(Clone, PartialEq)]
struct Draft {
    name: String,
    date: String,
    total: f64,
    kind: ExpenseType,
    category: Option<String>,
    sides: [Vec<(bool, f64, f64)>; 2],
    share_modes: [bool; 2],
    currency: String,
    source: f64,
    rate: String,
    repeat: Option<Repeat>,
    apply_to_next: Option<bool>,
    parts: Vec<CategoryPart>,
    wallet: Option<String>,
}

fn draft_of(props: &ExpenseFormProps) -> Draft {
    let side = |s: Signal<Vec<UserEntry>>| s.read().iter().map(|e| (e.checked, e.amount, e.shares)).collect();
    Draft {
        name: props.expense_name.read().clone(),
        date: props.date_str.read().clone(),
        total: *props.total_amount.read(),
        kind: props.expense_type.read().clone(),
        category: props.category.read().clone(),
        sides: [side(props.payers), side(props.debtors)],
        share_modes: [*props.payers_share_mode.read(), *props.debtors_share_mode.read()],
        currency: props.expense_currency.read().clone(),
        source: *props.source_amount.read(),
        rate: props.rate_input.read().clone(),
        repeat: props.repeat.and_then(|r| *r.value.read()),
        apply_to_next: props.apply_to_next.as_ref().map(|(s, _)| *s.read()),
        parts: props.parts.map(|p| p.read().clone()).unwrap_or_default(),
        wallet: props.wallet.as_ref().and_then(|w| w.value.read().clone()),
    }
}

/// A side that opened empty takes its first rows as opened (backlog 32.54): they are the late seed
/// of a form opened before its project's participants were known, not an edit, since an empty side
/// has nothing to tick. The debtors' seed also sets their share mode; the payers' toggle is the user's.
fn adopt_late_seed(opened: &mut Draft, now: &Draft) {
    for side in 0..2 {
        if opened.sides[side].is_empty() && !now.sides[side].is_empty() {
            opened.sides[side] = now.sides[side].clone();
            if side == 1 {
                opened.share_modes[1] = now.share_modes[1];
            }
        }
    }
}

/// Whether `now` differs from the form as it opened.
fn use_dirty(now: Draft) -> bool {
    let cell = use_hook(|| std::rc::Rc::new(std::cell::RefCell::new(now.clone())));
    let mut opened = cell.borrow_mut();
    adopt_late_seed(&mut opened, &now);
    now != *opened
}

#[component]
pub fn ExpenseForm(props: ExpenseFormProps) -> Element {
    let dirty = use_dirty(draft_of(&props));
    let mut discarding = use_signal(|| false);
    let on_close = props.on_close;
    let mut request_close = move || {
        if dirty {
            discarding.set(true);
        } else {
            on_close.call(());
        }
    };
    let mut expense_name = props.expense_name;
    let mut date_str = props.date_str;
    let mut total_amount = props.total_amount;
    let mut expense_type = props.expense_type;
    let mut category = props.category;
    let parts = props.parts;
    let mut splitting = use_signal(|| parts.is_some_and(|p| !p.read().is_empty()));
    let mut payers = props.payers;
    let mut debtors = props.debtors;
    let payers_share_mode = props.payers_share_mode;
    let debtors_share_mode = props.debtors_share_mode;
    let error_msg = props.error_msg;
    use_error_haptic(error_msg);
    let loading = props.loading;
    let mut expense_currency = props.expense_currency;
    let mut source_amount = props.source_amount;
    let mut rate_input = props.rate_input;
    let is_online = try_use_context::<Signal<bool>>();
    let mut typing = use_signal(|| false);
    let suggested = if typing() { suggestions(&props.past_names, &expense_name(), expense_type()) } else { Vec::new() };
    let today = crate::common::local_time::today();

    let project_currency = props.currency.clone();
    let foreign = expense_currency() != project_currency;
    let auto_rate = props.auto_rate;
    let rate = effective_rate(&rate_input(), auto_rate());

    // The rate table arrives asynchronously, so `auto_rate` can flip from `None` to `Some` *after* the
    // user picked the currency and typed the amount. Without this the handlers below would have
    // bailed out (no rate yet), leaving `total_amount` on the pre-conversion figure while the
    // preview showed the converted one - and submit would then write that stale total next to
    // correct conversion metadata, which is precisely the inconsistency the payload must never
    // carry. Reconciles only on a real change, so editing one participant's share is left alone.
    let reconcile_currency = props.currency.clone();
    use_effect(move || {
        let foreign = expense_currency() != reconcile_currency;
        let rate = effective_rate(&rate_input(), auto_rate());
        let Some(total) = project_total(source_amount(), foreign, rate) else { return };
        if shared::to_cents(total) == shared::to_cents(*total_amount.peek()) {
            return;
        }
        total_amount.set(total);
        redistribute(total, &mut payers.write(), *payers_share_mode.peek());
        redistribute(total, &mut debtors.write(), *debtors_share_mode.peek());
    });
    // Everything the three handlers need to re-split, gathered once so they cannot disagree.
    let resplit = move |source: f64, foreign: bool, rate: Option<f64>| {
        apply_total(
            total_amount,
            payers,
            debtors,
            payers_share_mode,
            debtors_share_mode,
            source,
            foreign,
            rate,
        );
    };

    crate::common::use_modal_focus("expense-form");

    // Debtors is the side that actually gets edited; payers is almost always right as seeded.
    let mut payers_open = use_signal(|| false);
    let mut managing = use_signal(|| false);
    let categories = props.categories.clone();
    let chip = categories.resolve(category().as_deref(), &expense_name());
    let inferred = categories.resolve(None, &expense_name());
    let customs = categories.custom_shown();
    let builtins = categories.builtin_shown();
    let split_default = parts.and_then(|p| {
        let ids: Vec<String> = customs.iter().chain(builtins.iter()).map(|c| c.id.clone()).collect();
        crate::expenses::helpers::category_parts::next_category(&chip.id, &p.read(), &ids)
    });
    let mut debtors_open = use_signal(|| true);

    // Every `AmountInput` below publishes its draft here while focused; `AmountOperatorBar` reads it.
    use_context_provider::<FocusedAmount>(|| Signal::new(None));
    let unclear = use_context_provider::<UnclearAmounts>(|| Signal::new(Default::default()));
    let mut refused_unclear = use_signal(|| false);
    let on_submit = props.on_submit;

    // The two errors about one field go in a footnote under it; the alert above keeps the rest.
    let refusal = use_standing_refusal(error_msg, payers, debtors, !foreign || rate.is_some());
    let name_error = refusal.clone().filter(|e| *e == FormError::NameRequired.message());
    let amount_error = refusal.clone().filter(|e| *e == FormError::AmountNotPositive.message());
    let form_error = if refused_unclear() && !unclear.read().is_empty() {
        Some(tid!("expense-amount-unclear"))
    } else {
        refusal.clone().filter(|_| name_error.is_none() && amount_error.is_none())
    };

    // A side that stops adding up forces itself open - collapsing must never hide the shortfall.
    let payers_expanded = payers_open() || !side_balances(&payers(), total_amount());
    let debtors_expanded = debtors_open() || !side_balances(&debtors(), total_amount());

    // `shrink-0` is load-bearing: `.collapse` is `overflow: hidden`, giving a flex item an
    // automatic minimum size of zero (CSS flexbox §4.5). Without it these shrink away inside the
    // bounded scroll body instead of making it scroll, clipping their own rows.
    // Their title and content carry `min-w-0`: `.collapse` is a grid whose one column is `auto`,
    // so a `truncate` name's full width widened it past the card and ate the right padding.
    let collapse_class = |expanded: bool| {
        // `w-auto`: daisyUI's `.collapse` is `width: 100%`, which a margin does not reduce - with
        // `mx-5` the box became a 100%-wide element with 2.5rem of margin around it and pushed
        // everything inside it off the right edge of the sheet. The utility is layered above
        // daisyUI's component rule, and the box then stretches to the scroller minus its margins.
        if expanded {
            "collapse collapse-arrow bg-base-200/60 rounded-box shrink-0 w-auto mx-5 mt-3 collapse-open"
        } else {
            "collapse collapse-arrow bg-base-200/60 rounded-box shrink-0 w-auto mx-5 mt-3 collapse-close"
        }
    };

    rsx! {
        div {
            id: "expense-form",
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            "data-sheet-dirty": if dirty { "true" },
            aria_modal: "true",
            aria_labelledby: "expense-form-title",
            tabindex: "-1",
            div { class: "modal-box max-w-md p-0 flex flex-col",
                SheetBar {
                    close_id: "expense-form-close",
                    task: true,
                    on_close: move |_| request_close(),
                    h2 { id: "expense-form-title", class: "sr-only", "{props.title}" }
                    // The type is a mode switch - it renames both participant sections and decides
                    // whether the category field exists at all - so it leads, above everything it
                    // governs. Styled as the app's other tab bars rather than as buttons: the
                    // loudest control on the sheet should not be the one that is changed least.
                    if props.show_type_selector {
                        div { role: "radiogroup", aria_label: tid!("expense-type-group"), class: "segmented tabs tabs-box bg-base-300 shadow-none grid grid-flow-col auto-cols-fr flex-1",
                            SegmentThumb {
                                index: TYPES.iter().filter(|(v, _)| !props.personal || *v != "Transfer").position(|(v, _)| *v == type_value(&expense_type())).unwrap_or(0),
                                count: TYPES.iter().filter(|(v, _)| !props.personal || *v != "Transfer").count(),
                            }
                            for (value , label) in TYPES.into_iter().filter(|(v, _)| !props.personal || *v != "Transfer") {
                                // A `label.tab` around a hidden radio, not a radio styled as the
                                // tab: iOS WebKit sizes a radio to its `::after` label even with
                                // `w-full`, so the active pill hugged "Dépense" and the cells read
                                // as uneven. A label stretches to its grid cell like any block.
                                label {
                                    class: if type_value(&expense_type()) == value {
                                        "tab tab-active min-w-0 whitespace-nowrap text-sm font-semibold"
                                    } else {
                                        "tab min-w-0 whitespace-nowrap text-sm text-base-content/70"
                                    },
                                    input {
                                        r#type: "radio",
                                        name: "expense-type",
                                        checked: type_value(&expense_type()) == value,
                                        oninput: move |_| {
                                            haptic(Haptic::Selection);
                                            expense_type.set(type_from_value(value));
                                        },
                                    }
                                    {tid!(label)}
                                }
                            }
                        }
                    } else {
                        span { class: SHEET_TITLE, "{props.title}" }
                    }
                }

                form { id: "expense-form-fields", class: "flex flex-col flex-1 overflow-hidden", onsubmit: move |e: FormEvent| {
                    let refused = !unclear.peek().is_empty();
                    refused_unclear.set(refused);
                    if refused {
                        e.prevent_default();
                        haptic(Haptic::Error);
                    } else {
                        on_submit.call(e);
                    }
                },
                div { class: "flex-1 overflow-y-auto flex flex-col",
                if let Some(err) = form_error.clone() {
                    div { id: "expense-form-error", role: "alert", class: "alert alert-error text-sm mx-5 mb-2", "{err}" }
                }

                    if let Some(banner) = props.banner.clone() {
                        div { id: "expense-form-banner", role: "status", class: "alert alert-info alert-soft text-sm py-2 mx-5 mb-2",
                            if let Some(icon) = props.banner_icon.clone() {
                                {icon}
                            }
                            "{banner}"
                        }
                    }

                    if let Some(hint) = props.amount_hint {
                        div {
                            id: "amount-hint",
                            class: "alert alert-info alert-soft text-sm py-2 mx-5 mb-2",
                            role: "status",
                            {tid!(hint)}
                        }
                    }

                    // The amount leads and takes the focus: it is the one figure the user always
                    // knows, and its `inputmode="decimal"` makes the numeric keyboard the only one
                    // the common case needs - the name, still being decided, follows it. No `input`
                    // box: the rule below is the field's whole edge, so the currency picker stops
                    // reading as a second field sharing a frame.
                    label { class: "relative flex items-baseline justify-between gap-2 px-5 pt-5 pb-4 border-b border-base-200 field-edge",
                            AmountInput {
                                id: "expense-amount",
                                class: "min-w-0 text-4xl leading-tight font-bold tracking-tight font-display tabular-nums caret-primary",
                                fit: true,
                                aria_label: tid!("field-amount"),
                                aria_required: "true",
                                aria_invalid: if refusal.is_some() && source_amount() <= 0.0 { "true" } else { "false" },
                                aria_describedby: if amount_error.is_some() { "expense-amount-error" } else if form_error.is_some() { "expense-form-error" } else { "" },
                                enterkeyhint: "next",
                                focus_on_mount: props.focus_amount,
                                value: source_amount(),
                                oninput: move |raw: String| {
                                    let Some(v) = parse_amount(&raw) else { return };
                                    source_amount.set(v);
                                    resplit(v, foreign, rate);
                                },
                            }
                            CurrencyPicker {
                                id: "expense-currency",
                                value: expense_currency(),
                                label: tid!("expense-currency"),
                                button_class: "flex items-center gap-1 text-base font-medium text-base-content/70 bg-transparent border-0 focus:outline-none cursor-pointer",
                                onchange: move |picked: String| {
                                    let now_foreign = picked != project_currency;
                                    expense_currency.set(picked);
                                    // The rate that applied to the old currency means nothing for
                                    // the new one - clearing it falls back to the InforEuro rate,
                                    // which the reconcile effect applies once the parent resolves it.
                                    rate_input.set(String::new());
                                    resplit(source_amount(), now_foreign, None);
                                },
                            }
                        }
                    if let Some(err) = amount_error.clone() {
                        p { id: "expense-amount-error", role: "alert", class: "px-5 pt-1 text-xs text-error", "{err}" }
                    }

                    div { class: "flex flex-col gap-1.5 px-5 pt-2.5 pb-3 border-b border-base-200",
                        label { class: "text-sm font-medium", r#for: "expense-name", {tid!("field-name")} }
                        div { class: "flex items-center h-12 rounded-field bg-base-100 border border-base-content/50 focus-within:border-primary focus-within:ring-3 focus-within:ring-primary/20 field-edge",
                        if expense_type() == ExpenseType::Expense {
                            // The chip shows the emoji alone; the transparent native select on top
                            // takes the tap and opens the full labelled list. A closed `<select>`
                            // is sized to its widest option, so shown directly it truncated.
                            label { class: "relative shrink-0 flex items-center gap-1 h-full ps-3 pe-2.5 border-e border-base-300 text-lg has-[select:focus-visible]:outline-2 has-[select:focus-visible]:outline-primary",
                            span { aria_hidden: "true", "{chip.emoji}" }
                            span { aria_hidden: "true", class: "text-xs opacity-60", "▾" }
                            select {
                                id: "expense-category",
                                class: "absolute inset-0 w-full opacity-0 cursor-pointer",
                                aria_label: tid!("expense-category"),
                                value: category().unwrap_or_default(),
                                oninput: move |e| {
                                    let v = e.value();
                                    category.set(if v.is_empty() { None } else { Some(v) });
                                },
                                // The empty option previews what the name files under, so
                                // "automatic" stops being a guess.
                                option { value: "", {tid!("expense-category-auto", emoji: inferred.emoji.clone())} }
                                if customs.is_empty() {
                                    for cat in builtins.iter() {
                                        option {
                                            value: "{cat.id}",
                                            selected: category().as_deref() == Some(cat.id.as_str()),
                                            "{cat.emoji} {cat.label()}"
                                        }
                                    }
                                } else {
                                    optgroup { label: tid!("categories-yours"),
                                        for cat in customs.iter() {
                                            option {
                                                value: "{cat.id}",
                                                selected: category().as_deref() == Some(cat.id.as_str()),
                                                "{cat.emoji} {cat.label()}"
                                            }
                                        }
                                    }
                                    optgroup { label: tid!("categories-builtin"),
                                        for cat in builtins.iter() {
                                            option {
                                                value: "{cat.id}",
                                                selected: category().as_deref() == Some(cat.id.as_str()),
                                                "{cat.emoji} {cat.label()}"
                                            }
                                        }
                                    }
                                }
                            }
                            }
                        }
                        input {
                            id: "expense-name",
                            class: "grow min-w-0 h-full px-3 bg-transparent focus:outline-none",
                            r#type: "text",
                            enterkeyhint: "next",
                            aria_required: "true",
                            aria_invalid: if refusal.is_some() && expense_name().trim().is_empty() { "true" },
                            aria_describedby: if name_error.is_some() { "expense-name-error" } else if form_error.is_some() { "expense-form-error" } else { "" },
                            placeholder: tid!("expense-name-placeholder"),
                            value: "{expense_name}",
                            oninput: move |e| {
                                typing.set(true);
                                expense_name.set(e.value());
                            },
                        }
                        }
                        if !suggested.is_empty() {
                            ul { id: "expense-name-suggestions", aria_label: tid!("name-suggestions"), class: "rounded-box bg-base-100 border border-base-300 shadow-md overflow-hidden divide-y divide-base-300",
                                for past in suggested {
                                    li { key: "{past.name}",
                                        button {
                                            r#type: "button",
                                            class: "name-suggestion flex items-center gap-2.5 w-full px-3 py-2.5 text-start active:bg-base-200",
                                            onclick: {
                                                let past = past.clone();
                                                move |_| {
                                                    haptic(Haptic::Selection);
                                                    expense_name.set(past.name.clone());
                                                    category.set(past.category.clone());
                                                    typing.set(false);
                                                }
                                            },
                                            span { aria_hidden: "true", class: "text-xl", "{past.emoji}" }
                                            span { class: "flex flex-col min-w-0",
                                                span { class: "truncate", "{past.name}" }
                                                span { class: "text-xs opacity-60 truncate",
                                                    if past.expense_type == ExpenseType::Expense {
                                                        "{past.shown.label()} · "
                                                    }
                                                    {crate::projects::home::activity_label(past.date, today)}
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if let Some(err) = name_error.clone() {
                            p { id: "expense-name-error", role: "alert", class: "text-xs text-error", "{err}" }
                        }
                        if expense_type() == ExpenseType::Expense && (props.manage_categories.is_some() || parts.is_some()) && !splitting() {
                            div { class: "flex items-center gap-4",
                                if props.manage_categories.is_some() {
                                    button {
                                        id: "expense-manage-categories",
                                        r#type: "button",
                                        class: "text-xs font-semibold text-primary py-1",
                                        aria_haspopup: "dialog",
                                        onclick: move |_| {
                                            crate::common::haptic(crate::common::Haptic::Light);
                                            managing.set(true);
                                        },
                                        {tid!("categories-manage")}
                                    }
                                }
                                if let Some(mut parts) = parts {
                                    button {
                                        id: "expense-split-categories",
                                        r#type: "button",
                                        class: "text-xs font-semibold text-primary py-1",
                                        onclick: move |_| {
                                            crate::common::haptic(crate::common::Haptic::Light);
                                            if let Some(c) = split_default.clone() {
                                                parts.write().push(CategoryPart { category: c, amount: 0.0 });
                                            }
                                            splitting.set(true);
                                        },
                                        {tid!("category-parts-title")}
                                    }
                                }
                            }
                        }
                    }
                    if let Some(mut parts) = parts.filter(|_| splitting() && expense_type() == ExpenseType::Expense) {
                        CategoryPartsEditor {
                            parts,
                            first: chip.clone(),
                            total: total_amount(),
                            currency: props.currency.clone(),
                            categories: categories.clone(),
                            on_single: move |_| {
                                parts.set(Vec::new());
                                splitting.set(false);
                            },
                        }
                    }

                    // Nearly every expense is entered the day it happened or the day after, and
                    // both used to cost opening the native calendar. The field itself stays - it is
                    // the third chip, visible rather than hidden behind the other two.
                    div { class: "flex items-center gap-2 px-5 py-2 border-b border-base-200",
                        if props.date_chips {
                            label { class: "sr-only", r#for: "expense-date", {tid!("field-date")} }
                            button {
                                r#type: "button",
                                class: if date_str() == today_iso() { "btn btn-sm btn-secondary" } else { "btn btn-sm btn-outline" },
                                onclick: move |_| date_str.set(today_iso()),
                                {tid!("date-today")}
                            }
                            button {
                                r#type: "button",
                                class: if date_str() == yesterday_iso() { "btn btn-sm btn-secondary" } else { "btn btn-sm btn-outline" },
                                onclick: move |_| date_str.set(yesterday_iso()),
                                {tid!("date-yesterday")}
                            }
                        } else {
                            label { class: "text-sm text-base-content/70", r#for: "expense-date", {tid!("recurring-next-on-label")} }
                        }
                        input {
                            id: "expense-date",
                            class: "input input-sm w-auto min-w-0 rounded-full tabular-nums",
                            r#type: "date",
                            value: "{date_str}",
                            oninput: move |e| date_str.set(e.value()),
                        }
                    }

                    if let Some(slot) = props.repeat {
                        RepeatRow {
                            repeat: slot.value,
                            date_str,
                            online: is_online.map(|s| s()).unwrap_or(true),
                            today: slot.today,
                            foreign: foreign.then(|| (total_amount(), props.currency.clone())),
                            backfill: slot.backfill,
                        }
                    }

                    if let Some(slot) = props.wallet.clone().filter(|w| w.wallets.len() >= 2 && *props.expense_type.read() == ExpenseType::Expense) {
                        super::paid_with::PaidWithRow { slot }
                    }

                    if foreign {
                        fieldset { class: "fieldset px-5",
                            label { class: "fieldset-legend", r#for: "expense-rate", {tid!("expense-rate")} }
                            input {
                                id: "expense-rate",
                                class: "input w-full tabular-nums",
                                r#type: "text",
                                inputmode: "decimal",
                                aria_describedby: "expense-rate-hint",
                                placeholder: auto_rate().map(crate::common::rate).unwrap_or_default(),
                                value: "{rate_input}",
                                oninput: move |e| {
                                    let raw = e.value();
                                    let next = effective_rate(&raw, auto_rate());
                                    rate_input.set(raw);
                                    resplit(source_amount(), true, next);
                                },
                            }
                            p {
                                id: "expense-rate-hint",
                                class: "text-xs text-base-content/70",
                                match (auto_rate(), props.rate_day.as_deref()) {
                                    (Some(r), Some(day)) => tid!(
                                        "expense-rate-hint",
                                        month: format_month_str(day),
                                        from: expense_currency(),
                                        to: props.currency.clone(),
                                        rate: crate::common::rate(r)
                                    ),
                                    _ => tid!("expense-rate-unavailable"),
                                }
                            }
                            if let Some(total) = project_total(source_amount(), true, rate) {
                                p {
                                    id: "expense-rate-preview",
                                    class: "label text-xs font-semibold tabular-nums",
                                    "≈ {crate::common::amount(total, &props.currency)}"
                                }
                            }
                        }
                    }

                    if !props.personal {
                    div { class: collapse_class(payers_expanded),
                        button {
                            r#type: "button",
                            // Layout utilities only: daisyUI's padding reserves the 3rem the
                            // absolute arrow needs, and its min-height is what the arrow's fixed
                            // `top` measures against.
                            class: "collapse-title flex items-center justify-between gap-3 text-left min-w-0",
                            aria_expanded: "{payers_expanded}",
                            onclick: move |_| payers_open.toggle(),
                            span { class: "text-sm font-medium shrink-0", {tid!(payers_label(&expense_type()))} }
                            span { class: "text-sm text-base-content/70 truncate", {participants_summary(&payers()).label()} }
                        }
                        div { class: "collapse-content min-w-0",
                            ParticipantsFieldset {
                                id: "expense-payers",
                                legend: tid!(payers_label(&expense_type())),
                                currency: props.currency.clone(),
                                total: total_amount,
                                entries: payers,
                                share_mode: payers_share_mode,
                            }
                        }
                    }

                    div { class: collapse_class(debtors_expanded),
                        button {
                            r#type: "button",
                            // Layout utilities only: daisyUI's padding reserves the 3rem the
                            // absolute arrow needs, and its min-height is what the arrow's fixed
                            // `top` measures against.
                            class: "collapse-title flex items-center justify-between gap-3 text-left min-w-0",
                            aria_expanded: "{debtors_expanded}",
                            onclick: move |_| debtors_open.toggle(),
                            span { class: "text-sm font-medium shrink-0", {tid!(debtors_label(&expense_type()))} }
                            span { class: "text-sm text-base-content/70 truncate", {participants_summary(&debtors()).label()} }
                        }
                        div { class: "collapse-content min-w-0",
                            ParticipantsFieldset {
                                id: "expense-debtors",
                                legend: tid!(debtors_label(&expense_type())),
                                currency: props.currency.clone(),
                                total: total_amount,
                                entries: debtors,
                                share_mode: debtors_share_mode,
                                default_shares: props.default_shares.clone(),
                            }
                        }
                    }
                    }

                    if let Some((mut apply_next, hint)) = props.apply_to_next.clone() {
                        fieldset { id: "apply-to", class: "flex flex-col gap-1 px-5 pt-4",
                            legend { class: "text-xs font-bold uppercase tracking-wide text-base-content/70 pb-1", {tid!("apply-to")} }
                            label { class: "flex items-center gap-3 py-1 cursor-pointer",
                                input {
                                    id: "apply-this-only",
                                    r#type: "radio",
                                    name: "apply-to",
                                    class: "radio radio-primary radio-sm",
                                    checked: !apply_next(),
                                    onchange: move |_| {
                                        haptic(Haptic::Selection);
                                        apply_next.set(false);
                                    },
                                }
                                span { class: "text-sm", {tid!("apply-this-only")} }
                            }
                            label { class: "flex items-center gap-3 py-1 cursor-pointer",
                                input {
                                    id: "apply-and-next",
                                    r#type: "radio",
                                    name: "apply-to",
                                    class: "radio radio-primary radio-sm",
                                    checked: apply_next(),
                                    onchange: move |_| {
                                        haptic(Haptic::Selection);
                                        apply_next.set(true);
                                    },
                                }
                                span { class: "flex flex-col",
                                    span { class: "text-sm", {tid!("apply-and-next")} }
                                    span { class: "text-xs text-base-content/70", "{hint}" }
                                }
                            }
                        }
                    }

                } // end scrollable body
                    SheetFooter {
                        on_cancel: move |_| request_close(),
                        button {
                            id: "expense-form-submit",
                            r#type: "submit",
                            class: "btn btn-primary",
                            disabled: loading(),
                            if loading() {
                                span { class: "loading loading-spinner loading-sm" }
                                "{props.loading_label}"
                            } else {
                                "{props.submit_label}"
                            }
                        }
                    }

                    AmountOperatorBar {}
                }
            }

            div {
                class: "modal-backdrop",
                onclick: move |_| request_close(),
            }
        }
        if let Some(project_id) = props.manage_categories.filter(|_| managing()) {
            crate::expenses::category_manager::CategoryManager {
                project_id,
                initial: categories.clone(),
                on_close: move |_| managing.set(false),
            }
        }
        if discarding() {
            DiscardConfirm {
                on_keep: move |_| discarding.set(false),
                on_discard: move |_| {
                    discarding.set(false);
                    on_close.call(());
                },
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus::dioxus_core::ElementId;
    use crate::common::test_dom::{click, focus, form_input, listener_ids, texts, value_writes};
    use crate::expenses::helpers::expense_form_helpers::{init_entries, late_seed, late_seed_debtors};
    use shared::{EncryptedPair, User};
    use std::cell::RefCell;
    use std::rc::Rc;

    /// (checked, amount) per row for payers and debtors, mirrored out on every render.
    type Rows = Vec<(bool, f64)>;
    type Spy = Rc<RefCell<(Rows, Rows)>>;

    #[derive(Props, Clone, PartialEq)]
    struct HarnessProps {
        spy: Spy,
        /// The currency the amount is typed in. Equal to the project's ("EUR") in every test but
        /// the conversion ones, which is what keeps the rate field out of the default template.
        #[props(default = "EUR".to_string())]
        expense_currency: String,
        #[props(default)]
        auto_rate: Option<f64>,
        #[props(default)]
        rate_slot: RateSlot,
    }

    type RateSlot = Rc<RefCell<Option<Signal<Option<f64>>>>>;

    /// Owns the signals `ExpenseForm` mutates, mirroring them into `spy` per render - reading them
    /// here subscribes the harness. Both sides start checked so assertions never depend on which
    /// fieldset the VirtualDom creates first.
    #[component]
    fn Harness(props: HarnessProps) -> Element {
        // The component translates its labels, and `tid!` panics with no provider above it.
        crate::i18n::use_test_i18n();
        let all_checked = || {
            let users: Vec<User> = (1..=2)
                .map(|id| User { id, payload: EncryptedPair::default(), ..Default::default() })
                .collect();
            let names = vec!["Alice".to_string(), "Bob".to_string()];
            let mut entries = init_entries(&users, &names, None, 0.0, false);
            for e in entries.iter_mut() {
                e.checked = true;
                e.shares = 1.0;
            }
            entries
        };
        let payers = use_signal(all_checked);
        let debtors = use_signal(all_checked);

        let rows = |e: &Vec<UserEntry>| -> Rows { e.iter().map(|e| (e.checked, e.amount)).collect() };
        *props.spy.borrow_mut() = (rows(&payers()), rows(&debtors()));

        let init_currency = props.expense_currency.clone();
        let initial_rate = props.auto_rate;
        let auto_rate = use_signal(move || initial_rate);
        *props.rate_slot.borrow_mut() = Some(auto_rate);

        rsx! {
            ExpenseForm {
                title: "t",
                submit_label: "s",
                loading_label: "l",
                currency: "EUR".to_string(),
                show_type_selector: false,
                expense_name: use_signal(String::new),
                date_str: use_signal(String::new),
                total_amount: use_signal(|| 0.0),
                expense_type: use_signal(|| ExpenseType::Expense),
                payers,
                debtors,
                category: use_signal(|| None),
                payers_share_mode: use_signal(|| false),
                debtors_share_mode: use_signal(|| false),
                error_msg: use_signal(|| None),
                loading: use_signal(|| false),
                expense_currency: use_signal(move || init_currency),
                source_amount: use_signal(|| 0.0),
                rate_input: use_signal(String::new),
                auto_rate: auto_rate(),
                rate_day: auto_rate().map(|_| "2026-09-01".to_string()),
                on_submit: move |_| {},
                on_close: move |_| {},
            }
        }
    }

    type NameSlot = Rc<RefCell<Option<Signal<String>>>>;
    type SidesSlot = Rc<RefCell<Option<(Signal<Vec<UserEntry>>, Signal<Vec<UserEntry>>, Signal<bool>)>>>;

    #[derive(Props, Clone, PartialEq)]
    struct GuardProps {
        name: NameSlot,
        closed: Rc<std::cell::Cell<bool>>,
        #[props(default)]
        sides: SidesSlot,
    }

    #[component]
    fn Guard(props: GuardProps) -> Element {
        crate::i18n::use_test_i18n();
        let name = use_signal(String::new);
        *props.name.borrow_mut() = Some(name);
        let payers = use_signal(Vec::new);
        let debtors = use_signal(Vec::new);
        let debtors_share_mode = use_signal(|| false);
        *props.sides.borrow_mut() = Some((payers, debtors, debtors_share_mode));
        let closed = props.closed.clone();
        rsx! {
            ExpenseForm {
                title: "t",
                submit_label: "s",
                loading_label: "l",
                currency: "EUR".to_string(),
                show_type_selector: false,
                expense_name: name,
                date_str: use_signal(String::new),
                total_amount: use_signal(|| 0.0),
                expense_type: use_signal(|| ExpenseType::Expense),
                payers,
                debtors,
                category: use_signal(|| None),
                payers_share_mode: use_signal(|| false),
                debtors_share_mode,
                error_msg: use_signal(|| None),
                loading: use_signal(|| false),
                expense_currency: use_signal(|| "EUR".to_string()),
                source_amount: use_signal(|| 0.0),
                rate_input: use_signal(String::new),
                auto_rate: None,
                rate_day: None,
                on_submit: move |_| {},
                on_close: move |_| closed.set(true),
            }
        }
    }

    /// Clicks the `pick`th listener of the first render (the ✕, Cancel and the backdrop are among
    /// them) on a fresh form, so no other click has changed it first: whether the form closed, and
    /// whether it asked to discard. None once `pick` runs past them.
    fn click_one(dirty: bool, pick: usize) -> Option<(bool, bool)> {
        click_after(dirty, false, false, pick)
    }

    /// [`click_one`], the participants seeded after the first render as `AddExpenseModal` does
    /// when they arrive late, once `seeded_late`, after the name is typed when `dirty`, and a debtor
    /// unticked after the seed when `unticked`.
    fn click_after(dirty: bool, seeded_late: bool, unticked: bool, pick: usize) -> Option<(bool, bool)> {
        let name: NameSlot = Rc::new(RefCell::new(None));
        let sides: SidesSlot = Rc::new(RefCell::new(None));
        let closed = Rc::new(std::cell::Cell::new(false));
        let mut dom = VirtualDom::new_with_props(Guard, GuardProps { name: name.clone(), closed: closed.clone(), sides: sides.clone() });
        let id = *listener_ids(&dom.rebuild_to_vec(), "click").get(pick)?;
        if dirty {
            let mut signal = name.borrow().expect("the harness publishes its name signal");
            dom.in_runtime(|| signal.set("Pizza".to_string()));
            dom.render_immediate_to_vec();
        }
        if seeded_late {
            let (mut payers, mut debtors, mut debtors_share_mode) = sides.borrow().expect("the harness publishes its sides");
            let users: Vec<User> = (1..=2).map(|id| User { id, payload: EncryptedPair::default(), ..Default::default() }).collect();
            let names = vec!["Alice".to_string(), "Bob".to_string()];
            let defaults = std::collections::BTreeMap::from([(1, 2)]);
            dom.in_runtime(|| {
                payers.set(late_seed(&[], &users, &names, Some(1), 0.0, false).expect("seeded"));
                let (seeded, by_shares) = late_seed_debtors(&[], &users, &names, None, 0.0, &defaults).expect("seeded");
                debtors.set(seeded);
                debtors_share_mode.set(by_shares);
            });
            dom.render_immediate_to_vec();
            if unticked {
                dom.in_runtime(|| debtors.write()[0].checked = false);
                dom.render_immediate_to_vec();
            }
        }
        dom.runtime().handle_event("click", click(), id);
        let asked = texts(&dom.render_immediate_to_vec()).iter().any(|t| t == "Discard changes?");
        Some((closed.get(), asked))
    }

    #[test]
    fn an_untouched_form_closes_at_once() {
        let outcomes: Vec<_> = (0..).map_while(|i| click_one(false, i)).collect();
        assert!(outcomes.iter().filter(|(closed, _)| *closed).count() >= 3, "✕, Cancel and the backdrop close: {outcomes:?}");
        assert!(!outcomes.iter().any(|(_, asked)| *asked), "{outcomes:?}");
    }

    #[test]
    fn a_form_seeded_late_closes_untouched_and_asks_once_typed() {
        let untouched: Vec<_> = (0..).map_while(|i| click_after(false, true, false, i)).collect();
        assert!(untouched.iter().filter(|(closed, _)| *closed).count() >= 3, "✕, Cancel and the backdrop close: {untouched:?}");
        assert!(!untouched.iter().any(|(_, asked)| *asked), "the late seed is not an edit: {untouched:?}");
        let typed: Vec<_> = (0..).map_while(|i| click_after(true, true, false, i)).collect();
        assert!(!typed.iter().any(|(closed, _)| *closed), "{typed:?}");
        assert!(typed.iter().filter(|(_, asked)| *asked).count() >= 3, "a name typed before the seed still asks: {typed:?}");
        let unticked: Vec<_> = (0..).map_while(|i| click_after(false, true, true, i)).collect();
        assert!(!unticked.iter().any(|(closed, _)| *closed), "{unticked:?}");
        assert!(unticked.iter().filter(|(_, asked)| *asked).count() >= 3, "a debtor unticked after the seed asks: {unticked:?}");
    }

    #[test]
    fn a_changed_form_asks_before_closing() {
        let outcomes: Vec<_> = (0..).map_while(|i| click_one(true, i)).collect();
        assert!(!outcomes.iter().any(|(closed, _)| *closed), "no close path may throw a typed form away unasked: {outcomes:?}");
        assert!(outcomes.iter().filter(|(_, asked)| *asked).count() >= 3, "✕, Cancel and the backdrop ask: {outcomes:?}");
    }

    /// Opens the discard confirm through the first listener that asks, then clicks the confirm's
    /// `pick`th listener. None once `pick` runs past them.
    fn answer_discard(pick: usize) -> Option<bool> {
        let name: NameSlot = Rc::new(RefCell::new(None));
        let closed = Rc::new(std::cell::Cell::new(false));
        let mut dom = VirtualDom::new_with_props(Guard, GuardProps { name: name.clone(), closed: closed.clone(), sides: SidesSlot::default() });
        let ids = listener_ids(&dom.rebuild_to_vec(), "click");
        let mut signal = name.borrow().expect("the harness publishes its name signal");
        dom.in_runtime(|| signal.set("Pizza".to_string()));
        dom.render_immediate_to_vec();
        for id in ids {
            dom.runtime().handle_event("click", click(), id);
            let m = dom.render_immediate_to_vec();
            if texts(&m).iter().any(|t| t == "Discard changes?") {
                let confirm = *listener_ids(&m, "click").get(pick)?;
                dom.runtime().handle_event("click", click(), confirm);
                dom.render_immediate_to_vec();
                return Some(closed.get());
            }
        }
        panic!("nothing asked to discard");
    }

    #[test]
    fn discard_closes_and_cancel_keeps_the_form() {
        let outcomes: Vec<bool> = (0..).map_while(answer_discard).collect();
        assert_eq!(outcomes.len(), 3, "Cancel, Discard and the backdrop: {outcomes:?}");
        assert_eq!(outcomes.iter().filter(|c| **c).count(), 1, "only Discard closes: {outcomes:?}");
    }

    #[derive(Props, Clone, PartialEq)]
    struct ModeProps {
        personal: bool,
    }

    #[component]
    fn Mode(props: ModeProps) -> Element {
        crate::i18n::use_test_i18n();
        let me = || {
            let users = vec![User { id: 1, payload: EncryptedPair::default(), ..Default::default() }];
            init_entries(&users, &["Moi".to_string()], Some(1), 0.0, true)
        };
        rsx! {
            ExpenseForm {
                title: "t",
                submit_label: "s",
                loading_label: "l",
                currency: "EUR".to_string(),
                show_type_selector: true,
                expense_name: use_signal(String::new),
                date_str: use_signal(String::new),
                total_amount: use_signal(|| 0.0),
                expense_type: use_signal(|| ExpenseType::Expense),
                payers: use_signal(me),
                debtors: use_signal(me),
                category: use_signal(|| None),
                payers_share_mode: use_signal(|| false),
                debtors_share_mode: use_signal(|| false),
                error_msg: use_signal(|| None),
                loading: use_signal(|| false),
                expense_currency: use_signal(|| "EUR".to_string()),
                source_amount: use_signal(|| 0.0),
                rate_input: use_signal(String::new),
                auto_rate: None,
                rate_day: None,
                on_submit: move |_| {},
                on_close: move |_| {},
                personal: props.personal,
                banner: props.personal.then(|| "Added to My expenses".to_string()),
            }
        }
    }

    /// Every text node and `aria-label` the first render wrote.
    fn rendered(personal: bool) -> Vec<String> {
        use dioxus::dioxus_core::{AttributeValue, Mutation};
        let mut dom = VirtualDom::new_with_props(Mode, ModeProps { personal });
        let m = dom.rebuild_to_vec();
        let mut out = texts(&m);
        for e in &m.edits {
            if let Mutation::SetAttribute { name: "aria-label", value: AttributeValue::Text(v), .. } = e {
                out.push(v.clone());
            }
        }
        out
    }

    #[test]
    fn a_personal_expense_has_no_participants_and_no_transfer() {
        let shared = rendered(false);
        assert!(shared.iter().any(|t| t == "Transfer"), "control: the shared form offers a transfer: {shared:?}");
        assert!(shared.iter().any(|t| t == "Who paid?"), "control: the shared form names the payers: {shared:?}");

        let personal = rendered(true);
        assert!(!personal.iter().any(|t| t == "Transfer"), "{personal:?}");
        assert!(!personal.iter().any(|t| t == "Who paid?"), "{personal:?}");
        assert!(personal.iter().any(|t| t == "Gain"), "income still goes in: {personal:?}");
        assert!(personal.iter().any(|t| t == "Added to My expenses"), "{personal:?}");
    }

    /// The amount field is an `AmountInput` child component, whose listener is registered after
    /// everything in the form's own template - last in both the default and the foreign template.
    /// These indices are mutation order, not template order; reading the source and counting
    /// downwards gives the wrong answer here - measure it. The count assertion in `harness_with`
    /// is what catches it moving.
    fn total(ids: &[ElementId]) -> ElementId {
        *ids.last().unwrap()
    }

    /// The rate input, in the foreign-currency template only: inside an `if foreign` block, so
    /// after every static listener and before the amount component's.
    const RATE: usize = 12;

    fn harness() -> (VirtualDom, Spy, Vec<ElementId>) {
        harness_with(HarnessProps {
            spy: Rc::new(RefCell::new((Vec::new(), Vec::new()))),
            expense_currency: "EUR".to_string(),
            auto_rate: None,
            rate_slot: RateSlot::default(),
        })
    }

    fn harness_with(props: HarnessProps) -> (VirtualDom, Spy, Vec<ElementId>) {
        let spy = props.spy.clone();
        let foreign = props.expense_currency != "EUR";
        let mut dom = VirtualDom::new_with_props(Harness, props);
        let ids = listener_ids(&dom.rebuild_to_vec(), "input");
        let expected = if foreign { 15 } else { 14 };
        assert_eq!(ids.len(), expected, "form template changed - re-index RATE above");
        (dom, spy, ids)
    }

    /// Foreign currency, InforEuro rate available: the amount is typed in USD and both sides split the
    /// **converted** total, which is what keeps `sum == total` in the project currency.
    #[test]
    fn a_foreign_amount_splits_the_converted_total() {
        let (mut dom, spy, ids) = harness_with(HarnessProps {
            spy: Rc::new(RefCell::new((Vec::new(), Vec::new()))),
            expense_currency: "USD".to_string(),
            auto_rate: Some(0.5),
            rate_slot: RateSlot::default(),
        });

        dom.runtime().handle_event("input", form_input("30"), total(&ids));
        dom.render_immediate_to_vec();

        let (payers, debtors) = spy.borrow().clone();
        assert_eq!(payers, vec![(true, 7.5), (true, 7.5)], "30 USD at 0.5 is 15 EUR, split two ways");
        assert_eq!(debtors, vec![(true, 7.5), (true, 7.5)]);
    }

    /// A typed rate overrides the InforEuro one and re-splits immediately - no blur, same as the amount.
    #[test]
    fn typing_a_rate_resplits_the_existing_amount() {
        let (mut dom, spy, ids) = harness_with(HarnessProps {
            spy: Rc::new(RefCell::new((Vec::new(), Vec::new()))),
            expense_currency: "USD".to_string(),
            auto_rate: Some(0.5),
            rate_slot: RateSlot::default(),
        });

        dom.runtime().handle_event("input", form_input("30"), total(&ids));
        dom.render_immediate_to_vec();
        dom.runtime().handle_event("input", form_input("2"), ids[RATE]);
        dom.render_immediate_to_vec();

        let (payers, _) = spy.borrow().clone();
        assert_eq!(payers, vec![(true, 30.0), (true, 30.0)], "30 USD at 2.0 is 60 EUR");
    }

    /// No rate anywhere: the split is left alone rather than shown wrong. Submit is what reports
    /// `RateUnavailable`.
    #[test]
    fn a_foreign_amount_with_no_rate_leaves_the_split_alone() {
        let (mut dom, spy, ids) = harness_with(HarnessProps {
            spy: Rc::new(RefCell::new((Vec::new(), Vec::new()))),
            expense_currency: "USD".to_string(),
            auto_rate: None,
            rate_slot: RateSlot::default(),
        });

        dom.runtime().handle_event("input", form_input("30"), total(&ids));
        dom.render_immediate_to_vec();

        let (payers, _) = spy.borrow().clone();
        assert_eq!(payers, vec![(true, 0.0), (true, 0.0)]);
    }

    /// Effects run only from `process_events`, which returns early while a scope is dirty.
    fn settle(dom: &mut VirtualDom) {
        for _ in 0..5 {
            dom.render_immediate_to_vec();
            dom.process_events();
        }
        dom.render_immediate_to_vec();
    }

    #[test]
    fn an_amount_typed_before_the_rate_arrives_is_converted_when_it_does() {
        let rate_slot = RateSlot::default();
        let (mut dom, spy, ids) = harness_with(HarnessProps {
            spy: Rc::new(RefCell::new((Vec::new(), Vec::new()))),
            expense_currency: "USD".to_string(),
            auto_rate: None,
            rate_slot: rate_slot.clone(),
        });

        settle(&mut dom);
        dom.runtime().handle_event("input", form_input("30"), total(&ids));
        settle(&mut dom);
        let mut auto_rate = rate_slot.borrow().unwrap();
        dom.in_runtime(|| auto_rate.set(Some(0.5)));
        settle(&mut dom);

        let (payers, debtors) = spy.borrow().clone();
        assert_eq!(payers, vec![(true, 7.5), (true, 7.5)]);
        assert_eq!(debtors, vec![(true, 7.5), (true, 7.5)]);
    }

    #[test]
    fn typing_the_total_splits_it_on_both_sides_without_waiting_for_a_blur() {
        let (mut dom, spy, ids) = harness();

        dom.runtime().handle_event("input", form_input("30"), total(&ids));
        dom.render_immediate_to_vec();

        let (payers, debtors) = spy.borrow().clone();
        assert_eq!(payers, vec![(true, 15.0), (true, 15.0)]);
        assert_eq!(debtors, vec![(true, 15.0), (true, 15.0)]);
    }

    #[test]
    fn the_total_opens_showing_zero() {
        let mut dom = VirtualDom::new_with_props(
            Harness,
            HarnessProps {
                spy: Rc::new(RefCell::new((Vec::new(), Vec::new()))),
                expense_currency: "EUR".to_string(),
                auto_rate: None,
                rate_slot: RateSlot::default(),
            },
        );
        let m = dom.rebuild_to_vec();
        let field = total(&listener_ids(&m, "input"));

        assert_eq!(value_writes(&m, field), vec!["0".to_string()]);
    }

    /// An empty field is 0: the split follows at once, and the "0" only lands on blur so the
    /// keystroke in progress is not clobbered.
    #[test]
    fn clearing_the_total_splits_zero_and_blur_shows_it() {
        let (mut dom, spy, ids) = harness();
        let field = total(&ids);

        dom.runtime().handle_event("input", form_input("30"), field);
        dom.render_immediate_to_vec();
        dom.runtime().handle_event("input", form_input(""), field);
        let m = dom.render_immediate_to_vec();

        assert_eq!(spy.borrow().0, vec![(true, 0.0), (true, 0.0)]);
        assert_eq!(spy.borrow().1, vec![(true, 0.0), (true, 0.0)]);
        assert!(!value_writes(&m, field).contains(&"0".to_string()));

        dom.runtime().handle_event("blur", focus(), field);
        let m = dom.render_immediate_to_vec();
        assert_eq!(value_writes(&m, field), vec!["0".to_string()]);
    }

    #[test]
    fn the_total_accepts_the_decimal_comma() {
        let (mut dom, spy, ids) = harness();

        dom.runtime().handle_event("input", form_input("12,50"), total(&ids));
        dom.render_immediate_to_vec();

        assert_eq!(spy.borrow().0, vec![(true, 6.25), (true, 6.25)]);
    }

    /// `value` is volatile in Dioxus - rewritten on every render - and an `f64` formats "12." as
    /// "12", which is how a mobile keyboard's decimal key got erased under the user's finger.
    #[test]
    fn a_trailing_separator_survives_the_render() {
        let (mut dom, spy, ids) = harness();

        for keystroke in ["12.", "12,", "12,0", "12.50"] {
            dom.runtime().handle_event("input", form_input(keystroke), total(&ids));
            let m = dom.render_immediate_to_vec();
            for written in value_writes(&m, total(&ids)) {
                assert_eq!(written, keystroke, "the render rewrote the field under the keystroke");
            }
        }
        assert_eq!(spy.borrow().0, vec![(true, 6.25), (true, 6.25)]);
    }

    /// Both sides follow whatever the total becomes, so a form never edited by hand always passes
    /// `validate_expense_form`.
    #[test]
    fn every_total_keystroke_leaves_both_sides_adding_up() {
        let (mut dom, spy, ids) = harness();

        for keystroke in ["1", "12", "12.5", "125", "100,005", "99999.99"] {
            dom.runtime().handle_event("input", form_input(keystroke), total(&ids));
            dom.render_immediate_to_vec();

            let total = crate::expenses::helpers::expense_form_helpers::parse_amount(keystroke)
                .expect("keystroke parses");
            let (payers, debtors) = spy.borrow().clone();
            assert!(
                shared::sums_to_total(total, payers.iter().map(|(_, a)| *a)),
                "payers do not add up after typing {keystroke}: {payers:?}"
            );
            assert!(
                shared::sums_to_total(total, debtors.iter().map(|(_, a)| *a)),
                "debtors do not add up after typing {keystroke}: {debtors:?}"
            );
        }
    }
    /// A mobile keyboard can submit without ever blurring, so an expression is evaluated on the
    /// keystroke like any other amount; blur only swaps the text on screen for the number.
    #[test]
    fn an_expression_splits_on_the_keystroke_and_blur_only_settles_the_text() {
        let (mut dom, spy, ids) = harness();
        let field = total(&ids);

        dom.runtime().handle_event("input", form_input("250/3"), field);
        let m = dom.render_immediate_to_vec();
        let (payers, debtors) = spy.borrow().clone();
        assert_eq!(payers, vec![(true, 41.67), (true, 41.66)], "split before any blur");
        assert_eq!(debtors, vec![(true, 41.67), (true, 41.66)]);
        for written in value_writes(&m, field) {
            assert_eq!(written, "250/3", "the expression stays on screen while focused");
        }

        dom.runtime().handle_event("blur", focus(), field);
        let m = dom.render_immediate_to_vec();
        assert_eq!(*spy.borrow(), (payers, debtors), "blur may settle the text, never the numbers");
        assert_eq!(value_writes(&m, field), vec!["83.33".to_string()]);
    }

    /// On mobile every event is a round trip, so a render that focus schedules lands after the first
    /// keystroke and writes back the text from before it: "900" became "0", and the form refused the
    /// expense.
    #[test]
    fn focusing_the_total_rewrites_nothing() {
        let (mut dom, _spy, ids) = harness();
        let field = total(&ids);

        dom.runtime().handle_event("focus", focus(), field);
        let m = dom.render_immediate_to_vec();
        assert!(value_writes(&m, field).is_empty(), "focus rewrote the field: {:?}", value_writes(&m, field));
    }

    /// The bar is below the footer and targets whatever amount field has focus - here, the total.
    /// Which row it targets when a participant is focused is covered in `participants_fieldset`.
    #[test]
    fn the_operator_bar_appears_on_focus_and_drives_the_total() {
        let (mut dom, spy, ids) = harness();
        let field = total(&ids);

        dom.runtime().handle_event("input", form_input("320"), field);
        let m = dom.render_immediate_to_vec();
        assert!(listener_ids(&m, "click").is_empty(), "no bar until a field is focused");

        dom.runtime().handle_event("focus", focus(), field);
        let m = dom.render_immediate_to_vec();
        let keys = listener_ids(&m, "click");
        assert_eq!(keys.len(), 5, "the bar carries +, −, ×, ÷ and =");

        // "−", then the keystroke the user types after it - the browser sends the whole value.
        dom.runtime().handle_event("click", click(), keys[1]);
        let m = dom.render_immediate_to_vec();
        assert_eq!(value_writes(&m, field).last().map(String::as_str), Some("320-"));

        dom.runtime().handle_event("input", form_input("320-25"), field);
        let m = dom.render_immediate_to_vec();
        let (payers, debtors) = spy.borrow().clone();
        assert_eq!(payers, vec![(true, 147.5), (true, 147.5)], "295 split two ways");
        assert_eq!(debtors, vec![(true, 147.5), (true, 147.5)]);
        assert!(
            texts(&m).iter().any(|t| t == "320-25"),
            "the expression shows in the bubble: {:?}",
            texts(&m)
        );

        // "=" settles the text without dropping focus, so the bar stays.
        dom.runtime().handle_event("click", click(), keys[4]);
        let m = dom.render_immediate_to_vec();
        assert_eq!(value_writes(&m, field).last().map(String::as_str), Some("295"));
        assert_eq!(*spy.borrow(), (payers, debtors), "settling the text moves no number");
    }

    /// A plain draft is left alone on blur: "12,50" must not come back as "12.5".
    #[test]
    fn blur_leaves_a_plain_draft_as_typed() {
        let (mut dom, _, ids) = harness();
        let field = total(&ids);

        dom.runtime().handle_event("input", form_input("12,50"), field);
        dom.render_immediate_to_vec();
        dom.runtime().handle_event("blur", focus(), field);
        let m = dom.render_immediate_to_vec();
        assert!(value_writes(&m, field).is_empty(), "nothing to settle, nothing rewritten");
    }

    type RefusedSlot = Rc<RefCell<Option<(Signal<Option<String>>, Signal<Vec<UserEntry>>, Signal<Vec<UserEntry>>, Signal<Option<f64>>)>>>;

    #[derive(Props, Clone, PartialEq)]
    struct RefusedProps {
        refusal: FormError,
        expense_currency: String,
        slot: RefusedSlot,
    }

    fn two_ticked() -> Vec<UserEntry> {
        let users: Vec<User> = (1..=2).map(|id| User { id, payload: EncryptedPair::default(), ..Default::default() }).collect();
        let mut entries = init_entries(&users, &["Alice".to_string(), "Bob".to_string()], None, 0.0, false);
        for e in entries.iter_mut() {
            e.checked = true;
            e.amount = 5.0;
        }
        entries
    }

    #[component]
    fn Refused(props: RefusedProps) -> Element {
        crate::i18n::use_test_i18n();
        let refusal = props.refusal;
        let error_msg = use_signal(move || Some(refusal.message()));
        let payers = use_signal(move || if refusal == FormError::NoPayer { Vec::new() } else { two_ticked() });
        let debtors = use_signal(move || if refusal == FormError::NoDebtor { Vec::new() } else { two_ticked() });
        let auto_rate = use_signal(|| None);
        *props.slot.borrow_mut() = Some((error_msg, payers, debtors, auto_rate));
        let currency = props.expense_currency.clone();
        rsx! {
            ExpenseForm {
                title: "t",
                submit_label: "s",
                loading_label: "l",
                currency: "EUR".to_string(),
                show_type_selector: false,
                expense_name: use_signal(|| "Café".to_string()),
                date_str: use_signal(String::new),
                total_amount: use_signal(|| 10.0),
                expense_type: use_signal(|| ExpenseType::Expense),
                payers,
                debtors,
                category: use_signal(|| None),
                payers_share_mode: use_signal(|| false),
                debtors_share_mode: use_signal(|| false),
                error_msg,
                loading: use_signal(|| false),
                expense_currency: use_signal(move || currency),
                source_amount: use_signal(|| 10.0),
                rate_input: use_signal(String::new),
                auto_rate: auto_rate(),
                rate_day: auto_rate().map(|_| "2026-09-01".to_string()),
                on_submit: move |_| {},
                on_close: move |_| {},
            }
        }
    }

    fn settled_texts(dom: &mut VirtualDom) -> Vec<String> {
        let mut out = Vec::new();
        for _ in 0..5 {
            out.extend(texts(&dom.render_immediate_to_vec()));
            dom.process_events();
        }
        out.extend(texts(&dom.render_immediate_to_vec()));
        out
    }

    /// Backlog 32.53: a refusal pressed before the participants or the rate were known.
    fn refused(refusal: FormError, expense_currency: &str, shown: &str) -> (VirtualDom, RefusedSlot) {
        let slot = RefusedSlot::default();
        let mut dom = VirtualDom::new_with_props(Refused, RefusedProps { refusal, expense_currency: expense_currency.to_string(), slot: slot.clone() });
        let first = texts(&dom.rebuild_to_vec());
        assert!(first.iter().any(|t| t == shown), "control: the refusal shows at first: {first:?}");
        (dom, slot)
    }

    #[test]
    fn a_refusal_about_nobody_goes_once_payers_arrive_and_does_not_come_back_unpressed() {
        let shown = "Select at least one payer.";
        let (mut dom, slot) = refused(FormError::NoPayer, "EUR", shown);
        let (error_msg, mut payers, _, _) = slot.borrow().unwrap();
        dom.in_runtime(|| payers.set(two_ticked()));
        settled_texts(&mut dom);
        assert_eq!(dom.in_runtime(|| error_msg.peek().clone()), None, "the refusal is answered, not just hidden");
        dom.in_runtime(|| payers.write().iter_mut().for_each(|e| e.checked = false));
        let after = settled_texts(&mut dom);
        assert!(!after.iter().any(|t| t == shown), "no refusal without a press: {after:?}");
    }

    #[test]
    fn a_refusal_about_no_debtor_goes_once_debtors_arrive() {
        let (mut dom, slot) = refused(FormError::NoDebtor, "EUR", "Select at least one person who owes.");
        let (error_msg, _, mut debtors, _) = slot.borrow().unwrap();
        dom.in_runtime(|| debtors.set(two_ticked()));
        settled_texts(&mut dom);
        assert_eq!(dom.in_runtime(|| error_msg.peek().clone()), None);
    }

    #[test]
    fn a_missing_rate_refusal_goes_once_the_rate_arrives() {
        let (mut dom, slot) = refused(FormError::RateUnavailable, "USD", "No automatic rate available - enter one by hand.");
        let (error_msg, _, _, mut auto_rate) = slot.borrow().unwrap();
        settled_texts(&mut dom);
        assert!(dom.in_runtime(|| error_msg.peek().is_some()), "control: no rate yet, it holds");
        dom.in_runtime(|| auto_rate.set(Some(1.1)));
        settled_texts(&mut dom);
        assert_eq!(dom.in_runtime(|| error_msg.peek().clone()), None);
    }
}
