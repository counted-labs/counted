//! The one project store, held by `AppLayout` for the life of the app.
//!
//! `AppLayout` never remounts, so this survives every navigation: opening an expense and coming
//! back reads already-decrypted data out of context instead of refetching and re-decrypting. The
//! store follows the route's project via [`project_id_of`] and fetches only when that changes - see
//! `docs/plans/expenses-tab-performance.md`.

use api::payments::payments_controller::sync_project_data;
use shared::time::DateTime;
use dioxus::prelude::*;
use crate::tid;
use shared::{Account, ProjectSync, NO_CACHED_VERSION};
use std::sync::Arc;
use uuid::Uuid;

use crate::common::{
    adopt_page_key, adopt_project_key, ensure_membership, key_answers, project_key, queued_expenses, read_from_ls,
    update_ls_if_changed, ClaimOutcome, Flash, LocalStorageState, ProjectKey, Queue,
};
use crate::expenses::helpers::expenses_page_helpers::{
    cache_live, cached_data_version, decide, key_for_project, resolved_for, For, Outcome,
};
use crate::expenses::helpers::expense_query::ExpenseQuery;
use crate::expenses::move_expense::MoveDraft;
use crate::ids::ExpenseId;
use crate::expenses::tabs::project_tabs::Tab;
use crate::expenses::helpers::project_data::{self, LiveData, ProjectData};
use crate::expenses::tabs::expenses_tab::{apply_mutation, ExpenseMutation};
use crate::recurring::materializer::use_recurring_materializer;
use crate::recurring::store::{self as recurring_store, RecurringData, RecurringSnapshot};
use crate::route::{project_id_of, Route};

/// The URL fragment, web only - no other target has one.
fn url_fragment() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        let hash = web_sys::window().and_then(|w| w.location().hash().ok()).unwrap_or_default();
        let frag = hash.trim_start_matches('#').to_string();
        (!frag.is_empty()).then_some(frag)
    }
    #[cfg(not(target_arch = "wasm32"))]
    None
}

/// Everything the project pages read. All `Copy` handles: the context is created once.
#[derive(Clone, Copy)]
pub struct ProjectStore {
    /// The page's one fetch. Outer `None` means no project has been opened yet.
    pub sync: Resource<Option<For<Result<ProjectSync, ServerFnError>>>>,
    /// Still-encrypted rows, resolved against the offline cache. Mutations patch this directly.
    pub live: Signal<Option<LiveData>>,
    /// The one decryption pass. **Check `data().project_id` before rendering it** - the store
    /// outlives any one page and still holds the previous project until the new sync lands.
    pub data: Memo<Arc<ProjectData>>,
    /// A share link opened without its `#fragment`: resolution failed for good.
    pub key_missing: Signal<bool>,
    /// The sync answered, but with nothing this device can render and no cache to fill the gap.
    /// Only a retry changes it - see [`Outcome::Unusable`].
    pub unusable: Signal<bool>,
    pub on_expenses_changed: Callback<ExpenseMutation>,
    /// The project's recurring rules, decrypted. Same caveat as `data`: check the project id.
    pub recurring: Memo<RecurringData>,
    /// The expenses tab's search and filters, here so they survive opening an expense and coming
    /// back. Cleared when another project is opened.
    pub query: Signal<ExpenseQuery>,
    /// An expense on its way to another project: set on the source's page, consumed by the
    /// destination's expenses tab once that project is the one loaded.
    pub pending_move: Signal<Option<MoveDraft>>,
    /// A row to copy (backlog 16.38): set on its page, consumed by its project's expenses tab, the
    /// one place the form of a copy opens. Any other page drops it.
    pub pending_duplicate: Signal<Option<(Uuid, ExpenseId)>>,
    /// The row whose page the expenses list last opened, by its row id: going back from that page
    /// lands on the list.
    pub opened_from_list: Signal<Option<(Uuid, i32)>>,
    /// The project page's tab, here so that coming back from history, a rule or an expense lands on
    /// it again. Paired with its project: any other opens on the expenses.
    pub tab: Signal<Option<(Uuid, Tab)>>,
}

