use shared::time::DateTime;
use api::account_projects::account_projects_controller::{
    batch_upsert_account_projects, get_account_projects,
};
use api::auth::auth_controller::me;
use api::users::users_controller::get_users_by_project_id;
use dioxus::fullstack::Json;
use dioxus::prelude::*;
use crate::tid;
use shared::{Account, AccountProject, EditableProject, ProjectDto, ProjectPayload, ProjectStatus};
use uuid::Uuid;

use std::collections::HashSet;

use crate::common::{
    apply_pull, clear_user_id, copy_missing, error_message, haptic, is_offline_error, key_offer_shown, is_rate_limited, key_of,
    forget_left, leave_project_and_forget, left_elsewhere, mark_converted, mark_synced, pending,
    read_from_ls, set_cached_projects_list, sleep, to_push, update_ls, use_reconnect, is_server_down,
    update_project_fresh, use_device_cache, use_switch_tab, enqueue, Queue, QUICK_ADD,
    write_to_ls,
    MeAnswered, MeRetry, ConfirmModal, Mascot, MascotPose, PageTitle,
    Flash, DockTab, Haptic, SegmentThumb, LocalStorageState, OpKind, ProjectEdit, ProjectKey, ProjectTile, PullToRefresh,
    QueuedOp, SpeedDialAction, SpeedDialFab, LEAVE_CONFIRM_MESSAGE, LEAVE_CONFIRM_TITLE, LEAVE_UNSENT,
};
use crate::common::account_sync::nothing_to_reconcile;
use crate::common::local_storage::{drop_spent_set_aside, remove_quarantined_ls, restore_set_aside, set_aside_projects};
use crate::common::fx_cache::read_fx;
use crate::common::recent;
use crate::common::offline_queue::{dropped_with_project, forget_project};
use crate::crypto::decrypt_json;
use crate::conversion::{conversion_plan, rows_verdicts, Verdict};
use crate::rotation_flow::{adopt_all, lost_projects, rotated_among, rotated_ids, use_adopt_retry, Holder};
use crate::decrypted::{project_status, status_edit};
use crate::expenses::helpers::my_spending::{cached_ledgers, keep_rules, sync_all, synced_ledgers, synced_rules, park_rules};
use crate::expenses::{EditProjectModal, OPEN_REIMBURSEMENTS};
use crate::icons::{ChartIcon, ChevronRightIcon, ImportIcon, KeyIcon, LinkIcon, LockIcon, PlusIcon, WalletIcon, ICON_HEADER};
use crate::payment_methods::refill_project_copies;
use crate::projects::home::{row_subtitle, BalanceCard, RowBalance};
use crate::projects::home_balances::{debts, glance, home_currency, totals, Debt, ProjectGlance};
use crate::projects::personal::{personal_project, PersonalExpenseSheet};
use crate::common::{QuickAdd, ScanSource};
use crate::expenses::helpers::scan_prefill::ScanPrefill;
use crate::expenses::hooks::use_receipt_scan::use_receipt_scan;
use crate::projects::project_row_sheet::ProjectRowSheet;
use crate::projects::personal_cards::{PersonalCreateSheet};
use crate::projects::import_flow::use_json_import;
use crate::projects::reminders::{self, Reminded};
use crate::projects::dock_notice::DockNotice;
use crate::projects::onboarding::OnboardingChoice;
use crate::projects::{AddProjectModal, ImportTricountModal, JoinProjectModal, JsonImportSheets};
use crate::friends::friends_service::my_private_key;
use crate::friends::{use_friends, use_requests_after_verification, Friends, InvitationsCard, NotificationsBell, NotificationsSheet};
use crate::route::Route;

/// Whether anything has been archived. The filter is noise until something has been, so the page
/// renders no control at all while this is false - which is most devices, most of the time.
///
/// `Closed` does not count: it is a distinct status that stays in the list, and only `Archived`
/// hides a row.
fn has_archived(state: &LocalStorageState) -> bool {
    state.cached_projects_list.iter().flatten().any(|p| status_of(state, p) == ProjectStatus::Archived)
}

fn status_of(state: &LocalStorageState, p: &ProjectDto) -> ProjectStatus {
    project_status(state.projects.iter().find(|lp| lp.project_id == p.id).and_then(key_of).as_ref(), p)
}

const CONVERSION_PACE_MS: u32 = 1_000;

/// The list as the last sync wrote it, minus what this device no longer holds and what lost its
/// key since: neither may be drawn as a live row (the second shows under `LostProjects`).
fn live_cached_list(state: &LocalStorageState) -> Option<Vec<ProjectDto>> {
    let live = |id: Uuid| state.projects.iter().any(|p| p.project_id == id && !p.key_rotated);
    let list = state.cached_projects_list.as_ref()?;
    Some(list.iter().filter(|p| live(p.id)).cloned().collect())
}

/// The sync's list, plus the cached row of each project whose switch waits on `me()`: its sync
/// carried no project, and it is neither lost nor locked yet.
fn with_deferred(mut fresh: Vec<ProjectDto>, state: &LocalStorageState, deferred: &[Uuid]) -> Vec<ProjectDto> {
    let cached = state.cached_projects_list.iter().flatten();
    let kept: Vec<ProjectDto> =
        cached.filter(|p| deferred.contains(&p.id) && !fresh.iter().any(|f| f.id == p.id)).cloned().collect();
    fresh.extend(kept);
    fresh
}

const LIST_RESYNC_MS: i64 = 30_000;

/// When the list last synced, for which projects, under which `resource_version` and in which
/// `recent` epoch.
#[derive(Clone, PartialEq, Debug)]
struct ListSync {
    at_ms: i64,
    ids: Vec<Uuid>,
    version: u64,
    epoch: u64,
}

thread_local! {
    static LAST_LIST_SYNC: std::cell::RefCell<Option<ListSync>> = const { std::cell::RefCell::new(None) };
}

fn synced_within(last: Option<&ListSync>, ids: &[Uuid], version: u64, now_ms: i64, epoch: u64) -> bool {
    last.is_some_and(|l| l.ids == ids && l.version == version && l.epoch == epoch && (0..LIST_RESYNC_MS).contains(&(now_ms - l.at_ms)))
}

/// Client-side only: the server's thread serves every visitor, and a throttle there would answer
/// one with another's empty store.
const THROTTLES: bool = cfg!(any(target_arch = "wasm32", target_os = "android", target_os = "ios"));

fn list_synced_recently(ids: &[Uuid], version: u64) -> bool {
    THROTTLES
        && LAST_LIST_SYNC.with(|last| synced_within(last.borrow().as_ref(), ids, version, DateTime::now_utc().unix_millis(), recent::epoch()))
}

/// The projects the last list sync could serve: from `KEY_LIFECYCLE_FROM` one held without its key
/// is dropped by the server, so a key arriving for it changes the list as a new project would.
fn keyed_ids(state: &LocalStorageState) -> Vec<Uuid> {
    state.projects.iter().filter(|p| key_of(p).is_some()).map(|p| p.project_id).collect()
}

thread_local! {
    static ACCOUNT_PROJECTS: std::cell::RefCell<Option<recent::Recent<Vec<AccountProject>>>> = const { std::cell::RefCell::new(None) };
}

fn note_list_sync(ids: Vec<Uuid>, version: u64, since: recent::Since) {
    if THROTTLES {
        let at_ms = DateTime::now_utc().unix_millis();
        LAST_LIST_SYNC.with(|last| *last.borrow_mut() = Some(ListSync { at_ms, ids, version, epoch: since.epoch() }));
    }
}

/// A pull bumps `pulls`, which the reconciliation's effect reads, and empties the two answers the
/// conversion waits for, so it waits for the fresh ones.
#[derive(Clone, Copy)]
struct Reconcile {
    pulls: Signal<u64>,
    account_answer: Signal<Option<Vec<AccountProject>>>,
    verdicts: Signal<Option<Vec<Verdict>>>,
}

impl Reconcile {
    fn superseded(&self, pull: u64) -> bool {
        *self.pulls.peek() != pull
    }
}

fn reconcile_for(auth: Signal<Option<Account>>, key: Signal<Option<[u8; 32]>>, reconcile: Reconcile) -> Option<(Account, Option<[u8; 32]>, u64)> {
    let pull = (reconcile.pulls)();
    Some((auth()?, key(), pull))
}

