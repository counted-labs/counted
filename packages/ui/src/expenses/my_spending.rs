//! "Mes dépenses" on the personal project's page: the month and what it adds up to (R1, R2), the
//! search pill (R1) and the groups it counts (R5).
use dioxus::prelude::*;
use shared::time::Date;
use uuid::Uuid;

use crate::common::{haptic, month_title, Haptic, ProjectTile, SheetBar, SHEET_TITLE};
use crate::expenses::helpers::budgets::month_meter;
use crate::expenses::helpers::my_spending::{shift_month, GroupLedger, MonthTotals};

/// A group as the R5 sheet lists it.
#[derive(Clone, Debug, PartialEq)]
pub struct CountedGroup {
    pub project_id: Uuid,
    pub name: String,
    pub emoji: Option<String>,
    pub members: usize,
    pub currency: String,
}

impl From<&GroupLedger> for CountedGroup {
    fn from(l: &GroupLedger) -> Self {
        Self { project_id: l.project_id, name: l.name.clone(), emoji: l.emoji.clone(), members: l.members, currency: l.data.currency.clone() }
    }
}
use crate::icons::{BackArrowIcon, BellIcon, CalendarIcon, ChartIcon, ChevronRightIcon, LockIcon, PlusIcon, SearchIcon, ICON_HEADER};
use crate::tid;

fn month_label(month: Date) -> String {
    format!("{} {}", month_title(month.month0() as usize), month.year())
}

