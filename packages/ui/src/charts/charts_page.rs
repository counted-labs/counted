use api::projects::projects_controller::get_projects_by_ids;
use shared::time::Date;
use api::users::users_controller::get_users_by_project_id;
use dioxus::fullstack::Json;
use dioxus::prelude::*;
use shared::{BatchProject, Expense, ExpenseType, Payment, ProjectDto, ProjectPayload, ProjectSync, NO_CACHED_VERSION};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

use super::cards::{
    BalanceCard, CategoryBreakdownCard, CategoryOverTimeCard, CategoryShareCard, PaidVsShareCard,
    PersonView, ProjectTotalsCard, RunningTotalCard, ScopeSwitch, SpendOverTimeCard, StatTiles,
};
use super::model::{by_part,
    aggregate_by_category, auto_bucket, average, balance_by_bucket, bucket_count, bucket_starts, category_shares, currencies, expense_count, filter_by_date_range, fold_categories,
    in_projects, paid_vs_share, per_person, running_total, sum_by_bucket, sum_by_expense, sum_over,
    total_spend, totals_by_project, with_my_share, Bucket, ChartCategories, GainRule, ProjectInfo, Scope, MAX_BUCKETS, OTHER,
};
use super::own::OwnCategories;
use super::own_cards::OwnCategoriesCard;
use super::primitives::{Column, EmptyState, Segment, Segmented};
use super::svg::label_every;
use crate::preferences::uncounted_projects;
use crate::categories::groups::{held_projects, settled};
use crate::categories::{ProjectCategories, ShownCategory};
use crate::common::{haptic, Haptic, SegmentThumb, 
    format_date, initials, key_of, month_abbrev, pending, project_key, read_from_ls, update_ls, user_color_class,
    use_device_cache, AppHeader, LocalStorageProject, LocalStorageState, PullToRefresh,
};
use crate::crypto::decrypt_json;
use crate::icons::{DownloadIcon, ICON_HEADER};
use crate::expenses::project_states::MissingKeyScreen;
use crate::expenses::project_actions_sheet::{MenuSheet, MoreButton, Row, GROUP_CLASS};
use crate::decrypted::{
    decrypt_ledger, decrypt_user, DecryptedExpense, DecryptedPayment,
    DecryptedUser,
};
use crate::expenses::helpers::export::{csv_field, CSV_BOM};
use crate::expenses::helpers::my_spending::{month_of, month_start, personal_month_start, sync_all};
use crate::ids::{Directory, ExpenseId};
use crate::route::Route;
use crate::tid;

pub fn export_csv_string(expenses: &[DecryptedExpense], users: &[DecryptedUser], categories: &ChartCategories) -> String {
    // Machine-readable header and type values, deliberately not translated: a CSV whose columns
    // rename themselves per UI language cannot be reimported or diffed against an older export.
    let mut out = format!("{CSV_BOM}date,name,category,amount,author,type,description\n");
    for e in &super::model::by_part(expenses) {
        let author = e
            .author_id
            .and_then(|id| users.iter().find(|u| u.id == id))
            .map(|u| u.name.as_str())
            .unwrap_or("");
        let etype = match e.expense_type {
            ExpenseType::Expense => "expense",
            ExpenseType::Transfer => "transfer",
            ExpenseType::Gain => "gain",
        };
        out.push_str(&format!(
            "{},{},{},{:.2},{},{},{}\n",
            csv_field(&e.date),
            csv_field(&e.name),
            csv_field(&categories.unrolled(e).export_label()),
            e.amount,
            csv_field(author),
            etype,
            csv_field(e.description.as_deref().unwrap_or(""))
        ));
    }
    out
}

#[derive(Clone, PartialEq, Default)]
struct ChartData {
    expenses: Vec<DecryptedExpense>,
    payments: Vec<DecryptedPayment>,
    my_share: HashMap<ExpenseId, f64>,
    my_paid: HashMap<ExpenseId, f64>,
    categories: HashMap<Uuid, ProjectCategories>,
    gain_rule: GainRule,
    /// Projects whose payments could not be read, or where I am nobody: their expenses are
    /// loaded but carry no share, so the headline says it is short.
    left_out: usize,
}

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Categories,
    People,
    Time,
}

/// As (value, translation key). Labels must stay short so five equal segments fit at 360px.
const PERIODS: [(&str, &str); 5] = [
    ("all", "period-all"),
    ("month", "period-month"),
    ("3months", "period-3months"),
    ("year", "period-year"),
    ("custom", "period-custom"),
];

/// `custom` alone leaves the dates alone: it means "whatever the two fields say".
fn apply_period(
    value: &'static str,
    start: u32,
    mut date_from: Signal<Option<Date>>,
    mut date_to: Signal<Option<Date>>,
    mut preset: Signal<&'static str>,
    earliest: Option<Date>,
) {
    let now = crate::common::local_today();
    match value {
        "all" => {
            date_from.set(earliest);
            date_to.set(Some(now));
        }
        "month" => {
            date_from.set(Some(month_start(month_of(now, start), start)));
            date_to.set(Some(now));
        }
        "3months" => {
            date_from.set(Some(now.checked_sub_days(90).unwrap_or(now)));
            date_to.set(Some(now));
        }
        "year" => {
            date_from.set(Date::from_ymd_opt(now.year(), 1, 1));
            date_to.set(Some(now));
        }
        _ => {}
    }
    preset.set(value);
}

fn earliest_date(expenses: &[DecryptedExpense]) -> Option<Date> {
    expenses.iter().filter_map(|e| Date::parse_ymd(&e.date)).min()
}

fn axis_label(start: Date, bucket: Bucket) -> String {
    match bucket {
        Bucket::Day | Bucket::Week => start.day().to_string(),
        Bucket::Month => month_abbrev(start.month0() as usize).chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default(),
    }
}

fn axis_labels(starts: &[Date], bucket: Bucket) -> Vec<String> {
    let every = label_every(starts.len(), 12);
    starts
        .iter()
        .enumerate()
        .map(|(i, d)| if i % every == 0 || i + 1 == starts.len() { axis_label(*d, bucket) } else { String::new() })
        .collect()
}

