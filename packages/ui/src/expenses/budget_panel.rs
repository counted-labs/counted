//! The personal project's Catégories tab (CAT, R3) and the budget sheet (B1, P3).

use dioxus::prelude::*;
use crate::common::{haptic, Haptic};
use shared::{Budgets, EditableProject, ProjectPayload};
use std::collections::{BTreeMap, HashMap};
use uuid::Uuid;

use crate::categories::{ProjectCategories, ShownCategory, CHART_CATEGORIES};
use crate::common::{error_message, update_project_fresh, whole_amount, ProjectKey, SheetBar, SheetFooter, SHEET_TITLE};
use crate::crypto::{decrypt_json, encrypt_padded_json};
use crate::expenses::helpers::budgets::{CategoryLine, Meter};
use crate::expenses::helpers::my_spending::{month_of, month_start, shift_month, Due};
use shared::time::Date;
use crate::expenses::helpers::expense_form_helpers::parse_amount;
use crate::icons::{ChevronRightIcon, PencilIcon, WalletIcon};
use crate::tid;

pub(crate) fn money(amount: f64, currency: &str) -> String {
    crate::common::amount(amount, currency)
}

pub(crate) fn ceiling(amount: f64) -> String {
    let plain = if amount.fract() == 0.0 { format!("{amount:.0}") } else { format!("{amount:.2}") };
    if crate::common::comma_language() { plain.replace('.', ",") } else { plain }
}

/// Catégories (plan personal-tracker-next.md CAT, D5): the month by category, a ceiling as a bar.
/// With no budget, total or ceiling, the offer comes first, with what a month usually costs.
#[component]
pub fn CategoriesPanel(
    lines: Vec<CategoryLine>,
    has_budget: bool,
    average: f64,
    currency: String,
    on_manage: EventHandler<()>,
    on_statistics: EventHandler<()>,
) -> Element {
    let statistics = rsx! {
        button {
            id: "categories-statistics",
            r#type: "button",
            class: "flex items-center justify-between py-3 text-sm font-semibold text-primary",
            onclick: move |_| on_statistics.call(()),
            {tid!("nav-charts")}
            span { aria_hidden: "true", ChevronRightIcon { size: 18 } }
        }
    };
    rsx! {
        if !has_budget {
            section { id: "budget-empty", class: "rounded-[20px] bg-base-100 shadow-soft p-4 flex flex-col items-center gap-2 text-center",
                span { class: "size-14 rounded-full bg-primary/10 text-primary flex items-center justify-center", WalletIcon { size: 26 } }
                span { class: "font-semibold", {tid!("budget-empty")} }
                if average > 0.0 {
                    span { class: "text-sm text-base-content/70", {tid!("budget-average", amount: crate::common::round_amount(average, &currency))} }
                }
                button {
                    id: "budget-define",
                    r#type: "button",
                    class: "btn btn-primary rounded-full mt-1",
                    onclick: move |_| on_manage.call(()),
                    {tid!("budget-define")}
                }
            }
        }
        section { id: "categories-panel", class: "rounded-[20px] bg-base-100 shadow-soft px-4 pt-1.5 flex flex-col",
            div { class: "flex justify-between items-center pt-2",
                if has_budget {
                    span {}
                    button {
                        id: "budget-manage",
                        r#type: "button",
                        class: "btn btn-sm btn-soft btn-primary rounded-full gap-1.5",
                        onclick: move |_| on_manage.call(()),
                        PencilIcon { size: 16 }
                        {tid!("budget-sheet-title")}
                    }
                } else {
                    h2 { class: "font-semibold", {tid!("categories-title")} }
                }
            }
            ul { class: "flex flex-col divide-y divide-base-200",
                for line in lines {
                    CategoryRow { key: "{line.category.id}", line, currency: currency.clone() }
                }
            }
            {statistics}
        }
    }
}

