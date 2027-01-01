//! The project page's one and only decryption pass.
//!
//! Every figure the page shows comes out of a single [`build`] call, held in a `use_memo` in
//! `expenses_page.rs`. Nothing below it decrypts. The page used to decrypt everything twice off
//! the same ciphertext - once for the stats, once for the rows. Guard:
//! `decrypt_count_is_linear`.

use shared::time::Date;
use shared::{
    balances::get_reimbursement_suggestions, Expense, ExpenseType, Payment, ProjectDto,
    ProjectStatus, ReimbursementSuggestion, User, UserBalance,
};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

use crate::categories::{ProjectCategories, ShownCategory};
use crate::decrypted::{
    decrypt_ledger, decrypt_user, DecryptedExpense,
    DecryptedPayment,
};
use crate::expenses::helpers::gain_rule;
use crate::expenses::tabs::expenses_tab::inconsistent_expense_ids;
use crate::ids::{canonical_order, Directory, ExpenseId, ParticipantId};

/// A decrypted expense plus the category emoji and parsed date every row needs.
///
/// Both are derived here and **never cached by expense id**: an edit replaces the ciphertext row
/// and the emoji must follow the new name, which an id-keyed cache would not.
///
/// A hand-picked category wins over the name so the row agrees with the charts - except when the
/// two agree, where the more specific leaf emoji wins: "Pizza" under Nourriture stays 🍕, moved to
/// Transport it becomes 🚕.
#[derive(Clone, Debug, PartialEq)]
pub struct RowExpense {
    pub expense: DecryptedExpense,
    pub emoji: String,
    pub category: ShownCategory,
    pub date: Date,
    /// Each category the amount counts for, `category` first with what the others leave (F1).
    pub counted: Vec<(ShownCategory, f64)>,
    /// The name of the card or account it was paid with, which the search matches (F3).
    pub wallet_name: Option<String>,
}

impl From<DecryptedExpense> for RowExpense {
    fn from(expense: DecryptedExpense) -> Self {
        Self::new(expense, &ProjectCategories::default())
    }
}

impl RowExpense {
    pub fn new(expense: DecryptedExpense, categories: &ProjectCategories) -> Self {
        let category = categories.resolve(expense.category.as_deref(), &expense.name);
        let emoji = categories.row_emoji(&category, &expense.name);
        // `created_at` rather than dropping the row: an unparseable date is still an expense, and
        // vanishing unexplained is worse than being filed under the day it was entered.
        let date = Date::parse_ymd(&expense.date)
            .unwrap_or_else(|| expense.created_at.date());
        let counted = crate::expenses::helpers::category_parts::split(None, expense.amount, &expense.parts)
            .into_iter()
            .map(|(id, amount)| match id {
                None => (category.clone(), amount),
                Some(id) => (categories.resolve(Some(id), &expense.name), amount),
            })
            .collect();
        Self { expense, emoji, category, date, counted, wallet_name: None }
    }
}

/// Net balance per participant and the transfers that settle them, computed on the device.
#[derive(Clone, Debug, PartialEq)]
pub struct UserSummary {
    pub reimbursement_suggestions: Vec<ReimbursementSuggestion<ParticipantId>>,
    pub summary: HashMap<ParticipantId, f64>,
}

/// The page's still-encrypted inputs, resolved against the offline cache and **tagged with the
/// project they belong to**.
///
/// The tag is load-bearing: the router renders `ExpensesPage { project_id }` with no `key:`
/// (`router-macro/src/route.rs`), so a deep link between projects reuses the component and every
/// `use_signal` survives. Untagged, A's rows render under B and land in B's cache entry beside B's
/// `data_version`, after which the server answers "unchanged" forever. Every consumer filters on
/// it rather than trusting mount semantics.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct LiveData {
    pub project_id: uuid::Uuid,
    pub project: Option<ProjectDto>,
    pub users: Vec<User>,
    pub expenses: Vec<Expense>,
    pub payments: Vec<Payment>,
    /// The `data_version` these exact rows correspond to; `None` for cached rows or after a local
    /// patch. It is the cache's claim to be current, so clearing it is deliberate: the rows are
    /// right but their version is not, and claiming a stale one gets "unchanged" back forever.
    pub version: Option<i64>,
}

