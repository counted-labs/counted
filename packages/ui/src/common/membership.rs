//! Who is still in a project, and what leaving one means.
//!
//! A project is deleted when its last member leaves, so every holder has to be countable
//! server-side. Accounts already are, through `account_projects`. A holder without an account -
//! a share link opened in a browser, a deep link, a project created while logged out - registers
//! a random `member_id` instead, one per project so the server cannot group a person's projects.
//!
//! See docs/project-membership.md.

use api::account_projects::account_projects_controller::upsert_account_project;
use api::auth::auth_controller::me;
use api::projects::projects_controller::{get_project, leave_project};
use dioxus::fullstack::Json;
use dioxus::prelude::*;
use shared::claim_tag::Bytes32;
use shared::{Account, LeaveProject, ProjectDto, UpsertAccountProject};
use uuid::Uuid;

use super::error_utils::{
    error_message, is_claim_proof_error, is_identity_restaged_error, is_identity_taken_error, is_participant_gone_error,
    is_project_gone_error,
};
use super::local_storage::{
    cached_project_row, clear_user_id, key_of, read_from_ls, remove_project, update_ls,
    update_ls_if_changed, upsert_project, upsert_project_key, LocalStorageState,
};
use crate::crypto::{claim_label, claim_token, key_to_fragment, wrap_key, WrapUse};
use crate::decrypted::{decrypt_project, DecryptedUser};
use std::sync::atomic::{AtomicU64, Ordering};

/// What a device does with a candidate key for a project - see `docs/e2ee.md`, "Which key gets
/// escrowed". A held key that has decrypted the project here (`opened`, or the `cached` row) is
/// kept: the server serves the rows a candidate is checked against, so it could otherwise swap in
/// a key of its own through a forged invitation. A held key with no such proof is kept too, unless
/// the candidate decrypts the cached row, or the `served` one when nothing is cached, and the user
/// then confirms the swap (signal-level-crypto.md decision G): either row is the server's word.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Adoption {
    Take,
    Keep,
    /// The name the candidate opens, for the question.
    Ask(String),
}

pub fn adoption(
    held: Option<[u8; 32]>,
    candidate: &[u8; 32],
    opened: bool,
    cached: Option<&ProjectDto>,
    served: Option<&ProjectDto>,
) -> Adoption {
    let decrypts = |key: &[u8; 32], p: &ProjectDto| decrypt_project(key, p).is_ok();
    match held {
        None => Adoption::Take,
        Some(held) if held == *candidate => Adoption::Take,
        Some(held) if opened || cached.is_some_and(|p| decrypts(&held, p)) => Adoption::Keep,
        Some(held) => match cached.or(served).filter(|p| !decrypts(&held, p)).map(|p| decrypt_project(candidate, p)) {
            Some(Ok(project)) => Adoption::Ask(project.name),
            _ => Adoption::Keep,
        },
    }
}

/// The question a link or an invitation raised and the user has not answered yet. One at a time:
/// a newer one replaces it, and the replaced one counts as declined.
#[derive(Debug, Clone, PartialEq)]
struct KeyOffer {
    id: u64,
    project_id: Uuid,
    name: String,
    held: [u8; 32],
    candidate: [u8; 32],
    answer: Option<bool>,
}

static KEY_OFFER: GlobalSignal<Option<KeyOffer>> = Signal::global(|| None);
static OFFERS: AtomicU64 = AtomicU64::new(0);
/// One key in place of another for a project: what a question is about.
#[derive(Clone, Copy, PartialEq)]
struct Swap {
    project_id: Uuid,
    held: [u8; 32],
    candidate: [u8; 32],
}

/// A swap its user declined, and how many questions had been answered once it was.
#[derive(Clone, Copy, PartialEq)]
struct Declined {
    swap: Swap,
    at: u64,
}

/// The last swap declined, for this run of the app.
static DECLINED: std::sync::Mutex<Option<Declined>> = std::sync::Mutex::new(None);
static ANSWERS: AtomicU64 = AtomicU64::new(0);
const ANSWER_POLL_MS: u32 = 150;

/// The project name to ask about, while a question waits for its answer.
pub fn key_offer_shown() -> Option<String> {
    KEY_OFFER.read().as_ref().filter(|o| o.answer.is_none()).map(|o| o.name.clone())
}