#[component]
fn CategoryRow(line: CategoryLine, currency: String) -> Element {
    let disc = rsx! {
        span { class: "size-10 shrink-0 rounded-full flex items-center justify-center text-xl", style: "background: color-mix(in oklab, {line.category.color()} 18%, white);", aria_hidden: "true",
            "{line.category.emoji}"
        }
    };
    let Some(budget) = line.budget.clone() else {
        return rsx! {
            li { class: "category-line flex items-center gap-3 py-2.5",
                {disc}
                span { class: "flex-1 min-w-0 font-medium text-sm truncate", dir: "auto", {line.category.label()} }
                strong { class: "text-sm tabular-nums whitespace-nowrap", "{money(line.spent, &currency)}" }
            }
        };
    };
    let meter = budget.meter();
    let width = (budget.ratio() * 100.0).clamp(0.0, 100.0);
    let bar = match meter {
        Meter::Left(_) => "bg-success",
        Meter::Near(_) | Meter::Over(_) => "bg-warning",
    };
    rsx! {
        li { class: "budget-line flex items-center gap-3 py-2.5",
            {disc}
            span { class: "flex-1 min-w-0 flex flex-col gap-1.5",
                span { class: "flex justify-between gap-2 text-sm",
                    span { class: "font-medium truncate", dir: "auto", {line.category.label()} }
                    span { class: "tabular-nums whitespace-nowrap",
                        span { aria_hidden: "true",
                            strong { "{money(budget.spent, &currency)}" }
                            span { class: "text-base-content/70", " / {crate::common::round_amount(budget.limit, &currency)}" }
                        }
                        span { class: "sr-only",
                            {tid!("charts-of-total", amount: money(budget.spent, &currency), total: crate::common::round_amount(budget.limit, &currency))}
                        }
                    }
                }
                span { class: "block h-1.5 rounded-full bg-base-200 overflow-hidden",
                    span { class: "block h-full rounded-full {bar}", style: "width: {width}%;" }
                }
                span { class: "budget-meter text-xs text-base-content/70",
                    match meter {
                        Meter::Left(left) => rsx! { {tid!("budget-left", amount: money(left, &currency))} },
                        Meter::Near(pct) => rsx! { span { class: "text-tile-amber-content font-semibold", "{pct} %" } },
                        Meter::Over(by) => rsx! { span { class: "text-tile-amber-content font-semibold", {tid!("budget-over", amount: money(by, &currency))} } },
                    }
                }
            }
        }
    }
}

/// The ceilings as typed for the categories the sheet shows, by id. `Err` names the first one that
/// is not an amount.
fn parsed(values: &BTreeMap<String, String>, shown: &[ShownCategory]) -> Result<BTreeMap<String, f64>, ShownCategory> {
    let mut typed = BTreeMap::new();
    for category in shown {
        let raw = values.get(&category.id).map(|v| v.trim()).unwrap_or("");
        if raw.is_empty() {
            continue;
        }
        match parse_amount(raw).filter(|v| *v > 0.0) {
            Some(v) => {
                typed.insert(category.id.clone(), v);
            }
            None => return Err(category.clone()),
        }
    }
    Ok(typed)
}

/// The month's budget as typed: `Ok(None)` for an empty field, `Err(())` for one that is not an amount.
fn parsed_total(raw: &str) -> Result<Option<f64>, ()> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Ok(None);
    }
    parse_amount(raw).filter(|v| *v > 0.0).map(Some).ok_or(())
}

/// What is left per day of the month from today, today included, months starting on day `start`.
pub fn per_day(left: f64, today: Date, start: u32) -> Option<f64> {
    let next_month = month_start(shift_month(month_of(today, start), 1), start);
    let days = next_month.days_since(today);
    (left > 0.0 && days > 0).then(|| left / days as f64)
}

/// "25 déc. - 24 janv.": the days `month` covers when it does not start on the 1st.
pub fn month_range(month: Date, start: u32) -> Option<String> {
    let from = month_start(month, start);
    let to = month_start(shift_month(month, 1), start).checked_add_days(-1)?;
    let short = |d: Date| tid!("month-day", day: d.day() as i64, month: crate::common::month_abbrev(d.month0() as usize));
    (start > 1).then(|| format!("{} - {}", short(from), short(to)))
}

/// A whole day from 1 to 31, or `None`.
fn parsed_start(raw: &str) -> Option<u32> {
    raw.trim().parse::<u32>().ok().filter(|d| (1..=31).contains(d))
}

/// The alert as the user set it, `None` when it shows what the sheet opened with.
fn toggled(opened: bool, now: bool) -> Option<bool> {
    (opened != now).then_some(now)
}

