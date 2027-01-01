//! "Mes dépenses" (designs R1, R2, R5, R7): the personal project's own rows plus my share of every
//! group this device holds, each group counted unless switched off in the encrypted preferences.

use api::payments::payments_controller::sync_projects;
use shared::time::Date;
use dioxus::fullstack::{Json, ServerFnError};
use dioxus::prelude::*;
use shared::{
    BatchSync, Expense, ExpenseType, KnownProject, Payment, ProjectDto, ProjectPayload, ProjectSync, User,
    NO_CACHED_VERSION,
};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

use crate::categories::custom::ProjectCategories;
use crate::charts::charts_page::{known_version, synced_rows};
use crate::common::fx_cache::{cross_rate, rate_in_month, CachedFx};
use crate::common::{
    is_rate_limited, key_of, recent, read_from_ls, set_project_cache, sleep, write_to_ls, LocalStorageProject, RATE_LIMIT_RETRY_MS,
    LocalStorageState,
};
use crate::crypto::decrypt_json;
use crate::decrypted::{pickable_users, DecryptedExpense};
use crate::expenses::helpers::project_data::{self, LiveData, ProjectData, RowExpense};
use crate::expenses::tabs::expenses_tab::my_debt_by_expense;
use crate::ids::{ExpenseId, ParticipantId};
use crate::recurring::model::{decrypt_rules, DecryptedRule};
use crate::recurring::schedule::due;
use crate::recurring::split::side_amounts;
use crate::recurring::view::counts;
use crate::preferences::Uncounted;

/// One group, decrypted as its own page would decrypt it.
#[derive(Clone, Debug, PartialEq)]
pub struct GroupLedger {
    pub project_id: Uuid,
    pub name: String,
    pub emoji: Option<String>,
    /// My participant there; `None` until I picked one, when no share is mine.
    pub me: Option<ParticipantId>,
    pub members: usize,
    pub data: ProjectData,
    /// The group's recurring rules as the sync served them; `None` from this device's cache alone,
    /// which keeps none (plan personal-tracker-next.md B1b).
    pub rules: Option<Vec<DecryptedRule>>,
}

/// My share of one group expense.
#[derive(Clone, Debug, PartialEq)]
pub struct ShareRow {
    /// The group's expense, its amount in the group's currency.
    pub row: RowExpense,
    pub project_id: Uuid,
    pub group: String,
    pub currency: String,
    pub share: f64,
    /// The share in the personal project's currency; `None` when no rate is known.
    pub converted: Option<f64>,
    /// Who paid; `None` when I did.
    pub payer: Option<String>,
    pub counted: bool,
}

pub fn first_of_month(date: Date) -> Date {
    date.with_day(1).unwrap_or(date)
}

pub fn shift_month(month: Date, by: i32) -> Date {
    let index = month.year() * 12 + month.month0() as i32 + by;
    Date::from_ymd_opt(index.div_euclid(12), index.rem_euclid(12) as u32 + 1, 1).unwrap_or(month)
}

const QUIET_DAYS: i64 = 3;

/// The day after the last entry, once it is three days old (plan personal-tracker-next.md C2).
pub fn catch_up_day(rows: &[RowExpense], today: Date) -> Option<Date> {
    let last = rows
        .iter()
        .filter(|r| r.expense.expense_type != ExpenseType::Transfer && r.date <= today)
        .map(|r| r.date)
        .max()?;
    (today.days_since(last) >= QUIET_DAYS).then(|| last.checked_add_days(1)).flatten()
}

pub fn entry_days(rows: &[RowExpense], today: Date) -> (usize, Option<Date>) {
    let days: std::collections::BTreeSet<Date> =
        rows.iter().filter(|r| r.expense.expense_type != ExpenseType::Transfer && r.date <= today).map(|r| r.date).collect();
    (days.len(), days.last().copied())
}

/// B5: whether `date` falls in `month` (a first of month) when months start on day `start`.
pub fn in_month(date: Date, month: Date, start: u32) -> bool {
    month_of(date, start) == month
}

/// The month `date` belongs to, named after the month most of it falls in: one that starts from day
/// 1 to 15 after the month it starts in, one that starts from day 16 after the month it ends in.
pub fn month_of(date: Date, start: u32) -> Date {
    let named = if start <= 15 { first_of_month(date) } else { shift_month(first_of_month(date), 1) };
    if date < month_start(named, start) { shift_month(named, -1) } else { named }
}

/// B5: the day the personal project's month starts on, from this device's cache; 1 without one.
pub fn personal_month_start(state: &LocalStorageState) -> u32 {
    let Some(p) = state.personal_project.and_then(|id| state.projects.iter().find(|p| p.project_id == id)) else { return 1 };
    key_of(p)
        .zip(p.cached_project.as_ref())
        .and_then(|(key, dto)| decrypt_json::<shared::ProjectPayload>(&key, &dto.payload).ok())
        .map_or(1, |payload| payload.month_start())
}

/// The first day of `month` when months start on day `start`.
pub fn month_start(month: Date, start: u32) -> Date {
    let from = if start <= 15 { month } else { shift_month(month, -1) };
    let days = shift_month(from, 1).days_since(from) as u32;
    from.with_day(start.min(days).max(1)).unwrap_or(from)
}

/// The rate frozen on the expense when it was typed in `to`, the month's InforEuro table otherwise.
pub fn convert(share: f64, expense: &DecryptedExpense, date: Date, from: &str, to: &str, fx: Option<&CachedFx>) -> Option<f64> {
    if from == to {
        return Some(share);
    }
    if let Some((typed, currency, _)) = expense.conversion() {
        if currency == to && expense.amount > 0.0 {
            return Some(share * typed / expense.amount);
        }
    }
    fx.and_then(|t| rate_in_month(t, date, from, to)).map(|rate| share * rate)
}

/// The counted groups this device holds, and how many of them it could read: a group never opened
/// here, read offline, has no rows (plan personal-tracker-next.md §3.4). `None` when it read them all.
pub fn groups_read(state: &LocalStorageState, ledgers: &[GroupLedger], personal: Uuid, uncounted: &Uncounted) -> Option<(usize, usize)> {
    let counted: Vec<Uuid> = state.projects.iter().map(|p| p.project_id).filter(|id| *id != personal && !uncounted.contains(id)).collect();
    let read = counted.iter().filter(|id| ledgers.iter().any(|l| l.project_id == **id)).count();
    (read < counted.len()).then_some((read, counted.len()))
}

/// One occurrence still to be written this month (plan personal-tracker-next.md B1, B1b).
#[derive(Clone, Debug, PartialEq)]
pub struct Due {
    pub name: String,
    pub date: Date,
    /// Mine, in the personal project's currency; `None` when no rate is known.
    pub amount: Option<f64>,
    pub project_id: Uuid,
    pub rule_id: Uuid,
    pub emoji: String,
    /// The group it comes from; `None` for one of my own rules.
    pub group: Option<String>,
    /// The whole occurrence in the group's currency; `None` for one of my own rules.
    pub of: Option<(f64, String)>,
    /// On or before today and still not written: a group shows it as "prévu".
    pub late: bool,
}

impl Due {
    /// A counted group's occurrence already due and still not written: the list shows it, hatched.
    pub fn planned(&self) -> bool {
        self.group.is_some() && self.late
    }
}

fn rule_emoji(categories: &ProjectCategories, rule: &DecryptedRule) -> String {
    let t = &rule.payload.template;
    categories.row_emoji(&categories.resolve(t.category.as_deref(), &t.name), &t.name)
}

/// What `today`'s month still owes from the rules: my own in full, my share of each counted group's.
/// Only an active expense rule counts; an occurrence before the rule's cursor is already a row.
#[allow(clippy::too_many_arguments)]
pub fn still_due(
    own: &[DecryptedRule],
    categories: &ProjectCategories,
    personal: Uuid,
    ledgers: &[GroupLedger],
    uncounted: &Uncounted,
    currency: &str,
    fx: Option<&CachedFx>,
    today: Date,
    start: u32,
) -> Vec<Due> {
    let named = month_of(today, start);
    let month = month_start(named, start);
    let month_end = month_start(shift_month(named, 1), start).checked_add_days(-1).unwrap_or(month);
    let occurrences = |rule: &DecryptedRule| {
        due(&rule.payload.rule, rule.payload.next, month_end, 62).into_iter().filter(move |(_, date)| *date >= month)
    };
    let mut out = Vec::new();
    for rule in own.iter().filter(|r| counts(r)) {
        for (_, date) in occurrences(rule) {
            out.push(Due {
                name: rule.payload.template.name.clone(),
                date,
                amount: Some(rule.payload.template.amount),
                project_id: personal,
                rule_id: rule.id,
                emoji: rule_emoji(categories, rule),
                group: None,
                of: None,
                late: date <= today,
            });
        }
    }
    for ledger in ledgers.iter().filter(|l| l.project_id != personal && !uncounted.contains(&l.project_id)) {
        let (Some(me), Some(rules)) = (ledger.me.and_then(ParticipantId::legacy_row), &ledger.rules) else { continue };
        for rule in rules.iter().filter(|r| counts(r)) {
            let t = &rule.payload.template;
            for (n, date) in occurrences(rule) {
                let share: f64 = side_amounts(&t.debtors, t.amount, n).iter().filter(|(id, _)| *id == me).map(|(_, a)| a).sum();
                if share <= 0.0 {
                    continue;
                }
                let typed = t.conversion().filter(|(_, c, _)| *c == currency && t.amount > 0.0);
                let amount = if ledger.data.currency == currency {
                    Some(share)
                } else if let Some((typed, _, _)) = typed {
                    Some(share * typed / t.amount)
                } else {
                    fx.and_then(|table| cross_rate(table, &ledger.data.currency, currency)).map(|rate| share * rate)
                };
                out.push(Due {
                    name: t.name.clone(),
                    date,
                    amount,
                    project_id: ledger.project_id,
                    rule_id: rule.id,
                    emoji: rule_emoji(&ledger.data.categories, rule),
                    group: Some(ledger.name.clone()),
                    of: Some((t.amount, ledger.data.currency.clone())),
                    late: date <= today,
                });
            }
        }
    }
    out.sort_by(|a, b| a.date.cmp(&b.date).then_with(|| a.name.cmp(&b.name)));
    out
}