/// "Open" stores the candidate, "Cancel" writes nothing: the held key, its `key_opened`
/// and its `chain_seen` stay as they were.
pub fn answer_key_offer(ls_ctx: Signal<LocalStorageState>, use_it: bool) {
    let Some(offer) = KEY_OFFER.peek().clone().filter(|o| o.answer.is_none()) else { return };
    let mut taken = false;
    let at = ANSWERS.fetch_add(1, Ordering::Relaxed) + 1;
    if use_it {
        update_ls(ls_ctx, |state| taken = take_offer(state, &offer));
    } else if let Ok(mut declined) = DECLINED.lock() {
        let swap = Swap { project_id: offer.project_id, held: offer.held, candidate: offer.candidate };
        *declined = Some(Declined { swap, at });
    }
    if let Some(waiting) = KEY_OFFER.write().as_mut().filter(|o| o.id == offer.id) {
        waiting.answer = Some(taken);
    }
}

/// The swap the user confirmed, unless the held key changed or opened the project meanwhile.
fn take_offer(state: &mut LocalStorageState, offer: &KeyOffer) -> bool {
    let unchanged = state
        .projects
        .iter()
        .find(|p| p.project_id == offer.project_id)
        .is_some_and(|e| key_of(e) == Some(offer.held) && !e.key_opened);
    if unchanged {
        store_key(state, offer.project_id, &offer.candidate);
    }
    unchanged
}

/// How many questions have been answered: what a call notes as it begins.
pub fn key_answers() -> u64 {
    ANSWERS.load(Ordering::Relaxed)
}

/// The swap declined once more than `since` questions had been answered, whoever asked it: the
/// one decline that answers a call begun at `since`, and the page's runs of an opening begun then.
fn declined_since(declined: Option<Declined>, since: u64) -> Option<Swap> {
    declined.filter(|d| d.at > since).map(|d| d.swap)
}

/// The answer a question already has when it is about to be asked, the device state read again
/// after the requests: the stored key is no longer `held`, so a confirmed answer or another way in
/// replaced it and nothing is left to ask; the held key opened the project meanwhile, so it stays;
/// or `declined`, the decline that answers this call ([`declined_since`]), is this very swap.
fn already_answered(state: &LocalStorageState, declined: Option<Swap>, asked: Swap) -> Option<bool> {
    let entry = state.projects.iter().find(|p| p.project_id == asked.project_id);
    let stored = entry.and_then(key_of);
    if stored != Some(asked.held) {
        return Some(stored == Some(asked.candidate));
    }
    (entry.is_some_and(|e| e.key_opened) || declined == Some(asked)).then_some(false)
}

fn store_key(state: &mut LocalStorageState, project_id: Uuid, key: &[u8; 32]) {
    upsert_project(state, project_id, None);
    upsert_project_key(state, project_id, key_to_fragment(key));
}

/// Polling, as `scan::recognise_off_thread` does: a channel would cost a dependency for a wait the
/// user sets the pace of.
async fn ask(project_id: Uuid, name: String, held: [u8; 32], candidate: [u8; 32]) -> bool {
    let id = OFFERS.fetch_add(1, Ordering::Relaxed);
    *KEY_OFFER.write() = Some(KeyOffer { id, project_id, name, held, candidate, answer: None });
    loop {
        crate::common::sleep(ANSWER_POLL_MS).await;
        let answer = match KEY_OFFER.peek().as_ref() {
            Some(offer) if offer.id == id => offer.answer,
            _ => return false,
        };
        if let Some(taken) = answer {
            *KEY_OFFER.write() = None;
            return taken;
        }
    }
}

/// The project row as the server serves it to a holder of `candidate`: the key under test is the
/// one whose token is sent, since a wrong held key's token is refused once tokens are enforced.
async fn served_under(project_id: Uuid, candidate: &[u8; 32]) -> Option<ProjectDto> {
    crate::common::project_token::scope_key(Some(candidate));
    get_project(project_id).await.ok()
}

/// Stores `candidate` as the project's key, under [`adoption`], asking the user when it says so.
/// Fetches the project only when a different key is held; offline, an unproven held key stays
/// unless the cached row settles the question. True when `candidate` is now the key.
pub async fn adopt_project_key(ls_ctx: Signal<LocalStorageState>, project_id: Uuid, candidate: [u8; 32]) -> bool {
    adopt(ls_ctx, project_id, candidate, key_answers()).await
}

/// [`adopt_project_key`] for the project page when its effect runs again on the link it was
/// opened with, as it does each time the account or its key resolves. `opened` is
/// [`key_answers`] as the page opened the project: a swap declined since is not asked again,
/// one declined in an earlier opening is.
pub async fn adopt_page_key(ls_ctx: Signal<LocalStorageState>, project_id: Uuid, candidate: [u8; 32], opened: u64) -> bool {
    adopt(ls_ctx, project_id, candidate, opened).await
}