#[component]
pub fn MonthSummary(
    month: Signal<Date>,
    #[props(default = 1)]
    start: u32,
    totals: MonthTotals,
    currency: String,
    /// The month's budget and what it still owes: the bar becomes the meter, "Reste" follows.
    #[props(default)]
    budget: Option<(f64, f64)>,
    #[props(default)]
    on_budget: Option<EventHandler<()>>,
    on_statistics: EventHandler<()>,
    /// The counted groups read, out of those held, when some could not be read.
    #[props(default)]
    groups_read: Option<(usize, usize)>,
) -> Element {
    let spent = totals.spent();
    let personal_pct = if spent > 0.0 { totals.personal / spent * 100.0 } else { 0.0 };
    let balance = totals.balance();
    let meter = budget.map(|(limit, due)| month_meter(totals.personal - totals.off_budget, totals.groups, due, limit));
    rsx! {
        div { class: "grid grid-cols-[2.75rem_1fr_2.75rem] items-center",
            span {}
            div { class: "justify-self-center flex items-center rounded-full bg-base-100 shadow-soft",
                button {
                    id: "month-prev",
                    r#type: "button",
                    class: "btn btn-ghost btn-circle size-11 min-h-11",
                    aria_label: tid!("my-spending-prev-month"),
                    onclick: move |_| month.set(shift_month(month(), -1)),
                    BackArrowIcon {}
                }
                span { class: "flex flex-col items-center leading-tight text-center",
                    span { id: "month-label", class: "font-semibold", "{month_label(month())}" }
                    if let Some(range) = crate::expenses::budget_panel::month_range(month(), start) {
                        span { id: "month-range", class: "text-xs text-base-content/70", "{range}" }
                    }
                }
                button {
                    id: "month-next",
                    r#type: "button",
                    class: "btn btn-ghost btn-circle size-11 min-h-11",
                    aria_label: tid!("my-spending-next-month"),
                    onclick: move |_| month.set(shift_month(month(), 1)),
                    ChevronRightIcon {}
                }
            }
            button {
                id: "personal-charts",
                r#type: "button",
                class: "btn btn-circle size-11 min-h-11 border-0 bg-base-100 shadow-soft text-base-content/70",
                aria_label: tid!("nav-charts"),
                onclick: move |_| on_statistics.call(()),
                ChartIcon { size: ICON_HEADER }
            }
        }
        section { id: "month-summary", class: "rounded-[20px] bg-base-100 shadow-soft p-4 flex flex-col",
            span { class: "text-[0.8125rem] text-base-content/70", {tid!("my-spending-spent")} }
            span { id: "month-spent", class: "font-display font-bold text-[1.75rem] tabular-nums mt-0.5 mb-2.5", crate::common::Ticked { value: spent, text: crate::common::amount(spent, &currency) } }
            match meter {
                Some(m) if m.left < 0.0 => rsx! {
                    span { id: "month-meter", class: "flex h-2.5 rounded-full overflow-hidden bg-warning" }
                },
                Some(m) => rsx! {
                    span { id: "month-meter", class: "flex h-2.5 rounded-full overflow-hidden bg-base-200",
                        span { class: "bg-primary", style: "width: {m.personal_pct}%;" }
                        span { class: "bg-accent/60", style: "width: {m.groups_pct}%;" }
                        span { class: "bg-primary/30", style: "width: {m.due_pct}%;" }
                    }
                },
                None => rsx! {
                    span { class: "flex h-2.5 rounded-full overflow-hidden gap-0.5 bg-base-200",
                        if totals.personal > 0.0 {
                            span { class: "bg-primary", style: "width: {personal_pct}%;" }
                        }
                        if totals.groups > 0.0 {
                            span { class: "bg-accent/60 flex-1" }
                        }
                    }
                },
            }
            div { class: "flex gap-4 mt-2.5 text-xs text-base-content/80",
                span { class: "flex items-center gap-1.5",
                    span { class: "size-2.5 rounded-[3px] bg-primary" }
                    {tid!("personal-badge")}
                    strong { id: "month-personal", class: "tabular-nums", {crate::common::amount(totals.personal, &currency)} }
                }
                span { class: "flex items-center gap-1.5",
                    span { class: "size-2.5 rounded-[3px] bg-accent/60" }
                    {tid!("my-spending-groups")}
                    strong { id: "month-groups", class: "tabular-nums", {crate::common::amount(totals.groups, &currency)} }
                }
            }
            if totals.income > 0.0 {
                div { class: "flex justify-between items-baseline gap-2 mt-3 pt-2.5 border-t border-base-200 text-[0.8125rem] text-base-content/80",
                    span {
                        {tid!("my-spending-income")}
                        " "
                        strong { id: "month-income", class: "text-base-content tabular-nums", {crate::common::amount(totals.income, &currency)} }
                    }
                    span {
                        {tid!("my-spending-balance")}
                        " "
                        strong { id: "month-balance", class: "text-base-content tabular-nums",
                            {crate::common::signed_amount(balance, &currency)}
                        }
                    }
                }
            }
            if totals.unconverted > 0 {
                p { class: "mt-2 text-xs text-base-content/60", {tid!("my-spending-unconverted", count: totals.unconverted as i64)} }
            }
            if let Some((read, total)) = groups_read {
                p { id: "month-groups-read", class: "mt-2 text-xs text-base-content/60", {tid!("my-spending-groups-read", read: read as i64, total: total as i64)} }
            }
            if let Some(m) = meter {
                button {
                    id: "month-left",
                    r#type: "button",
                    class: "flex justify-between items-center gap-2 mt-3 pt-2.5 border-t border-base-200 text-left",
                    onclick: move |_| {
                        if let Some(on_budget) = on_budget {
                            haptic(Haptic::Light);
                            on_budget.call(());
                        }
                    },
                    if m.left < 0.0 {
                        strong { class: "text-tile-amber-content tabular-nums", {tid!("budget-over", amount: crate::common::round_amount(-m.left, &currency))} }
                    } else {
                        strong { class: "tabular-nums", {tid!("budget-left", amount: crate::common::round_amount(m.left, &currency))} }
                    }
                    span { class: "text-base-content/40", aria_hidden: "true", ChevronRightIcon { size: 18 } }
                }
            }
        }
    }
}

#[component]
pub fn SearchPill(onclick: EventHandler<()>) -> Element {
    rsx! {
        button {
            id: "my-spending-search",
            r#type: "button",
            class: "h-10 rounded-full border border-base-300 bg-base-100 flex items-center gap-2 px-3.5 text-base-content/70 text-left",
            onclick: move |_| onclick.call(()),
            SearchIcon { size: 18 }
            {tid!("expenses-search-open")}
        }
    }
}

fn catch_up_label(day: Date, today: Date) -> String {
    let named = if today.days_since(day) < 7 {
        crate::recurring::labels::weekday_name(day.weekday())
    } else {
        crate::projects::home::activity_label(day, today)
    };
    tid!("catch-up-add", day: named)
}