/// Everything the page renders from, decrypted exactly once.
#[derive(Clone, Debug)]
pub struct ProjectData {
    /// Which project this was built from. The store outlives any one page, so a consumer that does
    /// not check this can render the previous project's rows in the window before the new sync
    /// lands. `None` when nothing is loaded.
    pub project_id: Option<uuid::Uuid>,
    pub expenses: Vec<RowExpense>,
    pub payments: Vec<DecryptedPayment>,
    /// The still-encrypted user rows - the avatar group and the participant pickers want these.
    pub users: Vec<User>,
    /// Where every id below was made.
    pub directory: Directory,
    pub user_names: HashMap<ParticipantId, String>,
    /// Payer ids per expense, for the "payée par …" subtitle.
    pub payers_by_expense: HashMap<ExpenseId, Vec<ParticipantId>>,
    /// Expenses whose payments no longer add up to their total.
    pub inconsistent: HashSet<ExpenseId>,
    pub summary: UserSummary,
    /// What was spent: `Expense` entries, less the gains in `reversed_gains`. Transfers never count.
    pub global_total: f64,
    /// Ids of the `Expense`-typed entries, so callers can apply the same exclusion.
    pub real_expense_ids: HashSet<ExpenseId>,
    /// Every gain once the project counts gains against whoever received them (SPEC 15.9.6), none
    /// before: their sides count reversed in balances and they lower the totals.
    pub reversed_gains: HashSet<ExpenseId>,
    /// The project was created before the gain rule (`ProjectPayload::predates_gain_rule`), so its
    /// gains once counted the other way.
    pub predates_gain_rule: bool,
    pub currency: String,
    pub project_status: ProjectStatus,
    /// The project's server creation date while its JSON import is not finished (D8).
    pub importing_since: Option<shared::time::DateTime>,
    pub read_only: bool,
    /// The account's "Mes dépenses": one participant, no balance to settle.
    pub personal: bool,
    /// The personal project's budgets; empty anywhere else.
    pub budgets: shared::Budgets,
    /// The personal project's ceilings on its own categories, by id; empty anywhere else.
    pub budgets_custom: std::collections::BTreeMap<String, f64>,
    /// The personal project's dated budgets for the whole month, oldest first; empty anywhere else.
    pub budget_totals: Vec<shared::DatedBudget>,
    /// The day the personal project's month starts on (B5); 1 anywhere else.
    pub month_start: u32,
    /// F5: the month the carry was switched on, while it is on; `None` anywhere else.
    pub rollover_from: Option<shared::time::Date>,
    /// A shared project's default share counts by participant row (backlog 16.23); empty in the
    /// personal project.
    pub default_shares: std::collections::BTreeMap<i32, u32>,
    pub categories: ProjectCategories,
    /// The personal project's cards and accounts (F3), archived ones included; empty anywhere else.
    pub wallets: Vec<crate::expenses::helpers::wallets::Wallet>,
    /// Expenses whose payload would not open or parse, left out of every figure. Not zero means the
    /// totals are partial, which the page has to say rather than present them as the whole project.
    pub unreadable_expenses: usize,
    /// The project row is here but its payload does not open under this key: the key is wrong,
    /// and nothing the page could show would be the project.
    pub project_unreadable: bool,
    /// False while the three body resources have produced neither live data nor a usable cache.
    /// The page shows its error/spinner instead of an empty project.
    pub loaded: bool,
    /// Identity stamp, fresh on every `build` - see the `PartialEq` impl below.
    pub revision: u64,
}

/// Spelled out because `ProjectStatus` has no `Default`, and inventing one would put a
/// meaningless status in the shared crate.
impl Default for ProjectData {
    fn default() -> Self {
        Self {
            project_id: None,
            expenses: Vec::new(),
            payments: Vec::new(),
            users: Vec::new(),
            directory: Directory::build(),
            user_names: HashMap::new(),
            payers_by_expense: HashMap::new(),
            inconsistent: HashSet::new(),
            summary: UserSummary {
                reimbursement_suggestions: Vec::new(),
                summary: HashMap::new(),
            },
            global_total: 0.0,
            real_expense_ids: HashSet::new(),
            reversed_gains: HashSet::new(),
            predates_gain_rule: false,
            currency: "...".to_string(),
            project_status: ProjectStatus::Ongoing,
            importing_since: None,
            read_only: false,
            personal: false,
            budgets: Default::default(),
            budgets_custom: Default::default(),
            budget_totals: Vec::new(),
            month_start: 1,
            rollover_from: None,
            default_shares: Default::default(),
            categories: Default::default(),
            wallets: Vec::new(),
            unreadable_expenses: 0,
            project_unreadable: false,
            loaded: false,
            revision: 0,
        }
    }
}

/// Identity, not field-by-field: every consumer should see a rebuild, and a deep compare would
/// cost more than it saves. Same `build` call is equal, any two builds are not.
///
/// **Keep `eq` reflexive.** It was once `{ false }`, so `x != x` held; `Memo::recompute` and
/// `ReadSignal`'s derived `PartialEq` both then reported "changed" on every read, and the
/// render/write cycle pinned the main thread - see `equality_is_reflexive`.
impl PartialEq for ProjectData {
    fn eq(&self, other: &Self) -> bool {
        self.revision == other.revision
    }
}

impl ProjectData {
    /// My share of what was spent, matching `global_total`.
    pub fn user_total(&self, user_id: ParticipantId) -> f64 {
        self.payments
            .iter()
            .filter(|p| p.user_id == user_id && p.is_debt)
            .map(|p| self.spent(p))
            .sum()
    }

    /// The project counts gains against whoever received them and holds at least one.
    pub fn has_reversed_gains(&self) -> bool {
        !self.reversed_gains.is_empty()
    }

    /// The notice that balances changed: a group from before the rule that holds a gain. One created
    /// under the rule never counted a gain the other way.
    pub fn shows_gain_rule_notice(&self) -> bool {
        self.has_reversed_gains() && self.predates_gain_rule
    }

    fn spent(&self, p: &DecryptedPayment) -> f64 {
        if self.real_expense_ids.contains(&p.expense_id) {
            p.amount
        } else if self.reversed_gains.contains(&p.expense_id) {
            -p.amount
        } else {
            0.0
        }
    }

    pub fn payor_label(&self, expense_id: ExpenseId) -> String {
        let payer_ids = self.payers_by_expense.get(&expense_id).map_or(&[][..], |v| v);
        match payer_ids.len() {
            0 => "inconnu".to_string(),
            1 => self.user_names.get(&payer_ids[0]).cloned().unwrap_or_else(|| "inconnu".to_string()),
            n => format!("{n} personnes"),
        }
    }
}