impl ProjectStore {
    /// The decrypted project, but only when it is the one asked for.
    pub fn data_for(&self, project_id: Uuid) -> Option<Arc<ProjectData>> {
        let d = self.data.read().clone();
        (d.project_id == Some(project_id)).then_some(d)
    }

    pub fn recurring_for(&self, project_id: Uuid) -> Option<RecurringData> {
        let r = self.recurring.read().clone();
        (r.project_id == Some(project_id)).then_some(r)
    }
}

/// Registers the store and the project-key context. Call once, from `AppLayout`.
pub fn use_project_store() -> ProjectStore {
    let ls_ctx = use_context::<Signal<LocalStorageState>>();
    let resource_version = use_context::<Signal<u64>>();
    let auth_ctx = use_context::<Signal<Option<Account>>>();
    let account_key_ctx = use_context::<Signal<Option<[u8; 32]>>>();
    let auth_answered = use_context::<Signal<crate::common::MeAnswered>>();
    let me_retry = use_context::<Signal<crate::common::MeRetry>>();
    let adopt_retry = crate::rotation_flow::use_adopt_retry();
    let is_online = use_context::<Signal<bool>>();
    let flash_ctx = use_context::<Signal<Option<Flash>>>();
    let pending_ops = use_context::<Signal<Queue>>();

    // The context signal must start `None`: the URL fragment never reaches the server, so resolving
    // it during the first render is a hydration mismatch that crashes the interpreter.
    let mut key_ctx = use_context_provider(|| ProjectKey(Signal::new(None))).0;
    let mut key_missing = use_signal(|| false);
    let held_key_changes = use_signal(|| 0u32);
    let mut unusable = use_signal(|| false);
    let mut live: Signal<Option<LiveData>> = use_signal(|| None);
    let mut recurring: Signal<Option<RecurringSnapshot>> = use_signal(|| None);
    let mut force_full_sync = use_signal(|| false);
    let mut local_changes = use_signal(|| 0u64);
    let mut query = use_signal(ExpenseQuery::default);
    let mut pending_move: Signal<Option<MoveDraft>> = use_signal(|| None);
    let mut pending_duplicate: Signal<Option<(Uuid, ExpenseId)>> = use_signal(|| None);
    let opened_from_list = use_signal(|| None);
    let tab = use_signal(|| None);

    // The project the store is following. It never falls back to `None`: leaving a project for the
    // list and returning must cost no request, and clearing it would refetch on the way back.
    let mut active: Signal<Option<Uuid>> = use_signal(|| None);
    let mut link_returns = use_signal(|| 0u32);
    let route = use_route::<Route>();
    let wanted = project_id_of(&route);
    let toward_a_list = matches!(route, Route::ExpensesPage { .. } | Route::PaymentPage { .. });
    let on_page = match route {
        Route::PaymentPage { project_id, expense_id } => Some((project_id, expense_id)),
        _ => None,
    };
    let mut opened_from_list: Signal<Option<(Uuid, i32)>> = opened_from_list;
    use_effect(use_reactive!(|on_page| {
        if opened_from_list.peek().is_some() && *opened_from_list.peek() != on_page {
            opened_from_list.set(None);
        }
    }));
    use_effect(use_reactive!(|(wanted, toward_a_list)| {
        let elsewhere = !toward_a_list || wanted != pending_duplicate.peek().as_ref().map(|(project, _)| *project);
        if elsewhere && pending_duplicate.peek().is_some() {
            pending_duplicate.set(None);
        }
    }));
    use_effect(use_reactive!(|wanted| {
        if let Some(id) = wanted {
            if *active.peek() != Some(id) {
                active.set(Some(id));
                query.set(ExpenseQuery::default());
                // Any project but the destination abandons the move.
                if pending_move.peek().as_ref().is_some_and(|m| m.to_project != id) {
                    pending_move.set(None);
                }
            } else if url_fragment().is_some() {
                // Back on the followed project by an address that carries a key: its link is
                // opened again, so the key check below runs again.
                *link_returns.write() += 1;
            }
        }
    }));
    let project_id = active();
    let link_return = link_returns();

    // Resolving the key is reactive on the project, not on the key signal. Keyed off `key_ctx` it
    // never re-ran on a project change, so the page decrypted B's rows with A's key - and the
    // persist below then wrote A's key into B's entry.
    let opened_at = use_hook(|| std::rc::Rc::new(std::cell::Cell::new(None::<(Uuid, u32, u64)>)));
    use_effect(use_reactive!(|(project_id, link_return)| {
        let Some(id) = project_id else { return };
        let opened = opened_at.get().filter(|(open, returned, _)| (*open, *returned) == (id, link_return)).map(|(_, _, at)| at);
        if opened.is_none() {
            opened_at.set(Some((id, link_return, key_answers())));
        }
        let resolved = key_for_project(url_fragment().as_deref(), &read_from_ls(), id);
        if *key_missing.peek() != resolved.is_none() {
            key_missing.set(resolved.is_none());
        }
        // Guarded: `Signal::set` notifies even for an equal value, and this one invalidates the
        // decryption memo.
        if *key_ctx.peek() != resolved {
            key_ctx.set(resolved);
        }
        let Some(k) = resolved else { return };

        // Holding the key is what makes this device a member, and every way in - create, join
        // modal, deep link, share link, Tricount import - passes through here. Reading `auth_ctx`
        // subscribes on purpose: when `me()` resolves later, an anonymous membership is upgraded.
        let account = auth_ctx();
        let account_key = account_key_ctx();
        let mut flash = flash_ctx;
        spawn(async move {
            // Persisted before the membership write, which escrows whatever the store holds. A
            // fragment key that differs from the held one is kept only if it decrypts the project.
            let held_before = project_key(id);
            let adopted = match opened {
                None => adopt_project_key(ls_ctx, id, k).await,
                Some(at) => adopt_page_key(ls_ctx, id, k, at).await,
            };
            // The sync ran under the token of the key held before; from `KEY_LIFECYCLE_FROM` the
            // server refused it, and nothing else would fetch again.
            if held_before.is_some() && project_key(id) != held_before {
                let mut held_key_changes = held_key_changes;
                *held_key_changes.write() += 1;
            }
            // The page decrypts and encrypts with the key the store holds once this settles: a
            // refused fragment key would read rows as an empty project and write new ones under a
            // key the other members do not hold. Accepted ones too, because the effect re-runs when
            // `auth_ctx` resolves and the superseded call may have reset the page to the old key.
            if *active.peek() == Some(id) {
                let held = project_key(id);
                if held.is_some() && *key_ctx.peek() != held {
                    let mut key_ctx = key_ctx;
                    key_ctx.set(held);
                }
            }
            // Once stored, the key has no business in the address bar, the browser history or
            // whatever syncs it (docs/e2ee.md). A key that was refused stays, as the link was given.
            #[cfg(target_arch = "wasm32")]
            if adopted && url_fragment().is_some() {
                crate::common::web_dom::clear_hash();
            }
            #[cfg(not(target_arch = "wasm32"))]
            let _ = adopted;
            // A key the rotation replaced (T10) claims nothing: the server refuses its token.
            if read_from_ls().projects.iter().any(|p| p.project_id == id && p.key_rotated) {
                return;
            }
            // `IdentityTaken` has already dropped the local `user_id`, so `stored_user_id()` goes
            // `None` and `ExpensesPage` reopens `UserSelectionModal` on its own. All that is left is
            // to say why, otherwise the picker reappears with no explanation.
            let member = account.clone();
            let outcome = ensure_membership(ls_ctx, id, account, account_key).await;
            if let (Some(member), Some(ak)) = (member, account_key) {
                let state = read_from_ls();
                let epoch = crate::common::cached_project_row(&state, id).map(|p| p.key_epoch).unwrap_or(0);
                crate::rotation_flow::ensure_member_key(id, &member, &ak, state.raw_wraps_ok(member.id), epoch).await;
            }
            match outcome {
                ClaimOutcome::IdentityTaken => {
                    flash.set(Some(Flash::err(tid!("identity-taken-repick"))));
                }
                ClaimOutcome::ParticipantGone => {
                    flash.set(Some(Flash::err(tid!("participant-gone-repick"))));
                }
                ClaimOutcome::ProofRejected => {
                    flash.set(Some(Flash::err(tid!("error-claim-proof-invalid"))));
                }
                ClaimOutcome::Ok => {}
            }
        });
    }));

    // Dropping the previous project's rows before the new sync lands saves a full decryption pass
    // over them under the wrong key. Only on a real switch - going to the list keeps them.
    use_effect(use_reactive!(|project_id| {
        let loaded = live.peek().as_ref().map(|l| l.project_id);
        if let (Some(loaded), Some(want)) = (loaded, project_id) {
            if loaded != want {
                live.set(None);
            }
        }
    }));

    let mut sync = use_resource(use_reactive!(|project_id| async move {
        let _v = resource_version();
        let _switched = held_key_changes();
        adopt_retry.track();
        let id = project_id?;
        // An answer asked before a local change landed would take its row off the screen
        // (backlog 51.18): it is asked again.
        loop {
        let changes = *local_changes.peek();
        // `peek`: this must not subscribe, or clearing the flag below would restart the fetch it
        // was set to fix. The restart is always explicit. The page's own rows claim first: the disk
        // cannot for a project past the web cache ceiling, which was re-downloaded whole on every
        // tab return.
        let held = live.peek().as_ref().filter(|l| l.project_id == id).and_then(|l| l.version);
        let manifested = ls_ctx.peek().projects.iter().any(|p| p.project_id == id && crate::common::local_storage::manifested(p));
        let shown = move || live.peek().as_ref().filter(|l| manifested && l.project_id == id).and_then(|l| Some((l.version?, crate::manifest_rows::digest(&l.expenses, &l.payments)?)));
        let known = match *force_full_sync.peek() {
            true => NO_CACHED_VERSION,
            false => held.unwrap_or_else(|| cached_data_version(&read_from_ls(), id)),
        };
        // A share link's first open: the key is still only in the fragment, since
        // `adopt_page_key` stores it from a spawned task that has not run yet.
        // No key, no request: the store still follows a project after it is left, and a keyless
        // sync can only be refused (docs/plans/stale-sync.md).
        let first_open = project_key(id).is_none();
        let token_key = project_key(id).or_else(|| key_for_project(url_fragment().as_deref(), &read_from_ls(), id))?;
        crate::common::project_token::scope_key(Some(&token_key));
        let mut asked = crate::manifest_read::asked_under(&read_from_ls(), id);
        let mut synced = sync_project_data(id, known, None).await;
        // The key changed: switch through the account's escrow or a rotation box when one passes
        // §8.4, then sync again under the new key; otherwise the page reads its cache, read-only.
        // Until `me()` answers nothing is known, so the page stays on its cache or skeleton.
        if synced.as_ref().err().is_some_and(crate::rotation_flow::is_key_rotated) {
            let holder = crate::rotation_flow::Holder::current(auth_answered, auth_ctx, account_key_ctx, me_retry);
            let adopted = crate::rotation_flow::adopt(ls_ctx, id, &holder).await;
            if adopted == crate::rotation_flow::Adopted::Retry {
                adopt_retry.schedule();
            } else {
                adopt_retry.settled();
            }
            match adopted {
                crate::rotation_flow::Adopted::Switched => {
                    if let Some(k) = project_key(id) {
                        key_ctx.set(Some(k));
                    }
                    crate::common::project_token::scope(id);
                    asked = crate::manifest_read::asked_under(&read_from_ls(), id);
                    synced = sync_project_data(id, NO_CACHED_VERSION, None).await;
                }
                crate::rotation_flow::Adopted::Deferred | crate::rotation_flow::Adopted::Retry => return None,
                crate::rotation_flow::Adopted::NoKey => {}
            }
        }
        let used = project_key(id).unwrap_or(token_key);
        let again = move || async move {
            crate::common::project_token::scope(id);
            sync_project_data(id, NO_CACHED_VERSION, None).await
        };
        let taken = crate::manifest_read::take(id, used, first_open, asked, synced, again, shown, shared::time::DateTime::now_utc().unix_secs()).await;
        if taken.unsaved {
            crate::common::local_storage::report_unsaved();
        }
        let stored = read_from_ls();
        if stored != *ls_ctx.peek() {
            let mut ls_ctx = ls_ctx;
            ls_ctx.set(stored);
        }
        let mut synced = taken.synced;
        if let Ok(answer) = synced.as_mut() {
            crate::common::update_ls_if_changed(ls_ctx, |state| crate::common::claim_tags::absorb(state, answer));
            if auth_ctx.peek().is_some() {
                let answer = answer.clone();
                spawn(async move {
                    let summary = |name: String| crate::tid!("history-claim-converted", name: name);
                    crate::common::convert_legacy_claims(crate::common::claim_tags::conversion(&read_from_ls(), &answer, &summary)).await
                });
            }
            spawn(crate::projects::reminder_handles::refresh(ls_ctx, id, answer.reminder_handle_kid, auth_ctx.peek().is_some()));
        }
        if *local_changes.peek() == changes {
            return Some((id, synced));
        }
        }
    }));

    // `use_reactive!`, like the two effects above, and for a sharper reason than they have: this
    // one runs first on `AppLayout`'s mount, where no project is open. Without a declared
    // dependency it would bail at the `let Some` before reading `sync`, subscribe to nothing, and
    // never be woken again - the store would stay empty for the life of the app and every project
    // page would sit on its skeleton for ever.
    use_effect(use_reactive!(|project_id| {
        let Some(id) = project_id else { return };
        // Every resource read stays in this block so the guards drop before anything below touches
        // a signal: one held across `sync.restart()` is a borrow conflict, across `ls_ctx.set()` a
        // re-entrancy panic.
        let (outcome, fresh_rules) = {
            let guard = sync.read();
            // `read_from_ls()`, not `ls_ctx()`: the effect below writes `ls_ctx`, and reading it
            // here would make that a self-trigger.
            let state = read_from_ls();
            let cached = state.projects.iter().find(|p| p.project_id == id);
            let resolved = guard.as_ref().and_then(|r| r.as_ref());
            let fresh_rules = resolved_for(resolved, id)
                .and_then(|r| r.as_ref().ok())
                .map(|s| RecurringSnapshot {
                    project_id: id,
                    rules: s.recurring.clone().unwrap_or_default(),
                    server_date: s.server_date,
                    member_day: recurring_store::member_day(s.server_time, s.server_date, crate::common::local_time::offset_at),
                });
            // `peek`: this effect writes `live` below.
            let live = live.peek();
            let held = live
                .as_ref()
                .filter(|l| l.project_id == id)
                .and_then(|l| Some((&l.expenses[..], &l.payments[..], l.version?)));
            (decide(resolved, cached, held, id), fresh_rules)
        };

        let answered = fresh_rules.is_some();
        match fresh_rules {
            Some(next) if recurring.peek().as_ref() != Some(&next) => recurring.set(Some(next)),
            None if recurring.peek().as_ref().is_some_and(|r| r.project_id != id) => {
                recurring.set(None)
            }
            _ => {}
        }

        // Guarded like every other set here: an unguarded one notifies on an equal value and
        // re-renders the page on every resolution.
        let dead_end = matches!(outcome, Outcome::Unusable);
        if *unusable.peek() != dead_end {
            unusable.set(dead_end);
        }

        if matches!(outcome, Outcome::Rotated) && live.peek().as_ref().is_some_and(|l| l.project_id == id) {
            live.set(None);
        }
        let Outcome::Load { users, project, expenses, payments, version } = outcome else {
            // One retry, not a loop: the flag latches on the way *in*, so a second "unchanged"
            // leaves the page waiting rather than restarting forever. The Load path below clears
            // it, which is what re-arms the recovery.
            if matches!(outcome, Outcome::Refetch) && !*force_full_sync.peek() {
                force_full_sync.set(true);
                sync.restart();
            }
            return;
        };

        // The claim was honoured, so the flag has done its job. Not by the cache drawn while the sync
        // runs: clearing it then would re-arm the retry before the forced sync answered.
        if answered && *force_full_sync.peek() {
            force_full_sync.set(false);
        }

        // Only on change: `Signal::set` notifies even for an equal value, so an unguarded set
        // re-runs the whole decryption pass on every resource resolution.
        let next = LiveData { project_id: id, project, users, expenses, payments, version };
        if live.peek().as_ref() != Some(&next) {
            live.set(Some(next));
        }
    }));

    // Separate from the effect producing `live`: one effect cannot read and write it without
    // re-triggering. Reading `live` rather than the resource is what caches locally-patched rows
    // too, with `version: None` so the next open refetches instead of claiming a stale version.
    use_effect(move || {
        let snapshot = live.read().clone();
        let Some(l) = snapshot.filter(|l| l.project.is_some()) else { return };

        // Both writes are expensive at scale (serialise the store, re-render every `ls_ctx`
        // reader) and an unchanged revisit is the common case - hence the `_if_changed` variant.
        update_ls_if_changed(ls_ctx, |next| cache_live(next, l));
    });

    // Patch locally, or fall back to a refetch when the mutation cannot be applied (an edit to a
    // row this device never had).
    let on_expenses_changed = use_callback(move |m: ExpenseMutation| {
        let mut guard = live.write();
        let applied = match guard.as_mut() {
            // Resolved after a switch: the other project picks the row up from the version bump
            // on its next open, and this one has nothing to refetch.
            Some(l) if !m.belongs_to(l.project_id) => return,
            Some(l) => {
                let applied = apply_mutation(&mut l.expenses, &mut l.payments, &m);
                if applied {
                    *local_changes.write() += 1;
                    // The new version is unknown here; claiming the old one gets "unchanged"
                    // back and this device never sees its own write again.
                    l.version = None;
                }
                applied
            }
            None => false,
        };
        drop(guard);
        if !applied {
            sync.restart();
        }
    });

    // Nothing else may enter here: adding `ls_ctx` invalidates the memo on every load (the cache
    // effect writes it) and pays for a second full decrypt. The write queue does, so an expense
    // added is listed and counted at once, before its replay lands; it changes only on a write or a replay,
    // and the rows are copied only when the open project has queued adds.
    let data: Memo<Arc<ProjectData>> = use_memo(move || {
        let live = live.read();
        let personal = ls_ctx.peek().personal_project;
        let queued = live
            .as_ref()
            .map(|l| queued_expenses(&pending_ops.read(), l.project_id, DateTime::now_utc()))
            .unwrap_or_default();
        Arc::new(match live.as_ref() {
            Some(l) if !queued.is_empty() => {
                let mut with_queued = l.clone();
                with_queued.expenses.extend(queued);
                project_data::build(key_ctx(), Some(&with_queued), personal)
            }
            _ => project_data::build(key_ctx(), live.as_ref(), personal),
        })
    });
    let recurring_data: Memo<RecurringData> =
        use_memo(move || recurring_store::build(key_ctx(), recurring.read().as_ref()));

    use_revalidation(sync, is_online);
    use_recurring_materializer(recurring_data, data, key_ctx, is_online, ls_ctx, sync, flash_ctx);
    use_conversion(live, recurring, key_ctx, is_online, sync);
    use_gain_rule_writer(live, key_ctx, is_online, sync);

    ProjectStore {
        sync,
        live,
        data,
        key_missing,
        unusable,
        on_expenses_changed,
        recurring: recurring_data,
        query,
        pending_move,
        pending_duplicate,
        opened_from_list,
        tab,
    }
}

