use std::collections::HashMap;

use dioxus::prelude::*;
use uuid::Uuid;

use super::cards::{ExpenseLines, ShowAll, OWN_PREVIEW};
use super::model::{money, ChartCategories, GainRule};
use super::own::{first_projects, OwnCategories, OwnMember, OwnRow};
use super::primitives::ChartCard;
use crate::categories::groups::{join, regroup, separate};
use crate::common::{haptic, use_modal_focus, Flash, Haptic, LocalStorageState, SheetBar, SheetFooter, SHEET_TITLE};
use crate::decrypted::DecryptedExpense;
use crate::icons::{InfoIcon, ICON_INLINE};
use crate::tid;

const LINK: &str = "min-h-11 px-1 text-xs font-semibold text-primary";

pub fn names_of(projects: impl Iterator<Item = Uuid>, project_names: &HashMap<Uuid, String>) -> String {
    projects.filter_map(|p| project_names.get(&p).cloned()).collect::<Vec<_>>().join(" · ")
}

#[component]
pub fn OwnCategoriesCard(
    rows: Vec<OwnRow>,
    own: OwnCategories,
    expenses: Vec<DecryptedExpense>,
    currency: String,
    lens: ChartCategories,
    gain_rule: GainRule,
    project_names: HashMap<Uuid, String>,
    all_projects: bool,
) -> Element {
    let ls = use_context::<Signal<LocalStorageState>>();
    let flash = use_context::<Signal<Option<Flash>>>();
    let all = use_signal(|| false);
    let mut expanded = use_signal(|| false);
    let mut open: Signal<Option<String>> = use_signal(|| None);
    let mut grouping: Signal<Option<String>> = use_signal(|| None);

    let spent_on: Vec<OwnRow> = rows.iter().filter(|r| r.count > 0).cloned().collect();
    let top = spent_on.first().map_or(0.0, |r| r.total);
    let count = spent_on.len();
    let shown = if all() { count } else { OWN_PREVIEW };
    let can_group = all_projects && rows.len() > 1;
    let names = own.names.clone();
    let on_separate = use_callback(move |(keys, message): (Vec<String>, String)| {
        haptic(Haptic::Light);
        regroup(ls, flash, message, |groups| separate(&names, groups, &keys));
    });
    let names = own.names.clone();
    let on_join = use_callback(move |(target, child): (OwnRow, OwnRow)| {
        grouping.set(None);
        open.set(Some(target.key.clone()));
        let message = tid!("category-group-joined", name: child.shown.label(), parent: target.shown.label());
        regroup(ls, flash, message, |groups| join(&names, groups, &target.keys(), &child.keys()));
    });

    if spent_on.is_empty() {
        return rsx! {};
    }
    rsx! {
        ChartCard { title: tid!("categories-yours"),
            div { id: "charts-own", class: "flex flex-col gap-1",
                {spent_on.into_iter().take(shown).enumerate().map(|(i, row)| {
                    let is_open = open().as_ref() == Some(&row.key);
                    let hint = if row.members.len() > 1 {
                        Some(tid!("category-group-count", count: row.members.len() as i64))
                    } else if row.projects.len() > 1 {
                        Some(tid!("charts-own-projects", count: row.projects.len() as i64))
                    } else {
                        None
                    };
                    let width = if row.total > 0.0 { row.total / top * 100.0 } else { 0.0 };
                    let press_id = format!("own-category-press-{i}");
                    let (toggled, pressed, grouped) = (row.key.clone(), row.key.clone(), row.key.clone());
                    rsx! {
                        div { key: "{row.key}", class: "flex flex-col",
                            button {
                                r#type: "button",
                                "data-own-category": "{row.key}",
                                "data-long-press": if can_group { press_id.clone() },
                                aria_expanded: is_open,
                                class: if is_open { "grid grid-cols-[1fr_auto] items-center gap-x-2 gap-y-1 px-2 py-1.5 min-h-11 rounded-field text-xs text-left bg-base-200 font-semibold" } else { "grid grid-cols-[1fr_auto] items-center gap-x-2 gap-y-1 px-2 py-1.5 min-h-11 rounded-field text-xs text-left hover:bg-base-200" },
                                onclick: move |_| {
                                    expanded.set(false);
                                    let same = open.peek().as_ref() == Some(&toggled);
                                    open.set(if same { None } else { Some(toggled.clone()) });
                                },
                                span { class: "min-w-0 truncate",
                                    span { dir: "auto", {format!("{} {}", row.shown.emoji, row.shown.label())} }
                                    if let Some(hint) = hint {
                                        span { class: "font-normal text-base-content/70", {format!(" {hint}")} }
                                    }
                                }
                                span { class: "tabular-nums", {money(row.total, &currency)} }
                                span { class: "bar-grow col-span-2 h-1.5 rounded-r-[3px]", style: "width: {width:.1}%; background: {row.shown.color()};" }
                            }
                            if can_group {
                                button {
                                    id: press_id.clone(),
                                    r#type: "button",
                                    hidden: true,
                                    tabindex: "-1",
                                    onclick: move |_| {
                                        haptic(Haptic::Medium);
                                        grouping.set(Some(pressed.clone()));
                                    },
                                }
                            }
                            if is_open {
                                div { class: "flex flex-col gap-1.5 ps-4 pe-2 pt-1.5 pb-2",
                                    if row.members.len() > 1 {
                                        GroupMembers { row: row.clone(), currency: currency.clone(), project_names: project_names.clone(), on_separate }
                                    } else if row.projects.len() > 1 {
                                        ProjectSplit { projects: row.projects.clone(), currency: currency.clone(), project_names: project_names.clone() }
                                    }
                                    ExpenseLines {
                                        expenses: own.expenses(&expenses, &row.key, &lens, &gain_rule),
                                        expanded,
                                        currency: currency.clone(),
                                        gain_rule: gain_rule.clone(),
                                    }
                                    if can_group {
                                        button {
                                            r#type: "button",
                                            class: "{LINK} self-start",
                                            aria_haspopup: "dialog",
                                            onclick: move |_| {
                                                haptic(Haptic::Light);
                                                grouping.set(Some(grouped.clone()));
                                            },
                                            {tid!("category-group-with")}
                                        }
                                    }
                                }
                            }
                        }
                    }
                })}
                if count > OWN_PREVIEW {
                    ShowAll { all, count }
                }
            }
        }
        if let Some(child) = grouping().and_then(|key| rows.iter().find(|r| r.key == key).cloned()) {
            GroupSheet {
                others: rows.iter().filter(|r| r.key != child.key).cloned().collect::<Vec<_>>(),
                child,
                currency,
                project_names,
                on_join,
                on_close: move |_| grouping.set(None),
            }
        }
    }
}