/// A pull reads again the list with its balances and reminders, the bell's friends, the invitations
/// and the account's projects.
fn read_again<T>(mut list: Resource<T>, friends: Friends, mut invitations: Signal<u64>, mut reconcile: Reconcile) {
    recent::forget_all();
    friends.reload();
    invitations += 1;
    reconcile.account_answer.set(None);
    reconcile.verdicts.set(None);
    reconcile.pulls += 1;
    list.restart();
}

/// Shaped like the grouped list it stands in for: one card of rows, tile, two lines and a balance.
#[component]
fn ProjectListSkeleton() -> Element {
    rsx! {
        div { class: "list-group shrink-0", style: "--separator-inset: 4.375rem", aria_hidden: "true",
            for _ in 0..4u8 {
                div { class: "flex items-center gap-3 px-4 py-3",
                    div { class: "skeleton size-[2.625rem] shrink-0 rounded-[13px]" }
                    div { class: "flex-1 flex flex-col gap-1.5",
                        div { class: "skeleton h-4 w-2/3" }
                        div { class: "skeleton h-3 w-1/2" }
                    }
                    div { class: "skeleton h-4 w-16" }
                }
            }
        }
    }
}

/// The projects of a list sync whose row lacks the gain rule or a claim tag secret, with the key
/// this device held for each when it synced. Last modified last: every write moves the row's
/// `updated_at`, which orders the list, so writing from the bottom up leaves the list in the order
/// it had.
fn gain_rule_due_among(before: &LocalStorageState, syncs: &[shared::ProjectSync]) -> Vec<(Uuid, [u8; 32])> {
    syncs
        .iter()
        .rev()
        .filter_map(|s| Some((s.project.as_ref()?, s.claim_secret_hash.map(|h| h.0))))
        .filter_map(|(p, stored)| {
            let entry = before.projects.iter().find(|e| e.project_id == p.id)?;
            let key = key_of(entry)?;
            let (manifested, pin, _) = crate::expenses::helpers::gain_rule::held(before, p.id, &key);
            crate::expenses::helpers::gain_rule::due(&key, p, manifested, pin, stored).then_some((p.id, key))
        })
        .collect()
}