fn columns(values: &[f64], labels: &[String], marked: Option<usize>, currency: &str) -> Vec<Column> {
    values
        .iter()
        .zip(labels)
        .enumerate()
        .map(|(i, (v, l))| Column {
            label: l.clone(),
            value: *v,
            value_label: (marked == Some(i) && *v > 0.0).then(|| super::model::money(*v, currency)),
        })
        .collect()
}

fn peak(values: &[f64]) -> Option<usize> {
    values
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(i, _)| i)
}

async fn load_projects() -> Vec<ProjectInfo> {
    let ls = read_from_ls();
    let ids: Vec<Uuid> = ls.projects.iter().map(|p| p.project_id).collect();
    if ids.is_empty() {
        return vec![];
    }
    let tokens = crate::common::project_token::tokens(&ids);
    let Ok(encrypted) = get_projects_by_ids(Json(BatchProject { ids, tokens })).await else {
        return vec![];
    };
    encrypted
        .into_iter()
        .filter_map(|p| project_info(ls.projects.iter().find(|lp| lp.project_id == p.id)?, &p))
        .collect()
}

fn project_info(local: &LocalStorageProject, dto: &ProjectDto) -> Option<ProjectInfo> {
    let payload = decrypt_json::<ProjectPayload>(&key_of(local)?, &dto.payload).ok()?;
    Some(ProjectInfo { id: dto.id, name: payload.name, currency: payload.currency, my_user_id: local.user_id })
}

/// What this device holds, drawn while the sync runs: only when every project with a key has a
/// complete cache, since a missing or truncated one would chart a total that is short.
fn cached_charts(ls: &LocalStorageState) -> Option<(Vec<ProjectInfo>, ChartData)> {
    let mut infos = Vec::new();
    let mut data = ChartData::default();
    for p in ls.projects.iter().filter(|p| key_of(p).is_some() && !p.key_rotated) {
        p.cached_data_version?;
        let dto = p.cached_project.as_ref()?;
        let rows = p.cached_expenses.clone().zip(p.cached_payments.clone())?;
        infos.extend(project_info(p, dto));
        add_project(&mut data, p, rows, Some(dto), ls.personal_project);
    }
    (!infos.is_empty()).then_some((infos, data))
}

/// `personal` is the account's "Mes dépenses", whose gains are income and never come off spending.
fn add_project(
    data: &mut ChartData,
    p: &LocalStorageProject,
    (expenses, payments): (Vec<Expense>, Vec<Payment>),
    project: Option<&ProjectDto>,
    personal: Option<Uuid>,
) {
    let Some(key) = key_of(p) else { return };
    let directory = Directory::build();
    let (decrypted_expenses, decrypted): (_, Vec<DecryptedPayment>) = decrypt_ledger(&key, &directory, &expenses, &payments);
    let payload = project.and_then(|d| decrypt_json::<ProjectPayload>(&key, &d.payload).ok());
    data.categories.insert(p.project_id, payload.as_ref().map(ProjectCategories::from_payload).unwrap_or_default());
    if personal != Some(p.project_id) {
        data.gain_rule.insert(p.project_id);
    }
    data.expenses.extend(decrypted_expenses);
    match p.user_id {
        Some(user_id) => {
            data.my_share.extend(sum_by_expense(&decrypted, directory.participant(user_id), true));
            data.my_paid.extend(sum_by_expense(&decrypted, directory.participant(user_id), false));
        }
        None => data.left_out += 1,
    }
    data.payments.extend(decrypted);
}

/// The version the cached rows were stored at, claimed only when both halves are still there.
pub(crate) fn known_version(p: &LocalStorageProject) -> i64 {
    p.cached_data_version
        .filter(|_| p.cached_expenses.is_some() && p.cached_payments.is_some())
        .unwrap_or(NO_CACHED_VERSION)
}

/// The sync's rows, or the cached ones when the server answered "unchanged".
pub(crate) fn synced_rows(sync: ProjectSync, cached: &LocalStorageProject) -> Option<(Vec<Expense>, Vec<Payment>)> {
    match (sync.expenses, sync.payments) {
        (Some(expenses), Some(payments)) => Some((expenses, payments)),
        _ => cached.cached_expenses.clone().zip(cached.cached_payments.clone()),
    }
}

async fn load_data(project_filter: Option<Uuid>) -> ChartData {
    let ids = read_from_ls()
        .projects
        .iter()
        .map(|p| p.project_id)
        .filter(|id| project_filter.is_none_or(|f| f == *id))
        .collect();
    let mut data = ChartData::default();
    let Ok((ls, syncs)) = sync_all(ids).await else {
        return data;
    };
    for p in ls.projects.iter().filter(|p| project_filter.is_none_or(|id| id == p.project_id)) {
        if key_of(p).is_none() {
            continue;
        }
        let Some(sync) = syncs.iter().find(|s| s.project.as_ref().is_some_and(|d| d.id == p.project_id)) else {
            continue;
        };
        let Some(rows) = synced_rows(sync.clone(), p) else {
            continue;
        };
        add_project(&mut data, p, rows, sync.project.as_ref(), ls.personal_project);
    }
    data
}

async fn load_users(project: Option<Uuid>) -> Vec<DecryptedUser> {
    let Some(pid) = project else {
        return vec![];
    };
    let Some(key) = project_key(pid) else {
        return vec![];
    };
    crate::common::project_token::scope(pid);
    let Ok(users) = get_users_by_project_id(pid).await else {
        return vec![];
    };
    users.into_iter().filter_map(|u| decrypt_user(&key, &Directory::build(), &u).ok()).collect()
}