/// The categories whose field differs from what the sheet opened with.
fn touched(shown: &[ShownCategory], opened: &BTreeMap<String, String>, values: &BTreeMap<String, String>) -> Vec<ShownCategory> {
    let text = |m: &BTreeMap<String, String>, id: &str| m.get(id).map(|v| v.trim().to_string()).unwrap_or_default();
    shown.iter().filter(|c| text(opened, &c.id) != text(values, &c.id)).cloned().collect()
}

/// The stored payload with the ceilings of the `touched` categories replaced: a built-in's in
/// `budgets.monthly`, a custom one's in `budgetsCustom`. Every other ceiling is kept as stored, and
/// the alert too unless `alert` says it was toggled: a value another device wrote while the sheet
/// was open survives. When both changed the same ceiling, the last save wins until the queued
/// project writes ask.
fn with_ceilings(payload: &mut ProjectPayload, touched: &[ShownCategory], typed: &BTreeMap<String, f64>, alert: Option<bool>) {
    let stored = payload.budgets();
    let alert = alert.unwrap_or(stored.monthly.is_empty() || stored.alert);
    let mut monthly = stored.monthly;
    for category in touched.iter().filter(|c| !c.is_custom()) {
        monthly.remove(&category.id);
        if let Some(v) = typed.get(&category.id) {
            monthly.insert(category.id.clone(), *v);
        }
    }
    payload.set_budgets(&Budgets { monthly, alert });
    let custom: Vec<String> = touched.iter().filter(|c| c.is_custom()).map(|c| c.id.clone()).collect();
    payload.merge_budgets_custom(&custom, typed);
}