#[component]
pub fn ProjectsPage() -> Element {
    let auth_ctx = use_context::<Signal<Option<Account>>>();
    let account_key_ctx = use_context::<Signal<Option<[u8; 32]>>>();
    let auth_answered = use_context::<Signal<MeAnswered>>();
    let me_retry = use_context::<Signal<MeRetry>>();
    let adopt_retry = use_adopt_retry();
    let ls_ctx = use_context::<Signal<LocalStorageState>>();
    let pending_ops = use_context::<Signal<Queue>>();
    // False first so SSR and the first client render agree; the client-only effect corrects it
    // after hydration. `peek` stops the effect subscribing to its own write.
    let mut show_archived = use_signal(|| false);
    use_effect(move || {
        let stored = read_from_ls().show_archived;
        if stored != *show_archived.peek() {
            show_archived.set(stored);
        }
    });

    let mut show_add_project = use_signal(|| false);
    let mut show_import_tricount = use_signal(|| false);
    let json_import = use_json_import();
    let mut show_join_project = use_signal(|| false);
    let mut show_personal_expense = use_signal(|| false);
    let mut receipt_scan = use_receipt_scan(show_personal_expense);
    let mut link_prefill = use_signal(|| None::<ScanPrefill>);
    let mut show_personal_create = use_signal(|| false);
    let switch = use_switch_tab();
    let friends = use_friends(true);
    use_requests_after_verification(friends);
    let bell_open = use_signal(|| false);
    let invitations = use_signal(|| 0u64);

    // What the account and the list's sync each answered, for the conversion further down. It needs
    // both, and must not start before reconciliation has dropped the projects left elsewhere.
    let account_answer: Signal<Option<Vec<AccountProject>>> = use_signal(|| None);
    let mut verdicts: Signal<Option<Vec<Verdict>>> = use_signal(|| None);
    let reconcile = Reconcile { pulls: use_signal(|| 0), account_answer, verdicts };
    let mut gain_rule_due: Signal<Vec<(Uuid, [u8; 32])>> = use_signal(Vec::new);

    // Reconciliation, both directions. Reads `account_key_ctx` as well as `auth_ctx` so it re-runs
    // when either resolves - on a fresh login both are set before this page renders, but a session
    // restored from the cookie resolves `me()` after the key is already seeded, and a device that
    // signs in later must still push what it was holding beforehand. A pull runs it again.
    let first_reconcile = use_hook(|| std::rc::Rc::new(std::cell::Cell::new(true)));
    use_effect(move || {
        let Some((account, account_key, pull)) = reconcile_for(auth_ctx, account_key_ctx, reconcile) else {
            return;
        };
        let reuse = first_reconcile.replace(false);
        spawn(async move {
            if let Some(ak) = &account_key {
                crate::auth::account_key::note_replaced(&read_from_ls(), account.id, ak);
            }
            let kept = reuse.then(|| recent::reuse(&ACCOUNT_PROJECTS, Some(account.id))).flatten();
            if let Some(server) = kept.filter(|s| nothing_to_reconcile(&read_from_ls(), s, &account, account_key.as_ref())) {
                let mut account_answer = account_answer;
                account_answer.set(Some(server));
                return;
            }
            let since = recent::since();
            let Ok(server) = get_account_projects().await else { return };
            crate::common::claim_tags::settle_tags_sent(&server);

            // Forget first: a project this account was seen holding that it no longer holds was
            // left on another device, unless a rotation removed the account (D14). Dropped before
            // the push reads the store, or it would be pushed straight back and the leave undone.
            // See common::account_sync.
            let reset = crate::auth::recovery_flow::memberships_reset(&read_from_ls(), &account);
            let left = if reset { vec![] } else { left_elsewhere(&read_from_ls(), &server, account.id) };
            if !left.is_empty() {
                let Ok(rotated) = rotated_among(&read_from_ls(), &left).await else { return };
                let mut forgotten = Vec::new();
                update_ls(ls_ctx, |state| forgotten = forget_left(state, &left, &rotated));
                if !forgotten.is_empty() {
                    forgotten.iter().for_each(|&project_id| forget_project(pending_ops, project_id));
                }
            }

            // Push next: what this device holds and the account does not. Without it a project
            // created while logged out never reaches `account_projects`, so no other device - and
            // no escrow - ever learns about it.
            let push = to_push(&read_from_ls(), &server, account_key.as_ref(), Some(&account));
            if left.is_empty() && push.is_empty() {
                recent::keep(&ACCOUNT_PROJECTS, account.id, since, server.clone());
            }
            let mut rejected: Vec<Uuid> = vec![];
            let mut accepted: Vec<Uuid> = vec![];
            let mut pushed = true;
            if !push.is_empty() {
                let written = batch_upsert_account_projects(Json(push.clone())).await;
                crate::auth::account_key::note(&written);
                pushed = written.is_ok();
                if let Ok(result) = written {
                    crate::common::claim_tags::note_tags_sent(&push, &server, &result);
                    rejected = result.identity_rejected;
                    accepted = result.accepted;
                }
            }
            if reset && pushed {
                update_ls(ls_ctx, |state| {
                    state.membership_epochs.insert(account.id, account.membership_epoch);
                });
            }

            // A project claimed here that the account's shared payment methods never reached -
            // saved on a device without its key, or claimed since. Refilled from a `me()` made
            // now, never from `account` above: that one is as old as this session, and a copy
            // derived from it could restore what another device has since withdrawn. An account
            // with no methods has nothing to copy, and its projects stay "missing" for ever: it
            // only decides whether to ask.
            if let Some(ak) = account_key {
                if account.payment_methods.is_some() && copy_missing(&read_from_ls(), &server) {
                    if let Ok(Some(fresh)) = me().await {
                        let _ = refill_project_copies(&fresh, &ak).await;
                        // Guarded: this effect reads `auth_ctx`, and a refill the server refused
                        // would otherwise re-run it forever.
                        if fresh != account {
                            let mut auth_ctx = auth_ctx;
                            auth_ctx.set(Some(fresh));
                        }
                    }
                }
            }

            // A pull since sent a newer read: this older answer could bring back a project it left.
            if reconcile.superseded(pull) {
                return;
            }
            let own_private_key = account_key.and_then(|ak| my_private_key(&account, &ak, ls_ctx.peek().raw_wraps_ok(account.id)));
            update_ls(ls_ctx, |state| {
                apply_pull(state, &server, account_key.as_ref(), account.id, own_private_key);
                mark_synced(state, &accepted, account.id);
                // The identity this device pushed is held by another account. Drop it locally so the
                // "who am I?" picker reopens, and so `to_push` stops re-sending a claim that will be
                // refused again on every load - the server has no second way to say no.
                //
                // Only when the account holds no identity of its own here. If it does, `apply_pull`
                // just installed that one and it is the right answer: clearing on top of it would
                // throw away a perfectly valid identity and demand a pointless re-pick.
                for project_id in &rejected {
                    let account_has_one = server
                        .iter()
                        .any(|p| p.project_id == *project_id && p.user_id.is_some());
                    if !account_has_one {
                        clear_user_id(state, *project_id);
                    }
                }
            });
            crate::common::creator_proof::claim_created_projects(ls_ctx).await;
            if reconcile.superseded(pull) {
                return;
            }

            let mut account_answer = account_answer;
            account_answer.set(Some(server));
        });
    });

    let resource_version = use_context::<Signal<u64>>();

    // Every membership, archived or not: the toggle only filters what renders. Skipping the
    // archived ones meant a project un-archived on another device stayed archived here.
    // A memo, not `ls_ctx()` in the resource: every `update_ls` would re-send the batch, and the
    // login sync writes once per converted project - enough to trip nginx's burst limit (429).
    let project_ids = use_memo(move || ls_ctx.read().projects.iter().map(|p| p.project_id).collect::<Vec<Uuid>>());

    // Every group's ledger and the list itself: this device's cache at once, then what the
    // resource's sync answers.
    let mut ledgers = use_device_cache(|| cached_ledgers(&read_from_ls(), Uuid::nil()));
    let cached_shown = use_device_cache(|| live_cached_list(&read_from_ls()));
    let mut synced = use_signal(|| false);

    // The keyed shell remounts this page on every back: its first run reuses a sync this recent.
    // Pull to refresh, an accepted invitation or a replayed project edit run it again.
    let first_run = use_hook(|| std::rc::Rc::new(std::cell::Cell::new(true)));
    let mut projects = use_resource(move || {
        let first = first_run.replace(false);
        async move {
            let version = resource_version();
            adopt_retry.track();
            let ids = project_ids();
            if ids.is_empty() {
                return Ok(vec![]);
            }
            let keyed = keyed_ids(&read_from_ls());
            if first && list_synced_recently(&keyed, version) {
                if let Some(list) = live_cached_list(&read_from_ls()) {
                    synced.set(true);
                    return Ok(list);
                }
            }
            // One request for the list and every group's balances: one per project tripped the
            // proxy's burst limit on accounts with a few groups.
            let since = recent::since();
            let mut result = sync_all(ids.clone()).await;
            // D17: a rotated project switches through a box or the escrow, then syncs under the new
            // key; one nothing reaches keeps a row (`lost_projects`) that opens artboard T10.
            let rotated = result.as_ref().map(|(_, syncs)| rotated_ids(syncs)).unwrap_or_default();
            let mut deferred = vec![];
            if !rotated.is_empty() {
                let holder = Holder::current(auth_answered, auth_ctx, account_key_ctx, me_retry);
                if holder == Holder::Unknown {
                    deferred = rotated.clone();
                }
                let adopted = adopt_all(ls_ctx, &rotated, &holder).await;
                if adopted.retry.is_empty() {
                    adopt_retry.settled();
                } else {
                    adopt_retry.schedule();
                    deferred.extend(adopted.retry);
                }
                if adopted.switched {
                    result = sync_all(ids.clone()).await;
                }
            }
            synced.set(true);
            let (before, syncs) = result?;
            if let (Some(account), Some(key)) = (auth_ctx.peek().clone(), *account_key_ctx.peek()) {
                let raw_ok = read_from_ls().raw_wraps_ok(account.id);
                spawn(crate::rotation_flow::ensure_member_keys(account, key, raw_ok, crate::rotation_flow::answered_epochs(&syncs)));
            }
            note_list_sync(keyed, version, since);
            let groups = synced_ledgers(&before, &syncs, Uuid::nil());
            let rules = synced_rules(since, &groups);
            match auth_ctx.peek().as_ref() {
                Some(account) => {
                    keep_rules(account.id, rules);
                }
                None if !auth_answered.peek().0 => park_rules(rules),
                None => {}
            }
            ledgers.set(groups);
            verdicts.set(Some(rows_verdicts(&before, &syncs)));
            gain_rule_due.set(gain_rule_due_among(&before, &syncs));
            let list = with_deferred(syncs.into_iter().filter_map(|s| s.project).collect(), &read_from_ls(), &deferred);
            // read_from_ls() and no `ls_ctx.set()` - deliberately *not* `update_ls`: this
            // closure reads `project_ids`, derived from `ls_ctx`, so refreshing the signal here
            // could re-run the resource. Safe as a disk-only write only because the cached list is read
            // back through `read_from_ls` (`has_archived` below) or the signal's own seed, and
            // because every other writer now bases on disk too.
            let mut state = read_from_ls();
            set_cached_projects_list(&mut state, list.clone());
            write_to_ls(&state);
            Ok(list)
        }
    });

    let is_online = use_context::<Signal<bool>>();
    use_reconnect(is_online, move || projects.restart());
    crate::common::returned::use_returned(crate::common::returned::LISTS_STALE_MS, move || projects.restart());

    use_effect(move || {
        if synced() && auth_answered().0 && auth_ctx.read().is_none() {
            spawn(crate::common::member_rotation::on_list_sync(ls_ctx));
        }
    });

    // The leak docs/plans/participant-links-encryption.md closes ties these expenses to this
    // account's email, so its devices convert every project they hold, opened or not - decided from
    // what the list and the account already answered (`conversion_plan`), so a project with nothing
    // left costs no request. The rest one at a time, paced: each is two to five requests, and back
    // to back on a fast link they outrun nginx's 10 a second within a dozen projects.
    let account_id = use_memo(move || auth_ctx.read().as_ref().map(|a| a.id));
    let mut converting = use_signal(|| false);
    let mut attempted: Signal<HashSet<Uuid>> = use_signal(HashSet::new);
    use_effect(move || {
        let Some(account) = account_id() else { return };
        if converting() {
            return;
        }
        let plan = {
            let (verdicts, answer) = (verdicts.read(), account_answer.read());
            let (Some(verdicts), Some(answer)) = (verdicts.as_ref(), answer.as_ref()) else { return };
            conversion_plan(&read_from_ls(), verdicts, answer, &attempted.peek())
        };
        if !plan.mark.is_empty() {
            update_ls(ls_ctx, |state| {
                for project_id in &plan.mark {
                    mark_converted(state, *project_id);
                }
            });
        }
        if plan.convert.is_empty() {
            return;
        }
        attempted.write().extend(plan.convert.iter().map(|(id, _)| *id));
        converting.set(true);
        spawn(async move {
            for (i, (project_id, key)) in plan.convert.into_iter().enumerate() {
                if i > 0 {
                    sleep(CONVERSION_PACE_MS).await;
                }
                if *account_id.peek() != Some(account) {
                    break;
                }
                let held = read_from_ls().projects.iter().any(|p| p.project_id == project_id && key_of(p) == Some(key));
                if held && crate::conversion::convert(key, project_id).await.is_ok() {
                    update_ls(ls_ctx, |state| mark_converted(state, project_id));
                }
            }
            converting.set(false);
        });
    });

    // SPEC 15.9.6 and backlog 25.18 S1: every project the list synced that still lacks the gain rule
    // or a claim tag secret, signed in or not.
    use_effect(move || {
        let due = gain_rule_due();
        if !due.is_empty() {
            spawn(async move {
                crate::expenses::helpers::gain_rule::write_batch(due).await;
            });
        }
    });

    // Personal projects are for accounts only: signed out, the shortcut never shows.
    let personal = use_memo(move || match (&*projects.read(), auth_ctx()) {
        (Some(Ok(list)), Some(_)) => personal_project(list, &ls_ctx.read()),
        _ => None,
    });

    // The personal sheet sent this device to sign up or in: once signed in, it reopens there, unless
    // the account already has its personal project (docs/plans/onboarding-ux.md, change 6).
    use_effect(move || {
        let (Some(account), Some(key)) = (auth_ctx(), account_key_ctx()) else { return };
        if !matches!(&*projects.read(), Some(Ok(_))) || !read_from_ls().personal_after_sign_in {
            return;
        }
        let has_one = crate::preferences::personal_named(&account, Some(&key)) != crate::preferences::PersonalNamed::Nothing
            || ls_ctx.peek().personal_project.is_some();
        update_ls(ls_ctx, |state| state.personal_after_sign_in = false);
        if !has_one {
            show_personal_create.set(true);
        }
    });

    // `counted://add` and `counted://scan`: the form or the camera once the list is known, or the
    // page as is when there is no personal project to add to - its card offers to create one.
    use_effect(move || {
        if QUICK_ADD.read().is_none() || projects.read().is_none() {
            return;
        }
        let Some(quick) = QUICK_ADD.write().take() else { return };
        if personal().is_none() {
            return;
        }
        match quick {
            QuickAdd::Scan if receipt_scan.available() => receipt_scan.start.call(ScanSource::Camera),
            QuickAdd::Scan => show_personal_expense.set(true),
            QuickAdd::Form { name, amount } => {
                link_prefill.set(Some(ScanPrefill { name, amount, ..Default::default() }));
                show_personal_expense.set(true);
            }
        }
    });

    let currency = use_memo(move || home_currency(personal().map(|p| p.currency), &ledgers.read()));
    let home_totals = use_memo(move || totals(&ledgers.read(), &currency(), read_fx().as_ref()));
    let home_debts = use_memo(move || debts(&ledgers.read()));
    let glance_of = move |id: Uuid| ledgers.read().iter().find(|l| l.project_id == id).map(glance);

    let mut flash = use_context::<Signal<Option<Flash>>>();
    let on_pay = move |project_id: Uuid| {
        *OPEN_REIMBURSEMENTS.write() = Some(project_id);
        navigator().push(Route::ExpensesPage { project_id });
    };
    let on_remind = move |debt: Debt| {
        haptic(Haptic::Light);
        let signed_in = auth_ctx.peek().is_some();
        spawn(async move {
            match reminders::remind(&debt, signed_in).await {
                Reminded::Sent => flash.set(Some(Flash::ok(tid!("home-remind-sent")))),
                Reminded::Share => reminders::share(&debt, flash).await,
            }
        });
    };

    let reminders = use_signal(Vec::new);
    let first_reminders = use_hook(|| std::rc::Rc::new(std::cell::Cell::new(true)));
    use_effect(move || {
        let loaded = matches!(&*projects.read(), Some(Ok(_)));
        if let Some(account) = account_id().filter(|_| loaded) {
            reminders::load(reminders, account, first_reminders.replace(false));
        } else if loaded && auth_answered().0 {
            reminders::load_tagged(reminders);
        }
    });

    // read_from_ls(), not `cached_list`: archiving while online writes the project row on the server
    // and the resource writes the merged cache with `write_to_ls` alone - `ls_ctx` is never set on
    // that path, so it stays stale for the rest of the session and the filter would not appear
    // until a reload. Reading `projects` re-runs this once the resource has written.
    // False first, like `show_archived`: SSR reads an empty store, so reading it during render
    // would add a tablist the server markup lacks and break hydration.
    let mut archived_exist = use_signal(|| false);
    use_effect(move || {
        let _ = projects.read();
        let exist = has_archived(&read_from_ls());
        if exist != *archived_exist.peek() {
            archived_exist.set(exist);
        }
    });

    let choose_archived = move |value: bool| {
        // Not `update_ls`: refreshing the signal would restart the resource, which reads `ls_ctx`,
        // for a flag that only filters the rows already loaded. Safe as a disk-only write because
        // `show_archived` is read back with `read_from_ls`, never off the signal. Copied locally so
        // the closure stays Fn + Copy and both tabs can hold it.
        if show_archived() != value {
            haptic(Haptic::Selection);
        }
        let mut show_archived = show_archived;
        show_archived.set(value);
        let mut state = read_from_ls();
        state.show_archived = value;
        write_to_ls(&state);
    };

    // The rows of `list`. `banner` marks a list the server could not refresh: it is said above the
    // rows, and nothing offers to create from it.
    let list_view = move |list: Vec<ProjectDto>, banner: Option<String>| -> Element {
        let shown = |p: &&ProjectDto| show_archived() || status_of(&ls_ctx.peek(), p) != ProjectStatus::Archived;
        // The personal project has its own tab: no list here shows it, locked or lost included.
        let mine = ls_ctx.read().personal_project;
        let filtered: Vec<ProjectDto> = list.iter().filter(shown).filter(|p| Some(p.id) != mine).cloned().collect();
        let listed: Vec<Uuid> = list.iter().map(|p| p.id).chain(mine).collect();
        let lost = lost_projects(&ls_ctx.read(), &listed);
        let locked = locked_projects(&ls_ctx.read(), &listed);
        let live = banner.is_none();
        let empty = filtered.is_empty() && lost.is_empty() && locked.is_empty();
        // Archived groups mean someone who has been here before: no first-time question for them.
        let first_time = list.iter().all(|p| Some(p.id) == mine);
        rsx! {
            if let Some(text) = banner {
                div { id: "projects-cached-banner", role: "alert",
                    class: "alert alert-warning alert-soft text-sm",
                    "{text}"
                }
            }
            if empty && live && first_time {
                OnboardingChoice {
                    on_share: move |_| show_add_project.set(true),
                    on_track: move |_| if mine.is_some() { switch.call(DockTab::Personal) } else { show_personal_create.set(true) },
                }
            } else if empty {
                div { id: "projects-none", class: "flex flex-col items-center gap-3 py-12 text-center",
                    Mascot { pose: MascotPose::Empty }
                    span { class: "font-display font-bold text-[1.375rem] text-balance", {tid!("projects-empty")} }
                    if live {
                        button {
                            id: "projects-none-share",
                            r#type: "button",
                            class: "btn btn-primary mt-2 w-full max-w-80",
                            onclick: move |_| {
                                haptic(Haptic::Light);
                                show_add_project.set(true);
                            },
                            {tid!("onboarding-share")}
                        }
                    }
                }
            } else {
                div { id: "projects-list", class: "list-group shrink-0", style: "--separator-inset: 4.375rem",
                    for project in filtered.into_iter() {
                        ProjectCard { key: "{project.id}", glance: glance_of(project.id), synced: synced(), project: project.clone(), on_change: move |_| projects.restart() }
                    }
                }
            }
            LostProjects { lost }
            LockedProjects { locked }
        }
    };
    let syncing_cached = projects.read().is_none() && cached_shown.read().is_some();

    rsx! {
        PageTitle { text: format!("{} · counted", tid!("nav-projects")) }
        div { class: "container app-container bg-base-100 overflow-auto p-4 pb-24 max-w-md w-full mx-auto flex flex-col gap-4",
            PullToRefresh { on_refresh: move |_| read_again(projects, friends, invitations, reconcile), busy: pending(&projects) }
            header { class: "nav-bar flex items-center justify-between min-h-14 pl-1",
                div { class: "flex items-center gap-2 min-w-0 overflow-hidden",
                    h1 { id: "projects-title", class: "font-display font-bold text-[1.625rem] tracking-tight min-w-0 truncate", {tid!("nav-projects")} }
                    if syncing_cached {
                        span { id: "projects-syncing", class: "loading loading-spinner loading-sm text-base-content/50", role: "status", aria_label: tid!("loading") }
                    }
                }
                div { class: "flex items-center shrink-0",
                    button {
                        id: "charts-open",
                        r#type: "button",
                        class: "btn btn-ghost btn-circle size-11 min-h-11",
                        aria_label: tid!("nav-charts"),
                        onclick: move |_| {
                            haptic(Haptic::Light);
                            navigator().push(Route::ChartsPage {});
                        },
                        ChartIcon { size: ICON_HEADER }
                    }
                    NotificationsBell { reminders, open: bell_open }
                    crate::auth::settings_button::SettingsButton {}
                }
            }
            NotificationsSheet { reminders, open: bell_open }

            // The personal project owes nobody: alone it would draw a card of zeros.
            if ledgers.read().iter().any(|l| Some(l.project_id) != ls_ctx.read().personal_project) {
                BalanceCard {
                    totals: home_totals(),
                    currency: currency(),
                    debts: home_debts(),
                    on_pay,
                    on_remind,
                }
            }

            crate::auth::recovery_ui::PendingResetBanner {}
            crate::auth::undelivered_notices::UndeliveredNoticeBanner {}
            crate::auth::keypair_banner::KeypairMismatchBanner {}
            InvitationsCard { on_accepted: move |_| projects.restart(), version: invitations }
            SetAsideProjects { on_restored: move |_| projects.restart() }

            // `show_archived` is an *include* flag, so the second tab is "All", not "Archived" -
            // labelling it the latter would promise a list that never renders.
            if archived_exist() {
                div { role: "tablist", class: "segmented tabs tabs-box bg-base-300 shadow-none grid grid-flow-col auto-cols-fr",
                    SegmentThumb { index: show_archived() as usize, count: 2 }
                    button {
                        id: "filter-active",
                        r#type: "button",
                        role: "tab",
                        aria_selected: !show_archived(),
                        class: if show_archived() { "tab flex-1 text-sm text-base-content/70" } else { "tab tab-active flex-1 text-sm font-semibold" },
                        onclick: move |_| choose_archived(false),
                        {tid!("projects-filter-active")}
                    }
                    button {
                        id: "filter-all",
                        r#type: "button",
                        role: "tab",
                        aria_selected: show_archived(),
                        class: if show_archived() { "tab tab-active flex-1 text-sm font-semibold" } else { "tab flex-1 text-sm text-base-content/70" },
                        onclick: move |_| choose_archived(true),
                        {tid!("projects-filter-all")}
                    }
                }
            }

            match &*projects.read() {
                // Still syncing: the list as this device last saw it, or a skeleton shaped like it.
                None => match cached_shown() {
                    Some(list) => list_view(list, None),
                    None => rsx! { ProjectListSkeleton {} },
                },
                // A refused refresh is no reason to drop a list already saved: nginx's 429 means this
                // client asked too fast, and `sync_all` has already retried once.
                Some(Err(e)) if is_offline_error(e) || is_rate_limited(e) || is_server_down(e) => {
                    let refused = is_rate_limited(e) || is_server_down(e);
                    // Disk, not the signal: the resource saves the list to disk only, so after a first
                    // sync in this session the signal can still hold none.
                    match live_cached_list(&read_from_ls()) {
                        Some(list) => list_view(
                            list,
                            Some(if refused { error_message(e) } else { tid!("projects-offline-banner") }),
                        ),
                        None if refused => rsx! {
                            div { role: "alert", class: "alert alert-error", "{error_message(e)}" }
                        },
                        None => rsx! {
                            div { class: "flex flex-col items-center gap-4 py-12 text-base-content/70",
                                Mascot { pose: MascotPose::Offline }
                                p { class: "font-semibold", {tid!("projects-no-local-data")} }
                                p { class: "text-sm text-center",
                                    {tid!("projects-no-local-data-hint")}
                                }
                            }
                        }
                    }
                }
                Some(Err(e)) => rsx! {
                    div { role: "alert", class: "alert alert-error", "{error_message(e)}" }
                },
                Some(Ok(list)) => list_view(list.clone(), None),
            }

            // FAB - fixed above the bottom dock, expands into import/join/create
            SpeedDialFab { id: "projects-fab", label: tid!("projects-add"),
                SpeedDialAction {
                    id: "import-action",
                    label: tid!("projects-import"),
                    icon: rsx! { ImportIcon {} },
                    onclick: move |_| json_import.open(),
                }
                SpeedDialAction {
                    id: "join-project-action",
                    label: tid!("projects-join"),
                    icon: rsx! { LinkIcon {} },
                    onclick: move |_| show_join_project.set(true),
                }
                SpeedDialAction {
                    id: "add-project-action",
                    label: tid!("projects-create"),
                    icon: rsx! { PlusIcon {} },
                    primary: personal().is_none(),
                    onclick: move |_| show_add_project.set(true),
                }
                if personal().is_some() || projects.read().as_ref().is_some_and(|r| r.is_ok()) {
                    SpeedDialAction {
                        id: "personal-expense-action",
                        label: tid!("projects-personal-expense"),
                        icon: rsx! { WalletIcon {} },
                        primary: personal().is_some(),
                        onclick: move |_| {
                            if personal().is_some() {
                                show_personal_expense.set(true);
                            } else {
                                show_personal_create.set(true);
                            }
                        },
                    }
                }
            }

            if show_personal_create() {
                PersonalCreateSheet {
                    currency: currency(),
                    on_close: move |_| show_personal_create.set(false),
                    on_created: move |_| switch.call(DockTab::Personal),
                }
            }

            if show_personal_expense() {
                if let Some(project) = personal() {
                    PersonalExpenseSheet {
                        project,
                        prefill: receipt_scan.prefill.read().clone().or(link_prefill()),
                        scanned: receipt_scan.prefill.read().is_some(),
                        on_close: move |_| {
                            show_personal_expense.set(false);
                            receipt_scan.prefill.set(None);
                            link_prefill.set(None);
                        },
                    }
                }
            }

            crate::widgets::WidgetHost { ledgers, synced }
            DockNotice {
                hold: show_personal_create() || show_personal_expense() || show_add_project() || show_import_tricount()
                    || show_join_project() || bell_open() || QUICK_ADD.read().is_some() || crate::widgets::WIDGET_PICK().is_some()
                    || key_offer_shown().is_some(),
            }

            if show_add_project() {
                AddProjectModal { on_close: move |_| show_add_project.set(false) }
            }
            if show_import_tricount() {
                ImportTricountModal { on_close: move |_| show_import_tricount.set(false) }
            }
            JsonImportSheets { import: json_import, on_tricount: move |_| show_import_tricount.set(true) }
            if show_join_project() {
                JoinProjectModal { on_close: move |_| show_join_project.set(false) }
            }
        }
    }
}