fn settle_groups(ls: Signal<LocalStorageState>, d: &ChartData) {
    let stored = read_from_ls();
    if stored.category_groups.is_empty() || stored.projects.is_empty() {
        return;
    }
    let readable = held_projects(&stored);
    let held: HashMap<Uuid, ProjectCategories> = d.categories.iter().filter(|(id, _)| readable.contains_key(id)).map(|(id, c)| (*id, c.clone())).collect();
    let joined: HashSet<Uuid> = stored.projects.iter().map(|p| p.project_id).collect();
    let next = settled(&stored.category_groups, &held, &joined);
    if next != stored.category_groups {
        update_ls(ls, |s| s.category_groups = next);
    }
}

#[component]
pub fn ChartsPage() -> Element {
    rsx! { Charts { preselected: None, back_to: Route::ProjectsPage {} } }
}

/// A project's statistics (plan personal-tracker-next.md CH). Mes dépenses opens on every project,
/// since its month adds up the groups' shares.
#[component]
pub fn GroupChartsPage(project_id: Uuid) -> Element {
    let ls = use_context::<Signal<LocalStorageState>>();
    let mut mounted = use_signal(|| false);
    use_effect(move || mounted.set(true));
    let held = ls.read().projects.iter().any(|p| p.project_id == project_id && key_of(p).is_some());
    if mounted() && !held {
        return rsx! {
            div { class: "container app-container bg-base-100 overflow-auto p-4 pb-24 max-w-md w-full mx-auto flex flex-col gap-4",
                AppHeader { title: tid!("nav-charts"), back_button_route: Route::ExpensesPage { project_id } }
                MissingKeyScreen {}
            }
        };
    }
    let personal = ls.read().personal_project == Some(project_id);
    rsx! { Charts { key: "{project_id}", preselected: (!personal).then_some(project_id), back_to: Route::ExpensesPage { project_id } } }
}