#[component]
pub fn BudgetSheet(
    project_id: Uuid,
    budgets: Budgets,
    custom: BTreeMap<String, f64>,
    /// Every shown category with its average of the three months before, most spent first.
    averages: Vec<(ShownCategory, f64)>,
    currency: String,
    /// This month's budget for the whole month, and what the three months before spent on average.
    total: Option<f64>,
    total_average: f64,
    /// "Reste", net of `dues`, while this month has a budget.
    left: Option<f64>,
    dues: Vec<Due>,
    /// A counted group's rules could not be read: offline, they are not cached.
    dues_offline: bool,
    today: Date,
    /// B5: the day the month starts on, `None` while an older build could still drop it.
    month_start: Option<u32>,
    /// F5: whether the rest carries to the next month, `None` while an older build could drop it.
    rollover: Option<bool>,
    /// The months the carry adds up, oldest first.
    carried: Vec<crate::expenses::helpers::budgets::CarriedMonth>,
    on_close: EventHandler<()>,
    on_saved: EventHandler<()>,
) -> Element {
    crate::common::use_modal_focus("budget-sheet");
    let key_ctx = use_context::<ProjectKey>().0;
    let is_online = use_context::<Signal<bool>>();
    let opened = use_hook(|| {
        budgets.monthly.iter().chain(custom.iter()).map(|(c, v)| (c.clone(), ceiling(*v))).collect::<BTreeMap<String, String>>()
    });
    let opened_alert = use_hook(|| budgets.monthly.is_empty() || budgets.alert);
    let initial = opened.clone();
    let mut values = use_signal(move || initial);
    let shown: Vec<ShownCategory> = averages.iter().map(|(c, _)| c.clone()).collect();
    let mut alert = use_signal(|| opened_alert);
    let opened_total = use_hook(|| total.map(ceiling).unwrap_or_default());
    let initial_total = opened_total.clone();
    let mut total_typed = use_signal(move || initial_total);
    let mut by_category = use_signal(|| false);
    let start = month_start.unwrap_or(1);
    let month = month_of(today, start);
    let mut start_typed = use_signal(move || start.to_string());
    let mut carry_on = use_signal(move || rollover.unwrap_or(false));
    let mut error_msg: Signal<Option<String>> = use_signal(|| None);
    let mut saving = use_signal(|| false);

    let on_save = move |_| {
        if !is_online() {
            error_msg.set(Some(tid!("budget-offline")));
            return;
        }
        let Some(key) = key_ctx() else { return };
        let typed = match parsed(&values.read(), &shown) {
            Ok(t) => t,
            Err(category) => {
                error_msg.set(Some(tid!("budget-invalid", category: category.label())));
                return;
            }
        };
        let total = match parsed_total(&total_typed()) {
            Ok(t) => t,
            Err(()) => {
                error_msg.set(Some(tid!("budget-invalid", category: tid!("budget-month"))));
                return;
            }
        };
        let Some(start_now) = parsed_start(&start_typed()) else {
            error_msg.set(Some(tid!("budget-invalid", category: tid!("budget-month-start"))));
            return;
        };
        let start_change = (month_start.is_some() && start_now != start).then_some(start_now);
        let rollover_change = rollover.filter(|was| *was != carry_on()).map(|_| carry_on());
        let total_change = (total_typed().trim() != opened_total.trim()).then_some(total);
        let any_ceiling = typed.values().any(|v| *v > 0.0) || total.is_some();
        let shown = touched(&shown, &opened, &values.read());
        let alert = toggled(opened_alert, alert());
        saving.set(true);
        error_msg.set(None);
        spawn(async move {
            let edit = |stored: &shared::ProjectDto| {
                let mut payload: ProjectPayload = decrypt_json(&key, &stored.payload)?;
                if let Some(total) = total_change {
                    payload.set_budget_total(month, total);
                }
                if let Some(day) = start_change {
                    payload.set_month_start(day);
                }
                if let Some(on) = rollover_change {
                    payload.set_rollover_from(on.then_some(month));
                }
                with_ceilings(&mut payload, &shown, &typed, alert);
                Ok(EditableProject {
                    claim_secret_hash: None,
                    id: project_id,
                    payload: Some(encrypt_padded_json(&key, &payload)?),
                    status: None,
                    history: None,
                    expected_iv: None,
                    notify_closed: false,
                    expected_rev: None,
                })
            };
            match update_project_fresh(project_id, edit).await {
                Ok(_) => {
                    if any_ceiling {
                        crate::badges::award(crate::badges::PREMIER_BUDGET);
                    }
                    on_saved.call(());
                }
                Err(e) => {
                    error_msg.set(Some(error_message(&e)));
                    saving.set(false);
                }
            }
        });
    };

    rsx! {
        div {
            id: "budget-sheet",
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "budget-sheet-title",
            tabindex: "-1",
            div { class: "modal-box max-w-md p-0 flex flex-col",
                SheetBar { close_id: "budget-close", task: true, on_close,
                    h2 { id: "budget-sheet-title", class: SHEET_TITLE, {tid!("budget-sheet-title")} }
                }
                div { class: "flex-1 overflow-y-auto flex flex-col gap-4 px-5 pt-1 pb-4",
                if let Some(left) = left {
                    div { id: "budget-sheet-left", class: "flex flex-col",
                        if left < 0.0 {
                            strong { class: "font-display text-[1.75rem] text-tile-amber-content tabular-nums", {tid!("budget-over", amount: crate::common::round_amount(-left, &currency))} }
                        } else {
                            strong { class: "font-display text-[1.75rem] tabular-nums", {tid!("budget-left", amount: crate::common::round_amount(left, &currency))} }
                        }
                        if let Some(daily) = per_day(left, today, start) {
                            span { class: "text-[0.8125rem] text-base-content/70", {tid!("budget-per-day", amount: crate::common::round_amount(daily.floor(), &currency))} }
                        }
                    }
                }
                if !dues.is_empty() || dues_offline {
                    div { id: "budget-due", class: "flex flex-col",
                        h3 { class: "text-[0.8125rem] font-semibold text-base-content/70 mb-1", {tid!("budget-upcoming")} }
                        ul { class: "flex flex-col",
                            {dues.iter().map(|d| {
                                let amount = d.amount.map(|a| money(a, &currency)).unwrap_or_else(|| "-".to_string());
                                rsx! {
                                    li { key: "{d.project_id}-{d.name}-{d.date.ymd()}", class: "flex items-center gap-2 py-1.5 text-sm",
                                        span { class: "flex-1 min-w-0 flex flex-col",
                                            span { class: "font-medium truncate", dir: "auto", "{d.name}" }
                                            span { class: "text-xs text-base-content/70 truncate",
                                                if let Some(group) = d.group.clone() { "{group} · " }
                                                {crate::common::format_date(d.date)}
                                            }
                                        }
                                        span { class: "tabular-nums", "{amount}" }
                                    }
                                }
                            })}
                        }
                        if dues_offline {
                            p { class: "text-xs text-base-content/60", {tid!("offline-banner")} }
                        }
                    }
                }
                if !carried.is_empty() {
                    ul { id: "budget-carried", class: "flex flex-col",
                        for c in carried.iter() {
                            li { key: "{c.month.ymd()}", class: "carried-month flex items-center gap-2 py-1.5 text-sm",
                                span { class: "flex-1 min-w-0 flex flex-col",
                                    span { class: "font-medium", {crate::common::month_title(c.month.month0() as usize)} }
                                    span { class: "text-xs text-base-content/70", {tid!("carry-spent", amount: whole_amount(c.spent, &currency))} }
                                }
                                span { class: if c.carried < 0.0 { "tabular-nums text-tile-amber-content" } else { "tabular-nums" },
                                    {crate::common::signed_amount(c.carried, &currency)}
                                }
                            }
                        }
                    }
                }
                if let Some(err) = error_msg() {
                    div { role: "alert", class: "alert alert-error text-sm", "{err}" }
                }
                div { class: "flex items-center gap-3 pt-3 border-t border-base-200",
                    span { class: "flex-1 min-w-0 flex flex-col",
                        span { class: "font-medium", {tid!("budget-month")} }
                        span { class: "text-xs text-base-content/70", {tid!("budget-average", amount: whole_amount(total_average, &currency))} }
                    }
                    label { class: "input w-28 h-11 rounded-xl gap-1",
                        input {
                            id: "budget-total",
                            class: "grow min-w-0 text-right",
                            r#type: "text",
                            inputmode: "decimal",
                            aria_label: tid!("budget-month"),
                            value: "{total_typed}",
                            oninput: move |e| total_typed.set(e.value()),
                        }
                        span { class: "text-base-content/60 text-sm", "{currency}" }
                    }
                }
                if month_start.is_some() {
                    div { class: "flex items-center gap-3",
                        span { class: "flex-1 min-w-0 flex flex-col",
                            span { class: "font-medium", {tid!("budget-month-start")} }
                            if let Some(range) = month_range(month, start) {
                                span { id: "budget-month-range", class: "text-xs text-base-content/70", "{range}" }
                            }
                        }
                        input {
                            id: "budget-month-start",
                            class: "input w-20 h-11 rounded-xl text-right",
                            r#type: "text",
                            inputmode: "numeric",
                            aria_label: tid!("budget-month-start"),
                            value: "{start_typed}",
                            oninput: move |e| start_typed.set(e.value()),
                        }
                    }
                }
                button {
                    id: "budget-by-category",
                    r#type: "button",
                    class: "flex items-center gap-3 text-left",
                    aria_expanded: by_category(),
                    onclick: move |_| by_category.set(!by_category()),
                    span { class: "flex-1 min-w-0 flex flex-col",
                        span { class: "font-medium", {tid!("budget-by-category")} }
                        span { class: "text-xs text-base-content/70",
                            {tid!("budget-ceilings", count: values.read().values().filter(|v| !v.trim().is_empty()).count() as i64)}
                        }
                    }
                    span { class: if by_category() { "text-base-content/40 rotate-90" } else { "text-base-content/40" }, aria_hidden: "true",
                        crate::icons::ChevronRightIcon { size: 18 }
                    }
                }
                if by_category() {
                ul { class: "flex flex-col gap-3",
                    {averages.into_iter().map(|(category , average)| {
                            let input_id = match CHART_CATEGORIES.iter().position(|c| *c == category.id) {
                                Some(index) => format!("budget-{index}"),
                                None => format!("budget-{}", category.id),
                            };
                            let label = category.label();
                            let value = values.read().get(&category.id).cloned().unwrap_or_default();
                            let id = category.id.clone();
                            rsx! {
                                li { key: "{category.id}", class: "flex items-center gap-3",
                                    span { class: "size-10 shrink-0 rounded-full flex items-center justify-center text-xl", style: "background: color-mix(in oklab, {category.color()} 18%, white);", aria_hidden: "true",
                                        "{category.emoji}"
                                    }
                                    span { class: "flex-1 min-w-0 flex flex-col",
                                        span { class: "font-medium truncate", dir: "auto", "{label}" }
                                        span { class: "text-xs text-base-content/70", {tid!("budget-average", amount: whole_amount(average, &currency))} }
                                    }
                                    label { class: "input w-28 h-11 rounded-xl gap-1",
                                        input {
                                            id: "{input_id}",
                                            class: "grow min-w-0 text-right",
                                            r#type: "text",
                                            inputmode: "decimal",
                                            aria_label: tid!("budget-for", category: label.clone()),
                                            value: "{value}",
                                            oninput: move |e| {
                                                values.write().insert(id.clone(), e.value());
                                            },
                                        }
                                        span { class: "text-base-content/60 text-sm", "{currency}" }
                                    }
                                }
                            }
                        })}
                }
                }
                if rollover.is_some() {
                    label { class: "flex items-center gap-3 text-sm cursor-pointer",
                        span { class: "flex-1 font-medium", {tid!("budget-rollover")} }
                        input {
                            id: "budget-rollover",
                            r#type: "checkbox",
                            role: "switch",
                            class: "toggle toggle-primary",
                            checked: carry_on(),
                            onchange: move |e| {
                                haptic(Haptic::Toggle(e.checked()));
                                carry_on.set(e.checked());
                            },
                        }
                    }
                }
                label { class: "flex items-center gap-3 px-3.5 py-3 rounded-box bg-primary/5 text-sm cursor-pointer",
                    span { class: "flex-1",
                        {tid!("budget-alert")}
                        span { class: "block text-xs text-base-content/70", {tid!("budget-alert-hint")} }
                    }
                    input {
                        id: "budget-alert",
                        r#type: "checkbox",
                        role: "switch",
                        class: "toggle toggle-primary",
                        checked: alert(),
                        onchange: move |e| {
                            haptic(Haptic::Toggle(e.checked()));
                            alert.set(e.checked());
                        },
                    }
                }
                }
                SheetFooter {
                    on_cancel: on_close,
                    button {
                        id: "budget-save",
                        r#type: "button",
                        class: "btn btn-primary",
                        disabled: saving(),
                        onclick: on_save,
                        if saving() {
                            span { class: "loading loading-spinner loading-sm" }
                        }
                        {tid!("save")}
                    }
                }
            }
            div { class: "modal-backdrop", onclick: move |_| on_close.call(()) }
        }
    }
}