/// Projects whose key changed with nothing to switch to (D17). No name is left to show; the row
/// opens the page that says what happened and offers a new link or removal (artboard T10).
#[component]
fn LostProjects(lost: Vec<Uuid>) -> Element {
    let nav = use_navigator();
    if lost.is_empty() {
        return rsx! {};
    }
    rsx! {
        div { id: "projects-lost", class: "list-group shrink-0", style: "--separator-inset: 4.375rem",
            for project_id in lost.into_iter() {
                button {
                    id: "project-lost-{project_id}",
                    r#type: "button",
                    class: "flex items-center gap-3 px-4 py-3 text-start row-press",
                    onclick: move |_| { nav.push(Route::ExpensesPage { project_id }); },
                    span { class: "size-[2.625rem] shrink-0 rounded-[13px] bg-tile-amber text-tile-amber-content flex items-center justify-center",
                        KeyIcon {}
                    }
                    span { class: "flex-1 min-w-0 flex flex-col gap-0.5",
                        span { class: "font-semibold text-[0.9375rem] truncate text-base-content/70", {tid!("project-rotated-title")} }
                        span { class: "text-xs text-base-content/70 line-clamp-2", {tid!("project-rotated-row-hint")} }
                    }
                    span { class: "list-chevron", ChevronRightIcon {} }
                }
            }
        }
    }
}