async fn adopt(ls_ctx: Signal<LocalStorageState>, project_id: Uuid, candidate: [u8; 32], since: u64) -> bool {
    let state = read_from_ls();
    let entry = state.projects.iter().find(|p| p.project_id == project_id);
    let held = entry.and_then(key_of);
    let opened = entry.is_some_and(|e| e.key_opened);
    let chain_seen = entry.map_or(0, |e| e.chain_seen);
    let cached = cached_project_row(&state, project_id).cloned();
    let served = match (held, &cached) {
        (Some(held), None) if held != candidate && !opened => served_under(project_id, &candidate).await,
        _ => None,
    };
    let decision = adoption(held, &candidate, opened, cached.as_ref(), served.as_ref());
    let Some(held) = held.filter(|_| decision != Adoption::Take) else {
        update_ls_if_changed(ls_ctx, |state| store_key(state, project_id, &candidate));
        // The link keeps its key in the address until the device holds it: a refused write lost it.
        return super::persist::writable() && super::project_key(project_id) == Some(candidate);
    };
    // A new link after a rotation: the held key is replaced by one whose row names it
    // (docs/plans/key-lifecycle.md §8.4), with no question asked.
    let served = match served {
        Some(served) => Some(served),
        None => served_under(project_id, &candidate).await,
    };
    if let Some(served) = served.as_ref() {
        let mut replaced = false;
        update_ls_if_changed(ls_ctx, |state| replaced = crate::server_fault::replace_forked(state, project_id, &candidate, served));
        if replaced {
            return true;
        }
    }
    if let Some(served) = served.filter(|s| crate::rotation::may_switch(&held, &candidate, s, chain_seen)) {
        let opened = crate::rotation::chain_len(&candidate, &served);
        update_ls(ls_ctx, |state| {
            crate::rotation_flow::switch_local(state, project_id, &held, &candidate, served.key_epoch, opened);
        });
        return true;
    }
    let Adoption::Ask(name) = decision else { return false };
    let declined = declined_since(DECLINED.lock().ok().and_then(|declined| *declined), since);
    match already_answered(&read_from_ls(), declined, Swap { project_id, held, candidate }) {
        Some(taken) => taken,
        None => ask(project_id, name, held, candidate).await,
    }
}

/// Translation keys, not sentences: both pages render them through `tid!`, and keeping them keys
/// is what lets this module stay free of an i18n context.
pub const LEAVE_CONFIRM_TITLE: &str = "leave-project-title";

/// One wording for both outcomes - the client cannot know whether it is the last member without
/// asking the server, and that round trip would buy nothing.
pub const LEAVE_CONFIRM_MESSAGE: &str = "leave-project-message";

/// Appended to the message while changes for the project are still queued: leaving drops them.
pub const LEAVE_UNSENT: &str = "leave-project-unsent";

/// Whether the server accepted the identity this device believes it is.
///
/// `IdentityTaken`: another account claims that participant. `ParticipantGone`: another member
/// removed the participant. In both the local `user_id` is already cleared, which is what makes
/// `ExpensesPage` reopen the picker.
///
/// `ProofRejected`: the server has a verifier for this project and this device's key does not
/// produce it. The local `user_id` is kept - the identity may be right and the key stale, and a
/// fresh pick would be refused for the same reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClaimOutcome {
    Ok,
    IdentityTaken,
    ParticipantGone,
    ProofRejected,
}