#[component]
fn Charts(preselected: Option<Uuid>, back_to: Route) -> Element {
    let mut active_tab = use_signal(|| Tab::Categories);
    let mut selected_project: Signal<Option<Uuid>> = use_signal(|| preselected);
    let account = use_context::<Signal<Option<shared::Account>>>();
    let account_key = use_context::<Signal<Option<[u8; 32]>>>();
    let mut date_from: Signal<Option<Date>> = use_signal(|| None);
    let mut date_to: Signal<Option<Date>> = use_signal(|| None);
    let mut preset: Signal<&'static str> = use_signal(|| "all");
    let mut scope = use_signal(|| Scope::Me);
    let mut chosen_currency: Signal<Option<String>> = use_signal(|| None);
    let mut chosen_bucket: Signal<Option<Bucket>> = use_signal(|| None);
    let mut trend_category: Signal<Option<ShownCategory>> = use_signal(|| None);

    let projects = use_resource(load_projects);
    let data = use_resource(move || load_data(selected_project()));
    let users = use_resource(move || load_users(selected_project()));
    let cached = use_device_cache(|| cached_charts(&read_from_ls()));
    let ls = use_context::<Signal<LocalStorageState>>();
    let personal_start = use_memo(move || personal_month_start(&ls.read()));

    crate::common::returned::use_returned(crate::common::returned::LISTS_STALE_MS, move || {
        let (mut p, mut d, mut u) = (projects, data, users);
        p.restart();
        d.restart();
        u.restart();
    });

    // All-time on the first load and on a project change; a refresh keeps the period, up to today.
    let mut dated_for: Signal<Option<Option<Uuid>>> = use_signal(|| None);
    use_effect(move || {
        if let Some(d) = data.read().as_ref().or(cached.read().as_ref().map(|c| &c.1)) {
            let same_project = dated_for.peek().is_some_and(|p| p == selected_project());
            let period = if same_project { *preset.peek() } else { "all" };
            let project = selected_project();
            let start = if project.is_none() || project == ls.peek().personal_project { *personal_start.peek() } else { 1 };
            apply_period(period, start, date_from, date_to, preset, earliest_date(&d.expenses));
            if !same_project {
                chosen_bucket.set(None);
                dated_for.set(Some(selected_project()));
            }
        }
    });

    // Judged on synced projects only: a cached one may not list a category created since.
    use_effect(move || {
        let Some(d) = data.read().clone().filter(|_| selected_project().is_none()) else { return };
        settle_groups(ls, &d);
    });

    let mut show_export = use_signal(|| false);
    let on_export = move |_: ()| {
        let (raw, seed) = (data.read(), cached.read());
        let Some(d) = raw.as_ref().or(seed.as_ref().map(|c| &c.1)) else {
            return;
        };
        let users = users.read().as_ref().cloned().unwrap_or_default();
        let categories = ChartCategories { projects: d.categories.clone(), roll_up: false };
        let csv = export_csv_string(&filter_by_date_range(&d.expenses, date_from(), date_to()), &users, &categories);
        crate::expenses::helpers::export::trigger_download(&csv, "depenses.csv", "text/csv;charset=utf-8");
    };

    let today = crate::common::local_today();
    let projects_list = projects.read().clone().or_else(|| cached.read().as_ref().map(|c| c.0.clone())).unwrap_or_default();
    let all_mode = selected_project().is_none();
    let selected_info = selected_project().and_then(|id| projects_list.iter().find(|p| p.id == id).cloned());
    let currency_list = currencies(&projects_list);
    let currency = match &selected_info {
        Some(p) => p.currency.clone(),
        None => chosen_currency().filter(|c| currency_list.contains(c)).or_else(|| currency_list.first().cloned()).unwrap_or_default(),
    };
    let uncounted = match (account.read().as_ref(), account_key()) {
        (Some(a), Some(k)) => uncounted_projects(a, &k),
        _ => Default::default(),
    };
    let scoped_ids: HashSet<Uuid> = match &selected_info {
        Some(p) => HashSet::from([p.id]),
        None => projects_list.iter().filter(|p| p.currency == currency && !uncounted.contains(&p.id)).map(|p| p.id).collect(),
    };
    let month_start_day = if all_mode || (selected_project().is_some() && selected_project() == ls.read().personal_project) { personal_start() } else { 1 };
    let my_user_id = selected_info.as_ref().and_then(|p| p.my_user_id).map(|id| Directory::build().participant(id));
    let effective_scope = if all_mode {
        Scope::Me
    } else if my_user_id.is_some() {
        scope()
    } else {
        Scope::Group
    };

    rsx! {
        div { class: "container app-container bg-base-100 overflow-auto p-4 pb-24 max-w-md w-full mx-auto flex flex-col gap-4",
            PullToRefresh {
                on_refresh: move |_| {
                    let (mut p, mut d, mut u) = (projects, data, users);
                    p.restart();
                    d.restart();
                    u.restart();
                },
                busy: pending(&projects) || pending(&data) || pending(&users),
            }
            AppHeader {
                title: tid!("nav-charts"),
                back_button_route: back_to,
                MoreButton { id: "charts-actions", label: tid!("export"), open: show_export }
            }
            if show_export() {
                MenuSheet { id: "charts-export-sheet", title: tid!("export"), on_close: move |_| show_export.set(false),
                    div { class: GROUP_CLASS,
                        Row {
                            id: "charts-export-csv",
                            label: tid!("export-csv"),
                            onclick: move |_| {
                                show_export.set(false);
                                on_export(());
                            },
                            DownloadIcon { size: ICON_HEADER }
                        }
                    }
                }
            }

            {
                let earliest = data.read().as_ref().or(cached.read().as_ref().map(|c| &c.1)).and_then(|d| earliest_date(&d.expenses));
                let from_val = date_from().map(|d| d.to_string()).unwrap_or_default();
                let to_val = date_to().map(|d| d.to_string()).unwrap_or_default();
                let min_date = earliest.map(|d| d.to_string()).unwrap_or_default();
                let today_str = today.to_string();
                rsx! {
                    div { class: "rounded-[var(--radius-box)] bg-base-100 shadow-soft p-3 flex flex-col gap-3",
                        label { class: "select bg-base-200 w-full border-0 min-h-11",
                            span { class: "label", {tid!("charts-project")} }
                            select {
                                id: "charts-project",
                                onchange: move |e| selected_project.set(e.value().parse::<Uuid>().ok()),
                                option { value: "all", selected: all_mode, {tid!("charts-all-projects")} }
                                for p in projects_list.iter() {
                                    option { value: "{p.id}", selected: selected_project() == Some(p.id), "{p.name}" }
                                }
                            }
                        }
                        if all_mode && currency_list.len() > 1 {
                            Segmented {
                                aria_label: tid!("charts-currency"),
                                segments: currency_list.iter().map(|c| Segment { label: c.clone(), active: *c == currency, enabled: true }).collect::<Vec<_>>(),
                                on_select: {
                                    let list = currency_list.clone();
                                    move |i: usize| chosen_currency.set(list.get(i).cloned())
                                },
                            }
                        }
                        Segmented {
                            aria_label: tid!("charts-period"),
                            segments: PERIODS.into_iter().map(|(value, key)| Segment { label: tid!(key), active: *preset.read() == value, enabled: true }).collect::<Vec<_>>(),
                            on_select: move |i: usize| apply_period(PERIODS[i].0, month_start_day, date_from, date_to, preset, earliest),
                        }
                        if *preset.read() == "custom" {
                            div { class: "flex gap-2 items-end",
                                fieldset { class: "fieldset flex-1 min-w-0",
                                    label { class: "fieldset-legend text-xs", r#for: "charts-date-from", {tid!("charts-date-from")} }
                                    input {
                                        id: "charts-date-from",
                                        class: "input bg-base-200 border-0 w-full min-h-11",
                                        r#type: "date",
                                        value: "{from_val}",
                                        min: "{min_date}",
                                        max: if to_val.is_empty() { today_str.clone() } else { to_val.clone() },
                                        oninput: move |e| {
                                            let d = Date::parse_ymd(&e.value());
                                            date_from.set(d);
                                            if let (Some(f), Some(t)) = (d, date_to()) {
                                                if f > t {
                                                    date_to.set(None);
                                                }
                                            }
                                            preset.set("custom");
                                        },
                                    }
                                }
                                fieldset { class: "fieldset flex-1 min-w-0",
                                    label { class: "fieldset-legend text-xs", r#for: "charts-date-to", {tid!("charts-date-to")} }
                                    input {
                                        id: "charts-date-to",
                                        class: "input bg-base-200 border-0 w-full min-h-11",
                                        r#type: "date",
                                        value: "{to_val}",
                                        min: if from_val.is_empty() { min_date.clone() } else { from_val.clone() },
                                        max: "{today_str}",
                                        oninput: move |e| {
                                            date_to.set(Date::parse_ymd(&e.value()));
                                            preset.set("custom");
                                        },
                                    }
                                }
                            }
                        } else if let (Some(f), Some(t)) = (date_from(), date_to()) {
                            p { class: "text-xs text-base-content/70", "{format_date(f)} → {format_date(t)}" }
                        }
                    }
                }
            }

            if !all_mode && my_user_id.is_some() {
                ScopeSwitch { scope: effective_scope, on_change: move |s| scope.set(s) }
            }

            match data.read().as_ref().or(cached.read().as_ref().map(|c| &c.1)) {
                Some(d) => {
                    let group = in_projects(&filter_by_date_range(&d.expenses, date_from(), date_to()), &scoped_ids);
                    let rule = &d.gain_rule;
                    let group_total = total_spend(&group, rule);
                    let mine = with_my_share(&group, &d.my_share, rule);
                    let chart_expenses = by_part(if effective_scope == Scope::Me { &mine } else { &group });
                    let lens = ChartCategories { projects: d.categories.clone(), roll_up: all_mode };
                    let groups = if all_mode { ls.read().category_groups.clone() } else { Vec::new() };
                    let own = OwnCategories::new(&d.categories, &groups);
                    let own_rows = own.rows(&chart_expenses, &lens, rule);
                    let users = users.read().as_ref().cloned().unwrap_or_default();
                    let from = date_from().or_else(|| earliest_date(&group)).unwrap_or(today);
                    let to = date_to().unwrap_or(today).max(from);
                    let auto = auto_bucket(from, to);
                    let fits = [Bucket::Day, Bucket::Week, Bucket::Month].map(|b| bucket_count(from, to, b, month_start_day) <= MAX_BUCKETS);
                    let spend_bucket = chosen_bucket().filter(|b| bucket_count(from, to, *b, month_start_day) <= MAX_BUCKETS).unwrap_or(auto);
                    let range = format!("{} → {}", format_date(from), format_date(to));

                    rsx! {
                        StatTiles {
                            scope: effective_scope,
                            currency: currency.clone(),
                            group_total,
                            count: expense_count(&group),
                            per_person: per_person(group_total, users.len()),
                            my_share: total_spend(&mine, rule),
                            my_paid: sum_over(&group, &d.my_paid, rule),
                        }
                        if all_mode && d.left_out > 0 {
                            p { class: "text-xs text-base-content/70 px-1", {tid!("charts-my-share-skipped", count: d.left_out as i64)} }
                        }

                        div { role: "tablist", class: "segmented tabs tabs-box bg-base-300 shadow-none grid grid-flow-col auto-cols-fr",
                            SegmentThumb { index: active_tab() as usize, count: 3 }
                            for (tab , id , label) in [
                                (Tab::Categories, "charts-tab-categories", tid!("charts-tab-categories")),
                                (Tab::People, "charts-tab-people", if all_mode { tid!("charts-tab-projects") } else { tid!("charts-tab-people") }),
                                (Tab::Time, "charts-tab-time", tid!("charts-tab-trends")),
                            ] {
                                button {
                                    id,
                                    role: "tab",
                                    aria_selected: active_tab() == tab,
                                    aria_controls: "charts-panel",
                                    class: if active_tab() == tab { "tab tab-active flex-1 !min-h-11 text-sm font-semibold whitespace-nowrap" } else { "tab flex-1 !min-h-11 text-sm text-base-content/70 whitespace-nowrap" },
                                    onclick: move |_| {
                                        if active_tab() != tab {
                                            haptic(Haptic::Selection);
                                        }
                                        active_tab.set(tab);
                                    },
                                    "{label}"
                                }
                            }
                        }

                        div {
                            id: "charts-panel",
                            role: "tabpanel",
                            class: "flex flex-col gap-4",
                            aria_labelledby: match active_tab() {
                                Tab::Categories => "charts-tab-categories",
                                Tab::People => "charts-tab-people",
                                Tab::Time => "charts-tab-time",
                            },
                            if chart_expenses.is_empty() {
                                EmptyState {}
                            } else {
                                match active_tab() {
                                    Tab::Categories => {
                                        let slices = fold_categories(&aggregate_by_category(&chart_expenses, &lens, rule), &lens);
                                        let card = rsx! {
                                            CategoryBreakdownCard { slices, expenses: chart_expenses.clone(), currency: currency.clone(), lens: lens.clone(), gain_rule: rule.clone() }
                                            OwnCategoriesCard {
                                                rows: own_rows,
                                                own,
                                                expenses: chart_expenses.clone(),
                                                currency: currency.clone(),
                                                lens: lens.clone(),
                                                gain_rule: rule.clone(),
                                                project_names: projects_list.iter().map(|p| (p.id, p.name.clone())).collect::<HashMap<_, _>>(),
                                                all_projects: all_mode,
                                            }
                                        };
                                        rsx! {
                                            {card}
                                            if effective_scope == Scope::Me {
                                                CategoryShareCard { rows: category_shares(&group, &d.my_share, &lens, rule), currency: currency.clone() }
                                            }
                                        }
                                    }
                                    Tab::People if all_mode => {
                                        let everything = with_my_share(&filter_by_date_range(&d.expenses, date_from(), date_to()), &d.my_share, rule);
                                        rsx! {
                                            ProjectTotalsCard { groups: totals_by_project(&everything, &projects_list, rule) }
                                        }
                                    }
                                    Tab::People => {
                                        let people: Vec<PersonView> = paid_vs_share(&group, &d.payments, rule)
                                            .into_iter()
                                            .map(|r| {
                                                let name = users.iter().find(|u| u.id == r.user_id).map(|u| u.name.clone()).unwrap_or_default();
                                                PersonView {
                                                    initials: initials(&name),
                                                    name,
                                                    color_class: user_color_class(r.user_id.legacy_row().unwrap_or_default()).to_string(),
                                                    paid: r.paid,
                                                    share: r.share,
                                                    is_me: Some(r.user_id) == my_user_id,
                                                }
                                            })
                                            .collect();
                                        let starts = bucket_starts(from, to, auto, month_start_day);
                                        rsx! {
                                            PaidVsShareCard { people, currency: currency.clone() }
                                            if let Some(uid) = my_user_id {
                                                BalanceCard {
                                                    values: balance_by_bucket(&d.expenses, &d.payments, uid, &starts, auto, month_start_day, rule),
                                                    labels: axis_labels(&starts, auto),
                                                    currency: currency.clone(),
                                                    range: range.clone(),
                                                }
                                            }
                                        }
                                    }
                                    Tab::Time => {
                                        let spend_starts = bucket_starts(from, to, spend_bucket, month_start_day);
                                        let spend = sum_by_bucket(&chart_expenses, &spend_starts, spend_bucket, month_start_day, rule);
                                        let spend_labels = axis_labels(&spend_starts, spend_bucket);
                                        let categories: Vec<ShownCategory> = aggregate_by_category(&chart_expenses, &lens, rule).into_iter().map(|(c, _)| c).collect();
                                        let own_chips: Vec<ShownCategory> = own_rows.iter().filter(|r| all_mode && r.count > 0).map(|r| r.shown.clone()).collect();
                                        let category = trend_category()
                                            .and_then(|c| categories.iter().chain(&own_chips).find(|s| s.id == c.id).cloned())
                                            .or_else(|| categories.iter().find(|c| c.id != OTHER).cloned())
                                            .unwrap_or_else(|| lens.other());
                                        let starts = bucket_starts(from, to, auto, month_start_day);
                                        let labels = axis_labels(&starts, auto);
                                        let in_category: Vec<DecryptedExpense> = match own_rows.iter().find(|r| r.shown.id == category.id) {
                                            Some(row) => own.expenses(&chart_expenses, &row.key, &lens, rule),
                                            None => chart_expenses.iter().filter(|e| lens.of(e) == category).cloned().collect(),
                                        };
                                        let category_values = sum_by_bucket(&in_category, &starts, auto, month_start_day, rule);
                                        let totals = sum_by_bucket(&chart_expenses, &starts, auto, month_start_day, rule);
                                        rsx! {
                                            SpendOverTimeCard {
                                                columns: columns(&spend, &spend_labels, peak(&spend), &currency),
                                                bucket: spend_bucket,
                                                fits,
                                                on_bucket: move |b| chosen_bucket.set(Some(b)),
                                                average: average(&spend),
                                                currency: currency.clone(),
                                                range: range.clone(),
                                            }
                                            CategoryOverTimeCard {
                                                categories,
                                                own: own_chips,
                                                selected: category,
                                                on_select: move |c| trend_category.set(Some(c)),
                                                columns: columns(&category_values, &labels, category_values.len().checked_sub(1), &currency),
                                                bucket: auto,
                                                average: average(&category_values),
                                                currency: currency.clone(),
                                                range: range.clone(),
                                            }
                                            RunningTotalCard {
                                                values: running_total(&totals),
                                                labels,
                                                bucket: auto,
                                                average: average(&totals),
                                                currency: currency.clone(),
                                                since: format_date(from),
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                None => rsx! { crate::common::ChartsSkeleton {} },
            }
        }
    }
}

#[cfg(any(test, fuzzing))]
pub(crate) fn exercise_hostile(expenses: Vec<Expense>, payments: Vec<shared::Payment>, users: Vec<shared::User>, me: i32, from: Option<Date>, to: Option<Date>, project: ProjectPayload) {
    use super::model::{aggregate_by_category, expenses_in_category, folded_category, percent};
    use crate::common::test_fixtures::TEST_KEY;

    let (expenses, payments) = decrypt_ledger(&TEST_KEY, &Directory::build(), &expenses, &payments);
    let users: Vec<DecryptedUser> = users.iter().filter_map(|u| decrypt_user(&TEST_KEY, &Directory::build(), u).ok()).collect();
    let today = Date::from_ymd_opt(2026, 11, 1).unwrap();
    let group = in_projects(&filter_by_date_range(&expenses, from, to), &HashSet::from([Uuid::nil()]));
    let my_share = sum_by_expense(&payments, Directory::build().participant(me), true);
    let my_paid = sum_by_expense(&payments, Directory::build().participant(me), false);
    let from = from.or_else(|| earliest_date(&group)).unwrap_or(today);
    let to = to.unwrap_or(today).max(from);
    for rule in [GainRule::new(), GainRule::from([Uuid::nil()])] {
    let rule = &rule;
    let mine = with_my_share(&group, &my_share, rule);

    let total = total_spend(&group, rule);
    let _ = (expense_count(&group), per_person(total, users.len()), sum_over(&group, &my_paid, rule), percent(total_spend(&mine, rule), total));
    let auto = auto_bucket(from, to);
    for (bucket, start) in [Bucket::Day, Bucket::Week, Bucket::Month].into_iter().flat_map(|b| [1, 16, 31].map(|s| (b, s))) {
        let _ = bucket_count(from, to, bucket, start);
        let starts = bucket_starts(from, to, bucket, start);
        assert!(starts.len() <= MAX_BUCKETS);
        let spend = sum_by_bucket(&group, &starts, bucket, start, rule);
        let _ = (label_every(starts.len(), 12), peak(&spend));
        let _ = (running_total(&spend), average(&spend));
        let _ = balance_by_bucket(&expenses, &payments, Directory::build().participant(me), &starts, auto, start, rule);
    }
    let categories = HashMap::from([(Uuid::nil(), ProjectCategories::from_payload(&project))]);
    for roll_up in [false, true] {
        let lens = ChartCategories { projects: categories.clone(), roll_up };
        for set in [&group, &mine] {
            let slices = fold_categories(&aggregate_by_category(set, &lens, rule), &lens);
            assert!(slices.len() <= if roll_up { crate::categories::CHART_CATEGORIES.len() } else { super::model::TOP_CATEGORIES + 1 });
            for (category, _) in &slices {
                let _ = (expenses_in_category(set, category, &slices, &lens, rule), category.color(), super::model::is_child(category, &slices));
                assert!(category.name.as_ref().is_none_or(|n| n.chars().count() <= crate::categories::custom::MAX_NAME_CHARS));
                assert!(shared::emoji::is_allowed_emoji(&category.emoji));
            }
            for e in set.iter() {
                let _ = folded_category(e, &slices, &lens);
            }
        }
        let _ = category_shares(&group, &my_share, &lens, rule);
        let own = OwnCategories::new(&categories, &Vec::new());
        for row in own.rows(&mine, &lens, rule) {
            assert_eq!(own.expenses(&mine, &row.key, &lens, rule).len(), row.count);
        }
    }
    let lens = ChartCategories { projects: categories, roll_up: false };
    let _ = paid_vs_share(&group, &payments, rule);
    let project = ProjectInfo { id: Uuid::nil(), name: "p".into(), currency: "EUR".into(), my_user_id: Some(me) };
    let _ = totals_by_project(&mine, &[project], rule);
    let _ = export_csv_string(&group, &users, &lens);
    }
}

#[cfg(test)]
mod tests {
    use shared::time::DateTime;
    use super::*;
    use crate::charts::model::aggregate_by_category;
    use crate::common::test_fixtures::{make_expense as make_row, make_payment, test_key};

    fn cached(version: Option<i64>) -> LocalStorageProject {
        let key = test_key();
        LocalStorageProject {
            cached_expenses: Some(vec![make_row(&key, 1, "cached", 10.0, ExpenseType::Expense, "2026-10-01")]),
            cached_payments: Some(vec![make_payment(&key, 1, 1, 1, false, 10.0)]),
            cached_data_version: version,
            ..Default::default()
        }
    }

    fn sync(rows: Option<Vec<Expense>>) -> ProjectSync {
        ProjectSync {
            claim_secret_hash: None,
            reminder_handle_kid: None,
            manifest: None,
            list: None,
            delta: None,
            claims: None,
            data_version: 7,
            project: None,
            users: None,
            payments: rows.as_ref().map(|_| vec![]),
            expenses: rows,
            recurring: None,
            server_date: None,
            server_time: None,
            rotated: None,
        }
    }

    #[test]
    fn a_complete_cache_claims_its_version() {
        assert_eq!(known_version(&cached(Some(7))), 7);
        assert_eq!(known_version(&cached(None)), NO_CACHED_VERSION);
        let half = LocalStorageProject { cached_payments: None, ..cached(Some(7)) };
        assert_eq!(known_version(&half), NO_CACHED_VERSION);
    }

    fn held(version: Option<i64>) -> LocalStorageProject {
        let key = test_key();
        let id = Uuid::from_u128(3);
        LocalStorageProject {
            project_id: id,
            user_id: Some(1),
            encryption_key: Some(crate::crypto::key_to_fragment(&key)),
            cached_project: Some(crate::common::test_fixtures::make_project(&key, id, "Trip", "EUR")),
            ..cached(version)
        }
    }

    #[test]
    fn the_cache_is_charted_while_the_sync_runs_only_when_every_project_is_complete() {
        let complete = LocalStorageState { projects: vec![held(Some(7))], ..Default::default() };
        let (infos, data) = cached_charts(&complete).expect("a complete cache is drawn");
        assert_eq!((infos[0].name.as_str(), infos[0].currency.as_str()), ("Trip", "EUR"));
        assert_eq!(data.expenses.len(), 1);

        let truncated = LocalStorageProject { project_id: Uuid::from_u128(4), ..held(None) };
        let short = LocalStorageState { projects: vec![held(Some(7)), truncated], ..Default::default() };
        assert!(cached_charts(&short).is_none(), "a truncated project would chart a short total");
    }

    #[test]
    fn a_custom_category_counts_in_its_parent_across_projects() {
        let key = test_key();
        let id = Uuid::from_u128(5);
        let mut project = ProjectPayload { name: "A".into(), currency: "USD".into(), description: None, status: None, extra: Default::default() };
        let books = crate::categories::custom::CategoryEdit::Create { id: "c-0000000b".into(), name: "Books".into(), emoji: None, parent: "Services" };
        crate::categories::custom::apply_edit(&mut project.extra, &books, None).unwrap();
        let dto = ProjectDto { payload: crate::crypto::encrypt_json(&key, &project).unwrap(), ..crate::common::test_fixtures::make_project(&key, id, "A", "USD") };
        let mut row = crate::common::test_fixtures::make_expense_with_category(&key, 1, "Dune", "c-0000000b");
        row.project_id = id;
        let payments = vec![make_payment(&key, 1, 1, 1, false, 10.0), make_payment(&key, 2, 1, 1, true, 5.0), make_payment(&key, 3, 1, 2, true, 5.0)];
        let local = LocalStorageProject { project_id: id, user_id: Some(1), encryption_key: Some(crate::crypto::key_to_fragment(&key)), ..Default::default() };
        let mut data = ChartData::default();
        add_project(&mut data, &local, (vec![row], payments), Some(&dto), None);

        let lens = ChartCategories { projects: data.categories.clone(), roll_up: true };
        let mine = with_my_share(&data.expenses, &data.my_share, &data.gain_rule);
        let slices = fold_categories(&aggregate_by_category(&mine, &lens, &data.gain_rule), &lens);
        assert_eq!(slices, vec![(ShownCategory::builtin("Services"), 5.0)]);

        let other = Uuid::from_u128(6);
        let bigger = ["Nourriture", "Transport", "Hébergement", "Loisirs", "Shopping"].iter().enumerate().map(|(i, c)| DecryptedExpense {
            id: crate::ids::ExpenseId::from_row(10 + i as i32),
            project_id: other,
            category: Some(c.to_string()),
            ..make_expense("x", 50.0 - i as f64, ExpenseType::Expense, Some(1))
        });
        let everything: Vec<DecryptedExpense> = mine.into_iter().chain(bigger).collect();
        let slices = fold_categories(&aggregate_by_category(&everything, &lens, &data.gain_rule), &lens);
        assert!(slices.contains(&(ShownCategory::builtin("Services"), 5.0)), "{slices:?}");
    }

    #[test]
    fn unchanged_reads_the_cache_and_changed_reads_the_response() {
        let (expenses, payments) = synced_rows(sync(None), &cached(Some(7))).unwrap();
        assert_eq!((expenses.len(), payments.len()), (1, 1));

        let (expenses, payments) = synced_rows(sync(Some(vec![])), &cached(Some(6))).unwrap();
        assert!(expenses.is_empty() && payments.is_empty());
    }

    fn make_expense(name: &str, amount: f64, expense_type: ExpenseType, author_id: Option<i32>) -> DecryptedExpense {
        DecryptedExpense {
            id: crate::ids::ExpenseId::from_row(0),
            author_id: author_id.map(crate::ids::ParticipantId::from_row),
            project_id: Uuid::nil(),
            created_at: DateTime::default(),
            name: name.to_string(),
            description: None,
            amount,
            expense_type,
            date: "2025-01-01".to_string(),
            category: None,
            source_currency: None,
            source_amount: None,
            rate: None,
            recurring_id: None,
            estimate: false,
            copyable: true,
            parts: Vec::new(), wallet: None, off_budget: false,
        }
    }

    fn category_of(name: &str) -> &'static str {
        ChartCategories::default().of(&make_expense(name, 0.0, ExpenseType::Expense, Some(1))).parent
    }

    #[test]
    fn keyword_categories() {
        for (name, cat) in [
            ("restaurant", "Nourriture"),
            ("pizza", "Nourriture"),
            ("coffee", "Nourriture"),
            ("beer", "Nourriture"),
            ("grocery", "Nourriture"),
            ("uber", "Transport"),
            ("train", "Transport"),
            ("hotel", "Hébergement"),
            ("cinema", "Loisirs"),
            ("something totally unknown", "Autres"),
            ("PIZZA", "Nourriture"),
            ("Hotel du Nord", "Hébergement"),
        ] {
            assert_eq!(category_of(name), cat, "{name}");
        }
    }

    #[test]
    fn stored_category_takes_priority_unless_unknown() {
        let mut e = make_expense("pizza", 10.0, ExpenseType::Expense, Some(1));
        let lens = ChartCategories::default();
        e.category = Some("Loisirs".to_string());
        assert_eq!(lens.of(&e).id, "Loisirs");
        e.category = Some("UnknownCategory".to_string());
        assert_eq!(lens.of(&e).id, "Nourriture");
    }

    #[test]
    fn category_totals_exclude_transfers_and_gains() {
        let expenses = vec![
            make_expense("restaurant", 30.0, ExpenseType::Expense, Some(1)),
            make_expense("petit restaurant", 20.0, ExpenseType::Expense, Some(1)),
            make_expense("transfer", 100.0, ExpenseType::Transfer, Some(1)),
            make_expense("refund", 50.0, ExpenseType::Gain, Some(1)),
        ];
        assert_eq!(aggregate_by_category(&expenses, &ChartCategories::default(), &GainRule::new()), vec![(ShownCategory::builtin("Nourriture"), 50.0)]);
    }

    #[test]
    fn axis_labels_thin_but_keep_the_last() {
        let from = Date::from_ymd_opt(2026, 9, 1).unwrap();
        let starts: Vec<Date> = (0..30).map(|i| from.checked_add_days(i).unwrap()).collect();
        let labels = axis_labels(&starts, Bucket::Day);
        assert_eq!(labels[0], "1");
        assert_eq!(labels[1], "");
        assert_eq!(labels[29], "30");
    }

    #[test]
    fn peak_marks_the_largest_column() {
        assert_eq!(peak(&[1.0, 5.0, 3.0]), Some(1));
        assert_eq!(peak(&[]), None);
    }

    #[test]
    fn export_csv_renders_removed_author_as_blank() {
        let csv = export_csv_string(&[make_expense("orphan", 10.0, ExpenseType::Expense, None)], &[], &ChartCategories::default());
        let row = csv.lines().nth(1).unwrap();
        assert!(row.contains("orphan"), "{row}");
        assert!(row.contains(",,"), "author column must be blank: {row}");
    }

    #[test]
    fn export_csv_comma_in_name_is_quoted() {
        let csv = export_csv_string(&[make_expense("Bière, frites", 12.0, ExpenseType::Expense, Some(1))], &[], &ChartCategories::default());
        assert!(csv.contains("\"Bière, frites\""));
    }

    #[test]
    fn export_csv_has_header() {
        assert!(export_csv_string(&[], &[], &ChartCategories::default()).starts_with("\u{feff}date,name,category,amount,author,type,description\n"));
    }

    #[test]
    fn export_csv_one_row() {
        let mut e = make_expense("Dîner", 45.5, ExpenseType::Expense, Some(1));
        e.date = "2025-06-15".to_string();
        let csv = export_csv_string(&[e], &[], &ChartCategories::default());
        for part in ["2025-06-15", "Dîner", "45.50", "expense"] {
            assert!(csv.contains(part), "{part} in {csv}");
        }
    }

    #[test]
    fn export_csv_writes_a_custom_category_by_its_name_and_guards_formulas() {
        let mut e = make_expense("Biocoop", 9.0, ExpenseType::Expense, Some(1));
        e.category = Some("c-0000000a".into());
        let list = serde_json::json!([{ "id": "c-0000000a", "name": "=Bio", "parent": "Nourriture" }]);
        let lens = ChartCategories { projects: HashMap::from([(Uuid::nil(), ProjectCategories::from_value(Some(&list)))]), roll_up: true };
        let csv = export_csv_string(&[e], &[], &lens);
        assert!(csv.contains("'=Bio") || csv.contains("\"'=Bio\""), "{csv}");
        assert!(!csv.contains("c-0000000a"), "{csv}");
    }
    #[test]
    fn an_expense_dated_at_the_calendar_floor_charts_by_week() {
        let key = test_key();
        let expenses = vec![make_row(&key, 1, "x", 1.0, ExpenseType::Expense, "-9999-01-01")];
        let (expenses, _) = decrypt_ledger(&key, &Directory::build(), &expenses, &[]);
        let from = earliest_date(&expenses).expect("the date parses");
        let to = Date::from_ymd_opt(2026, 11, 1).unwrap();
        assert!(bucket_count(from, to, Bucket::Week, 1) > MAX_BUCKETS);
        assert!(bucket_starts(from, to, Bucket::Week, 1).len() <= MAX_BUCKETS);
    }

    /// chrono's floor, below jiff's: unparseable now, so the chart starts from the other rows
    /// (docs/plans/chrono-to-jiff.md D4).
    #[test]
    fn a_date_below_the_calendar_floor_is_left_unparsed() {
        let key = test_key();
        let expenses = vec![make_row(&key, 1, "x", 1.0, ExpenseType::Expense, "-262143-01-01")];
        let (expenses, _) = decrypt_ledger(&key, &Directory::build(), &expenses, &[]);
        assert_eq!(earliest_date(&expenses), None);
    }

    mod hostile_payloads {
        use crate::common::hostile;
        use proptest::prelude::*;

        proptest! {
            #![proptest_config(ProptestConfig::with_cases(300))]

            #[test]
            fn any_ledger_charts(expenses in hostile::expenses(), payments in hostile::payments(), users in hostile::users(), me in hostile::id(), from in proptest::option::of(hostile::date()), to in proptest::option::of(hostile::date()), project in hostile::project_payload()) {
                crate::charts::charts_page::exercise_hostile(expenses, payments, users, me, from, to, project);
            }
        }
    }
}