/// Every shown category, most spent first over the three months before, so the ones that matter
/// sit at the top of the sheet.
pub fn sheet_categories(averages: &HashMap<String, f64>, categories: &ProjectCategories) -> Vec<(ShownCategory, f64)> {
    let mut all: Vec<(ShownCategory, f64)> = categories
        .builtin_shown()
        .into_iter()
        .chain(categories.custom_shown())
        .map(|c| {
            let average = averages.get(&c.id).copied().unwrap_or(0.0);
            (c, average)
        })
        .collect();
    all.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The mock-up's "environ 24 € par jour": 382 left on 16 December, 16 days with today.
    #[test]
    fn what_is_left_is_spread_over_the_days_left_today_included() {
        let day = |s| Date::parse_ymd(s).unwrap();
        let daily = per_day(382.0, day("2026-12-16"), 1).unwrap();
        assert!((daily - 23.875).abs() < 1e-9);
        assert_eq!(per_day(10.0, day("2026-12-31"), 1), Some(10.0));
        assert_eq!(per_day(-40.0, day("2026-12-16"), 1), None);
        assert_eq!(per_day(90.0, day("2026-12-16"), 25), Some(10.0), "nine days to the 24th, today included");
    }

    #[test]
    fn a_month_start_is_a_whole_day_of_the_month() {
        assert_eq!(parsed_start(" 25 "), Some(25));
        assert_eq!(parsed_start("1"), Some(1));
        assert_eq!(parsed_start("0"), None);
        assert_eq!(parsed_start("32"), None);
        assert_eq!(parsed_start("2,5"), None);
    }

    #[test]
    fn an_empty_month_budget_ends_it_and_a_wrong_one_is_refused() {
        assert_eq!(parsed_total("  "), Ok(None));
        assert_eq!(parsed_total("1200"), Ok(Some(1200.0)));
        assert_eq!(parsed_total("0"), Err(()));
        assert_eq!(parsed_total("abc"), Err(()));
    }

    fn typed(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs.iter().map(|(c, v)| (c.to_string(), v.to_string())).collect()
    }

    fn builtins() -> Vec<ShownCategory> {
        ProjectCategories::default().builtin_shown()
    }

    #[test]
    fn typed_ceilings_become_budgets_and_blanks_are_dropped() {
        let got = parsed(&typed(&[("Nourriture", "400"), ("Loisirs", "120,50"), ("Transport", "  ")]), &builtins()).unwrap();
        assert_eq!(got.get("Nourriture"), Some(&400.0));
        assert_eq!(got.get("Loisirs"), Some(&120.5));
        assert_eq!(got.len(), 2);
    }

    #[test]
    fn a_non_amount_names_its_category() {
        let shopping = ShownCategory::builtin("Shopping");
        assert_eq!(parsed(&typed(&[("Shopping", "beaucoup")]), &builtins()), Err(shopping.clone()));
        assert_eq!(parsed(&typed(&[("Shopping", "0")]), &builtins()), Err(shopping));
    }

    #[test]
    fn the_sheet_lists_every_category_most_spent_first() {
        let cats = sheet_categories(&HashMap::from([("Transport".to_string(), 94.0), ("Nourriture".to_string(), 365.0)]), &ProjectCategories::default());
        assert_eq!(cats.len(), CHART_CATEGORIES.len());
        assert_eq!(&cats[..2], &[(ShownCategory::builtin("Nourriture"), 365.0), (ShownCategory::builtin("Transport"), 94.0)]);
    }

    #[test]
    fn saving_keeps_every_ceiling_the_sheet_did_not_show() {
        let list = serde_json::json!([{ "id": "c-0000000a", "name": "Bio", "parent": "Nourriture" }, { "id": "Loisirs", "hidden": true }]);
        let categories = ProjectCategories::from_value(Some(&list));
        let shown: Vec<ShownCategory> = sheet_categories(&HashMap::new(), &categories).into_iter().map(|(c, _)| c).collect();
        let mut payload: ProjectPayload = serde_json::from_value(serde_json::json!({
            "name": "M", "currency": "EUR",
            "budgets": { "monthly": { "Loisirs": 50.0, "Future": 7.0, "Transport": 80.0 }, "alert": false },
            "budgetsCustom": { "c-0000000a": 10.0, "c-000000ff": 20.0 },
        }))
        .unwrap();
        let typed = parsed(&typed(&[("Nourriture", "300"), ("c-0000000a", "40")]), &shown).unwrap();
        with_ceilings(&mut payload, &shown, &typed, Some(true));
        let monthly = payload.budgets().monthly;
        assert_eq!(monthly.get("Nourriture"), Some(&300.0));
        assert_eq!((monthly.get("Loisirs"), monthly.get("Future"), monthly.get("Transport")), (Some(&50.0), Some(&7.0), None));
        assert_eq!(payload.budgets_custom(), BTreeMap::from([("c-0000000a".to_string(), 40.0), ("c-000000ff".to_string(), 20.0)]));
        assert!(payload.budgets().alert);
    }

    #[test]
    fn saving_one_ceiling_keeps_the_others_and_the_alert_as_another_device_left_them() {
        let shown = builtins();
        let mut fresh: ProjectPayload = serde_json::from_value(serde_json::json!({
            "name": "M", "currency": "EUR",
            "budgets": { "monthly": { "Nourriture": 300.0, "Transport": 80.0 }, "alert": true },
        }))
        .unwrap();
        let opened = typed(&[("Nourriture", "300"), ("Transport", "50")]);
        let values = typed(&[("Nourriture", "400"), ("Transport", "50")]);
        let changed = touched(&shown, &opened, &values);
        assert_eq!(changed, [ShownCategory::builtin("Nourriture")]);
        with_ceilings(&mut fresh, &changed, &parsed(&values, &shown).unwrap(), None);
        let budgets = fresh.budgets();
        assert_eq!(budgets.monthly.get("Nourriture"), Some(&400.0));
        assert_eq!(budgets.monthly.get("Transport"), Some(&80.0), "untouched, it keeps the fresh row's value");
        assert!(budgets.alert, "not toggled, it keeps the fresh row's value");
    }

    #[test]
    fn an_untouched_alert_is_left_to_the_stored_row() {
        assert_eq!(toggled(true, true), None);
        assert_eq!(toggled(false, true), Some(true));
        assert_eq!(toggled(true, false), Some(false));
        let mut fresh: ProjectPayload = serde_json::from_value(serde_json::json!({
            "name": "M", "currency": "EUR", "budgets": { "monthly": { "Nourriture": 300.0 }, "alert": false },
        }))
        .unwrap();
        with_ceilings(&mut fresh, &[], &BTreeMap::new(), toggled(true, true));
        assert!(!fresh.budgets().alert, "switched off elsewhere, an untouched toggle does not switch it back on");
    }
}