/// Records this device as a member of the project. Idempotent, and called from `ExpensesPage` on
/// every open - which is every path that could have just acquired the key, so the escrowed key,
/// the claim label and the claim token ride on this write rather than getting calls of their own.
pub async fn ensure_membership(
    ls_ctx: Signal<LocalStorageState>,
    project_id: Uuid,
    account: Option<Account>,
    account_key: Option<[u8; 32]>,
) -> ClaimOutcome {
    // Without an account the identity lives only in localStorage: nothing for the server to refuse.
    let Some(account) = account else {
        super::member_rotation::on_sync(ls_ctx, project_id).await;
        return ClaimOutcome::Ok;
    };

    let state = read_from_ls();
    let entry = state.projects.iter().find(|p| p.project_id == project_id);
    let user_id = entry.and_then(|p| p.user_id);
    let project_key = entry.and_then(key_of);
    // `account_key` is None when this device holds a session but not the key (local store cleared,
    // or a session from before the key was persisted): the membership still goes up unkeyed, as it
    // does with a key the store has replaced since (backlog 0.1032).
    // No payment-methods copy: its only writer is `payment_methods::refill_project_copies`.
    if let Some(ak) = &account_key {
        crate::auth::account_key::note_replaced(&state, account.id, ak);
    }
    let account_key = account_key.filter(|ak| crate::auth::account_key::epoch_of(&state, ak).is_some());
    let (key, label) = match (account_key, project_key) {
        (Some(ak), Some(pk)) => (wrap_key(&ak, WrapUse::Escrow(project_id), &pk), claim_label(&account, &ak, &pk)),
        _ => (None, None),
    };
    let amk_epoch = Some(crate::auth::account_key::held_epoch(&state));
    let amk_account = account_key.and_then(|ak| crate::auth::account_key::account_of(&state, &ak));
    // §2.6 and §3: every open repairs the claim's tag, written beside the `user_id` it is computed from.
    let tag = user_id.and_then(|row| entry.and_then(|e| super::claim_tags::own_claim_tag(e, row)));
    let send = |claim_tag| {
        let write = UpsertAccountProject {
            claim_tag,
            project_id,
            user_id,
            key: key.clone(),
            claim_label: label.clone(),
            // Sent with or without a claim: it also seeds the verifier of a project that predates it.
            claim_token: project_key.map(|pk| claim_token(&pk).to_vec()),
            amk_epoch,
            amk_account,
        };
        async move {
            let result = upsert_account_project(Json(write)).await;
            crate::auth::account_key::note(&result);
            result
        }
    };

    let outcome = claim_with_tag(send, tag).await;
    if matches!(outcome, ClaimOutcome::IdentityTaken | ClaimOutcome::ParticipantGone) {
        update_ls(ls_ctx, |state| clear_user_id(state, project_id));
    }
    outcome
}

/// Backlog 25.18 S4: the claims a sync showed still held by `user_id` alone go up as tags. Best
/// effort: a refusal changes nothing, and the next sync shows what landed or sends it again.
pub async fn convert_legacy_claims(convert: Option<shared::ConvertLegacyClaims>) {
    if let Some(convert) = convert.and_then(super::claim_tags::unsent) {
        if api::account_projects::account_projects_controller::convert_legacy_claims(Json(convert.clone())).await.is_err() {
            super::claim_tags::unsend(&convert);
        }
    }
}

/// The claim write with its tag; refused over the tag alone, it goes again without it, so the
/// escrow and the label land and the identity stays (§2.6, 25.39 (a), review of S2 High A (c)): a
/// `user_id` the server takes again is this account's own, whoever holds the tag.
pub async fn write_claim<F, Fut>(send: F, tag: Option<Bytes32>) -> Result<(), ServerFnError>
where
    F: Fn(Option<Bytes32>) -> Fut,
    Fut: std::future::Future<Output = Result<(), ServerFnError>>,
{
    let first = send(tag).await;
    let over_the_tag = |e: &ServerFnError| is_identity_restaged_error(e) || is_identity_taken_error(e);
    match first {
        Err(e) if tag.is_some() && over_the_tag(&e) => send(None).await,
        first => first,
    }
}

async fn claim_with_tag<F, Fut>(send: F, tag: Option<Bytes32>) -> ClaimOutcome
where
    F: Fn(Option<Bytes32>) -> Fut,
    Fut: std::future::Future<Output = Result<(), ServerFnError>>,
{
    outcome(&write_claim(send, tag).await)
}

fn outcome(result: &Result<(), ServerFnError>) -> ClaimOutcome {
    match result {
        Err(e) if is_identity_taken_error(e) => ClaimOutcome::IdentityTaken,
        Err(e) if is_participant_gone_error(e) => ClaimOutcome::ParticipantGone,
        Err(e) if is_claim_proof_error(e) => ClaimOutcome::ProofRejected,
        _ => ClaimOutcome::Ok,
    }
}

/// Whether this participant is spoken for by *someone else's* account: claimed, and not the
/// identity this device already holds, so a person's own claim stays selectable.
pub fn identity_locked(user: &DecryptedUser, my_user_id: Option<crate::ids::ParticipantId>) -> bool {
    user.claimed && Some(user.id) != my_user_id
}