/// C2: the day after the last entry, once three days are quiet; the whole line opens the form dated that day.
#[component]
pub fn CatchUp(day: Date, today: Date, on_add: EventHandler<Date>) -> Element {
    rsx! {
        button {
            id: "catch-up",
            r#type: "button",
            class: "rounded-[20px] bg-base-100 shadow-soft flex items-center gap-3 px-3.5 py-3 text-left",
            onclick: move |_| {
                haptic(Haptic::Light);
                on_add.call(day);
            },
            span { class: "size-8 shrink-0 rounded-full grid place-items-center bg-primary/15 text-primary", CalendarIcon { size: 16 } }
            span { class: "grow font-semibold", {catch_up_label(day, today)} }
            span { class: "size-8 shrink-0 rounded-full grid place-items-center bg-primary text-primary-content", PlusIcon { size: 16 } }
        }
    }
}

#[component]
pub fn ReminderOffer(time: (u8, u8), on_answer: EventHandler<bool>) -> Element {
    rsx! {
        div { id: "reminder-offer", class: "rounded-[20px] bg-base-100 shadow-soft flex items-center gap-2 px-3.5 py-2.5",
            span { class: "size-8 shrink-0 rounded-full grid place-items-center bg-primary/15 text-primary", BellIcon { size: 16 } }
            span { class: "grow font-semibold", {tid!("evening-reminder-offer", time: crate::evening_reminder::format_time(time))} }
            button {
                id: "reminder-offer-no",
                r#type: "button",
                class: "btn btn-ghost btn-sm",
                onclick: move |_| {
                    haptic(Haptic::Light);
                    on_answer.call(false);
                },
                {tid!("evening-reminder-no")}
            }
            button {
                id: "reminder-offer-yes",
                r#type: "button",
                class: "btn btn-primary btn-soft btn-sm",
                onclick: move |_| {
                    haptic(Haptic::Light);
                    on_answer.call(true);
                },
                {tid!("evening-reminder-yes")}
            }
        }
    }
}

/// R5: every group this device holds, each with its switch.
#[component]
pub fn CountedGroupsSheet(
    groups: Vec<CountedGroup>,
    uncounted: crate::preferences::Uncounted,
    currency: String,
    on_toggle: EventHandler<(Uuid, bool)>,
    on_close: EventHandler<()>,
) -> Element {
    crate::common::use_modal_focus("counted-groups-sheet");
    rsx! {
        div {
            id: "counted-groups-sheet",
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "counted-groups-title",
            tabindex: "-1",
            div { class: "modal-box max-w-md p-0 flex flex-col",
                SheetBar { close_id: "counted-groups-close", on_close,
                    h2 { id: "counted-groups-title", class: SHEET_TITLE, {tid!("counted-groups")} }
                }
                div { class: "flex-1 overflow-y-auto flex flex-col gap-4 px-5 pt-1 pb-6",
                p { class: "text-sm text-base-content/70", {tid!("counted-groups-intro")} }
                if groups.is_empty() {
                    p { class: "text-sm text-base-content/70", {tid!("counted-groups-empty")} }
                }
                ul { class: "flex flex-col divide-y divide-base-200",
                    {groups.into_iter().map(|ledger| {
                            let id = ledger.project_id;
                            let counted = !uncounted.contains(&id);
                            let detail = if ledger.currency == currency {
                                format!("{} · {}", tid!("move-members", count: ledger.members as i64), ledger.currency)
                            } else {
                                format!(
                                    "{} · {}",
                                    tid!("move-members", count: ledger.members as i64),
                                    tid!("counted-groups-converted", from: ledger.currency.clone(), to: currency.clone()),
                                )
                            };
                            rsx! {
                                li { key: "{id}",
                                    label { class: "flex items-center gap-3 py-2.5 cursor-pointer",
                                        ProjectTile { name: ledger.name.clone(), id, emoji: ledger.emoji.clone() }
                                        span { class: "flex-1 min-w-0 flex flex-col gap-0.5",
                                            span { class: "font-semibold truncate", "{ledger.name}" }
                                            span { class: "text-xs text-base-content/70", "{detail}" }
                                        }
                                        input {
                                            id: "counted-group-{id}",
                                            r#type: "checkbox",
                                            role: "switch",
                                            class: "toggle toggle-primary",
                                            checked: counted,
                                            onchange: move |e| {
                                                haptic(Haptic::Toggle(e.checked()));
                                                on_toggle.call((id, e.checked()));
                                            },
                                        }
                                    }
                                }
                            }
                        })}
                }
                p { class: "flex gap-2 items-start text-xs text-base-content/70",
                    span { class: "shrink-0 flex", LockIcon { size: 15 } }
                    {tid!("counted-groups-encrypted")}
                }
                }
            }
            div { class: "modal-backdrop", onclick: move |_| on_close.call(()) }
        }
    }
}