/// Converts the open project once per session when what it loaded still has rows in the format
/// before docs/plans/participant-links-encryption.md - written before the conversion ran, or since
/// by an older build. Once, so a row that cannot be converted does not refetch the project forever.
fn use_conversion(
    live: Signal<Option<LiveData>>,
    recurring: Signal<Option<RecurringSnapshot>>,
    key_ctx: Signal<Option<[u8; 32]>>,
    is_online: Signal<bool>,
    sync: Resource<Option<For<Result<ProjectSync, ServerFnError>>>>,
) {
    let mut attempted: Signal<std::collections::HashSet<Uuid>> = use_signal(Default::default);
    use_effect(move || {
        let (Some(key), true) = (key_ctx(), is_online()) else { return };
        let needed = {
            let live = live.read();
            let recurring = recurring.read();
            live.as_ref().and_then(|l| {
                let project = l.project.as_ref()?;
                let rules = recurring
                    .as_ref()
                    .filter(|r| r.project_id == l.project_id)
                    .map_or(&[][..], |r| &r.rules[..]);
                crate::conversion::needs_conversion(&key, project, &l.expenses, &l.payments, rules)
                    .then_some(l.project_id)
            })
        };
        let Some(id) = needed.filter(|id| !attempted.peek().contains(id)) else { return };
        attempted.write().insert(id);
        spawn(async move {
            if crate::conversion::convert(key, id).await.is_ok() {
                let mut sync = sync;
                sync.restart();
            }
        });
    });
}