/// Leaves the project and drops every local trace of it, its queued ops and the ops that wait on
/// them included: with the key gone, none of them can be sent.
///
/// Local state is cleared only on success: forgetting the `member_id` while the server still
/// holds the row would leave a member nobody can remove, and the project could never be deleted.
pub async fn leave_project_and_forget(
    ls_ctx: Signal<LocalStorageState>,
    pending_ops: Signal<super::Queue>,
    project_id: Uuid,
) -> Result<(), String> {
    let signed_out = signed_out_now(super::member_rotation::known_signed_out(), || async { me().await.map(|account| account.is_none()) })
        .await
        .map_err(|e| error_message(&e))?;
    let state = read_from_ls();
    let member_only = member_only(&state, signed_out);
    let mut left: Vec<Uuid> = Vec::new();
    let mut leaves = first_leaves(&state, project_id, member_only);
    // Twice at most: a rotation join answered meanwhile may have recorded an id the first round did
    // not name, and nothing would leave with it once the entry is forgotten.
    for _ in 0..2 {
        for leave in leaves {
            left.extend(leave.member_id);
            crate::common::project_token::scope(project_id);
            match leave_project(Json(leave)).await {
                Ok(()) => {}
                // Already gone - someone else was the last one out. Nothing to leave, so treat it as a
                // success and let the local entry go, otherwise a dangling project would be unremovable.
                Err(e) if is_project_gone_error(&e) => {}
                Err(e) => return Err(error_message(&e)),
            }
        }
        let now = read_from_ls();
        let held = now.projects.iter().find(|p| p.project_id == project_id).map(|p| [p.anon_member_id, p.member_rotation.pending()]);
        leaves = held.into_iter().flatten().flatten().filter(|id| !left.contains(id)).map(|id| LeaveProject { project_id, member_id: Some(id), handle: None, member_only }).collect();
        if leaves.is_empty() {
            break;
        }
    }

    update_ls(ls_ctx, |state| remove_project(state, project_id));
    super::offline_queue::forget_project(pending_ops, project_id);

    Ok(())
}

/// `known` while `me()` has answered in this run, asked once otherwise: a leave that cannot tell
/// goes nowhere rather than end the membership of a session this tab never saw (0.740).
async fn signed_out_now<Fut: std::future::Future<Output = Result<bool, ServerFnError>>>(known: Option<bool>, ask: impl FnOnce() -> Fut) -> Result<bool, ServerFnError> {
    match known {
        Some(signed_out) => Ok(signed_out),
        None => ask().await,
    }
}

/// Known signed out, by `me()` and by the store, a leave removes only the anonymous membership it
/// names: a session cookie this tab never saw would otherwise end that account's membership too (0.738).
fn member_only(state: &LocalStorageState, signed_out: bool) -> bool {
    signed_out && state.account_key.is_none()
}