#[component]
fn ProjectSplit(projects: Vec<(Uuid, f64)>, currency: String, project_names: HashMap<Uuid, String>) -> Element {
    let mut all = use_signal(|| false);
    let (shown, left) = first_projects(&projects, all());
    rsx! {
        div { class: "flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-base-content/70",
            for (project , amount) in shown.iter().copied() {
                span {
                    bdi { {project_names.get(&project).cloned().unwrap_or_default()} }
                    {format!(" {}", money(amount, &currency))}
                }
            }
            if left > 0 {
                button { r#type: "button", class: LINK, aria_label: tid!("charts-show-all", count: projects.len() as i64), onclick: move |_| all.set(true), "+{left}" }
            }
        }
    }
}

#[component]
fn GroupMembers(row: OwnRow, currency: String, project_names: HashMap<Uuid, String>, on_separate: EventHandler<(Vec<String>, String)>) -> Element {
    let mut about = use_signal(|| false);
    let subtitle = |m: &OwnMember| {
        let projects = names_of(m.projects.iter().copied(), &project_names);
        if m.total == 0.0 { projects } else { format!("{projects} · {}", money(m.total, &currency)) }
    };
    let keys = row.keys();
    let count = row.members.len();
    rsx! {
        div { class: "flex flex-col",
            {row.members.iter().enumerate().map(|(i, m)| {
                let (key, name) = (m.key.clone(), m.name.clone());
                rsx! {
                    div { key: "{m.key}", class: "flex items-center gap-2 min-h-11 text-xs",
                        span { class: "flex-1 min-w-0 flex flex-col",
                            span { class: "truncate", dir: "auto", "{m.name}" }
                            span { class: "truncate text-base-content/70", dir: "auto", {subtitle(m)} }
                        }
                        if i == 0 {
                            span { class: "badge badge-ghost badge-sm shrink-0", {tid!("category-group-head")} }
                            button {
                                r#type: "button",
                                class: "btn btn-ghost btn-circle size-11 min-h-11 shrink-0",
                                aria_label: tid!("category-group-about"),
                                aria_expanded: about(),
                                onclick: move |_| about.toggle(),
                                InfoIcon { size: ICON_INLINE }
                            }
                        } else {
                            button {
                                r#type: "button",
                                class: "{LINK} shrink-0",
                                aria_label: tid!("category-group-separate-name", name: name.clone()),
                                onclick: move |_| on_separate.call((vec![key.clone()], tid!("category-group-separated", name: name.clone()))),
                                {tid!("category-group-separate")}
                            }
                        }
                    }
                }
            })}
            if about() {
                p { role: "note", class: "order-first rounded-field bg-base-200 px-2.5 py-2 text-xs", {tid!("category-group-about-body")} }
            }
            button {
                r#type: "button",
                class: "{LINK} self-start",
                onclick: move |_| on_separate.call((keys.clone(), tid!("category-group-separated-all", count: count as i64))),
                {tid!("category-group-separate-all")}
            }
        }
    }
}

#[component]
fn GroupSheet(
    child: OwnRow,
    others: Vec<OwnRow>,
    currency: String,
    project_names: HashMap<Uuid, String>,
    on_join: EventHandler<(OwnRow, OwnRow)>,
    on_close: EventHandler<()>,
) -> Element {
    use_modal_focus("category-group-sheet");
    let mut picked: Signal<Option<String>> = use_signal(|| None);
    let projects_of = |row: &OwnRow| {
        let mut projects: Vec<Uuid> = row.members.iter().flat_map(|m| m.projects.iter().copied()).collect();
        projects.sort_unstable();
        projects.dedup();
        names_of(projects.into_iter(), &project_names)
    };
    let target = picked().and_then(|key| others.iter().find(|r| r.key == key).cloned());
    rsx! {
        div {
            id: "category-group-sheet",
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "category-group-title",
            tabindex: "-1",
            div { class: "modal-box max-w-md p-0 flex flex-col",
                SheetBar { close_id: "category-group-close", task: true, on_close,
                    h2 { id: "category-group-title", class: SHEET_TITLE, {tid!("category-group-title", name: child.shown.label())} }
                }
                div { class: "flex-1 overflow-y-auto flex flex-col gap-3 px-5 pt-1 pb-4",
                    p { class: "text-xs text-base-content/70", dir: "auto", {format!("{} · {}", projects_of(&child), money(child.total, &currency))} }
                    div { role: "radiogroup", aria_labelledby: "category-group-title", class: "bg-base-200 rounded-box overflow-hidden divide-y divide-base-300",
                        {others.iter().map(|row| {
                            let key = row.key.clone();
                            rsx! {
                                label { key: "{row.key}", class: "flex items-center gap-3 px-3 py-2 min-h-13 cursor-pointer",
                                    input {
                                        r#type: "radio",
                                        name: "category-group-target",
                                        class: "radio radio-primary radio-sm shrink-0",
                                        checked: picked().as_ref() == Some(&row.key),
                                        onchange: move |_| picked.set(Some(key.clone())),
                                    }
                                    span { class: "flex-1 min-w-0 flex flex-col",
                                        span { class: "text-sm font-semibold truncate", dir: "auto", {format!("{} {}", row.shown.emoji, row.shown.label())} }
                                        span { class: "text-xs text-base-content/70 truncate", dir: "auto", {projects_of(row)} }
                                    }
                                }
                            }
                        })}
                    }
                }
                SheetFooter { on_cancel: on_close,
                    button {
                        id: "category-group-confirm",
                        r#type: "button",
                        class: "btn btn-primary",
                        disabled: target.is_none(),
                        onclick: move |_| {
                            if let Some(target) = target.clone() {
                                on_join.call((target, child.clone()));
                            }
                        },
                        {tid!("category-group-confirm")}
                    }
                }
            }
            div { class: "modal-backdrop", onclick: move |_| on_close.call(()) }
        }
    }
}