/// SPEC 15.9.6 and backlog 25.18 S1: the gain rule and the claim tag secret into the open
/// project's row when it lacks either.
fn use_gain_rule_writer(
    live: Signal<Option<LiveData>>,
    key_ctx: Signal<Option<[u8; 32]>>,
    is_online: Signal<bool>,
    sync: Resource<Option<For<Result<ProjectSync, ServerFnError>>>>,
) {
    use_effect(move || {
        let (Some(key), true) = (key_ctx(), is_online()) else { return };
        let due = live.read().as_ref().and_then(|l| {
            let project = l.project.as_ref()?;
            let (manifested, pin, stored) = crate::expenses::helpers::gain_rule::held(&read_from_ls(), l.project_id, &key);
            crate::expenses::helpers::gain_rule::due(&key, project, manifested, pin, stored).then_some(l.project_id)
        });
        let Some(id) = due else { return };
        spawn(async move {
            if crate::expenses::helpers::gain_rule::write_due(id, key).await {
                let mut sync = sync;
                sync.restart();
            }
        });
    });
}

/// Refetch on the two events that can have changed the project behind our back: the network coming
/// back, and the app being foregrounded. Navigation deliberately does not - that is the point of
/// the store.
fn use_revalidation(sync: Resource<Option<For<Result<ProjectSync, ServerFnError>>>>, is_online: Signal<bool>) {
    crate::common::use_reconnect(is_online, move || {
        let mut sync = sync;
        sync.restart();
    });

    // Android has no reliable `visibilitychange` in a WebView, and this is not JS - the same hook
    // the deep-link listener uses to read the resume intent.
    #[cfg(any(target_os = "android", target_os = "ios"))]
    dioxus::mobile::use_wry_event_handler(move |event, _| {
        use dioxus::mobile::tao::event::Event;
        let mut sync = sync;
        if let Event::Resumed = event {
            sync.restart();
        }
    });

    // Unconditional hook with the target inside it: gating the `use_hook` itself would give the
    // wasm render one more hook than the SSR render.
    use_hook(move || {
        // `visibilitychange` through web-sys, never `document::eval` - the CSP refuses
        // `new Function` and the throw freezes the app (DOCUMENTATION §8).
        #[cfg(target_arch = "wasm32")]
        crate::common::web_dom::on_tab_visible(move || {
            let mut sync = sync;
            sync.restart();
        });
        // Named, not `let _`: `Resource` is a future, and `let _ =` on one reads as a dropped
        // task (clippy::let_underscore_future). Nothing is being fired and forgotten - this
        // branch exists only so `sync` counts as used where there is no tab to watch.
        #[cfg(not(target_arch = "wasm32"))]
        let _sync_unused_off_web = sync;
    });
}