/// A store once taken for damaged was kept beside an empty one: what it holds and this device does
/// not is offered, never put back unasked, since the file may have been planted.
#[component]
fn SetAsideProjects(on_restored: EventHandler<()>) -> Element {
    let mut ls_ctx = use_context::<Signal<LocalStorageState>>();
    let mut found = use_signal(|| 0usize);
    let mut deleting = use_signal(|| false);
    use_effect(move || {
        let state = ls_ctx.read();
        drop_spent_set_aside(&state);
        found.set(set_aside_projects(&state).len());
    });
    if found() == 0 {
        return rsx! {};
    }
    rsx! {
        div { id: "projects-set-aside", class: "rounded-box border border-base-300 bg-base-100 p-4 flex flex-col gap-3",
            div { class: "flex items-center gap-3",
                span { class: "size-[2.625rem] shrink-0 rounded-[13px] bg-tile-amber text-tile-amber-content flex items-center justify-center", KeyIcon {} }
                span { class: "flex-1 min-w-0 font-semibold text-[0.9375rem]", {tid!("set-aside-title", count: found() as i64)} }
            }
            div { class: "flex flex-wrap gap-2",
                button {
                    id: "set-aside-restore",
                    r#type: "button",
                    class: "btn btn-primary btn-sm",
                    onclick: move |_| {
                        let (state, landed) = restore_set_aside();
                        ls_ctx.set(state);
                        if landed {
                            on_restored.call(());
                        } else {
                            crate::common::local_storage::report_unsaved();
                        }
                    },
                    {tid!("participant-restore")}
                }
                button {
                    id: "set-aside-delete",
                    r#type: "button",
                    class: "btn btn-ghost btn-sm",
                    onclick: move |_| deleting.set(true),
                    {tid!("delete")}
                }
            }
        }
        if deleting() {
            ConfirmModal {
                title: tid!("set-aside-delete-title"),
                message: tid!("set-aside-delete-message"),
                confirm_label: tid!("delete"),
                action_sheet: true,
                on_cancel: move |_| deleting.set(false),
                on_confirm: move |_| {
                    deleting.set(false);
                    remove_quarantined_ls();
                    found.set(0);
                },
            }
        }
    }
}