/// Every expense of every group where I owe something, and under a group's gain rule every gain I
/// share in, as a negative share: the money came back. Transfers settle debts, so they are no share.
pub fn share_rows(ledgers: &[GroupLedger], uncounted: &Uncounted, currency: &str, fx: Option<&CachedFx>) -> Vec<ShareRow> {
    let mut out = Vec::new();
    for ledger in ledgers {
        let Some(me) = ledger.me else { continue };
        let debts = my_debt_by_expense(&ledger.data.payments, me);
        for row in &ledger.data.expenses {
            let id = row.expense.id;
            let sign = match row.expense.expense_type {
                ExpenseType::Expense => 1.0,
                ExpenseType::Gain if ledger.data.reversed_gains.contains(&id) => -1.0,
                _ => continue,
            };
            let Some(share) = debts.get(&id).copied().filter(|s| *s > 0.0).map(|s| sign * s) else { continue };
            let by_me = ledger.data.payers_by_expense.get(&id).is_some_and(|p| p[..] == [me]);
            out.push(ShareRow {
                row: row.clone(),
                project_id: ledger.project_id,
                group: ledger.name.clone(),
                currency: ledger.data.currency.clone(),
                share,
                converted: convert(share, &row.expense, row.date, &ledger.data.currency, currency, fx),
                payer: (!by_me).then(|| ledger.data.payor_label(id)),
                counted: uncounted.counts_in(ledger.project_id, row.date),
            });
        }
    }
    out
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MonthTotals {
    pub personal: f64,
    pub groups: f64,
    pub income: f64,
    /// Counted shares left out of `groups` for want of a rate.
    pub unconverted: usize,
    /// The part of `personal` left out of the budget (E1).
    pub off_budget: f64,
}

impl MonthTotals {
    pub fn spent(&self) -> f64 {
        self.personal + self.groups
    }

    /// What the budget measures: the month's spending but for "Hors budget".
    pub fn in_budget(&self) -> f64 {
        self.spent() - self.off_budget
    }

    pub fn balance(&self) -> f64 {
        self.income - self.spent()
    }
}

pub fn month_totals(own: &[RowExpense], shares: &[ShareRow], month: Date, start: u32) -> MonthTotals {
    let mut totals = MonthTotals::default();
    for r in own.iter().filter(|r| in_month(r.date, month, start)) {
        match r.expense.expense_type {
            ExpenseType::Expense => {
                totals.personal += r.expense.amount;
                if r.expense.off_budget {
                    totals.off_budget += r.expense.amount;
                }
            }
            ExpenseType::Gain => totals.income += r.expense.amount,
            ExpenseType::Transfer => {}
        }
    }
    for s in shares.iter().filter(|s| s.counted && in_month(s.row.date, month, start)) {
        match s.converted {
            Some(amount) => totals.groups += amount,
            None => totals.unconverted += 1,
        }
    }
    totals
}

/// The month a home screen widget shows (backlog 50.1): own spending and group
/// shares, with every ceiling taken together as `(limit, spent)`. From this device's cache alone:
/// `None` until the personal project has been opened here once.
#[derive(Clone, Debug, PartialEq)]
pub struct PersonalMonth {
    pub month: Date,
    pub totals: MonthTotals,
    pub budget: Option<(f64, f64)>,
    /// Parent categories by what went into them, biggest first: the built-in id, its rename if any.
    pub categories: Vec<(&'static str, Option<String>, f64)>,
}

pub fn personal_month(
    state: &LocalStorageState,
    personal: Uuid,
    ledgers: &[GroupLedger],
    uncounted: &Uncounted,
    fx: Option<&CachedFx>,
    today: Date,
) -> Option<PersonalMonth> {
    let p = state.projects.iter().find(|p| p.project_id == personal)?;
    let key = key_of(p)?;
    let data = project_data::build(
        Some(key),
        Some(&LiveData {
            project_id: personal,
            project: p.cached_project.clone(),
            users: p.cached_users.clone().unwrap_or_default(),
            expenses: p.cached_expenses.clone()?,
            payments: p.cached_payments.clone().unwrap_or_default(),
            version: None,
        }),
        Some(personal),
    );
    let start = data.month_start;
    let month = month_of(today, start);
    let mut shares = share_rows(ledgers, uncounted, &data.currency, fx);
    shares.retain(|s| s.project_id != personal);
    let spent = crate::expenses::helpers::budgets::spent_by_category(&data.expenses, &shares, month, start);
    let lines = crate::expenses::helpers::budgets::budget_lines(&data.budgets, &data.budgets_custom, &data.categories, &spent);
    // A custom category's spending also counts for its parent, so a ceiling under a parent that has
    // its own is already inside the parent's.
    let counted: Vec<_> = lines
        .iter()
        .filter(|l| !(l.category.is_custom() && lines.iter().any(|p| !p.category.is_custom() && p.category.id == l.category.parent)))
        .collect();
    let totals = month_totals(&data.expenses, &shares, month, start);
    let budget = match shared::budget_total_in(&data.budget_totals, month) {
        Some(total) => Some((total, totals.in_budget())),
        None => (!counted.is_empty()).then(|| (counted.iter().map(|l| l.limit).sum(), counted.iter().map(|l| l.spent).sum())),
    };
    let mut categories: Vec<(&'static str, Option<String>, f64)> = crate::categories::CHART_CATEGORIES
        .iter()
        .filter_map(|id| spent.get(*id).filter(|amount| **amount > 0.0).map(|amount| (*id, data.categories.shown_builtin(id).name, *amount)))
        .collect();
    categories.sort_by(|a, b| b.2.total_cmp(&a.2));
    Some(PersonalMonth { month, totals, budget, categories })
}

/// What a list of results adds up to: own expenses, and counted shares in the personal currency.
pub fn results_total(rows: &[&RowExpense], shares: &HashMap<ExpenseId, &ShareRow>, own_amount: impl Fn(&RowExpense) -> f64) -> f64 {
    rows.iter()
        .map(|r| match shares.get(&r.expense.id) {
            Some(s) => s.converted.filter(|_| s.counted).unwrap_or(0.0),
            None if r.expense.expense_type == ExpenseType::Expense => own_amount(r),
            None => 0.0,
        })
        .sum()
}

/// Every project in `ids` in one request, written back to the cache so the next call claims those
/// versions and is answered "unchanged". Also returns the state the claims were made from: an
/// "unchanged" answer means its cached rows, which a full web quota may since have dropped.
pub async fn sync_all(ids: Vec<Uuid>) -> Result<(LocalStorageState, Vec<ProjectSync>), ServerFnError> {
    let before = read_from_ls();
    if ids.is_empty() {
        return Ok((before, vec![]));
    }
    let projects = ids
        .into_iter()
        .map(|id| KnownProject {
            id,
            known_version: before.projects.iter().find(|p| p.project_id == id).map_or(NO_CACHED_VERSION, known_version),
            token: crate::common::project_token::tokens(&[id]).pop().flatten(),
            list_since: None,
        })
        .collect();
    let request = BatchSync { projects };
    let mut asked = crate::manifest_read::pins(&before);
    let syncs = match sync_projects(Json(request.clone())).await {
        Err(e) if is_rate_limited(&e) => {
            sleep(RATE_LIMIT_RETRY_MS).await;
            asked = crate::manifest_read::pins(&read_from_ls());
            sync_projects(Json(request.clone())).await?
        }
        result => result?,
    };
    let now = shared::time::DateTime::now_utc().unix_secs();
    let taken = take_batch(&before, &asked, &request, syncs, |again| sync_projects(Json(again)), now).await;
    if taken.unsaved {
        crate::common::local_storage::report_unsaved();
    }
    Ok((before, taken.synced?))
}

/// The batch's answers once judged against the store. `unsaved`: a pin did not reach the store, so
/// nothing was taken (SPEC 15.10.7 "When a pin is written").
pub struct BatchTaken {
    pub synced: Result<Vec<ProjectSync>, ServerFnError>,
    pub unsaved: bool,
}

/// `syncs`, the answers to `request` made from the state `before` under the pins `asked`,
/// judged and written back, `again`
/// the request with no known version for every project whose list was refused or whose held rows
/// were unchecked.
pub async fn take_batch<Fut: std::future::Future<Output = Result<Vec<ProjectSync>, ServerFnError>>>(before: &LocalStorageState, asked: &[crate::manifest_read::BatchAsked], request: &BatchSync, mut syncs: Vec<ProjectSync>, again: impl FnOnce(BatchSync) -> Fut, now: i64) -> BatchTaken {
    let unsaved = || BatchTaken { synced: Err(crate::server_fault::fault_error()), unsaved: true };
    let mut state = read_from_ls();
    let mut stored = crate::manifest_read::pins(&state);
    let on_disk = crate::manifest_read::recorded(&state);
    let mut reads: Vec<Option<crate::manifest_read::Read>> = syncs.iter().map(|sync| crate::manifest_read::judge_in(&mut state, before, asked, sync, false, now)).collect();
    let asked_again: Vec<KnownProject> = request
        .projects
        .iter()
        .filter(|known| syncs.iter().zip(&reads).any(|(sync, read)| sync.project.as_ref().is_some_and(|p| p.id == known.id) && read.as_ref().is_some_and(|r| r.outcome == crate::manifest_read::Outcome::AskWhole)))
        .map(|known| KnownProject { list_since: None, known_version: NO_CACHED_VERSION, ..known.clone() })
        .collect();
    if !asked_again.is_empty() {
        let landed = write_to_ls(&state);
        if !landed && crate::manifest_read::pins(&state) != stored {
            return unsaved();
        }
        let lost = if landed { vec![] } else { on_disk };
        let judged = crate::manifest_read::pins(&state);
        let answers = again(BatchSync { projects: asked_again }).await;
        state = read_from_ls();
        stored = crate::manifest_read::pins(&state);
        crate::manifest_read::judge_moved(&mut state, before, asked, &judged, &syncs, &mut reads, &lost, now);
        let answers = match answers {
            Ok(answers) => answers,
            Err(e) => {
                if !landed {
                    write_to_ls(&state);
                }
                return BatchTaken { synced: Err(e), unsaved: false };
            }
        };
        for answer in answers {
            let Some(at) = syncs.iter().position(|s| s.project.as_ref().is_some_and(|p| answer.project.as_ref().is_some_and(|a| a.id == p.id))) else { continue };
            let Some(read) = crate::manifest_read::judge_in(&mut state, before, &judged, &answer, true, now) else { continue };
            reads[at] = Some(read);
            syncs[at] = answer;
        }
    }
    let mut kept = Vec::with_capacity(syncs.len());
    let mut checked = vec![];
    for (sync, read) in syncs.into_iter().zip(reads) {
        let (shown, taken) = take_answer(&mut state, sync, read, &request.projects);
        kept.extend(shown);
        checked.extend(taken);
    }
    let landed = write_to_ls(&state);
    if !landed && crate::manifest_read::pins(&state) != stored {
        return unsaved();
    }
    if landed {
        checked.into_iter().for_each(|(rows, record)| crate::manifest_rows::keep(&rows, record, crate::manifest_rows::By::Batch));
    }
    BatchTaken { synced: Ok(kept), unsaved: false }
}

/// The rows a batch answer took, with the record stamped beside the pin in the batch's one write and
/// kept once it lands.
pub type TakenRows = (crate::manifest_rows::Rows, Option<crate::manifest_rows::RowsChecked>);

/// One answer of the batch, judged as `read`, on the state the batch writes once: the answer shown,
/// the cached rows for one whose read takes none, and the rows taken (backlog 0.862).
pub fn take_answer(state: &mut LocalStorageState, mut sync: ProjectSync, read: Option<crate::manifest_read::Read>, claimed: &[KnownProject]) -> (Option<ProjectSync>, Option<TakenRows>) {
    let pinned = sync.project.as_ref().is_some_and(|p| state.projects.iter().any(|e| e.project_id == p.id && e.manifest_pin.is_some()));
    if read.as_ref().is_some_and(|read| !read.takes_rows(pinned)) {
        return (crate::manifest_read::held_sync(state, &sync), None);
    }
    let rows = read.and_then(|read| read.rows);
    if let Some(rows) = &rows {
        crate::manifest_rows::blank(rows, &mut sync);
    }
    crate::common::claim_tags::absorb(state, &mut sync);
    let mut taken = None;
    if still_claims(state, &sync, claimed) {
        cache_sync(state, &sync);
        if let Some(rows) = rows {
            let record = rows.checked_and_stamped(&sync, state.projects.iter_mut().find(|p| p.project_id == rows.manifest.project));
            taken = Some((rows, record));
        }
    }
    (Some(sync), taken)
}

/// The cache still claims what the request claimed. One written while the request was out, such
/// as the import's own (docs/plans/stale-sync.md I4), is newer than this answer.
fn still_claims(state: &LocalStorageState, sync: &ProjectSync, claimed: &[KnownProject]) -> bool {
    let Some(id) = sync.project.as_ref().map(|p| p.id) else { return false };
    let held = state.projects.iter().find(|p| p.project_id == id).map_or(NO_CACHED_VERSION, known_version);
    claimed.iter().any(|k| k.id == id && k.known_version == held)
}

pub(crate) fn cache_sync(state: &mut LocalStorageState, sync: &ProjectSync) {
    let Some(project) = sync.project.clone() else { return };
    let id = project.id;
    let Some(entry) = state.projects.iter_mut().find(|p| p.project_id == id) else { return };
    let users = sync.users.clone().or_else(|| entry.cached_users.clone()).unwrap_or_default();
    match (sync.expenses.clone(), sync.payments.clone()) {
        (Some(expenses), Some(payments)) => {
            set_project_cache(state, id, project, users, expenses, payments, Some(sync.data_version))
        }
        _ => {
            entry.cached_project = Some(project);
            entry.cached_users = Some(users);
        }
    }
}

/// Every other project this device holds a key for, in one request, or none when the last one is
/// this recent. Offline, a group falls back to its cached rows. With the rules to keep when it synced.
pub async fn load_ledgers(personal: Uuid, account: Option<Uuid>) -> (Vec<GroupLedger>, Option<SyncedRules>) {
    let kept = recent::reuse(&LAST_RULES, account).and_then(|kept| with_kept_rules(&read_from_ls(), &kept, personal));
    if let Some(ledgers) = kept {
        return (ledgers, None);
    }
    let since = recent::since();
    match sync_all(ledger_ids(&read_from_ls())).await {
        Ok((before, syncs)) => {
            let ledgers = synced_ledgers(&before, &syncs, personal);
            let rules = synced_rules(since, &ledgers);
            (ledgers, Some(rules))
        }
        Err(_) => (cached_ledgers(&read_from_ls(), personal), None),
    }
}

/// The rules one group was synced with, and what its cache held then.
#[derive(Clone, Debug, PartialEq)]
pub struct KeptRules {
    project_id: Uuid,
    cached: (Option<[u8; 32]>, Option<i64>),
    rules: Option<Vec<DecryptedRule>>,
}

thread_local! {
    static LAST_RULES: std::cell::RefCell<Option<recent::Recent<Vec<KeptRules>>>> = const { std::cell::RefCell::new(None) };
}

/// What a sync of every group leaves to keep: only the rules, which this device's cache does not
/// hold, beside what the cache held then. The rows are read from the cache again, so a write made
/// since shows at once.
#[derive(Clone)]
pub struct SyncedRules {
    since: recent::Since,
    rules: Vec<KeptRules>,
}

pub fn synced_rules(since: recent::Since, ledgers: &[GroupLedger]) -> SyncedRules {
    SyncedRules { since, rules: rules_of(&read_from_ls(), ledgers) }
}

/// Kept for the account the session answers, which may come after the sync (backlog 32.60, 32.61).
pub fn keep_rules(account: Uuid, synced: SyncedRules) {
    forget_parked_rules();
    recent::keep(&LAST_RULES, account, synced.since, synced.rules);
}

thread_local! {
    static PARKED_RULES: std::cell::RefCell<Option<SyncedRules>> = const { std::cell::RefCell::new(None) };
}

/// Synced before `me()` answered: held outside the page that synced them (backlog 32.66), so leaving
/// it before the answer keeps them.
pub fn park_rules(synced: SyncedRules) {
    if recent::reuses() {
        PARKED_RULES.set(Some(synced));
    }
}

pub fn forget_parked_rules() {
    PARKED_RULES.take();
}

/// At the app root: the park is kept for the account `me()` answers, dropped if it answers none or an
/// account arrives another way first.
pub fn use_parked_rules_claim(answered: Signal<crate::common::MeAnswered>, auth: Signal<Option<shared::Account>>) {
    use_effect(move || {
        let account = auth.read().as_ref().map(|a| a.id);
        match (answered().0, account) {
            (true, Some(account)) => {
                if let Some(rules) = PARKED_RULES.take() {
                    keep_rules(account, rules);
                }
            }
            (true, None) | (false, Some(_)) => forget_parked_rules(),
            (false, None) => {}
        }
    });
}

fn cached_at(state: &LocalStorageState, id: Uuid) -> (Option<[u8; 32]>, Option<i64>) {
    state
        .projects
        .iter()
        .find(|p| p.project_id == id && !p.key_rotated)
        .map_or((None, None), |p| (key_of(p), p.cached_data_version))
}

fn rules_of(state: &LocalStorageState, ledgers: &[GroupLedger]) -> Vec<KeptRules> {
    ledgers
        .iter()
        .map(|l| KeptRules { project_id: l.project_id, cached: cached_at(state, l.project_id), rules: l.rules.clone() })
        .collect()
}

/// This device's cache with the kept rules, or `None` when a group came, left, changed key or moved
/// to another version since.
fn with_kept_rules(state: &LocalStorageState, kept: &[KeptRules], personal: Uuid) -> Option<Vec<GroupLedger>> {
    let mut ledgers = cached_ledgers(state, personal);
    let others = |id: &Uuid| *id != personal;
    let held: HashSet<Uuid> = state.projects.iter().filter(|p| key_of(p).is_some()).map(|p| p.project_id).filter(others).collect();
    let known: HashSet<Uuid> = kept.iter().map(|k| k.project_id).filter(others).collect();
    if held != known || ledgers.len() != known.len() {
        return None;
    }
    for ledger in &mut ledgers {
        let kept = kept.iter().find(|k| k.project_id == ledger.project_id)?;
        if kept.cached.1.is_none() || kept.cached != cached_at(state, ledger.project_id) {
            return None;
        }
        ledger.rules = kept.rules.clone();
    }
    Some(ledgers)
}

fn ledger_ids(state: &LocalStorageState) -> Vec<Uuid> {
    state.projects.iter().map(|p| p.project_id).collect()
}

/// The groups as `sync_all` answered them, each falling back to `state`'s cache where the server
/// sent no rows or no longer has the project. A project whose key changed falls back to nothing:
/// its cache is what a removed member must no longer see (D14).
pub fn synced_ledgers(state: &LocalStorageState, syncs: &[ProjectSync], personal: Uuid) -> Vec<GroupLedger> {
    let ledgers = state
        .projects
        .iter()
        .filter(|p| p.project_id != personal && !syncs.iter().any(|s| s.rotated == Some(p.project_id)))
        .filter_map(|p| match syncs.iter().find(|s| s.project.as_ref().is_some_and(|d| d.id == p.project_id)) {
            Some(sync) => ledger_of(
                p,
                sync.project.clone(),
                sync.users.clone().or_else(|| p.cached_users.clone()),
                synced_rows(sync.clone(), p),
                sync.recurring.as_deref(),
            ),
            None => ledger_of(p, p.cached_project.clone(), p.cached_users.clone(), cached_rows(p), None),
        })
        .collect();
    sorted(ledgers)
}

/// The same groups from this device's cache alone, for a first render before the sync answers.
pub fn cached_ledgers(state: &LocalStorageState, personal: Uuid) -> Vec<GroupLedger> {
    let ledgers = state
        .projects
        .iter()
        .filter(|p| p.project_id != personal)
        .filter_map(|p| ledger_of(p, p.cached_project.clone(), p.cached_users.clone(), cached_rows(p), None))
        .collect();
    sorted(ledgers)
}

fn cached_rows(p: &LocalStorageProject) -> Option<(Vec<Expense>, Vec<Payment>)> {
    p.cached_expenses.clone().zip(p.cached_payments.clone())
}

fn sorted(mut ledgers: Vec<GroupLedger>) -> Vec<GroupLedger> {
    ledgers.sort_by_key(|l| l.name.to_lowercase());
    ledgers
}

fn ledger_of(
    p: &LocalStorageProject,
    project: Option<ProjectDto>,
    users: Option<Vec<User>>,
    rows: Option<(Vec<Expense>, Vec<Payment>)>,
    rules: Option<&[shared::RecurringExpense]>,
) -> Option<GroupLedger> {
    let key = key_of(p)?;
    let (project, (expenses, payments)) = (project?, rows?);
    let payload = decrypt_json::<ProjectPayload>(&key, &project.payload).ok()?;
    let data = project_data::build(
        Some(key),
        Some(&LiveData {
            project_id: p.project_id,
            project: Some(project),
            users: users.unwrap_or_default(),
            expenses,
            payments,
            version: None,
        }),
        None,
    );
    Some(GroupLedger {
        project_id: p.project_id,
        emoji: payload.emoji(),
        name: payload.name,
        me: p.user_id.map(|id| data.directory.participant(id)),
        members: pickable_users(Some(&key), &data.users, &[]).len(),
        data,
        rules: rules.map(|r| decrypt_rules(&key, r)),
    })
}

#[cfg(any(test, fuzzing))]
#[allow(clippy::too_many_arguments)]
pub(crate) fn exercise_hostile(
    group: Vec<Expense>,
    payments: Vec<Payment>,
    users: Vec<User>,
    own: Vec<Expense>,
    me: Option<i32>,
    budgets: shared::Budgets,
    rates: HashMap<String, f64>,
    project: ProjectPayload,
) {
    use crate::common::test_fixtures::{make_project, TEST_KEY};
    use crate::crypto::encrypt_json;
    use crate::expenses::helpers::budgets::{average_by_category, budget_lines, crossed, spent_by_category};

    let k = TEST_KEY;
    let (group_id, personal) = (Uuid::from_u128(1), Uuid::from_u128(2));
    let group_project = ProjectDto {
        payload: encrypt_json(&k, &ProjectPayload { currency: "USD".into(), ..project.clone() }).unwrap(),
        ..make_project(&k, group_id, "g", "USD")
    };
    let group_data = project_data::build(
        Some(k),
        Some(&LiveData { project_id: group_id, project: Some(group_project), users, expenses: group, payments, version: None }),
        None,
    );
    let mut payload = project;
    payload.set_budgets(&budgets);
    let project = ProjectDto { payload: encrypt_json(&k, &payload).unwrap(), ..make_project(&k, personal, "", "") };
    let personal_data = project_data::build(
        Some(k),
        Some(&LiveData { project_id: personal, project: Some(project), users: vec![], expenses: own, payments: vec![], version: None }),
        Some(personal),
    );
    let me = me.map(|id| group_data.directory.participant(id));
    let ledgers = [GroupLedger { project_id: group_id, name: "g".into(), emoji: None, me, members: 2, data: group_data, rules: None }];
    let fx = CachedFx { day: "2026-11-01".into(), base: "EUR".into(), rates, fetched_at: 0, ..Default::default() };
    let shares = share_rows(&ledgers, &Uncounted::default(), "EUR", Some(&fx));
    let month = first_of_month(Date::from_ymd_opt(2026, 11, 1).unwrap());
    let totals = month_totals(&personal_data.expenses, &shares, month, 1);
    assert!(totals.spent().is_finite() && totals.balance().is_finite());
    let spent = spent_by_category(&personal_data.expenses, &shares, month, 1);
    let _ = average_by_category(&personal_data.expenses, &shares, month, 1);
    for line in budget_lines(&personal_data.budgets, &personal_data.budgets_custom, &personal_data.categories, &spent) {
        let _ = (line.meter(), crossed(line.spent, 1.0, line.limit));
    }
    let _ = crate::expenses::budget_panel::sheet_categories(&spent, &personal_data.categories);
    let by_id: HashMap<ExpenseId, &ShareRow> = shares.iter().map(|s| (s.row.expense.id, s)).collect();
    let rows: Vec<&RowExpense> = personal_data.expenses.iter().collect();
    assert!(results_total(&rows, &by_id, |r| r.expense.amount).is_finite());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_fixtures::{make_expense, make_payment, make_project, make_user, test_key};

    fn day(s: &str) -> Date {
        Date::parse_ymd(s).unwrap()
    }

    fn ledger(name: &str, currency: &str, me: Option<i32>, expenses: Vec<Expense>, payments: Vec<Payment>) -> GroupLedger {
        ledger_in(Uuid::new_v4(), name, currency, me, expenses, payments)
    }

    fn ledger_in(project_id: Uuid, name: &str, currency: &str, me: Option<i32>, expenses: Vec<Expense>, payments: Vec<Payment>) -> GroupLedger {
        let k = test_key();
        let data = project_data::build(
            Some(k),
            Some(&LiveData {
                project_id,
                project: Some(make_project(&k, project_id, name, currency)),
                users: vec![make_user(&k, 7, "Moi"), make_user(&k, 8, "Clara")],
                expenses,
                payments,
                version: None,
            }),
            None,
        );
        GroupLedger { project_id, name: name.to_string(), emoji: None, me: me.map(ParticipantId::from_row), members: 2, data, rules: None }
    }

    /// Clara paid 128 for a dinner, my share 32; I paid 20 for a taxi, my share 10; a transfer owes
    /// nothing.
    fn corsica(me: Option<i32>) -> GroupLedger {
        let (expenses, payments) = corsica_rows();
        ledger("Corsica", "EUR", me, expenses, payments)
    }

    fn corsica_rows() -> (Vec<Expense>, Vec<Payment>) {
        let k = test_key();
        (
            vec![
                make_expense(&k, 1, "Dîner", 128.0, ExpenseType::Expense, "2026-10-11"),
                make_expense(&k, 2, "Taxi", 20.0, ExpenseType::Expense, "2026-09-30"),
                make_expense(&k, 3, "Remboursement", 50.0, ExpenseType::Transfer, "2026-10-11"),
            ],
            vec![
                make_payment(&k, 1, 1, 8, false, 128.0),
                make_payment(&k, 2, 1, 7, true, 32.0),
                make_payment(&k, 3, 1, 8, true, 96.0),
                make_payment(&k, 4, 2, 7, false, 20.0),
                make_payment(&k, 5, 2, 7, true, 10.0),
                make_payment(&k, 6, 2, 8, true, 10.0),
                make_payment(&k, 7, 3, 8, false, 50.0),
                make_payment(&k, 8, 3, 7, true, 50.0),
            ],
        )
    }

    /// Clara received 30 that was all mine: under the gain rule it comes off what I spent.
    #[test]
    fn my_share_of_a_refund_a_member_received_lowers_what_i_spent() {
        let k = test_key();
        let (mut expenses, mut payments) = corsica_rows();
        expenses.push(make_expense(&k, 4, "Cagnotte", 30.0, ExpenseType::Gain, "2026-10-11"));
        payments.extend([make_payment(&k, 9, 4, 8, false, 30.0), make_payment(&k, 10, 4, 7, true, 30.0)]);
        let group = ledger_in(Uuid::new_v4(), "Corsica", "EUR", Some(7), expenses, payments);
        let rows = share_rows(std::slice::from_ref(&group), &Uncounted::default(), "EUR", None);
        let got: Vec<(i32, f64)> = rows.iter().map(|s| (s.row.expense.id.legacy_row().unwrap(), s.share)).collect();
        assert_eq!(got, vec![(1, 32.0), (2, 10.0), (4, -30.0)]);
        assert_eq!(month_totals(&[], &rows, day("2026-10-01"), 1).groups, 2.0);
        let by_category = crate::expenses::helpers::budgets::spent_by_category(&[], &rows, day("2026-10-01"), 1);
        assert_eq!(by_category.values().sum::<f64>(), 2.0);
    }

    #[test]
    fn my_share_of_each_group_expense_and_nothing_else() {
        let rows = share_rows(&[corsica(Some(7))], &Uncounted::default(), "EUR", None);
        let got: Vec<(i32, f64, Option<String>)> = rows.iter().map(|s| (s.row.expense.id.legacy_row().unwrap(), s.share, s.payer.clone())).collect();
        assert_eq!(got, vec![(1, 32.0, Some("Clara".to_string())), (2, 10.0, None)]);
        assert!(rows.iter().all(|s| s.counted && s.converted == Some(s.share)));
    }

    #[test]
    fn no_identity_there_no_share() {
        assert!(share_rows(&[corsica(None)], &Uncounted::default(), "EUR", None).is_empty());
    }

    #[test]
    fn a_switched_off_group_is_listed_but_not_counted() {
        let group = corsica(Some(7));
        let rows = share_rows(std::slice::from_ref(&group), &Uncounted::from([group.project_id]), "EUR", None);
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().all(|s| !s.counted));
        assert_eq!(month_totals(&[], &rows, day("2026-10-01"), 1), MonthTotals::default());
    }

    #[test]
    fn a_group_switched_off_in_december_still_counts_in_october() {
        let group = corsica(Some(7));
        let rows = share_rows(std::slice::from_ref(&group), &Uncounted::off_since(group.project_id, day("2026-12-03")), "EUR", None);
        assert!(rows.iter().all(|s| s.counted));
        assert_ne!(month_totals(&[], &rows, day("2026-10-01"), 1), MonthTotals::default());
    }

    /// E1: the laptop stays in "Vous avez dépensé" and leaves the budget, its ceiling included.
    #[test]
    fn an_expense_out_of_the_budget_counts_in_the_month_and_not_in_the_budget() {
        let k = test_key();
        let mut own: Vec<RowExpense> = [
            make_expense(&k, 20, "Courses", 46.0, ExpenseType::Expense, "2026-10-11"),
            make_expense(&k, 23, "Ordinateur", 1299.0, ExpenseType::Expense, "2026-10-12"),
        ]
        .iter()
        .map(|e| RowExpense::from(crate::decrypted::decrypt_expense(&k, &crate::ids::Directory::build(), e).unwrap()))
        .collect();
        own[1].expense.off_budget = true;
        let totals = month_totals(&own, &[], day("2026-10-01"), 1);
        assert_eq!(totals.spent(), 1345.0);
        assert_eq!(totals.in_budget(), 46.0);
        let spent = crate::expenses::helpers::budgets::spent_by_category(&own, &[], day("2026-10-01"), 1);
        assert_eq!(spent.values().sum::<f64>(), 46.0);
    }

    #[test]
    fn the_month_adds_own_expenses_counted_shares_and_income() {
        let k = test_key();
        let own: Vec<RowExpense> = [
            make_expense(&k, 20, "Courses", 46.30, ExpenseType::Expense, "2026-10-11"),
            make_expense(&k, 21, "Salaire", 2400.0, ExpenseType::Gain, "2026-10-10"),
            make_expense(&k, 22, "Loyer", 800.0, ExpenseType::Expense, "2026-09-01"),
        ]
        .iter()
        .map(|e| RowExpense::from(crate::decrypted::decrypt_expense(&k, &crate::ids::Directory::build(), e).unwrap()))
        .collect();
        let shares = share_rows(&[corsica(Some(7))], &Uncounted::default(), "EUR", None);
        let totals = month_totals(&own, &shares, day("2026-10-01"), 1);
        assert!((totals.personal - 46.30).abs() < 1e-9);
        assert_eq!(totals.groups, 32.0);
        assert_eq!(totals.income, 2400.0);
        assert!((totals.balance() - (2400.0 - 78.30)).abs() < 1e-9);
        assert_eq!(month_totals(&own, &shares, day("2026-09-01"), 1).spent(), 810.0);
    }

    #[test]
    fn the_home_card_adds_up_the_month_from_the_cache_whatever_the_ceilings() {
        use crate::crypto::{encrypt_json, key_to_fragment};
        let k = test_key();
        let category_of = |e: &Expense| RowExpense::from(crate::decrypted::decrypt_expense(&k, &crate::ids::Directory::build(), e).unwrap()).category;
        let courses = make_expense(&k, 20, "Courses", 46.30, ExpenseType::Expense, "2026-10-11");
        let personal_id = Uuid::new_v4();
        let mut personal = make_project(&k, personal_id, "Mes dépenses", "EUR");
        let mut payload: ProjectPayload = decrypt_json(&k, &personal.payload).unwrap();
        payload.extra.insert("kind".into(), "personal".into());
        payload.set_budgets(&shared::Budgets {
            monthly: [(category_of(&courses).id, 100.0)].into_iter().collect(),
            alert: true,
        });
        personal.payload = encrypt_json(&k, &payload).unwrap();
        let mine = LocalStorageProject {
            project_id: personal_id,
            encryption_key: Some(key_to_fragment(&k)),
            cached_project: Some(personal),
            cached_expenses: Some(vec![
                courses.clone(),
                make_expense(&k, 21, "Salaire", 2400.0, ExpenseType::Gain, "2026-10-10"),
            ]),
            ..Default::default()
        };
        let group = corsica(Some(7));
        let group_id = Uuid::new_v4();
        let dinner = make_expense(&k, 1, "Dîner", 128.0, ExpenseType::Expense, "2026-10-11");
        let trip = LocalStorageProject {
            project_id: group_id,
            encryption_key: Some(key_to_fragment(&k)),
            user_id: Some(7),
            cached_project: Some(make_project(&k, group_id, "Corsica", "EUR")),
            cached_users: Some(group.data.users.clone()),
            cached_expenses: Some(vec![dinner.clone()]),
            cached_payments: Some(vec![
                make_payment(&k, 1, 1, 8, false, 128.0),
                make_payment(&k, 2, 1, 7, true, 32.0),
                make_payment(&k, 3, 1, 8, true, 96.0),
            ]),
            ..Default::default()
        };
        let state = LocalStorageState { projects: vec![mine.clone(), trip], ..Default::default() };
        let today = day("2026-10-12");

        let month = personal_month(&state, personal_id, &cached_ledgers(&state, personal_id), &Uncounted::default(), None, today).unwrap();
        assert!((month.totals.spent() - 78.30).abs() < 1e-9);

        let mut want: Vec<(&str, f64)> = Vec::new();
        for (parent, amount) in [(category_of(&courses).parent, 46.30), (category_of(&dinner).parent, 32.0)] {
            match want.iter_mut().find(|(p, _)| *p == parent) {
                Some((_, total)) => *total += amount,
                None => want.push((parent, amount)),
            }
        }
        want.sort_by(|a, b| b.1.total_cmp(&a.1));
        assert_eq!(month.categories.len(), want.len());
        for ((id, rename, amount), (want_id, want_amount)) in month.categories.iter().zip(&want) {
            assert_eq!((id, rename), (want_id, &None));
            assert!((amount - want_amount).abs() < 1e-9, "{id}: {amount}");
        }

        let uncounted = personal_month(&state, personal_id, &cached_ledgers(&state, personal_id), &Uncounted::from([group_id]), None, today).unwrap();
        assert!((uncounted.totals.spent() - 46.30).abs() < 1e-9);

        let unopened = LocalStorageProject { cached_expenses: None, ..mine };
        let state = LocalStorageState { projects: vec![unopened], ..Default::default() };
        assert_eq!(personal_month(&state, personal_id, &cached_ledgers(&state, personal_id), &Uncounted::default(), None, today), None);
    }

    /// Plan personal-tracker-next.md B3: the budget for the month wins over the ceilings inside it.
    #[test]
    fn the_budget_for_the_month_wins_over_the_ceilings() {
        use crate::crypto::{encrypt_json, key_to_fragment};
        let k = test_key();
        let personal_id = Uuid::new_v4();
        let courses = make_expense(&k, 20, "Courses", 46.30, ExpenseType::Expense, "2026-10-11");
        let category = RowExpense::from(crate::decrypted::decrypt_expense(&k, &crate::ids::Directory::build(), &courses).unwrap()).category.id;
        let project = make_project(&k, personal_id, "Mes dépenses", "EUR");
        let mut payload: ProjectPayload = decrypt_json(&k, &project.payload).unwrap();
        payload.set_budgets(&shared::Budgets { monthly: [(category, 100.0)].into_iter().collect(), alert: true });
        let budget = |payload: &ProjectPayload| {
            let held = LocalStorageProject {
                project_id: personal_id,
                encryption_key: Some(key_to_fragment(&k)),
                cached_project: Some(shared::ProjectDto { payload: encrypt_json(&k, payload).unwrap(), ..project.clone() }),
                cached_expenses: Some(vec![courses.clone()]),
                ..Default::default()
            };
            let state = LocalStorageState { projects: vec![held], ..Default::default() };
            personal_month(&state, personal_id, &[], &Uncounted::default(), None, day("2026-10-12")).unwrap().budget
        };

        assert_eq!(budget(&payload), Some((100.0, 46.30)));
        payload.set_budget_total(day("2026-10-01"), Some(1200.0));
        assert_eq!(budget(&payload), Some((1200.0, 46.30)));
        payload.set_budget_total(day("2026-11-01"), None);
        assert_eq!(budget(&payload), Some((1200.0, 46.30)), "ended from next month, October keeps it");
    }

    /// Plan personal-tracker-next.md §3.4: the batch the projects page sends, so no request names the
    /// personal project by leaving it out.
    #[test]
    fn the_personal_page_asks_for_every_project_the_personal_one_included() {
        let personal = Uuid::from_u128(1);
        let held = |id| LocalStorageProject { project_id: id, ..Default::default() };
        let state = LocalStorageState { projects: vec![held(Uuid::from_u128(2)), held(personal)], ..Default::default() };

        assert_eq!(ledger_ids(&state), vec![Uuid::from_u128(2), personal]);
    }

    #[test]
    fn a_counted_group_this_device_could_not_read_is_named_and_an_uncounted_one_is_not() {
        let personal = Uuid::from_u128(1);
        let read = corsica(Some(7));
        let (unread, uncounted) = (Uuid::from_u128(3), Uuid::from_u128(4));
        let held = |id| LocalStorageProject { project_id: id, ..Default::default() };
        let state = LocalStorageState { projects: vec![held(personal), held(read.project_id), held(unread), held(uncounted)], ..Default::default() };
        let skipped = Uncounted::from([uncounted]);

        assert_eq!(groups_read(&state, std::slice::from_ref(&read), personal, &skipped), Some((1, 2)));
        let all = LocalStorageState { projects: vec![held(personal), held(read.project_id)], ..Default::default() };
        assert_eq!(groups_read(&all, &[read], personal, &skipped), None);
    }

    fn rule(name: &str, amount: f64, debtors: Vec<(i32, f64)>, anchor: &str, next: u32) -> DecryptedRule {
        use crate::recurring::model::{Ends, Freq, RecurringPayload, Rule, Side, Template};
        DecryptedRule {
            id: Uuid::new_v4(),
            version: 1,
            iv: String::new(),
            author_id: Some(7),
            created_at: Default::default(),
            payload: RecurringPayload {
                template: Template {
                    name: name.into(),
                    expense_type: "expense".into(),
                    category: None,
                    amount,
                    payers: Side { exact: true, entries: vec![(8, amount)] },
                    debtors: Side { exact: false, entries: debtors },
                    source_currency: None,
                    source_amount: None,
                    rate: None,
                    rate_ack: None,
                    variable: false,
                    extra: Default::default(),
                },
                rule: Rule { freq: Freq::Weekly, interval: 1, anchor: day(anchor), ends: Ends::Never },
                next,
                paused: false,
                seed: Uuid::new_v4(),
                author_id: None,
                extra: Default::default(),
            },
        }
    }

    /// Plan personal-tracker-next.md B1, B1b: on 16 December, my weekly rule from the 2nd written up
    /// to the 9th leaves the 16th, 23rd and 30th; the group's from the 4th, written once, leaves the
    /// 11th and 18th late and the 25th, my half of each. Nothing from another month, an uncounted
    /// group, a paused rule or a gain.
    #[test]
    fn what_the_month_still_owes_is_my_rules_and_my_share_of_each_counted_group() {
        let personal = Uuid::from_u128(1);
        let today = day("2026-12-16");
        let own = rule("Café", 4.0, vec![(1, 1.0)], "2026-12-02", 2);
        let mut paused = rule("Gym", 30.0, vec![(1, 1.0)], "2026-12-01", 0);
        paused.payload.paused = true;
        let mut gain = rule("Salaire", 100.0, vec![(1, 1.0)], "2026-12-01", 0);
        gain.payload.template.expense_type = "gain".into();
        let mut coloc = ledger("Coloc", "EUR", Some(7), vec![], vec![]);
        coloc.rules = Some(vec![rule("Courses", 60.0, vec![(7, 1.0), (8, 1.0)], "2026-12-04", 1)]);
        let mut trip = ledger("Trip", "EUR", Some(7), vec![], vec![]);
        trip.rules = Some(vec![rule("Hôtel", 80.0, vec![(7, 1.0), (8, 1.0)], "2026-12-04", 0)]);
        let uncounted = Uncounted::from([trip.project_id]);

        let got = still_due(&[own, paused, gain], &ProjectCategories::default(), personal, &[coloc, trip], &uncounted, "EUR", None, today, 1);
        let seen: Vec<(&str, String, Option<f64>, bool)> = got.iter().map(|d| (d.name.as_str(), d.date.ymd(), d.amount, d.late)).collect();

        assert_eq!(seen, vec![
            ("Courses", "2026-12-11".into(), Some(30.0), true),
            ("Café", "2026-12-16".into(), Some(4.0), true),
            ("Courses", "2026-12-18".into(), Some(30.0), false),
            ("Café", "2026-12-23".into(), Some(4.0), false),
            ("Courses", "2026-12-25".into(), Some(30.0), false),
            ("Café", "2026-12-30".into(), Some(4.0), false),
        ]);
        let planned: Vec<_> = got.iter().filter(|d| d.planned()).map(|d| (d.name.as_str(), d.date.ymd(), d.of.clone())).collect();
        assert_eq!(planned, vec![("Courses", "2026-12-11".into(), Some((60.0, "EUR".to_string())))], "my own late Café writes itself, so the list draws only the group's");
    }

    #[test]
    fn a_group_in_another_currency_converts_or_says_it_cannot() {
        let mut usd = ledger("NY", "USD", Some(7), vec![], vec![]);
        usd.rules = Some(vec![rule("Loyer", 100.0, vec![(7, 1.0)], "2026-12-20", 0)]);
        let fx = CachedFx { day: "2026-12-15".into(), base: "EUR".into(), rates: [("EUR".to_string(), 1.0), ("USD".to_string(), 2.0)].into_iter().collect(), fetched_at: 0, ..Default::default() };
        let today = day("2026-12-16");

        let converted = still_due(&[], &ProjectCategories::default(), Uuid::nil(), std::slice::from_ref(&usd), &Uncounted::default(), "EUR", Some(&fx), today, 1);
        assert_eq!(converted[0].amount, Some(50.0));
        assert_eq!(still_due(&[], &ProjectCategories::default(), Uuid::nil(), &[usd], &Uncounted::default(), "EUR", None, today, 1)[0].amount, None);
    }

    /// The projects page passes every ledger it holds, the personal project's own included.
    #[test]
    fn the_personal_project_is_not_counted_again_as_a_group() {
        use crate::crypto::key_to_fragment;
        let k = test_key();
        let personal_id = Uuid::new_v4();
        let personal = LocalStorageProject {
            project_id: personal_id,
            encryption_key: Some(key_to_fragment(&k)),
            user_id: Some(7),
            cached_project: Some(make_project(&k, personal_id, "Mes dépenses", "EUR")),
            cached_users: Some(corsica(Some(7)).data.users.clone()),
            cached_expenses: Some(vec![make_expense(&k, 1, "Courses", 128.0, ExpenseType::Expense, "2026-10-11")]),
            cached_payments: Some(vec![
                make_payment(&k, 1, 1, 8, false, 128.0),
                make_payment(&k, 2, 1, 7, true, 32.0),
                make_payment(&k, 3, 1, 8, true, 96.0),
            ]),
            ..Default::default()
        };
        let state = LocalStorageState { projects: vec![personal], ..Default::default() };
        let page_ledgers = cached_ledgers(&state, Uuid::nil());
        assert_eq!(page_ledgers.len(), 1);
        let spent = |ledgers: &[GroupLedger]| {
            personal_month(&state, personal_id, ledgers, &Uncounted::default(), None, day("2026-10-12")).unwrap().totals.spent()
        };

        assert_eq!(spent(&page_ledgers), spent(&[]));
    }

    #[test]
    fn a_ledger_carries_its_project_emoji() {
        use crate::crypto::{encrypt_json, key_to_fragment};
        let k = test_key();
        let id = Uuid::new_v4();
        let mut project = make_project(&k, id, "Ski", "EUR");
        let mut payload: ProjectPayload = decrypt_json(&k, &project.payload).unwrap();
        payload.set_emoji(Some("🎿"));
        project.payload = encrypt_json(&k, &payload).unwrap();
        let entry = LocalStorageProject {
            project_id: id,
            encryption_key: Some(key_to_fragment(&k)),
            cached_project: Some(project),
            cached_expenses: Some(vec![]),
            cached_payments: Some(vec![]),
            ..Default::default()
        };
        let state = LocalStorageState { projects: vec![entry], ..Default::default() };
        let ledgers = cached_ledgers(&state, Uuid::nil());
        assert_eq!(ledgers[0].emoji.as_deref(), Some("🎿"));
    }

    #[test]
    fn another_currency_converts_or_is_left_out_and_counted_as_such() {
        let k = test_key();
        let ny = ledger(
            "New York",
            "USD",
            Some(7),
            vec![make_expense(&k, 1, "Diner", 100.0, ExpenseType::Expense, "2026-10-02")],
            vec![make_payment(&k, 1, 1, 8, false, 100.0), make_payment(&k, 2, 1, 7, true, 50.0)],
        );
        let none = share_rows(std::slice::from_ref(&ny), &Uncounted::default(), "EUR", None);
        assert_eq!(none[0].converted, None);
        assert_eq!(month_totals(&[], &none, day("2026-10-01"), 1).unconverted, 1);

        let table = CachedFx {
            rates: [("EUR".to_string(), 1.0), ("USD".to_string(), 1.25)].into_iter().collect(),
            ..Default::default()
        };
        let rows = share_rows(std::slice::from_ref(&ny), &Uncounted::default(), "EUR", Some(&table));
        assert_eq!(rows[0].converted, Some(40.0));

        let mut by_month = table.clone();
        by_month.months.insert("2026-10-01".to_string(), [("EUR".to_string(), 1.0), ("USD".to_string(), 2.0)].into_iter().collect());
        let rows = share_rows(&[ny], &Uncounted::default(), "EUR", Some(&by_month));
        assert_eq!(rows[0].converted, Some(25.0), "an October share converts at October's table, not the current one");
    }

    #[test]
    fn a_rate_frozen_on_the_expense_wins_over_the_table() {
        let mut expense = RowExpense::from(crate::decrypted::decrypt_expense(
            &test_key(),
            &crate::ids::Directory::build(),
            &make_expense(&test_key(), 1, "Hotel", 110.0, ExpenseType::Expense, "2026-10-02"),
        ).unwrap())
        .expense;
        expense.source_currency = Some("EUR".to_string());
        expense.source_amount = Some(100.0);
        expense.rate = Some(1.1);
        let table = CachedFx { rates: [("EUR".to_string(), 1.0), ("USD".to_string(), 2.0)].into_iter().collect(), ..Default::default() };
        let october = day("2026-10-02");
        assert_eq!(convert(55.0, &expense, october, "USD", "EUR", Some(&table)), Some(50.0));
        assert_eq!(convert(55.0, &expense, october, "USD", "GBP", None), None);
    }

    #[test]
    fn months_shift_across_years() {
        assert_eq!(shift_month(day("2026-01-01"), -1), day("2025-12-01"));
        assert_eq!(shift_month(day("2026-12-01"), 1), day("2027-01-01"));
        assert_eq!(first_of_month(day("2026-10-12")), day("2026-10-01"));
    }

    #[test]
    fn a_month_is_named_after_the_month_most_of_it_falls_in() {
        assert_eq!(month_of(day("2026-12-31"), 1), day("2026-12-01"));
        assert_eq!(month_of(day("2027-01-04"), 5), day("2026-12-01"), "the 5th to the 4th: named after where it starts");
        assert_eq!(month_of(day("2027-01-05"), 5), day("2027-01-01"));
        assert_eq!(month_of(day("2026-12-24"), 25), day("2026-12-01"));
        assert_eq!(month_of(day("2026-12-25"), 25), day("2027-01-01"), "paid on the 25th, January starts then");
        assert_eq!(month_start(day("2027-01-01"), 25), day("2026-12-25"));
        assert_eq!(month_start(day("2027-03-01"), 31), day("2027-02-28"), "past a month's length, its last day");
        assert_eq!(month_of(day("2027-02-28"), 31), day("2027-03-01"));
        assert_eq!(month_of(day("2027-02-27"), 31), day("2027-02-01"));
        assert!(in_month(day("2026-12-26"), day("2027-01-01"), 25));
        assert!(!in_month(day("2026-12-26"), day("2026-12-01"), 25));
    }

    /// Every day is in exactly one month, and the months follow each other with no gap.
    #[test]
    fn every_start_day_tiles_the_year() {
        for start in 1..=31 {
            let mut d = day("2026-01-01");
            let mut previous = month_of(d, start);
            while d < day("2028-01-01") {
                let month = month_of(d, start);
                assert!(month == previous || month == shift_month(previous, 1), "start {start} on {}", d.ymd());
                assert!(month_start(month, start) <= d && d < month_start(shift_month(month, 1), start), "start {start} on {}", d.ymd());
                previous = month;
                d = d.checked_add_days(1).unwrap();
            }
        }
    }

    #[test]
    fn results_add_own_expenses_and_counted_shares_only() {
        let group = corsica(Some(7));
        let shares = share_rows(std::slice::from_ref(&group), &Uncounted::from([group.project_id]), "EUR", None);
        let k = test_key();
        let own = RowExpense::from(crate::decrypted::decrypt_expense(&k, &crate::ids::Directory::build(), &make_expense(&k, 30, "Resto", 48.0, ExpenseType::Expense, "2026-10-11")).unwrap());
        let by_id: HashMap<ExpenseId, &ShareRow> = shares.iter().map(|s| (s.row.expense.id, s)).collect();
        let rows: Vec<&RowExpense> = std::iter::once(&own).chain(shares.iter().map(|s| &s.row)).collect();
        assert_eq!(results_total(&rows, &by_id, |r| r.expense.amount), 48.0);
    }

    fn held(id: Uuid) -> LocalStorageState {
        LocalStorageState {
            projects: vec![LocalStorageProject { project_id: id, ..Default::default() }],
            ..Default::default()
        }
    }

    fn answer(id: Uuid, version: i64, expenses: Option<Vec<Expense>>) -> ProjectSync {
        let k = test_key();
        ProjectSync {
            claim_secret_hash: None,
            reminder_handle_kid: None,
            manifest: None,
            list: None,
            delta: None,
            claims: None,
            data_version: version,
            project: Some(make_project(&k, id, "Corse", "EUR")),
            users: Some(vec![make_user(&k, 1, "Ana")]),
            payments: expenses.as_ref().map(|_| vec![]),
            expenses,
            recurring: Some(vec![]),
            server_date: None,
            server_time: None,
            rotated: None,
        }
    }

    fn cafe() -> Vec<Expense> {
        vec![make_expense(&test_key(), 1, "Café", 3.0, ExpenseType::Expense, "2026-10-01")]
    }

    #[test]
    fn a_rotated_project_shows_no_ledger_from_its_old_cache() {
        let id = Uuid::new_v4();
        let mut state = held(id);
        crate::common::upsert_project_key(&mut state, id, crate::crypto::key_to_fragment(&test_key()));
        cache_sync(&mut state, &answer(id, 7, Some(cafe())));
        assert_eq!(synced_ledgers(&state, &[], Uuid::nil()).len(), 1, "a project the answer left out keeps its cache");
        let rotated = ProjectSync { claim_secret_hash: None, reminder_handle_kid: None, manifest: None, list: None, delta: None, claims: None, data_version: -1, project: None, users: None, expenses: None, payments: None, recurring: None, server_date: None, server_time: None, rotated: Some(id) };
        assert!(synced_ledgers(&state, &[rotated], Uuid::nil()).is_empty());
    }

    #[test]
    fn kept_rules_come_back_over_the_rows_cached_now() {
        let id = Uuid::new_v4();
        let mut state = held(id);
        crate::common::upsert_project_key(&mut state, id, crate::crypto::key_to_fragment(&test_key()));
        let sync = answer(id, 7, Some(cafe()));
        cache_sync(&mut state, &sync);
        let synced = synced_ledgers(&state, &[sync], Uuid::nil());
        assert_eq!(synced[0].rules, Some(vec![]));
        let kept = rules_of(&state, &synced);

        let mut again = with_kept_rules(&state, &kept, Uuid::nil()).unwrap();
        again[0].data.revision = synced[0].data.revision;
        assert_eq!(again, synced);

        state.projects[0].cached_expenses = Some(vec![]);
        let written = with_kept_rules(&state, &kept, Uuid::nil()).unwrap();
        assert!(written[0].data.expenses.is_empty(), "this device's own write shows at once");
    }

    #[test]
    fn kept_rules_are_dropped_when_a_group_moved_left_came_or_changed_key() {
        let id = Uuid::new_v4();
        let mut state = held(id);
        crate::common::upsert_project_key(&mut state, id, crate::crypto::key_to_fragment(&test_key()));
        let sync = answer(id, 7, Some(cafe()));
        cache_sync(&mut state, &sync);
        let kept = rules_of(&state, &synced_ledgers(&state, &[sync], Uuid::nil()));

        let changed = |change: &dyn Fn(&mut LocalStorageState)| {
            let mut state = state.clone();
            change(&mut state);
            with_kept_rules(&state, &kept, Uuid::nil())
        };
        assert!(changed(&|_| ()).is_some());
        assert_eq!(changed(&|s| s.projects[0].cached_data_version = Some(8)), None, "another version");
        assert_eq!(changed(&|s| s.projects[0].key_rotated = true), None, "removed from the group");
        assert_eq!(changed(&|s| s.projects[0].encryption_key = Some(crate::crypto::key_to_fragment(&[9; 32]))), None, "another key");
        assert_eq!(changed(&|s| s.projects[0].cached_expenses = None), None, "a cache cut by a full quota");
        assert_eq!(changed(&|s| s.projects.clear()), None, "left");
        assert_eq!(
            changed(&|s| crate::common::upsert_project_key(s, Uuid::new_v4(), crate::crypto::key_to_fragment(&test_key()))),
            None,
            "joined"
        );
    }

    #[test]
    fn a_full_answer_is_cached_at_its_version() {
        let id = Uuid::new_v4();
        let mut state = held(id);
        cache_sync(&mut state, &answer(id, 7, Some(cafe())));
        assert_eq!(known_version(&state.projects[0]), 7);
        assert_eq!(state.projects[0].cached_expenses.as_ref().map(Vec::len), Some(1));
    }

    #[test]
    fn an_unchanged_answer_keeps_the_cached_rows_and_their_version() {
        let id = Uuid::new_v4();
        let mut state = held(id);
        cache_sync(&mut state, &answer(id, 7, Some(cafe())));
        cache_sync(&mut state, &answer(id, 7, None));
        assert_eq!(known_version(&state.projects[0]), 7);
        assert_eq!(state.projects[0].cached_expenses.as_ref().map(Vec::len), Some(1));
    }

    #[test]
    fn the_catch_up_names_the_day_after_the_last_entry_once_three_days_are_quiet() {
        let k = test_key();
        let rows = |dates: &[(&str, ExpenseType)]| {
            let expenses = dates.iter().enumerate().map(|(i, (d, t))| make_expense(&k, i as i32 + 1, "x", 3.0, t.clone(), d)).collect();
            ledger("Moi", "EUR", Some(7), expenses, vec![]).data.expenses.clone()
        };
        let thursday = rows(&[("2026-12-17", ExpenseType::Expense), ("2026-12-10", ExpenseType::Gain)]);
        assert_eq!(catch_up_day(&thursday, day("2026-12-19")), None);
        assert_eq!(catch_up_day(&thursday, day("2026-12-20")), Some(day("2026-12-18")));
        assert_eq!(catch_up_day(&thursday, day("2026-12-21")), Some(day("2026-12-18")));

        let friday = rows(&[("2026-12-17", ExpenseType::Expense), ("2026-12-18", ExpenseType::Expense)]);
        assert_eq!(catch_up_day(&friday, day("2026-12-21")), Some(day("2026-12-19")));
        let saturday = rows(&[("2026-12-19", ExpenseType::Expense)]);
        assert_eq!(catch_up_day(&saturday, day("2026-12-21")), None);

        let ahead = rows(&[("2026-12-10", ExpenseType::Expense), ("2026-12-30", ExpenseType::Expense), ("2026-12-20", ExpenseType::Transfer)]);
        assert_eq!(catch_up_day(&ahead, day("2026-12-21")), Some(day("2026-12-11")), "a planned date and a transfer are no entry");
        assert_eq!(catch_up_day(&[], day("2026-12-21")), None, "nothing before the first entry");
    }

    #[test]
    fn a_project_this_device_does_not_hold_is_not_cached() {
        let mut state = held(Uuid::new_v4());
        cache_sync(&mut state, &answer(Uuid::new_v4(), 7, Some(cafe())));
        assert_eq!(state.projects.len(), 1);
        assert!(state.projects[0].cached_project.is_none());
    }

    #[test]
    fn an_answer_to_a_claim_the_cache_has_moved_past_is_dropped() {
        let id = Uuid::new_v4();
        let mut state = held(id);
        let claimed = |known_version| vec![KnownProject { id, known_version, token: None, list_since: None }];
        let empty = answer(id, 3, Some(vec![]));
        assert!(still_claims(&state, &empty, &claimed(NO_CACHED_VERSION)), "nothing cached, nothing claimed");
        cache_sync(&mut state, &answer(id, 7, Some(cafe())));
        assert!(!still_claims(&state, &empty, &claimed(NO_CACHED_VERSION)), "the import cached 7 while the batch was out");
        assert!(still_claims(&state, &answer(id, 9, Some(cafe())), &claimed(7)));
        assert!(!still_claims(&state, &answer(id, 9, Some(cafe())), &claimed(6)));
    }
    mod hostile_payloads {
        use crate::common::hostile;
        use proptest::prelude::*;
        use shared::Budgets;
        use std::collections::HashMap;

        fn budgets() -> impl Strategy<Value = Budgets> {
            let category = prop_oneof![prop::sample::select(crate::categories::CHART_CATEGORIES.to_vec()).prop_map(String::from), any::<String>()];
            (prop::collection::btree_map(category, hostile::amount(), 0..6), any::<bool>()).prop_map(|(monthly, alert)| Budgets { monthly, alert })
        }

        fn rates() -> impl Strategy<Value = HashMap<String, f64>> {
            prop::collection::hash_map(prop_oneof![Just("EUR".to_string()), Just("USD".to_string()), any::<String>()], hostile::amount(), 0..4)
        }

        proptest! {
            #![proptest_config(ProptestConfig::with_cases(300))]

            #[test]
            fn any_group_and_personal_ledger_adds_up(group in hostile::expenses(), payments in hostile::payments(), users in hostile::users(), own in hostile::expenses(), me in proptest::option::of(hostile::id()), budgets in budgets(), rates in rates(), project in hostile::project_payload()) {
                crate::expenses::helpers::my_spending::exercise_hostile(group, payments, users, own, me, budgets, rates, project);
            }
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod rules_park_tests {
    use super::*;
    use crate::common::MeAnswered;
    use dioxus::dioxus_core::{ScopeId, VirtualDom};
    use shared::Account;

    #[derive(Clone, Copy, PartialEq)]
    enum Shown {
        List,
        Group,
    }

    type Session = (Signal<MeAnswered>, Signal<Option<Account>>, Signal<Shown>);

    thread_local! {
        static SESSION: std::cell::Cell<Option<Session>> = const { std::cell::Cell::new(None) };
    }

    #[component]
    fn Shell() -> Element {
        let answered = use_signal(|| MeAnswered(false));
        let auth = use_signal(|| None::<Account>);
        let shown = use_signal(|| Shown::List);
        use_parked_rules_claim(answered, auth);
        use_hook(|| SESSION.set(Some((answered, auth, shown))));
        match shown() {
            Shown::List => rsx! { List {} },
            Shown::Group => rsx! { "a group" },
        }
    }

    #[component]
    fn List() -> Element {
        use_hook(|| park_rules(SyncedRules { since: recent::since(), rules: vec![] }));
        rsx! { "the list" }
    }

    fn signed_in(id: u128) -> Option<Account> {
        Some(Account { id: Uuid::from_u128(id), ..Default::default() })
    }

    fn parked_then_left() -> (VirtualDom, Session) {
        recent::REUSES_IN_THIS_TEST.set(true);
        let mut dom = VirtualDom::new(Shell);
        dom.rebuild_in_place();
        let session = SESSION.get().unwrap();
        let mut shown = session.2;
        dom.in_scope(ScopeId::APP, || shown.set(Shown::Group));
        dom.render_immediate_to_vec();
        (dom, session)
    }

    fn reused_for(id: u128) -> bool {
        recent::reuse(&LAST_RULES, Some(Uuid::from_u128(id))).is_some()
    }

    #[test]
    fn rules_parked_by_a_page_left_before_me_answers_are_kept_for_the_account_it_answers() {
        let (mut dom, (mut answered, mut auth, _)) = parked_then_left();
        dom.in_scope(ScopeId::APP, || {
            auth.set(signed_in(7));
            answered.set(MeAnswered(true));
        });
        dom.render_immediate_to_vec();
        assert!(reused_for(7), "the next page reuses the groups the list synced, so it syncs none");
        assert!(!reused_for(8));
    }

    #[test]
    fn rules_parked_by_a_page_still_shown_when_me_answers_are_kept_for_its_account() {
        recent::REUSES_IN_THIS_TEST.set(true);
        let mut dom = VirtualDom::new(Shell);
        dom.rebuild_in_place();
        let (mut answered, mut auth, _) = SESSION.get().unwrap();
        dom.in_scope(ScopeId::APP, || {
            auth.set(signed_in(7));
            answered.set(MeAnswered(true));
        });
        dom.render_immediate_to_vec();
        assert!(reused_for(7));
    }

    #[test]
    fn a_park_is_kept_for_no_account_but_the_first_me_answers() {
        {
            let (mut dom, (mut answered, mut auth, _)) = parked_then_left();
            dom.in_scope(ScopeId::APP, || auth.set(signed_in(8)));
            dom.render_immediate_to_vec();
            dom.in_scope(ScopeId::APP, || answered.set(MeAnswered(true)));
            dom.render_immediate_to_vec();
            assert!(!reused_for(8), "an account signed in before me() answered");
        }
        {
            let (mut dom, (mut answered, mut auth, _)) = parked_then_left();
            dom.in_scope(ScopeId::APP, || answered.set(MeAnswered(true)));
            dom.render_immediate_to_vec();
            dom.in_scope(ScopeId::APP, || auth.set(signed_in(8)));
            dom.render_immediate_to_vec();
            assert!(!reused_for(8), "me() answered signed out, then a sign-in");
        }
        {
            let (mut dom, (mut answered, mut auth, _)) = parked_then_left();
            forget_parked_rules();
            dom.in_scope(ScopeId::APP, || {
                auth.set(signed_in(7));
                answered.set(MeAnswered(true));
            });
            dom.render_immediate_to_vec();
            assert!(!reused_for(7), "signed out before me() answered");
        }
        {
            let (mut dom, (mut answered, mut auth, _)) = parked_then_left();
            recent::forget_all();
            dom.in_scope(ScopeId::APP, || {
                auth.set(signed_in(7));
                answered.set(MeAnswered(true));
            });
            dom.render_immediate_to_vec();
            assert!(!reused_for(7), "forgotten while parked: another account or master key");
        }
    }
}