// Monotonic, so no two `build` results compare equal. Thread-local rather than an atomic: the only
// rendering target is single-threaded wasm, and a shared counter would make one test's stamps
// depend on another's.
thread_local! {
    static REVISION: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Never 0: that is `ProjectData::default()`'s stamp, so empty pages compare equal and an
/// unloaded memo does not churn.
fn next_revision() -> u64 {
    REVISION.with(|c| {
        let next = c.get().wrapping_add(1).max(1);
        c.set(next);
        next
    })
}

/// Rows whose ciphertext will not open are dropped - one corrupt row must not take the page down.
/// `personal_project` is the account's "Mes dépenses", which alone puts a page in personal mode:
/// the payload's `kind` is writable by every key holder (audit 2026-10-19 M3).
pub fn build(key: Option<[u8; 32]>, live: Option<&LiveData>, personal_project: Option<Uuid>) -> ProjectData {
    let (Some(k), Some(live)) = (key, live) else {
        return ProjectData::default();
    };
    let (users, expenses, payments) = (&live.users, &live.expenses, &live.payments);
    let project = live.project.as_ref();
    let payload = project.and_then(|p| crate::crypto::decrypt_json::<shared::ProjectPayload>(&k, &p.payload).ok());
    let personal = personal_project == Some(live.project_id);
    let categories = payload.as_ref().map(ProjectCategories::from_payload).unwrap_or_default();
    let wallets = payload.as_ref().filter(|_| personal).map(|p| crate::expenses::helpers::wallets::wallets(&p.extra)).unwrap_or_default();
    let directory = Directory::build();

    // Only the payments of expenses the page lists: the rest used to move balances by rows nobody
    // could see.
    let (decrypted, payments): (Vec<DecryptedExpense>, Vec<DecryptedPayment>) =
        decrypt_ledger(&k, &directory, expenses, payments);
    let unreadable_expenses = expenses.len() - decrypted.len();
    let user_names: HashMap<ParticipantId, String> =
        users.iter().filter_map(|u| decrypt_user(&k, &directory, u).ok().map(|d| (d.id, d.name))).collect();

    // Borrowed before `decrypted` moves into the row wrappers, so no clone. The signature stays
    // `&[DecryptedExpense]` - 18 tests are written against it.
    let inconsistent = inconsistent_expense_ids(&decrypted, &payments);

    let real_expense_ids: HashSet<ExpenseId> = decrypted
        .iter()
        .filter(|d| d.expense_type == ExpenseType::Expense)
        .map(|d| d.id)
        .collect();

    let reversed_gains: HashSet<ExpenseId> = if !personal {
        decrypted.iter().filter(|d| d.expense_type == ExpenseType::Gain).map(|d| d.id).collect()
    } else {
        HashSet::new()
    };

    let global_total: f64 = payments
        .iter()
        .filter(|p| !p.is_debt)
        .map(|p| match (real_expense_ids.contains(&p.expense_id), reversed_gains.contains(&p.expense_id)) {
            (true, _) => p.amount,
            (_, true) => -p.amount,
            _ => 0.0,
        })
        .sum();

    let mut payers_by_expense: HashMap<ExpenseId, Vec<ParticipantId>> = HashMap::new();
    for p in payments.iter().filter(|p| !p.is_debt) {
        payers_by_expense.entry(p.expense_id).or_default().push(p.user_id);
    }

    let summary = summary_from_payments(&payments, &reversed_gains);

    let (currency, project_status) = match (project, payload.as_ref()) {
        (Some(p), Some(pp)) => (pp.currency.clone(), pp.status.clone().unwrap_or_else(|| p.status.clone())),
        (Some(p), None) => (String::new(), p.status.clone()),
        (None, _) => ("...".to_string(), ProjectStatus::Ongoing),
    };

    ProjectData {
        project_id: Some(live.project_id),
        expenses: decrypted
            .into_iter()
            .map(|e| {
                let wallet_name = e.wallet.as_deref().and_then(|id| wallets.iter().find(|w| w.id == id)).map(|w| w.name.clone());
                RowExpense { wallet_name, ..RowExpense::new(e, &categories) }
            })
            .collect(),
        payments,
        users: live.users.clone(),
        directory,
        user_names,
        payers_by_expense,
        inconsistent,
        summary,
        global_total,
        real_expense_ids,
        reversed_gains,
        predates_gain_rule: payload.as_ref().is_some_and(shared::ProjectPayload::predates_gain_rule),
        currency,
        project_status,
        importing_since: payload.as_ref().filter(|p| crate::projects::import_write::is_importing(p)).and(project).map(|p| p.created_at),
        read_only: project.is_some_and(|p| p.read_only),
        personal,
        budgets: payload.as_ref().filter(|_| personal).map(|p| p.budgets()).unwrap_or_default(),
        budgets_custom: payload.as_ref().filter(|_| personal).map(|p| p.budgets_custom()).unwrap_or_default(),
        budget_totals: payload.as_ref().filter(|_| personal).map(|p| p.budget_totals()).unwrap_or_default(),
        month_start: payload.as_ref().filter(|_| personal).map_or(1, |p| p.month_start()),
        rollover_from: payload.as_ref().filter(|_| personal).and_then(|p| p.rollover_from()),
        default_shares: payload.as_ref().filter(|p| !personal && !p.is_personal()).map(|p| p.default_shares_map()).unwrap_or_default(),
        categories,
        wallets,
        unreadable_expenses,
        project_unreadable: project.is_some() && payload.is_none(),
        loaded: true,
        revision: next_revision(),
    }
}

/// Net balance per user (positive is owed) and the transfers that settle them. Every payment
/// counts, transfers and gains included: they move real money. Ties settle on each participant's
/// index in [`canonical_order`], taken over every participant with a balance, dangling ones too.
pub fn summary_from_payments(payments: &[DecryptedPayment], reversed_gains: &HashSet<ExpenseId>) -> UserSummary {
    let mut balances: HashMap<ParticipantId, f64> = HashMap::new();
    for dp in payments {
        *balances.entry(dp.user_id).or_insert(0.0) += gain_rule::balance_delta(dp, reversed_gains.contains(&dp.expense_id));
    }
    let order = canonical_order(balances.keys().copied());
    let ranked: Vec<UserBalance<u32>> =
        order.iter().enumerate().map(|(rank, id)| UserBalance { user_id: rank as u32, amount: balances[id] }).collect();
    let suggestions = get_reimbursement_suggestions(ranked)
        .into_iter()
        .map(|s| ReimbursementSuggestion {
            amount: s.amount,
            user_id_debtor: order[s.user_id_debtor as usize],
            user_id_payer: order[s.user_id_payer as usize],
        })
        .collect();
    UserSummary { reimbursement_suggestions: suggestions, summary: balances }
}

#[cfg(test)]
mod tests {
    use shared::time::DateTime;
    use super::*;
    use crate::common::test_fixtures::{
        large_project, make_expense, make_expense_with_category, make_payment, make_project, make_user, test_key,
    };
    use crate::crypto::count_decrypts;
    use uuid::Uuid;

    fn live(users: Vec<User>, expenses: Vec<Expense>, payments: Vec<Payment>) -> LiveData {
        LiveData {
            project_id: uuid::Uuid::nil(),
            project: None,
            users,
            expenses,
            payments,
            version: None,
        }
    }

    /// `large_project()` is a `&'static` fixture, so rows are cloned - outside `count_decrypts`,
    /// so the clone never lands in a decryption count.
    fn large_live() -> LiveData {
        let p = large_project();
        live(p.users.clone(), p.expenses.clone(), p.payments.clone())
    }

    fn built(l: &LiveData) -> ProjectData {
        build(Some(test_key()), Some(l), None)
    }

    /// The tag is what stops A's rows rendering under B - see [`LiveData`].
    ///
    /// The store is shared and outlives any one page, so it still holds A while B is mounting.
    /// `build` stamps the id it actually built from and `ProjectStore::data_for` compares it; a
    /// consumer that skipped that check would render A's expenses under B's header.
    #[test]
    fn data_belonging_to_another_project_is_refused() {
        let k = test_key();
        let a = Uuid::from_u128(1);
        let b = Uuid::from_u128(2);
        let held = LiveData {
            project_id: a,
            project: None,
            users: vec![],
            expenses: vec![expense(&k, 1, "Pizza", "2025-01-01")],
            payments: vec![],
            version: None,
        };

        let built = build(Some(k), Some(&held), None);
        assert!(built.loaded);
        assert_eq!(built.expenses.len(), 1);
        assert_eq!(built.project_id, Some(a), "the pass must name the project it decrypted");

        // What every consumer does before rendering, and what `data_for` encodes.
        assert!(built.project_id == Some(a));
        assert!(built.project_id != Some(b), "B must show its skeleton, never A's rows");
    }

    /// Nothing loaded is nobody's project - `data_for` must not match a page on it.
    #[test]
    fn an_unloaded_pass_names_no_project() {
        assert_eq!(ProjectData::default().project_id, None);
        assert_eq!(build(Some(test_key()), None, None).project_id, None);
    }

    /// A wrong key drops every row, and the page must not present that as an empty project: the
    /// count of what did not open is what says so.
    #[test]
    fn a_wrong_key_drops_every_row_without_panicking() {
        let k = test_key();
        let other = [0x11u8; 32];
        let l = live(
            vec![make_user(&k, 7, "Alice")],
            vec![expense(&k, 1, "Pizza", "2025-01-01")],
            vec![make_payment(&k, 1, 1, 7, false, 10.0)],
        );
        let data = build(Some(other), Some(&l), None);
        assert!(data.expenses.is_empty());
        assert!(data.payments.is_empty());
        assert!(data.user_names.is_empty());
        assert_eq!(data.global_total, 0.0);
        assert!(data.summary.summary.is_empty());
        assert_eq!(data.unreadable_expenses, 1);
    }

    #[test]
    fn a_project_row_that_does_not_open_is_unreadable_not_empty() {
        let k = test_key();
        let mut l = live(vec![], vec![], vec![]);
        l.project = Some(crate::common::test_fixtures::make_project(&k, Uuid::nil(), "Trip", "EUR"));
        assert!(!build(Some(k), Some(&l), None).project_unreadable);
        assert!(build(Some([0x11u8; 32]), Some(&l), None).project_unreadable);
        assert!(!build(Some(k), Some(&live(vec![], vec![], vec![])), None).project_unreadable, "no row, nothing to judge");
    }

    #[test]
    fn a_readable_project_counts_nothing_unreadable() {
        let k = test_key();
        let l = live(vec![], vec![expense(&k, 1, "Pizza", "2025-01-01")], vec![]);
        assert_eq!(build(Some(k), Some(&l), None).unreadable_expenses, 0);
    }

    /// Balances follow the rows the page shows. An expense that will not open is not listed, so
    /// its payments moving the balances was money nobody could see or correct.
    #[test]
    fn an_unreadable_expense_moves_no_balance() {
        let k = test_key();
        let other = [0x11u8; 32];
        let l = live(
            vec![make_user(&k, 7, "Alice"), make_user(&k, 8, "Bob")],
            vec![expense(&k, 1, "Pizza", "2025-01-01"), expense(&other, 2, "Hidden", "2025-01-02")],
            vec![
                make_payment(&k, 1, 1, 7, false, 10.0),
                make_payment(&k, 2, 1, 8, true, 10.0),
                make_payment(&k, 3, 2, 7, false, 50.0),
                make_payment(&k, 4, 2, 8, true, 50.0),
            ],
        );
        let data = built(&l);
        assert_eq!(data.summary.summary.get(&ParticipantId::from_row(7)), Some(&10.0));
        assert_eq!(data.summary.summary.get(&ParticipantId::from_row(8)), Some(&-10.0));
    }

    /// One unreadable expense must not take the other rows, the totals or the balances with it.
    #[test]
    fn one_corrupt_row_does_not_take_the_page_down() {
        let k = test_key();
        let mut bad = expense(&k, 2, "Corrompu", "2025-01-01");
        bad.payload.ct = "not_valid_base64!!!".to_string();
        let l = live(
            vec![],
            vec![make_expense(&k, 1, "Pizza", 30.0, ExpenseType::Expense, "2025-01-01"), bad],
            vec![make_payment(&k, 1, 1, 7, false, 30.0)],
        );
        let data = build(Some(k), Some(&l), None);
        assert_eq!(data.expenses.len(), 1, "the readable row survives");
        assert_eq!(data.expenses[0].expense.id, ExpenseId::from_row(1));
        assert!((data.global_total - 30.0).abs() < 0.01);
        assert!(data.loaded);
    }

    /// Regression guard for the freeze in `c0e10e0` - see the `PartialEq` impl.
    #[test]
    fn equality_is_reflexive() {
        let k = test_key();
        let l = live(vec![], vec![expense(&k, 1, "Pizza", "2025-01-01")], vec![]);
        let data = build(Some(k), Some(&l), None);
        #[allow(clippy::eq_op)]
        {
            assert!(data == data, "a value must equal itself, or every consumer sees a change");
        }
        assert_eq!(ProjectData::default(), ProjectData::default(), "and so must two empty pages");
    }

    /// The other half: a rebuild means new data, even when the inputs happen to be identical.
    #[test]
    fn two_builds_are_never_equal() {
        let k = test_key();
        let l = live(vec![], vec![expense(&k, 1, "Pizza", "2025-01-01")], vec![]);
        assert_ne!(build(Some(k), Some(&l), None), build(Some(k), Some(&l), None));
    }

    #[test]
    fn without_a_key_nothing_is_attempted() {
        let l = large_live();
        let (data, n) = count_decrypts(|| build(None, Some(&l), None));
        assert_eq!(n, 0, "without a key nothing may be decrypted");
        assert!(!data.loaded, "and the page must not render an empty project as if it loaded");
    }

    /// `large_project()` is 10 users + 1 000 expenses + 5 000 payments, so one decrypt per row is
    /// 6 010. Per-row decryption cost ~5.02M; decrypting in parent *and* tab cost 12 020.
    #[test]
    fn decrypt_count_is_linear() {
        let l = large_live();
        let (data, n) = count_decrypts(|| built(&l));
        assert_eq!(data.expenses.len(), 1_000, "every expense should survive the pass");
        assert_eq!(n, 6_010, "one decryption per row of data, not per row x payment: got {n}");
    }

    /// An edit patches one row into `LiveData` and the memo rebuilds the whole page from it: the
    /// rows that did not change must come back without being decrypted again.
    #[test]
    fn an_edit_decrypts_only_the_row_it_changed() {
        let k = test_key();
        let mut l = large_live();
        let (_, cold) = count_decrypts(|| built(&l));
        assert_eq!(cold, 6_010);

        let id = l.expenses[0].id;
        l.expenses[0] = make_expense(&k, id, "edited", 100.0, ExpenseType::Expense, "2025-01-01");
        crate::crypto::DECRYPT_COUNT.with(|c| c.set(0));
        let data = built(&l);
        assert_eq!(crate::crypto::DECRYPT_COUNT.with(|c| c.get()), 1);
        assert!(data.expenses.iter().any(|r| r.expense.id == ExpenseId::from_row(id) && r.expense.name == "edited"));
    }

    #[test]
    #[ignore = "timing: cargo test -p ui --release -- --ignored --nocapture"]
    fn build_timing() {
        let l = large_live();
        for pass in ["first", "second"] {
            let t = std::time::Instant::now();
            built(&l);
            println!("build large_project, {pass} pass: {:?}", t.elapsed());
        }
    }

    fn expense(k: &[u8; 32], id: i32, name: &str, date: &str) -> Expense {
        make_expense(k, id, name, 10.0, ExpenseType::Expense, date)
    }

    #[test]
    fn the_emoji_comes_from_the_name() {
        let k = test_key();
        let data =
            build(Some(k), Some(&live(vec![], vec![expense(&k, 1, "Pizza", "2025-01-01")], vec![])), None);
        assert_eq!(data.expenses[0].emoji, "🍕");
    }

    /// Why `RowExpense` derives the emoji rather than caching it by id.
    #[test]
    fn renaming_an_expense_updates_its_emoji() {
        let k = test_key();
        let before =
            build(Some(k), Some(&live(vec![], vec![expense(&k, 1, "Taxi", "2025-01-01")], vec![])), None);
        assert_eq!(before.expenses[0].emoji, "🚕");

        let after =
            build(Some(k), Some(&live(vec![], vec![expense(&k, 1, "Pizza", "2025-01-01")], vec![])), None);
        assert_eq!(after.expenses[0].emoji, "🍕", "a rename must re-derive the emoji");
    }

    /// The category the user picked wins over the name, so the row agrees with the charts.
    #[test]
    fn a_picked_category_overrides_the_name() {
        let k = test_key();
        let e = make_expense_with_category(&k, 1, "Pizza", "Transport");
        let data = build(Some(k), Some(&live(vec![], vec![e], vec![])), None);
        assert_eq!(data.expenses[0].emoji, "🚕");
    }

    /// When the pick agrees with what the name inferred, the leaf emoji is the better of the two.
    #[test]
    fn a_picked_category_matching_the_name_keeps_the_leaf_emoji() {
        let k = test_key();
        let e = make_expense_with_category(&k, 1, "Pizza", "Nourriture");
        let data = build(Some(k), Some(&live(vec![], vec![e], vec![])), None);
        assert_eq!(data.expenses[0].emoji, "🍕");
    }

    #[test]
    fn the_project_list_resolves_custom_categories_and_overrides() {
        let k = test_key();
        let mut payload = crate::crypto::decrypt_json::<shared::ProjectPayload>(
            &k,
            &crate::common::test_fixtures::make_project(&k, Uuid::nil(), "p", "EUR").payload,
        )
        .unwrap();
        payload.extra.insert(
            "categories".into(),
            serde_json::json!([
                { "id": "c-0000000a", "name": "Courses bio", "emoji": "🥕", "parent": "Nourriture" },
                { "id": "Transport", "hidden": true },
            ]),
        );
        let project = ProjectDto { payload: crate::crypto::encrypt_json(&k, &payload).unwrap(), ..crate::common::test_fixtures::make_project(&k, Uuid::nil(), "p", "EUR") };
        let rows = vec![make_expense_with_category(&k, 1, "Biocoop", "c-0000000a"), expense(&k, 2, "Taxi", "2025-01-01")];
        let data = build(Some(k), Some(&LiveData { project: Some(project), ..live(vec![], rows, vec![]) }), None);
        let bio = data.expenses.iter().find(|r| r.expense.id == ExpenseId::from_row(1)).unwrap();
        assert_eq!((bio.category.id.as_str(), bio.category.parent, bio.emoji.as_str()), ("c-0000000a", "Nourriture", "🥕"));
        let taxi = data.expenses.iter().find(|r| r.expense.id == ExpenseId::from_row(2)).unwrap();
        assert_eq!((taxi.category.id.as_str(), taxi.emoji.as_str()), ("Autres", "💵"));
        assert_eq!(data.categories.custom_count(), 1);
    }

    #[test]
    fn a_category_outside_the_chart_list_falls_back_to_the_name() {
        let k = test_key();
        let e = make_expense_with_category(&k, 1, "Pizza", "PasUneCategorie");
        let data = build(Some(k), Some(&live(vec![], vec![e], vec![])), None);
        assert_eq!(data.expenses[0].emoji, "🍕");
    }

    /// It used to be dropped from the list outright, with nothing to show the user why.
    #[test]
    fn an_unparseable_date_falls_back_to_created_at_instead_of_vanishing() {
        let k = test_key();
        let expenses = vec![expense(&k, 1, "Pizza", "pas-une-date")];
        let data = build(Some(k), Some(&live(vec![], expenses, vec![])), None);
        assert_eq!(data.expenses.len(), 1, "the row must still render");
        assert_eq!(data.expenses[0].date, data.expenses[0].expense.created_at.date());
    }

    #[test]
    fn transfers_and_gains_stay_out_of_the_totals() {
        let k = test_key();
        let expenses = vec![
            make_expense(&k, 1, "Pizza", 30.0, ExpenseType::Expense, "2025-01-01"),
            make_expense(&k, 2, "Remboursement", 50.0, ExpenseType::Transfer, "2025-01-01"),
        ];
        let payments = vec![
            make_payment(&k, 1, 1, 7, false, 30.0),
            make_payment(&k, 2, 2, 7, false, 50.0),
        ];
        let data = build(Some(k), Some(&live(vec![], expenses, payments)), None);
        assert_eq!(data.global_total, 30.0, "only Expense entries count toward the total");
        assert!(data.real_expense_ids.contains(&ExpenseId::from_row(1)));
        assert!(!data.real_expense_ids.contains(&ExpenseId::from_row(2)));
    }

    #[test]
    fn gains_come_off_the_totals() {
        let k = test_key();
        let expenses = vec![
            make_expense(&k, 1, "Pizza", 25.0, ExpenseType::Expense, "2025-01-01"),
            make_expense(&k, 2, "Cagnotte", 12.5, ExpenseType::Gain, "2025-01-01"),
        ];
        let payments = vec![
            make_payment(&k, 1, 1, 1, false, 25.0),
            make_payment(&k, 2, 2, 1, false, 12.5),
        ];
        let data = build(Some(k), Some(&live(vec![], expenses, payments)), None);
        assert!((data.global_total - 12.5).abs() < 0.01, "got {}", data.global_total);
        assert!(!data.real_expense_ids.contains(&ExpenseId::from_row(2)));
    }

    fn ruled_project(k: &[u8; 32], id: Uuid, rule: Option<serde_json::Value>) -> ProjectDto {
        let mut payload =
            shared::ProjectPayload { name: "Trip".into(), currency: "EUR".into(), description: None, status: None, extra: Default::default() };
        if let Some(value) = rule {
            payload.extra.insert(shared::GAINS_DEBIT_RECEIVER.into(), value);
        }
        ProjectDto { payload: crate::crypto::encrypt_json(k, &payload).unwrap(), ..make_project(k, id, "Trip", "EUR") }
    }

    fn gift_received_by_1_for_both(k: &[u8; 32]) -> (Vec<Expense>, Vec<Payment>) {
        (
            vec![make_expense(k, 1, "Gift", 10.0, ExpenseType::Gain, "2026-11-26")],
            vec![make_payment(k, 1, 1, 1, false, 10.0), make_payment(k, 2, 1, 1, true, 5.0), make_payment(k, 3, 1, 2, true, 5.0)],
        )
    }

    fn ruled(k: [u8; 32], id: Uuid, rule: Option<serde_json::Value>, (expenses, payments): (Vec<Expense>, Vec<Payment>)) -> ProjectData {
        let l = LiveData { project_id: id, project: Some(ruled_project(&k, id, rule)), ..live(vec![], expenses, payments) };
        build(Some(k), Some(&l), None)
    }

    /// From the build that writes the key, the rule holds in every project whatever its row says:
    /// a row from before the key, one a member stripped of it, or any value.
    #[test]
    fn a_gain_counts_against_whoever_received_it_with_or_without_the_key() {
        let k = test_key();
        for rule in [None, Some(serde_json::Value::Null), Some(serde_json::json!(true)), Some(serde_json::json!(false)), Some(serde_json::json!("created"))] {
            let data = ruled(k, Uuid::new_v4(), rule.clone(), gift_received_by_1_for_both(&k));
            assert!(data.has_reversed_gains(), "{rule:?}");
            assert_eq!(data.summary.summary[&ParticipantId::from_row(1)], -5.0, "{rule:?}: received 10 for both, so owes the other 5");
            assert_eq!(data.summary.summary[&ParticipantId::from_row(2)], 5.0, "{rule:?}");
            let suggestion = &data.summary.reimbursement_suggestions[0];
            assert_eq!((suggestion.user_id_debtor, suggestion.user_id_payer, suggestion.amount), (ParticipantId::from_row(1), ParticipantId::from_row(2), 5.0));
            assert_eq!((data.global_total, data.user_total(ParticipantId::from_row(1)), data.user_total(ParticipantId::from_row(2))), (-10.0, -5.0, -5.0));
        }
    }

    #[test]
    fn the_notice_shows_in_a_group_from_before_the_rule_that_holds_a_gain() {
        let k = test_key();
        for (rule, shown) in [(None, true), (Some(serde_json::json!(true)), true), (Some(serde_json::json!(shared::GAIN_RULE_AT_CREATION)), false)] {
            assert_eq!(ruled(k, Uuid::new_v4(), rule.clone(), gift_received_by_1_for_both(&k)).shows_gain_rule_notice(), shown, "{rule:?}");
            assert!(!ruled(k, Uuid::new_v4(), rule.clone(), (vec![], vec![])).shows_gain_rule_notice(), "{rule:?}: no gain");
        }
        let id = Uuid::new_v4();
        let (expenses, payments) = gift_received_by_1_for_both(&k);
        let l = LiveData { project_id: id, project: Some(ruled_project(&k, id, None)), ..live(vec![], expenses, payments) };
        assert!(!build(Some(k), Some(&l), Some(id)).shows_gain_rule_notice(), "the personal project");
    }

    #[test]
    fn the_personal_project_never_takes_the_rule_its_gains_are_income() {
        let k = test_key();
        let id = Uuid::new_v4();
        let (expenses, payments) = gift_received_by_1_for_both(&k);
        let l = LiveData { project_id: id, project: Some(ruled_project(&k, id, Some(serde_json::json!(true)))), ..live(vec![], expenses, payments) };
        let data = build(Some(k), Some(&l), Some(id));
        assert!(!data.has_reversed_gains());
        assert_eq!(data.global_total, 0.0);
    }

    /// The Tricount registry behind issue #3, as Counted stores it once incomes import as gains.
    /// Tricount's own screens show Person1 +5,00, Person2 -5,00, a total of 130,00 and Person1's
    /// spending at 45,00.
    #[test]
    fn the_reporters_ledger_balances_and_totals_as_tricount_shows_them() {
        let k = test_key();
        let (p1, p2) = (1, 2);
        type Entry<'a> = (i32, ExpenseType, f64, i32, &'a [(i32, f64)]);
        let entries: [Entry; 7] = [
            (1, ExpenseType::Gain, 10.0, p1, &[(p1, 5.0), (p2, 5.0)]),
            (2, ExpenseType::Expense, 40.0, p2, &[(p1, 20.0), (p2, 20.0)]),
            (3, ExpenseType::Expense, 30.0, p1, &[(p2, 30.0)]),
            (4, ExpenseType::Gain, 20.0, p1, &[(p1, 10.0), (p2, 10.0)]),
            (5, ExpenseType::Gain, 10.0, p2, &[(p1, 10.0)]),
            (6, ExpenseType::Expense, 50.0, p2, &[(p1, 25.0), (p2, 25.0)]),
            (7, ExpenseType::Expense, 50.0, p1, &[(p1, 25.0), (p2, 25.0)]),
        ];
        let (mut expenses, mut payments) = (vec![], vec![]);
        for (id, kind, amount, payer, debtors) in entries {
            expenses.push(make_expense(&k, id, "entry", amount, kind, "2026-11-26"));
            payments.push(make_payment(&k, payments.len() as i32 + 1, id, payer, false, amount));
            for (user, share) in debtors {
                payments.push(make_payment(&k, payments.len() as i32 + 1, id, *user, true, *share));
            }
        }
        let data = ruled(k, Uuid::new_v4(), Some(serde_json::json!(true)), (expenses, payments));
        assert!((data.summary.summary[&ParticipantId::from_row(p1)] - 5.0).abs() < 0.001, "got {}", data.summary.summary[&ParticipantId::from_row(p1)]);
        assert!((data.summary.summary[&ParticipantId::from_row(p2)] + 5.0).abs() < 0.001);
        assert!((data.global_total - 130.0).abs() < 0.001, "got {}", data.global_total);
        assert!((data.user_total(ParticipantId::from_row(p1)) - 45.0).abs() < 0.001, "got {}", data.user_total(ParticipantId::from_row(p1)));
        assert!((data.user_total(ParticipantId::from_row(p1)) + data.user_total(ParticipantId::from_row(p2)) - data.global_total).abs() < 0.001);
    }

    #[test]
    fn user_total_excludes_transfers_too() {
        let k = test_key();
        let expenses = vec![
            make_expense(&k, 1, "Pizza", 30.0, ExpenseType::Expense, "2025-01-01"),
            make_expense(&k, 2, "Remboursement", 50.0, ExpenseType::Transfer, "2025-01-01"),
        ];
        let payments = vec![
            make_payment(&k, 1, 1, 7, true, 30.0),
            make_payment(&k, 2, 2, 7, true, 50.0),
        ];
        let data = build(Some(k), Some(&live(vec![], expenses, payments)), None);
        assert_eq!(data.user_total(ParticipantId::from_row(7)), 30.0);
    }

    /// "Mes dépenses" is what you consumed, not what you fronted. User 1 pays 200 for a 50/50
    /// split: their total is 100, not 200.
    #[test]
    fn user_total_is_the_debt_share_not_the_amount_paid() {
        let k = test_key();
        let expenses = vec![make_expense(&k, 1, "Pizza", 200.0, ExpenseType::Expense, "2025-01-01")];
        let payments = vec![
            make_payment(&k, 1, 1, 1, false, 200.0),
            make_payment(&k, 2, 1, 1, true, 100.0),
            make_payment(&k, 3, 1, 2, true, 100.0),
        ];
        let data = build(Some(k), Some(&live(vec![], expenses, payments)), None);
        assert!((data.user_total(ParticipantId::from_row(1)) - 100.0).abs() < 0.01, "got {}", data.user_total(ParticipantId::from_row(1)));
    }

    #[test]
    fn user_total_sums_across_expenses_and_is_zero_without_any() {
        let k = test_key();
        let expenses = vec![
            make_expense(&k, 1, "Pizza", 30.0, ExpenseType::Expense, "2025-01-01"),
            make_expense(&k, 2, "Taxi", 20.0, ExpenseType::Expense, "2025-01-02"),
        ];
        let payments = vec![
            make_payment(&k, 1, 1, 1, true, 30.0),
            make_payment(&k, 2, 2, 1, true, 20.0),
        ];
        let data = build(Some(k), Some(&live(vec![], expenses, payments)), None);
        assert!((data.user_total(ParticipantId::from_row(1)) - 50.0).abs() < 0.01);
        assert_eq!(data.user_total(ParticipantId::from_row(99)), 0.0, "a user with no debt rows owes nothing");
        assert_eq!(ProjectData::default().user_total(ParticipantId::from_row(1)), 0.0);
    }

    #[test]
    fn payor_label_reads_the_index() {
        let k = test_key();
        let users = vec![make_user(&k, 7, "Alice"), make_user(&k, 8, "Bob")];
        let one = vec![make_payment(&k, 1, 1, 7, false, 10.0), make_payment(&k, 2, 1, 8, true, 10.0)];
        let data = build(Some(k), Some(&live(users.clone(), vec![expense(&k, 1, "Pizza", "2025-01-01")], one)), None);
        assert_eq!(data.payor_label(ExpenseId::from_row(1)), "Alice");

        let two = vec![
            make_payment(&k, 1, 1, 7, false, 5.0),
            make_payment(&k, 2, 1, 8, false, 5.0),
        ];
        let data = build(Some(k), Some(&live(users, vec![expense(&k, 1, "Pizza", "2025-01-01")], two)), None);
        assert_eq!(data.payor_label(ExpenseId::from_row(1)), "2 personnes");
        assert_eq!(data.payor_label(ExpenseId::from_row(99)), "inconnu", "an expense nobody paid");
    }

    fn dp(user_id: i32, is_debt: bool, amount: f64) -> DecryptedPayment {
        DecryptedPayment {
            id: 0,
            expense_id: ExpenseId::from_row(1),
            user_id: ParticipantId::from_row(user_id),
            is_debt,
            amount,
            created_at: DateTime::default(),
        }
    }

    #[test]
    fn summary_of_nothing_is_empty() {
        let s = summary_from_payments(&[], &HashSet::new());
        assert!(s.summary.is_empty());
        assert!(s.reimbursement_suggestions.is_empty());
    }

    #[test]
    fn the_payer_is_owed_and_the_debtor_owes() {
        let s = summary_from_payments(&[dp(1, false, 30.0), dp(2, true, 30.0)], &HashSet::new());
        assert!(s.summary[&ParticipantId::from_row(1)] > 0.0, "payer should have positive balance");
        assert!(s.summary[&ParticipantId::from_row(2)] < 0.0, "debtor should have negative balance");
        assert!((s.summary[&ParticipantId::from_row(1)] + s.summary[&ParticipantId::from_row(2)]).abs() < 0.01, "net must be zero");
    }

    #[test]
    fn a_split_expense_balances() {
        let s = summary_from_payments(&[dp(1, false, 30.0), dp(2, true, 15.0), dp(3, true, 15.0)], &HashSet::new());
        assert!((s.summary[&ParticipantId::from_row(1)] - 30.0).abs() < 0.01);
        assert!((s.summary[&ParticipantId::from_row(2)] + 15.0).abs() < 0.01);
        assert!((s.summary[&ParticipantId::from_row(3)] + 15.0).abs() < 0.01);
        assert_eq!(s.reimbursement_suggestions.len(), 2);
    }

    #[test]
    fn the_suggestion_points_from_debtor_to_payer() {
        let s = summary_from_payments(&[dp(1, false, 100.0), dp(2, true, 100.0)], &HashSet::new());
        assert_eq!(s.reimbursement_suggestions.len(), 1);
        let sug = &s.reimbursement_suggestions[0];
        assert_eq!(sug.user_id_debtor, ParticipantId::from_row(2));
        assert_eq!(sug.user_id_payer, ParticipantId::from_row(1));
        assert!((sug.amount - 100.0).abs() < 0.01);
    }

    /// A row that will not open is dropped by the pass, so it never reaches the summary - one
    /// corrupt payment must not take the whole project's balances down with it.
    #[test]
    fn a_corrupt_payment_is_dropped_not_surfaced() {
        let k = test_key();
        let mut bad = make_payment(&k, 2, 1, 99, true, 50.0);
        bad.payload.ct = "not_valid_base64!!!".to_string();
        let payments = vec![make_payment(&k, 1, 1, 1, false, 20.0), bad];
        let expenses = vec![expense(&k, 1, "Pizza", "2025-01-01")];
        let data = build(Some(k), Some(&live(vec![], expenses, payments)), None);
        assert_eq!(data.payments.len(), 1, "the corrupt row must be dropped");
        assert!(data.summary.summary.contains_key(&ParticipantId::from_row(1)));
        assert!(!data.summary.summary.contains_key(&ParticipantId::from_row(99)));
    }
}