/// Projects this device holds without their key that the list did not serve: from
/// `KEY_LIFECYCLE_FROM` the server answers only to the key's token, so nothing reaches the device to
/// draw a card with. A rotated one keeps its own row (`lost_projects`).
fn locked_projects(state: &LocalStorageState, listed: &[Uuid]) -> Vec<Uuid> {
    state
        .projects
        .iter()
        .filter(|p| key_of(p).is_none() && !p.key_rotated && !listed.contains(&p.project_id))
        .map(|p| p.project_id)
        .collect()
}

/// The locked card, from the store alone: no name to show, and tapping it asks for the share link.
#[component]
fn LockedProjects(locked: Vec<Uuid>) -> Element {
    let mut unlocking: Signal<Option<Uuid>> = use_signal(|| None);
    if locked.is_empty() {
        return rsx! {};
    }
    rsx! {
        div { id: "projects-locked", class: "list-group shrink-0", style: "--separator-inset: 4.375rem",
            for project_id in locked.into_iter() {
                button {
                    id: "project-card-{project_id}",
                    r#type: "button",
                    class: "flex items-center gap-3 px-4 py-3 text-start row-press",
                    onclick: move |_| {
                        haptic(Haptic::Light);
                        unlocking.set(Some(project_id));
                    },
                    span { class: "size-[2.625rem] shrink-0 rounded-[13px] bg-tile-amber text-tile-amber-content flex items-center justify-center",
                        LockIcon {}
                    }
                    span { class: "flex-1 min-w-0 flex flex-col gap-0.5",
                        span { class: "font-semibold text-[0.9375rem] truncate text-base-content/70", {tid!("missing-encryption-key-title")} }
                        span { class: "text-xs text-base-content/70 line-clamp-2", {tid!("project-locked-hint")} }
                    }
                    span { class: "list-chevron", ChevronRightIcon {} }
                }
            }
        }
        if let Some(project_id) = unlocking() {
            JoinProjectModal {
                expect_project_id: project_id,
                on_close: move |_| unlocking.set(None),
            }
        }
    }
}

#[derive(PartialEq, Props, Clone)]
struct ProjectCardProps {
    project: ProjectDto,
    /// What this device knows of the group's money and members; `None` before its first sync.
    glance: Option<ProjectGlance>,
    /// The page's syncs have answered, so `glance` is as fresh as it will get.
    synced: bool,
    on_change: EventHandler<()>,
}