fn first_leaves(state: &LocalStorageState, project_id: Uuid, member_only: bool) -> Vec<LeaveProject> {
    let entry = state.projects.iter().find(|p| p.project_id == project_id);
    let member_id = entry.and_then(|p| p.anon_member_id);
    let handle = entry.and_then(|p| p.reminder_handle.as_ref()).map(|h| h.row());
    // A rotation's other id goes first: once the entry is forgotten nothing could leave with it.
    let rotating = entry.and_then(|p| p.member_rotation.pending()).map(|id| LeaveProject { project_id, member_id: Some(id), handle: None, member_only });
    rotating.into_iter().chain([LeaveProject { project_id, member_id, handle, member_only }]).collect()
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod key_guard {
    /// Rendered with `tid!` on a value, so the crate-wide scanner in `i18n` does not see them.
    #[test]
    fn leave_confirm_keys_are_known_messages() {
        let known = crate::i18n::locale_ids(crate::i18n::FALLBACK);
        for key in [super::LEAVE_CONFIRM_TITLE, super::LEAVE_CONFIRM_MESSAGE, super::LEAVE_UNSENT] {
            assert!(known.contains(key), "{key} is not defined in the fallback locale");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project_under(key: &[u8; 32]) -> ProjectDto {
        let payload = crate::crypto::encrypt_json(
            key,
            &shared::ProjectPayload { name: "Trip".into(), currency: "EUR".into(), description: None, status: None, extra: Default::default() },
        )
        .unwrap();
        ProjectDto { chain: None,
            id: Uuid::nil(),
            payload,
            status: shared::ProjectStatus::Ongoing,
            created_at: Default::default(),
            has_admin: false,
            key_lifecycle: false,
            key_epoch: 0,
            has_creator_proof: false,
            read_only: false,
            rev: None,
        }
    }

    const GOOD: [u8; 32] = [1; 32];
    const WRONG: [u8; 32] = [2; 32];

    const SERVERS: [u8; 32] = [3; 32];

    const ASK: fn() -> Adoption = || Adoption::Ask("Trip".into());

    #[test]
    fn a_wrong_key_never_replaces_the_held_one() {
        assert_eq!(adoption(Some(GOOD), &WRONG, false, None, Some(&project_under(&GOOD))), Adoption::Keep);
        assert_eq!(adoption(Some(GOOD), &WRONG, false, Some(&project_under(&GOOD)), None), Adoption::Keep);
    }

    #[test]
    fn an_unverifiable_key_never_replaces_the_held_one() {
        assert_eq!(adoption(Some(GOOD), &WRONG, false, None, None), Adoption::Keep);
        assert_eq!(adoption(Some(WRONG), &SERVERS, false, None, Some(&project_under(&GOOD))), Adoption::Keep);
    }

    /// Decision G: a key that opens the project row, cached or served, still needs the user before
    /// it replaces a held key that never opened it. Both rows are the server's word.
    #[test]
    fn an_unproven_held_key_is_not_replaced_without_the_user() {
        assert_eq!(adoption(Some(WRONG), &SERVERS, false, None, Some(&project_under(&SERVERS))), ASK());
        assert_eq!(adoption(Some(WRONG), &SERVERS, false, Some(&project_under(&SERVERS)), None), ASK());
    }

    #[test]
    fn a_held_key_the_served_row_opens_is_not_questioned() {
        let both = project_under(&GOOD);
        assert_eq!(adoption(Some(GOOD), &GOOD, false, None, Some(&both)), Adoption::Take);
        assert_eq!(adoption(Some(GOOD), &SERVERS, false, None, Some(&both)), Adoption::Keep);
    }

    #[test]
    fn a_first_key_or_the_same_key_needs_no_proof() {
        assert_eq!(adoption(None, &WRONG, false, None, None), Adoption::Take);
        assert_eq!(adoption(Some(GOOD), &GOOD, true, None, None), Adoption::Take);
    }

    /// The server boxes a key of its own for a project this device holds and serves a row under it:
    /// a key that opened the project here stays, whatever the server serves or got cached.
    #[test]
    fn a_server_key_never_replaces_one_that_opened_the_project() {
        let served = project_under(&SERVERS);
        assert_eq!(adoption(Some(GOOD), &SERVERS, true, None, Some(&served)), Adoption::Keep);
        assert_eq!(adoption(Some(GOOD), &SERVERS, true, Some(&served), None), Adoption::Keep);
        assert_eq!(adoption(Some(GOOD), &SERVERS, false, Some(&project_under(&GOOD)), Some(&served)), Adoption::Keep);
    }

    /// A cached row is what a candidate answers to, not the one the server serves now.
    #[test]
    fn the_cached_row_outranks_the_served_one() {
        assert_eq!(adoption(Some(WRONG), &SERVERS, false, Some(&project_under(&GOOD)), Some(&project_under(&SERVERS))), Adoption::Keep);
    }

    #[test]
    fn a_leave_made_signed_out_names_only_its_anonymous_memberships() {
        let (project_id, old, new) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let entry = crate::common::LocalStorageProject {
            project_id,
            anon_member_id: Some(new),
            member_rotation: crate::common::member_rotation::MemberRotation::Leaving { old, after: 0 },
            ..Default::default()
        };
        let mut state = LocalStorageState { projects: vec![entry], ..Default::default() };
        assert!(member_only(&state, true));
        let leaves = first_leaves(&state, project_id, member_only(&state, true));
        assert_eq!(leaves.iter().map(|l| (l.member_id, l.member_only)).collect::<Vec<_>>(), vec![(Some(old), true), (Some(new), true)]);

        assert!(!member_only(&state, false));
        state.account_key = Some("key".into());
        assert!(!member_only(&state, true));
        assert!(first_leaves(&state, project_id, member_only(&state, true)).iter().all(|l| !l.member_only));
    }

    fn settled<T>(f: impl std::future::Future<Output = T>) -> T {
        match std::pin::pin!(f).poll(&mut std::task::Context::from_waker(std::task::Waker::noop())) {
            std::task::Poll::Ready(v) => v,
            std::task::Poll::Pending => panic!("the fake answers at once"),
        }
    }

    #[test]
    fn a_leave_before_me_answered_asks_it_once_before_choosing_the_flag() {
        let asked = std::cell::Cell::new(0);
        let ask = |answer: Result<bool, ServerFnError>| {
            let asked = &asked;
            move || {
                asked.set(asked.get() + 1);
                std::future::ready(answer)
            }
        };
        assert_eq!(settled(signed_out_now(None, ask(Ok(true)))), Ok(true), "no session: the leave names only its anonymous rows");
        assert_eq!(asked.get(), 1);
        assert_eq!(settled(signed_out_now(None, ask(Ok(false)))), Ok(false));
        assert!(settled(signed_out_now(None, ask(Err(refused("offline"))))).is_err(), "no answer, no leave");
        assert_eq!(asked.get(), 3);
        assert_eq!(settled(signed_out_now(Some(true), ask(Ok(false)))), Ok(true));
        assert_eq!(settled(signed_out_now(Some(false), ask(Ok(true)))), Ok(false));
        assert_eq!(asked.get(), 3, "an answered me() is not asked again");
    }

    fn holding(key: &[u8; 32], opened: bool) -> (LocalStorageState, KeyOffer) {
        let project_id = Uuid::new_v4();
        let entry = crate::common::LocalStorageProject {
            project_id,
            encryption_key: Some(key_to_fragment(key)),
            key_opened: opened,
            chain_seen: 2,
            ..Default::default()
        };
        let offer = KeyOffer { id: 0, project_id, name: "Trip".into(), held: WRONG, candidate: GOOD, answer: None };
        (LocalStorageState { projects: vec![entry], ..Default::default() }, offer)
    }

    #[test]
    fn a_confirmed_key_replaces_the_held_one_and_its_proofs() {
        let (mut state, offer) = holding(&WRONG, false);
        assert!(take_offer(&mut state, &offer));
        assert_eq!(key_of(&state.projects[0]), Some(GOOD));
        assert_eq!(state.projects[0].chain_seen, 0);
    }

    /// I12, SPEC §15.9.5 Q5: a key taken in place of the held one keeps the previous keys.
    #[test]
    fn a_confirmed_key_keeps_the_previous_keys() {
        let (mut state, offer) = holding(&WRONG, false);
        state.projects[0].previous_keys = vec![(0, "k0".into())];
        assert!(take_offer(&mut state, &offer));
        assert_eq!(state.projects[0].previous_keys, vec![(0, "k0".to_string())]);
    }

    /// The answer lands after the question: a held key that changed or opened the project in
    /// between is not the one the user agreed to drop.
    #[test]
    fn a_confirmation_never_replaces_a_key_that_changed_or_opened_meanwhile() {
        for (key, opened) in [(SERVERS, false), (WRONG, true)] {
            let (mut state, offer) = holding(&key, opened);
            let before = state.clone();
            assert!(!take_offer(&mut state, &offer));
            assert_eq!(state, before);
        }
    }

    /// Two calls read the same held key before either asked: the one that asks second finds its
    /// question answered, by the key now stored.
    #[test]
    fn a_question_is_not_asked_once_the_held_key_was_replaced() {
        let (mut state, offer) = holding(&WRONG, false);
        let asked = Swap { project_id: offer.project_id, held: WRONG, candidate: GOOD };
        assert_eq!(already_answered(&state, None, asked), None);
        assert!(take_offer(&mut state, &offer));
        assert_eq!(already_answered(&state, None, asked), Some(true));
        assert_eq!(already_answered(&state, None, Swap { candidate: SERVERS, ..asked }), Some(false));
        state.projects.clear();
        assert_eq!(already_answered(&state, None, asked), Some(false));
    }

    /// A held key that opened the project while the candidate was read is never replaced, so the
    /// question has nothing left to offer.
    #[test]
    fn a_question_is_not_asked_once_the_held_key_opened_the_project() {
        let (state, offer) = holding(&WRONG, true);
        let asked = Swap { project_id: offer.project_id, held: WRONG, candidate: GOOD };
        assert_eq!(already_answered(&state, None, asked), Some(false));
    }

    #[test]
    fn a_decline_answers_that_very_swap_and_no_other() {
        let (state, offer) = holding(&WRONG, false);
        let asked = Swap { project_id: offer.project_id, held: WRONG, candidate: GOOD };
        assert_eq!(already_answered(&state, Some(asked), asked), Some(false));
        assert_eq!(already_answered(&state, Some(asked), Swap { candidate: SERVERS, ..asked }), None);
        assert_eq!(already_answered(&state, Some(Swap { project_id: Uuid::new_v4(), ..asked }), asked), None);
        assert_eq!(already_answered(&state, Some(Swap { held: SERVERS, ..asked }), asked), None);
        assert_eq!(already_answered(&state, None, asked), None);
    }

    /// A call, or an opening and its runs, is answered by a decline given since it began, even to
    /// the question of a run that began after it, and by none given before.
    #[test]
    fn a_decline_answers_what_began_before_it_and_nothing_after() {
        let swap = Swap { project_id: Uuid::new_v4(), held: WRONG, candidate: GOOD };
        let declined = Some(Declined { swap, at: 3 });
        assert!(declined_since(declined, 2) == Some(swap));
        assert!(declined_since(declined, 0) == Some(swap));
        assert!(declined_since(declined, 3).is_none());
        assert!(declined_since(declined, 4).is_none());
        assert!(declined_since(None, 0).is_none());
    }

    fn refused(message: &str) -> ServerFnError {
        ServerFnError::ServerError { message: message.into(), code: 409, details: None }
    }

    type Sent = std::rc::Rc<std::cell::RefCell<Vec<Option<Bytes32>>>>;

    /// Each answer in turn, and the tag each write named.
    fn answering(answers: Vec<Result<(), ServerFnError>>) -> (impl Fn(Option<Bytes32>) -> std::future::Ready<Result<(), ServerFnError>>, Sent) {

        let sent = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let answers = std::cell::RefCell::new(std::collections::VecDeque::from(answers));
        let log = sent.clone();
        (move |tag| {
            log.borrow_mut().push(tag);
            std::future::ready(answers.borrow_mut().pop_front().expect("no more answers"))
        }, sent)
    }

    fn settle(send: impl Fn(Option<Bytes32>) -> std::future::Ready<Result<(), ServerFnError>>, tag: Option<Bytes32>) -> ClaimOutcome {
        use std::future::Future;
        match std::pin::pin!(claim_with_tag(send, tag)).poll(&mut std::task::Context::from_waker(std::task::Waker::noop())) {
            std::task::Poll::Ready(outcome) => outcome,
            std::task::Poll::Pending => panic!("the fake answers at once"),
        }
    }

    /// 25.39 (a): a tag another account holds restaged keeps the identity, and the membership goes up
    /// without the tag so its escrow lands; the next sync retries.
    #[test]
    fn a_restaged_tag_keeps_the_identity_and_lands_the_rest() {
        let tag = Some(Bytes32([1; 32]));
        let (send, sent) = answering(vec![Err(refused(shared::errors::IDENTITY_RESTAGED)), Ok(())]);
        assert_eq!(settle(send, tag), ClaimOutcome::Ok);
        assert_eq!(*sent.borrow(), vec![tag, None]);
    }

    /// Review of S2 High A (c), 25.29: a tag another account holds as its own while this account
    /// holds the participant by `user_id` keeps the identity; only a refusal of the `user_id` itself
    /// drops it.
    #[test]
    fn identity_taken_on_the_tag_alone_keeps_the_identity() {
        let tag = Some(Bytes32([1; 32]));
        let (send, sent) = answering(vec![Err(refused(shared::errors::IDENTITY_TAKEN)), Ok(())]);
        assert_eq!(settle(send, tag), ClaimOutcome::Ok);
        assert_eq!(*sent.borrow(), vec![tag, None]);

        let (send, _) = answering(vec![Err(refused(shared::errors::IDENTITY_TAKEN)), Err(refused(shared::errors::IDENTITY_TAKEN))]);
        assert_eq!(settle(send, tag), ClaimOutcome::IdentityTaken);
        let (send, sent) = answering(vec![Err(refused(shared::errors::IDENTITY_TAKEN))]);
        assert_eq!(settle(send, None), ClaimOutcome::IdentityTaken);
        assert_eq!(sent.borrow().len(), 1);
        let (send, sent) = answering(vec![Ok(())]);
        assert_eq!(settle(send, tag), ClaimOutcome::Ok);
        assert_eq!(*sent.borrow(), vec![tag]);
    }

    fn user(id: i32, claimed: bool) -> DecryptedUser {
        DecryptedUser {
            id: crate::ids::ParticipantId::from_row(id),
            name: "Alice".into(),
            created_at: None,
            claimed,
            admin: false,
            claim_name: claimed.then(|| "Jonathan".to_string()),
            payment_methods: vec![],
            removed: false,
        }
    }

    #[test]
    fn an_unclaimed_participant_is_never_locked() {
        assert!(!identity_locked(&user(1, false), None));
        assert!(!identity_locked(&user(1, false), Some(crate::ids::ParticipantId::from_row(2))));
    }

    #[test]
    fn a_participant_claimed_by_someone_else_is_locked() {
        assert!(identity_locked(&user(1, true), None));
        assert!(identity_locked(&user(1, true), Some(crate::ids::ParticipantId::from_row(2))));
    }

    /// The case that matters most: locking someone out of their own identity would make the picker
    /// unusable for exactly the people who claimed correctly.
    #[test]
    fn my_own_claim_stays_selectable() {
        assert!(!identity_locked(&user(1, true), Some(crate::ids::ParticipantId::from_row(1))));
    }
}