#[component]
fn ProjectCard(props: ProjectCardProps) -> Element {
    let nav = use_navigator();
    let project = props.project.clone();
    let project_id = project.id;
    let mut show_edit_modal = use_signal(|| false);

    let is_online = use_context::<Signal<bool>>();
    let pending_ops = use_context::<Signal<Queue>>();
    let ls_ctx = use_context::<Signal<LocalStorageState>>();
    let mut flash = use_context::<Signal<Option<Flash>>>();
    let mut show_leave_confirm = use_signal(|| false);
    let mut show_unlock_modal = use_signal(|| false);

    // `ls_ctx.read()`, not `read_from_ls()`: the signal is authoritative now that every writer goes
    // through `update_ls`, and reading it subscribes - so a key arriving (escrow unwrapped by the
    // account sync, or the unlock modal) re-renders this card instead of leaving it locked until a
    // reload. `.read()`, not `ls_ctx()`, which would clone every cached row per card per render.
    let stored_key: Option<[u8; 32]> =
        ls_ctx.read().projects.iter().find(|p| p.project_id == project_id).and_then(key_of);

    let mut key_ctx = use_context_provider(|| ProjectKey(Signal::new(stored_key))).0;
    // The provider's initializer runs once, so without this the context stays `None` after an
    // unlock and `EditProjectModal` would refuse to save on a card that is visibly decrypted.
    use_effect(move || {
        if *key_ctx.peek() != stored_key {
            key_ctx.set(stored_key);
        }
    });

    // Long press anywhere opens the same sheet as the `...` trigger, so the whole card is the
    // target rather than a 32px button.
    let mut sheet_open = use_signal(|| false);

    let decrypted_project =
        stored_key.and_then(|k| decrypt_json::<ProjectPayload>(&k, &project.payload).ok());
    // No key, or a key that does not open this payload. Everything derived below is empty in that
    // case, which is what used to render as a blank card - so the card renders a locked state
    // instead, and offers the one action that fixes it.
    let locked = decrypted_project.is_none();
    let project_status =
        decrypted_project.as_ref().and_then(|p| p.status.clone()).unwrap_or_else(|| project.status.clone());
    let display_name = decrypted_project.as_ref().map(|p| p.name.clone()).unwrap_or_default();
    let display_emoji = decrypted_project.as_ref().and_then(|p| p.emoji());
    let display_currency =
        decrypted_project.as_ref().map(|p| p.currency.clone()).unwrap_or_default();
    let today = crate::common::local_today();
    let subtitle = {
        let mut parts: Vec<String> = props.glance.as_ref().map(|g| row_subtitle(g, today)).into_iter().collect();
        match project_status {
            ProjectStatus::Ongoing => {}
            ProjectStatus::Closed => parts.push(tid!("status-closed")),
            ProjectStatus::Archived => parts.push(tid!("status-archived")),
        }
        if parts.is_empty() { display_currency.clone() } else { parts.join(" · ") }
    };

    // Only for the edit sheet, and only once it opens: the row itself takes its member count from
    // the page's sync, so the list makes no participant request of its own.
    let users = use_resource(move || async move {
        if !show_edit_modal() {
            return Ok(vec![]);
        }
        crate::common::project_token::scope(project_id);
        get_users_by_project_id(project_id).await
    });

    // Offline this queues for replay and updates the cached list optimistically, so the card
    // reflects the new status until the queue drains.
    let queue_label = display_name.clone();
    let status_source = project.clone();
    let apply_status = move |status: ProjectStatus| {
        let payload = stored_key
            .and_then(|k| status_edit(&k, &status_source, &status).ok())
            .and_then(|e| e.payload);
        let on_change = props.on_change;
        if !is_online() {
            let queued = enqueue(pending_ops, QueuedOp::new(
                Uuid::new_v4(),
                &queue_label,
                OpKind::EditProject(ProjectEdit {
                    project_id,
                    name_description: None,
                    status: Some(status.clone()),
                    history: None,
                    emoji: None,
                }),
            ));
            if !queued {
                return;
            }
            update_ls(ls_ctx, |state| {
                if let Some(ref mut list) = state.cached_projects_list {
                    if let Some(p) = list.iter_mut().find(|p| p.id == project_id) {
                        p.status = status;
                        if let Some(payload) = payload {
                            p.payload = payload;
                        }
                    }
                }
            });
            on_change.call(());
            return;
        }
        spawn(async move {
            // Without the key nothing can be written into the payload; the column is all there is.
            let edit = |stored: &ProjectDto| match stored_key {
                Some(k) => status_edit(&k, stored, &status),
                None => Ok(EditableProject {
                    claim_secret_hash: None,
                    id: project_id,
                    payload: None,
                    status: Some(status.clone()),
                    history: None,
                    expected_iv: None,
                    notify_closed: false,
                    expected_rev: None,
                }),
            };
            if let Err(e) = update_project_fresh(project_id, edit).await {
                flash.set(Some(Flash::err(error_message(&e))));
            }
            on_change.call(());
        });
    };

    rsx! {
        div {
            id: "project-card-{project_id}",
            class: "relative flex items-center first:rounded-t-[20px] last:rounded-b-[20px] press-row",
            "data-synced": props.synced,
            "data-long-press": "long-press-project-{project_id}",
            button {
                id: "long-press-project-{project_id}",
                r#type: "button",
                hidden: true,
                tabindex: "-1",
                onclick: move |_| {
                    haptic(Haptic::Medium);
                    sheet_open.set(true);
                },
            }
            div {
            class: if locked { "flex-1 min-w-0 flex items-center gap-3 ps-4 pe-3 py-3 cursor-pointer" } else { "flex-1 min-w-0 flex items-center gap-3 px-4 py-3 cursor-pointer" },
            role: "button",
            tabindex: "0",
            // Locked opens the unlock modal instead: `ExpensesPage` would only reach
            // `MissingKeyScreen`, which is the same dead end one navigation further away.
            onclick: move |_| {
                if locked {
                    show_unlock_modal.set(true);
                } else {
                    nav.push(Route::ExpensesPage { project_id });
                }
            },
            onkeydown: move |e| {
                let key = e.key();
                if key == Key::Enter || key == Key::Character(" ".to_string()) {
                    e.prevent_default();
                    if locked {
                        show_unlock_modal.set(true);
                    } else {
                        nav.push(Route::ExpensesPage { project_id });
                    }
                }
            },
            if locked {
                span { class: "size-[2.625rem] shrink-0 rounded-[13px] bg-tile-amber text-tile-amber-content flex items-center justify-center",
                    LockIcon {}
                }
            } else {
                ProjectTile { name: display_name.clone(), id: project_id, emoji: display_emoji.clone() }
            }
            span { class: "flex-1 min-w-0 flex flex-col gap-0.5",
                if locked {
                    span { class: "font-semibold text-[0.9375rem] truncate text-base-content/70", {tid!("missing-encryption-key-title")} }
                    span { class: "text-xs text-base-content/70 line-clamp-2", {tid!("project-locked-hint")} }
                } else {
                    span { class: "font-semibold text-[0.9375rem] truncate", "{display_name}" }
                    span { class: "text-xs text-base-content/70 truncate", "{subtitle}" }
                }
            }
            if locked {
                span { class: "shrink-0 text-base-content/50", ChevronRightIcon {} }
            } else if let Some((balance, pending)) = props.glance.as_ref().and_then(|g| g.balance.map(|b| (b, g.pending))) {
                RowBalance { balance, pending, currency: display_currency.clone() }
            }
            }
            // The row's actions open on a long press; the trigger stays in the tab order for the
            // keyboard and is drawn only for a locked row, whose actions have no other way in.
            button {
                r#type: "button",
                class: if locked { "btn btn-ghost btn-circle btn-sm me-4" } else { "sr-only focus:not-sr-only focus:me-4" },
                aria_label: if locked { tid!("project-actions") } else { format!("{}, {display_name}", tid!("project-actions")) },
                aria_haspopup: "dialog",
                aria_expanded: sheet_open(),
                onclick: move |_| {
                    haptic(Haptic::Light);
                    sheet_open.set(true);
                },
                "..."
            }
        }
        if sheet_open() {
            ProjectRowSheet {
                title: if locked { tid!("missing-encryption-key-title") } else { display_name.clone() },
                locked,
                status: project_status.clone(),
                on_close: move |_| sheet_open.set(false),
                on_edit: move |_| show_edit_modal.set(true),
                on_unlock: move |_| show_unlock_modal.set(true),
                on_status: apply_status,
                on_leave: move |_| show_leave_confirm.set(true),
            }
        }
        if show_unlock_modal() {
            JoinProjectModal {
                expect_project_id: project_id,
                on_close: move |_| show_unlock_modal.set(false),
            }
        }
        if show_edit_modal() {
            if let Some(Ok(user_list)) = users.read().as_ref() {
                    EditProjectModal {
                        project: project.clone(),
                        users: user_list.clone(),
                        on_close: move |_| show_edit_modal.set(false),
                        on_saved: move |_| {
                            show_edit_modal.set(false);
                            props.on_change.call(());
                        },
                    }
            }
        }
        if show_leave_confirm() {
            ConfirmModal {
                title: tid!(LEAVE_CONFIRM_TITLE),
                message: match dropped_with_project(project_id) {
                    0 => tid!(LEAVE_CONFIRM_MESSAGE),
                    n => format!("{} {}", tid!(LEAVE_CONFIRM_MESSAGE), tid!(LEAVE_UNSENT, count: n as i64)),
                },
                confirm_label: tid!("leave"),
                on_cancel: move |_| show_leave_confirm.set(false),
                on_confirm: move |_| {
                    let on_change = props.on_change;
                    show_leave_confirm.set(false);
                    spawn(async move {
                        match leave_project_and_forget(ls_ctx, pending_ops, project_id).await {
                            // `leave_project_and_forget` already refreshed `ls_ctx`.
                            Ok(_) => {}
                            // Membership survives on the server, so keep the local entry -
                            // dropping it leaves a member nobody can remove.
                            Err(e) => flash.set(Some(Flash::err(e))),
                        }
                        on_change.call(());
                    });
                },
            }
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::{test_fixtures, LocalStorageProject};

    fn id(n: u8) -> Uuid {
        Uuid::from_bytes([n; 16])
    }

    fn project(n: u8, status: ProjectStatus) -> ProjectDto {
        ProjectDto {
            status,
            ..test_fixtures::make_project(&test_fixtures::TEST_KEY, id(n), "p", "EUR")
        }
    }

    fn state(member_ids: &[u8], cached: Option<Vec<ProjectDto>>) -> LocalStorageState {
        LocalStorageState {
            projects: member_ids
                .iter()
                .map(|n| LocalStorageProject { project_id: id(*n), ..Default::default() })
                .collect(),
            cached_projects_list: cached,
            ..Default::default()
        }
    }

    /// The home writes the key into every synced project lacking it, or the stored hash of its claim
    /// tag secret, that this device holds a key for, under the key it held at the sync.
    #[test]
    fn the_gain_rule_is_due_on_the_synced_projects_without_it_this_device_holds_a_key_for() {
        let key = test_fixtures::TEST_KEY;
        let sync = |project: ProjectDto| shared::ProjectSync {
            claim_secret_hash: None,
            reminder_handle_kid: None,
            manifest: None,
            list: None,
            delta: None,
            claims: None,
            data_version: 1,
            project: Some(project),
            users: None,
            expenses: None,
            payments: None,
            recurring: None,
            server_date: None,
            server_time: None,
            rotated: None,
        };
        let mut written = ProjectPayload::new_project("p".into(), "EUR".into(), None);
        written.take_gain_rule();
        let with_key = ProjectDto { payload: crate::crypto::encrypt_padded_json(&key, &written).unwrap(), ..project(2, ProjectStatus::Ongoing) };
        let mut before = state(&[1, 2, 3, 6], None);
        for entry in before.projects.iter_mut().filter(|e| e.project_id != id(3)) {
            entry.encryption_key = Some(crate::crypto::key_to_fragment(&key));
        }
        let syncs = vec![
            sync(project(1, ProjectStatus::Ongoing)),
            shared::ProjectSync { claim_secret_hash: written.claim_tag_secret().map(|s| shared::claim_tag::Bytes32(shared::claim_tag::claim_secret_hash(&s))), ..sync(with_key) },
            sync(project(3, ProjectStatus::Ongoing)),
            sync(project(4, ProjectStatus::Ongoing)),
            shared::ProjectSync { project: None, rotated: Some(id(5)), ..sync(project(5, ProjectStatus::Ongoing)) },
            sync(project(6, ProjectStatus::Archived)),
        ];
        assert_eq!(gain_rule_due_among(&before, &syncs), vec![(id(6), key), (id(1), key)], "the list's last first");
    }

    /// Backlog 0.395: a project this device keeps a manifest pin or floor for is due for no claim tag
    /// secret; one whose answer alone carries a manifest is, as in v1.
    #[test]
    fn a_held_manifest_leaves_no_secret_due_and_a_served_one_alone_does() {
        let key = test_fixtures::TEST_KEY;
        let mut written = ProjectPayload::new_project("p".into(), "EUR".into(), None);
        written.take_gain_rule();
        written.extra.remove(shared::CLAIM_TAG_SECRET);
        let row = |n| ProjectDto { payload: crate::crypto::encrypt_padded_json(&key, &written).unwrap(), ..project(n, ProjectStatus::Ongoing) };
        let manifest = shared::ServedManifest { e: 1, s: 1, mepoch: 1, count: 0, root: "r".into(), ext: None, mac: "m".into() };
        let sync = |n, manifest| shared::ProjectSync {
            claim_secret_hash: None,
            reminder_handle_kid: None,
            manifest,
            list: None,
            delta: None,
            claims: None,
            data_version: 1,
            project: Some(row(n)),
            users: None,
            expenses: None,
            payments: None,
            recurring: None,
            server_date: None,
            server_time: None,
            rotated: None,
        };
        let mut before = state(&[1, 2, 3], None);
        for entry in before.projects.iter_mut() {
            entry.encryption_key = Some(crate::crypto::key_to_fragment(&key));
        }
        let pin = crate::v2_manifest::Pin { epoch: 1, mepoch: 1, mac: [7; 32], ext: Vec::new() };
        before.projects[0].manifest_pin = Some(pin.clone());
        before.projects[1].manifest_floor = Some(pin);
        let syncs = vec![sync(1, None), sync(2, None), sync(3, Some(manifest))];
        assert_eq!(gain_rule_due_among(&before, &syncs), vec![(id(3), key)]);
    }

    #[test]
    fn a_held_project_without_its_key_keeps_a_row_the_list_no_longer_serves() {
        let mut s = state(&[1, 2, 3, 4], None);
        s.projects[1].encryption_key = Some(crate::crypto::key_to_fragment(&test_fixtures::TEST_KEY));
        s.projects[2].key_rotated = true;
        assert_eq!(locked_projects(&s, &[id(3)]), vec![id(1), id(4)], "2 holds its key, 3 lost it to a rotation");
        assert_eq!(locked_projects(&s, &[id(1)]), vec![id(4)], "1 is served, as a locked card below the floor");
        assert_eq!(keyed_ids(&s), vec![id(2)], "unlocking 1 or 4 changes what the last list sync covered");
    }

    #[test]
    fn the_cached_list_drops_what_this_device_left_and_what_lost_its_key() {
        let cached = vec![project(1, ProjectStatus::Ongoing), project(2, ProjectStatus::Ongoing), project(3, ProjectStatus::Ongoing)];
        let mut s = state(&[1, 3], Some(cached));
        s.projects[1].key_rotated = true;
        let ids: Vec<Uuid> = live_cached_list(&s).unwrap().iter().map(|p| p.id).collect();
        assert_eq!(ids, vec![id(1)], "2 was left here, 3 lost its key");
        assert_eq!(live_cached_list(&state(&[1], None)), None, "never synced: the skeleton");
    }

    /// A rotated project waiting on `me()` is in none of the list's three kinds of row, so the list
    /// it saves would lose it for good.
    #[test]
    fn a_project_whose_switch_waits_on_the_account_keeps_its_cached_row() {
        let cached = vec![project(1, ProjectStatus::Ongoing), project(2, ProjectStatus::Ongoing), project(3, ProjectStatus::Ongoing)];
        let s = state(&[1, 2, 3], Some(cached));
        let ids = |list: Vec<ProjectDto>| list.iter().map(|p| p.id).collect::<Vec<Uuid>>();
        let fresh = vec![project(1, ProjectStatus::Ongoing)];
        assert_eq!(ids(with_deferred(fresh.clone(), &s, &[id(2)])), vec![id(1), id(2)], "2 waits, 3 is gone from the server");
        assert_eq!(ids(with_deferred(fresh.clone(), &s, &[id(1)])), vec![id(1)], "never twice");
        assert_eq!(ids(with_deferred(fresh, &state(&[1, 2], None), &[id(2)])), vec![id(1)], "nothing cached to keep");
    }

    #[test]
    fn read_again_asks_the_friends_the_invitations_and_the_account_again() {
        use dioxus::dioxus_core::{ScopeId, VirtualDom};
        use crate::friends::FriendsStore;
        type Held = (Resource<()>, Friends, FriendsStore, Signal<u64>, Reconcile);
        thread_local! {
            static HELD: std::cell::Cell<Option<Held>> = const { std::cell::Cell::new(None) };
            static RECONCILED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
        }
        #[allow(non_snake_case)]
        fn Harness() -> Element {
            use_context_provider(|| Signal::new(None::<Account>));
            use_context_provider(|| Signal::new(None::<[u8; 32]>));
            use_context_provider(|| Signal::new(None::<Flash>));
            use_context_provider(|| Signal::new(LocalStorageState::default()));
            let store = crate::friends::use_friends_store();
            use_context_provider(|| store);
            let friends = use_friends(true);
            let list = use_resource(|| async {});
            let invitations = use_signal(|| 0u64);
            let (auth, key) = (use_signal(|| Some(Account::default())), use_signal(|| Some([7u8; 32])));
            let reconcile = Reconcile { pulls: use_signal(|| 0), account_answer: use_signal(|| Some(vec![])), verdicts: use_signal(|| Some(vec![])) };
            use_effect(move || {
                if reconcile_for(auth, key, reconcile).is_some() {
                    RECONCILED.set(RECONCILED.get() + 1);
                }
            });
            use_hook(|| HELD.set(Some((list, friends, store, invitations, reconcile))));
            rsx! {}
        }
        let mut dom = VirtualDom::new(Harness);
        dom.rebuild_in_place();
        dom.process_events();
        dom.process_events();
        assert_eq!(RECONCILED.get(), 1, "once on a render, without a pull");
        let (list, friends, store, invitations, reconcile) = HELD.take().unwrap();
        dom.in_scope(ScopeId::APP, || {
            let asked = store.next_read();
            assert!(!reconcile.superseded(0));
            read_again(list, friends, invitations, reconcile);
            assert!(reconcile.superseded(0), "a read sent before the pull lands no answer");
            assert!(store.next_read() > asked, "the bell's friends list");
            assert_eq!(*invitations.peek(), 1, "the invitations card");
            assert!(reconcile.account_answer.peek().is_none() && reconcile.verdicts.peek().is_none(), "the conversion waits for both fresh answers");
        });
        dom.process_events();
        dom.process_events();
        assert_eq!(RECONCILED.get(), 2, "the account's projects, once per pull (0.1024)");
    }

    #[test]
    fn the_list_resyncs_after_the_window_or_on_any_change() {
        let last = ListSync { at_ms: 1_000, ids: vec![id(1)], version: 2, epoch: 4 };
        assert!(synced_within(Some(&last), &[id(1)], 2, 1_000 + LIST_RESYNC_MS - 1, 4));
        assert!(!synced_within(Some(&last), &[id(1)], 2, 1_000 + LIST_RESYNC_MS, 4), "the window is over");
        assert!(!synced_within(Some(&last), &[id(1), id(2)], 2, 2_000, 4), "a project joined");
        assert!(!synced_within(Some(&last), &[id(1)], 3, 2_000, 4), "a replayed edit bumped the version");
        assert!(!synced_within(Some(&last), &[id(1)], 2, 500, 4), "a clock that went back");
        assert!(!synced_within(Some(&last), &[id(1)], 2, 2_000, 5), "the app came back, or a forget since (0.880)");
        assert!(!synced_within(None, &[id(1)], 2, 2_000, 4));
    }

    /// The filter is rendered only when this is true, so a false positive puts a dead control on
    /// the page of every user who has never archived anything.
    #[test]
    fn a_device_with_no_cache_shows_no_archived_filter() {
        assert!(!has_archived(&state(&[1, 2], None)));
    }

    #[test]
    fn ongoing_and_closed_projects_alone_show_no_archived_filter() {
        let s = state(
            &[1, 2],
            Some(vec![project(1, ProjectStatus::Ongoing), project(2, ProjectStatus::Closed)]),
        );
        assert!(!has_archived(&s));
    }

    #[test]
    fn one_archived_project_is_enough_to_show_the_filter() {
        let s = state(
            &[1, 2],
            Some(vec![project(1, ProjectStatus::Ongoing), project(2, ProjectStatus::Archived)]),
        );
        assert!(has_archived(&s));
    }
}
