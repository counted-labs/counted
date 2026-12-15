//! The network half of a project key rotation (docs/plans/key-lifecycle.md §8.3-8.6): the admin's
//! scan, staging and commit, and every other device's switch to the new key.

use api::account_projects::account_projects_controller::{get_account_projects, upsert_account_project};
use api::projects::projects_controller::get_project;
use api::projects::rotation_controller::{
    abort_rotation, commit_rotation, drop_rotation_box, read_rotation_rows, rotation_boxes, rotation_members,
    set_member_key, stage_rotation_rows, start_rotation,
};
use dioxus::fullstack::Json;
use dioxus::prelude::*;
use shared::{
    errors, Account, AccountProject, AbortRotation, CommitRotation, EncryptedPair, HistoryAction, HistoryContext, HistoryEntity, HistoryPayload,
    ProjectDto, ProjectRef, QuarantinedRow, ReadRotationRows, RotationBox, RotationMember, RotationRow, SetMemberKey, StageRotationRows,
    ProjectSync, StartRotation, UpsertAccountProject, User,
};
use uuid::Uuid;

use crate::common::local_storage::{key_of, read_from_ls, LocalStorageState};
use crate::common::{answered, is_rate_limited, MeAnswered, MeRetry, CONFIRM_WAITS_MS, RATE_LIMIT_RETRY_MS};
use crate::common::project_token::{scope, scope_key};
use crate::common::{update_ls, upsert_project_key};
use crate::crypto::{
    claim_token, claim_verifier, decrypt, encrypt, generate_key, key_to_fragment, open_wrap, wrap_key,
    WrapUse,
};
use crate::entity_ids::sealed_history;
use crate::decrypted::{pickable_users, user_name};
use crate::friends::friends_service::own_keys;
use crate::rotation::{chained_payload, may_escrow, member_key_entry, may_switch, open_box, recipient_keys, restage, seal_box};
use crate::tid;

/// What the scan found, with every readable row already staged under the new key. Nothing is
/// switched until [`commit`]; [`abort`] lifts the freeze.
#[derive(Clone, PartialEq)]
pub struct Scan {
    pub project_id: Uuid,
    pub rotation_id: Uuid,
    pub key_epoch: i32,
    pub k2: [u8; 32],
    /// Rows no member's key opens (an AEAD failure, nothing else): set aside, never shown (D10).
    pub quarantine: Vec<QuarantinedRow>,
    pub members: Vec<RotationMember>,
}

/// The participant a rotation removes, by name for the history entry and the sheets.
#[derive(Debug, Clone, PartialEq)]
pub struct Removal {
    pub user_id: i32,
    pub name: String,
}

/// The account that claims this participant. With one, the removal is the commit's `remove`;
/// without, there is no membership to delete and hiding the participant is all it takes (D13).
pub fn claimant(members: &[RotationMember], user_id: i32) -> Option<Uuid> {
    members.iter().find(|m| m.user_id == Some(user_id)).map(|m| m.account_id)
}

/// Every member but the rotater and whoever leaves, whose directory entry checks (D11).
fn boxable<'a>(
    k1: &'a [u8; 32],
    members: &'a [RotationMember],
    me: Uuid,
    leaving: &'a [Uuid],
) -> impl Iterator<Item = (&'a RotationMember, (Vec<u8>, Vec<u8>))> + 'a {
    members
        .iter()
        .filter(move |m| m.account_id != me && !leaving.contains(&m.account_id))
        .filter_map(move |m| Some((m, recipient_keys(k1, m)?)))
}

/// What the rotate sheet says (artboard T8): how many members get the key on their own, and the
/// participants no boxed account claims, who get the new link from the rotater. Hidden participants
/// and the one being removed get neither.
#[derive(Debug, Clone, PartialEq)]
pub struct Audience {
    pub boxed: usize,
    pub by_link: Vec<String>,
}

pub fn audience(k1: &[u8; 32], users: &[User], members: &[RotationMember], me: Uuid, removee: Option<i32>) -> Audience {
    let leaving: Vec<Uuid> = removee.and_then(|id| claimant(members, id)).into_iter().collect();
    let boxed: Vec<&RotationMember> = boxable(k1, members, me, &leaving).map(|(m, _)| m).collect();
    let claimed: Vec<i32> = members
        .iter()
        .filter(|m| m.account_id == me || boxed.iter().any(|b| b.account_id == m.account_id))
        .filter_map(|m| m.user_id)
        .collect();
    Audience {
        boxed: boxed.len(),
        by_link: pickable_users(Some(k1), users, &[])
            .iter()
            .filter(|u| Some(u.id) != removee && !claimed.contains(&u.id))
            .map(|u| user_name(k1, u))
            .collect(),
    }
}

/// The audience before anything is frozen: the member list needs no rotation in progress.
pub async fn load_audience(
    project_id: Uuid,
    k1: [u8; 32],
    users: Vec<User>,
    me: Uuid,
    removee: Option<i32>,
) -> Result<Audience, ServerFnError> {
    scope_key(Some(&k1));
    let members = rotation_members(Json(ProjectRef { project_id })).await?;
    Ok(audience(&k1, &users, &members, me, removee))
}

/// The names shown, at most three, and how many more there are.
pub fn first_names(names: &[String]) -> (&[String], usize) {
    let shown = names.len().min(3);
    (&names[..shown], names.len() - shown)
}

/// "Tom", "Tom and Sam", "Tom, Sam and Hugo", "Tom, Sam, Hugo and 27 others".
pub fn names_and_others(names: &[String]) -> String {
    match first_names(names) {
        ([], _) => String::new(),
        ([one], 0) => one.clone(),
        ([rest @ .., last], 0) => tid!("rotation-names-and", first: rest.join(", "), last: last.clone()),
        (shown, more) => tid!("rotation-names-and-others", names: shown.join(", "), count: more as i64),
    }
}

/// The link as the new-link sheet shows it: enough to recognise it, not the key.
pub fn short_link(url: &str) -> String {
    let url = url.split_once("://").map_or(url, |(_, rest)| rest);
    let (base, fragment) = url.split_once('#').unwrap_or((url, ""));
    let base = base.get(..base.len().saturating_sub(32)).unwrap_or(base);
    let fragment: String = fragment.chars().take(4).collect();
    format!("{base}…#{fragment}…")
}

fn project_error() -> ServerFnError {
    ServerFnError::ServerError { message: errors::INVALID_PAYLOAD.into(), code: 400, details: None }
}

/// Freezes the project, reads every row, re-seals each under a new key and stages it. A wrong key
/// stops here: the project row must open under `k1`, or nothing is staged. `hidden` is the
/// participant a removal hides under the new key. `rotation_id` is drawn once per sheet: a start
/// whose answer was lost is lifted by it, or answered by it when sent again (backlog 33.32).
/// `sealed` hears the rows staged so far after each page (backlog 0.87).
pub async fn begin(project_id: Uuid, rotation_id: Uuid, k1: [u8; 32], me: Uuid, hidden: Option<i32>, sealed: impl FnMut(usize)) -> Result<Scan, ServerFnError> {
    scope_key(Some(&k1));
    let started = match start_rotation(Json(StartRotation { project_id, rotation_id: Some(rotation_id) })).await {
        Ok(started) => started,
        Err(e) => {
            if !answered(&e) {
                scope_key(Some(&k1));
                let _ = abort_rotation(Json(AbortRotation { project_id, rotation_id })).await;
            }
            return Err(e);
        }
    };
    let scanned = scan(&ScanServer { k1 }, project_id, started.rotation_id, &k1, me, hidden, sealed).await;
    if scanned.is_err() {
        scope_key(Some(&k1));
        let _ = abort_rotation(Json(AbortRotation { project_id, rotation_id: started.rotation_id })).await;
    }
    let (k2, quarantine) = scanned?;
    scope_key(Some(&k1));
    let members = rotation_members(Json(ProjectRef { project_id })).await?;
    Ok(Scan { project_id, rotation_id: started.rotation_id, key_epoch: started.key_epoch, k2, quarantine, members })
}

/// The scan's two calls and its clock, apart so a test can answer them.
trait ScanCalls {
    fn now_ms(&self) -> i64;
    async fn pause(&self, ms: u32);
    async fn read(&self, req: ReadRotationRows) -> Result<Vec<RotationRow>, ServerFnError>;
    async fn stage(&self, req: StageRotationRows) -> Result<(), ServerFnError>;
}

struct ScanServer {
    k1: [u8; 32],
}

impl ScanCalls for ScanServer {
    fn now_ms(&self) -> i64 {
        shared::time::DateTime::now_utc().unix_millis()
    }
    async fn pause(&self, ms: u32) {
        crate::common::sleep(ms).await;
    }
    async fn read(&self, req: ReadRotationRows) -> Result<Vec<RotationRow>, ServerFnError> {
        scope_key(Some(&self.k1));
        read_rotation_rows(Json(req)).await
    }
    async fn stage(&self, req: StageRotationRows) -> Result<(), ServerFnError> {
        scope_key(Some(&self.k1));
        stage_rotation_rows(Json(req)).await
    }
}

/// The scan's share of nginx's general zone (10 r/s, burst 30): 8 a second after a burst of 10,
/// so the page's other requests keep the rest and a key change of any size stays under the limit
/// (backlog 0.82).
const SCAN_PER_MS: f64 = 8.0 / 1_000.0;
const SCAN_BURST: f64 = 10.0;
/// Tries after a 429 for one request, each waiting [`RATE_LIMIT_RETRY_MS`] longer: nginx sends no
/// `Retry-After` with it.
const SCAN_RETRIES: u32 = 5;

struct Pace {
    tokens: f64,
    at: i64,
}

impl Pace {
    fn new(now: i64) -> Self {
        Pace { tokens: SCAN_BURST, at: now }
    }

    fn wait_ms(&mut self, now: i64) -> u32 {
        let tokens = (self.tokens + (now - self.at).max(0) as f64 * SCAN_PER_MS).min(SCAN_BURST);
        let wait = ((1.0 - tokens).max(0.0) / SCAN_PER_MS).ceil();
        self.tokens = tokens + wait * SCAN_PER_MS - 1.0;
        self.at = now + wait as i64;
        wait as u32
    }

    fn empty(&mut self, now: i64) {
        self.tokens = 0.0;
        self.at = now;
    }
}

async fn paced<T, F: std::future::Future<Output = Result<T, ServerFnError>>>(
    calls: &impl ScanCalls,
    pace: &mut Pace,
    mut send: impl FnMut() -> F,
) -> Result<T, ServerFnError> {
    let mut refusals = 0;
    loop {
        let wait = pace.wait_ms(calls.now_ms());
        if wait > 0 {
            calls.pause(wait).await;
        }
        match send().await {
            Err(e) if is_rate_limited(&e) && refusals < SCAN_RETRIES => {
                refusals += 1;
                calls.pause(RATE_LIMIT_RETRY_MS * refusals).await;
                pace.empty(calls.now_ms());
            }
            sent => return sent,
        }
    }
}

async fn scan(
    calls: &impl ScanCalls,
    project_id: Uuid,
    rotation_id: Uuid,
    k1: &[u8; 32],
    me: Uuid,
    hidden: Option<i32>,
    mut sealed: impl FnMut(usize),
) -> Result<([u8; 32], Vec<QuarantinedRow>), ServerFnError> {
    let k2 = generate_key();
    let mut quarantine = Vec::new();
    let mut staged_so_far = 0;
    let mut pace = Pace::new(calls.now_ms());
    for table in shared::ROTATION_TABLES {
        let mut after: Option<String> = None;
        loop {
            let read = ReadRotationRows { project_id, rotation_id, table: table.into(), after: after.clone() };
            let page = paced(calls, &mut pace, || calls.read(read.clone())).await?;
            let full = page.len() >= shared::ROTATION_PAGE;
            after = page.last().map(|r| r.id.clone());
            let (staged, set_aside) = restage_page(table, page, hidden, me, k1, &k2)?;
            quarantine.extend(set_aside);
            if !staged.is_empty() {
                staged_so_far += staged.len();
                let stage = StageRotationRows { project_id, rotation_id, table: table.into(), rows: staged };
                paced(calls, &mut pace, || calls.stage(stage.clone())).await?;
                sealed(staged_so_far);
            }
            if !full || table == "projects" {
                break;
            }
        }
    }
    Ok((k2, quarantine))
}

/// One page re-sealed under `k2`, and the rows no key opens, set aside (D10). A claim label or
/// payment-methods copy is neither unless it is the rotater's own: it has one writer, its account,
/// and the commit clears every one not staged for its owner's device to write back.
fn restage_page(
    table: &str,
    page: Vec<RotationRow>,
    hidden: Option<i32>,
    me: Uuid,
    k1: &[u8; 32],
    k2: &[u8; 32],
) -> Result<(Vec<RotationRow>, Vec<QuarantinedRow>), ServerFnError> {
    let membership = table == "claim_labels" || table == "payment_methods";
    let (mut staged, mut quarantine) = (Vec::new(), Vec::new());
    for row in page {
        if table == "projects" {
            let plain = decrypt(k1, &row.payload).map_err(|_| project_error())?;
            let chained = chained_payload(k1, &plain).map_err(|_| project_error())?;
            staged.push(RotationRow { id: row.id, payload: encrypt(k2, &chained).map_err(|_| project_error())? });
            continue;
        }
        if membership && row.id != me.to_string() {
            continue;
        }
        match restage(table, &row.id, hidden, k1, k2, &row.payload) {
            Some(payload) => staged.push(RotationRow { id: row.id, payload }),
            None if membership => {}
            None => quarantine.push(QuarantinedRow { table: table.into(), id: row.id }),
        }
    }
    Ok((staged, quarantine))
}

pub async fn abort(scan: &Scan, k1: &[u8; 32]) {
    scope_key(Some(k1));
    let _ = abort_rotation(Json(AbortRotation { project_id: scan.project_id, rotation_id: scan.rotation_id })).await;
}

/// The new key boxed to every member whose directory entry checks (D11), each box naming the keys
/// it is sealed to.
fn seal_boxes(k1: &[u8; 32], members: &[RotationMember], me: Uuid, leaving: &[Uuid], project_id: Uuid, key_epoch: i32, k2: &[u8; 32]) -> Vec<shared::BoxedRotationKey> {
    boxable(k1, members, me, leaving)
        .filter_map(|(m, (x25519, kem))| {
            let sealed = seal_box(&x25519, &kem, project_id, m.account_id, key_epoch, k2)?;
            Some(shared::BoxedRotationKey { to_account_id: m.account_id, sealed, box_key_hash: Some(shared::box_key_hash(&x25519, &kem).to_vec()) })
        })
        .collect()
}

/// The switch. `remove` leaves in the same transaction; every other member whose directory entry
/// checks gets the new key boxed (D11). A member who replaced their keys since the scan is boxed
/// again from the member list as it stands (backlog 33.20). The rotater's other devices pull it
/// from the escrow written here. Answers how many boxes went out.
pub async fn commit(
    ls_ctx: Signal<LocalStorageState>,
    scan: &Scan,
    k1: [u8; 32],
    account: &Account,
    account_key: [u8; 32],
    remove: Vec<Uuid>,
    history: Option<HistoryContext>,
) -> Result<usize, ServerFnError> {
    let project_id = scan.project_id;
    let escrow = wrap_key(&account_key, WrapUse::Escrow(project_id), &scan.k2).ok_or_else(project_error)?;
    let raw_ok = read_from_ls().raw_wraps_ok(account.id);
    let member_key = own_member_key_entry(&scan.k2, account, &account_key, raw_ok);
    let wrote_entry = member_key.is_some();
    let mut members = scan.members.clone();
    let mut attempt = 0;
    let boxed = loop {
        attempt += 1;
        let boxes = seal_boxes(&k1, &members, account.id, &remove, project_id, scan.key_epoch, &scan.k2);
        let boxed = boxes.len();
        scope_key(Some(&k1));
        let committed = commit_rotation(Json(CommitRotation {
            project_id,
            rotation_id: scan.rotation_id,
            new_verifier: claim_verifier(&scan.k2).to_vec(),
            escrow: escrow.clone(),
            amk_epoch: crate::auth::account_key::held_amk_epoch(),
            member_key: member_key.clone(),
            boxes,
            remove: remove.clone(),
            quarantine: scan.quarantine.clone(),
            history: history.clone(),
            hidden_user_id: None,
        }))
        .await;
        crate::auth::account_key::note(&committed);
        match committed {
            Err(ServerFnError::ServerError { message, .. }) if message == errors::BOX_KEY_UNKNOWN && attempt < 3 => {
                scope_key(Some(&k1));
                members = rotation_members(Json(ProjectRef { project_id })).await?;
            }
            committed => {
                commit_settled(&Server, committed, project_id, &scan.k2, &CONFIRM_WAITS_MS).await?;
                break boxed;
            }
        }
    };
    let stamp = wrote_entry.then(|| own_keys(account, &account_key, raw_ok).map(|own| member_key_stamp(&own))).flatten();
    update_ls(ls_ctx, |state| {
        let seen = state.projects.iter().find(|p| p.project_id == project_id).map_or(0, |p| p.chain_seen);
        switch_local(state, project_id, &k1, &scan.k2, scan.key_epoch, seen + 1);
        if let (Some(stamp), Some(entry)) = (&stamp, state.projects.iter_mut().find(|p| p.project_id == project_id)) {
            entry.member_key_at = Some(scan.key_epoch);
            entry.member_key_for = Some(stamp.clone());
        }
    });
    Ok(boxed)
}

/// A commit whose answer was lost landed when the project row, read with the new key's token, opens
/// under it: before the commit that token is refused (backlog 33.35). While that read gets no answer
/// either, it is made again after each of `waits`.
async fn commit_settled(calls: &impl AdoptCalls, committed: Result<(), ServerFnError>, project_id: Uuid, k2: &[u8; 32], waits: &[u32]) -> Result<(), ServerFnError> {
    let lost = match committed {
        Err(e) if !answered(&e) => e,
        committed => return committed,
    };
    for wait in std::iter::once(0).chain(waits.iter().copied()) {
        if wait > 0 {
            crate::common::sleep(wait).await;
        }
        scope_key(Some(k2));
        match calls.project(project_id).await {
            Ok(project) if project.id == project_id && decrypt(k2, &project.payload).is_ok() => return Ok(()),
            Err(e) if !answered(&e) => continue,
            _ => break,
        }
    }
    Err(lost)
}

/// A finished rotation: the key this device switched to, and how many members got it boxed.
#[derive(Debug, Clone, PartialEq)]
pub struct Rotated {
    pub k2: [u8; 32],
    pub boxed: usize,
}

/// The whole rotation, from the freeze to the switch, with the history entry under the new key
/// (D16) and the actor inside it. A removed participant is hidden under the new key either way, and
/// one an account claims also loses its membership in the commit (D13). A failed commit lifts the
/// freeze.
#[allow(clippy::too_many_arguments)]
pub async fn rotate(
    ls_ctx: Signal<LocalStorageState>,
    project_id: Uuid,
    k1: [u8; 32],
    account: &Account,
    account_key: [u8; 32],
    my_user_id: Option<i32>,
    removal: Option<Removal>,
    rotation_id: Uuid,
    sealed: impl FnMut(usize),
) -> Result<Rotated, ServerFnError> {
    let scan = begin(project_id, rotation_id, k1, account.id, removal.as_ref().map(|r| r.user_id), sealed).await?;
    let remove: Vec<Uuid> = removal.as_ref().and_then(|r| claimant(&scan.members, r.user_id)).into_iter().collect();
    let summary = match &removal {
        Some(r) => tid!("history-member-removed", name: r.name.clone()),
        None => tid!("history-key-changed"),
    };
    let history = sealed_history(
        &scan.k2,
        HistoryPayload {
            summary,
            actor_user_id: my_user_id,
            action: Some(HistoryAction::Updated),
            entity: Some(HistoryEntity::Project),
            entity_id: None,
            extra: Default::default(),
        },
    )
    .ok();
    match commit(ls_ctx, &scan, k1, account, account_key, remove, history).await {
        Ok(boxed) => {
            update_ls(ls_ctx, |state| crate::server_fault::record_change(state, project_id, scan.key_epoch, removal.as_ref().map(|r| r.user_id)));
            Ok(Rotated { k2: scan.k2, boxed })
        }
        Err(e) => {
            abort(&scan, &k1).await;
            Err(e)
        }
    }
}

/// Moves this device to `k2`: the old key to `previous_keys`, the caches (K1 ciphertext) dropped.
/// Nothing is written to the write queue: the replay reseals what it sends from `previous_keys`
/// (SPEC §15.9.5 Q5), which is why they are never dropped. `chain_seen` is the length of the
/// chain the new key opened (L1). The member-key mark is cleared: the entry for the new epoch is
/// written by the next project open, or by `commit` when it sent one. Nothing changes, and false
/// is answered, once `k1` is no longer the key held: another adoption got there first.
pub fn switch_local(state: &mut LocalStorageState, project_id: Uuid, k1: &[u8; 32], k2: &[u8; 32], key_epoch: i32, chain_seen: usize) -> bool {
    if !holds(state, project_id, k1) {
        return false;
    }
    upsert_project_key(state, project_id, key_to_fragment(k2));
    if let Some(entry) = state.projects.iter_mut().find(|p| p.project_id == project_id) {
        entry.previous_keys.push((key_epoch - 1, key_to_fragment(k1)));
        entry.key_opened = true;
        entry.chain_seen = chain_seen;
        entry.key_epoch_pin = entry.key_epoch_pin.max(key_epoch);
        entry.key_rotated = false;
        entry.member_key_at = None;
        entry.member_key_for = None;
        entry.cached_project = None;
        entry.cached_users = None;
        entry.cached_expenses = None;
        entry.cached_payments = None;
        entry.cached_data_version = None;
    }
    true
}

fn holds(state: &LocalStorageState, project_id: Uuid, key: &[u8; 32]) -> bool {
    state.projects.iter().find(|p| p.project_id == project_id).and_then(key_of) == Some(*key)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Adopted {
    /// The held key changed, here or by another adoption since the read: sync again.
    Switched,
    /// No box and no escrow passes §8.4: the device keeps its cache, read-only.
    NoKey,
    /// The account is not known yet: nothing was tried and nothing marked.
    Deferred,
    /// A call got no answer: nothing marked, the cache kept, adoption runs again later.
    Retry,
}

/// The three reads an adoption makes, apart so a test can answer them.
trait AdoptCalls {
    async fn account_projects(&self) -> Result<Vec<AccountProject>, ServerFnError>;
    async fn rotation_boxes(&self) -> Result<Vec<RotationBox>, ServerFnError>;
    async fn project(&self, project_id: Uuid) -> Result<ProjectDto, ServerFnError>;
}

struct Server;

impl AdoptCalls for Server {
    async fn account_projects(&self) -> Result<Vec<AccountProject>, ServerFnError> {
        get_account_projects().await
    }
    async fn rotation_boxes(&self) -> Result<Vec<RotationBox>, ServerFnError> {
        rotation_boxes().await
    }
    async fn project(&self, project_id: Uuid) -> Result<ProjectDto, ServerFnError> {
        get_project(project_id).await
    }
}

const ADOPT_RETRY_FIRST_MS: u32 = 2_000;
const ADOPT_RETRY_MAX_MS: u32 = 60_000;

/// Runs adoption again after an `Adopted::Retry`: two seconds, then twice as long each time, at
/// most a minute apart, as `MeRetry` does for `me()`.
#[derive(Clone, Copy, PartialEq)]
pub struct AdoptRetry {
    tick: Signal<u32>,
    delay: Signal<u32>,
}

pub fn use_adopt_retry() -> AdoptRetry {
    AdoptRetry { tick: use_signal(|| 0), delay: use_signal(|| ADOPT_RETRY_FIRST_MS) }
}

impl AdoptRetry {
    /// Subscribes the calling resource, so it runs again when a retry is due.
    pub fn track(&self) {
        let _ = self.tick.read();
    }

    pub fn schedule(mut self) {
        let delay = *self.delay.peek();
        self.delay.set((delay * 2).min(ADOPT_RETRY_MAX_MS));
        spawn(async move {
            crate::common::sleep(delay).await;
            *self.tick.write() += 1;
        });
    }

    pub fn settled(mut self) {
        if *self.delay.peek() != ADOPT_RETRY_FIRST_MS {
            self.delay.set(ADOPT_RETRY_FIRST_MS);
        }
    }
}

/// Who opens the boxes. `Unknown` until `me()` answers: the boxes of an account still loading are
/// out of sight, which is no proof that no key reached this device.
#[derive(Debug, Clone, PartialEq)]
pub enum Holder {
    Unknown,
    SignedOut,
    Account(Box<Account>, Option<[u8; 32]>),
}

impl Holder {
    pub fn of(answered: bool, account: Option<Account>, account_key: Option<[u8; 32]>) -> Self {
        match (account, answered) {
            (Some(account), _) => Holder::Account(Box::new(account), account_key),
            (None, true) => Holder::SignedOut,
            (None, false) => Holder::Unknown,
        }
    }

    /// While unknown, subscribes the calling resource to sign-in, so it runs again once `me()`
    /// answers or a login sets the account, and asks for `me()` again in case the boot call failed.
    pub fn current(
        answered: Signal<MeAnswered>,
        auth: Signal<Option<Account>>,
        account_key: Signal<Option<[u8; 32]>>,
        mut retry: Signal<MeRetry>,
    ) -> Self {
        let holder = Self::of(answered.peek().0, auth.peek().clone(), *account_key.peek());
        if holder == Holder::Unknown {
            let _ = (answered.read(), auth.read());
            retry.write().0 += 1;
        }
        holder
    }
}

/// After a `PROJECT_KEY_ROTATED`: the account's own escrow and its rotation boxes are the only
/// candidates, and each must pass `may_switch` against the row the server serves under it. A box
/// never fills an empty slot: with no key held, nothing is taken from one. The project is marked
/// lost only once every call answered (I4).
pub async fn adopt(ls_ctx: Signal<LocalStorageState>, project_id: Uuid, holder: &Holder) -> Adopted {
    adopt_through(&Server, ls_ctx, project_id, holder).await
}

async fn adopt_through(calls: &impl AdoptCalls, ls_ctx: Signal<LocalStorageState>, project_id: Uuid, holder: &Holder) -> Adopted {
    let (account, account_key) = match holder {
        Holder::Unknown => return Adopted::Deferred,
        Holder::SignedOut => (None, None),
        Holder::Account(account, account_key) => (Some(&**account), *account_key),
    };
    let Some(held) = read_from_ls().projects.iter().find(|p| p.project_id == project_id).and_then(key_of) else {
        return Adopted::NoKey;
    };
    let mut candidates: Vec<([u8; 32], bool)> = Vec::new();
    let mut unanswered = false;
    if let (Some(account), Some(ak)) = (account, account_key) {
        match calls.account_projects().await {
            Ok(rows) => {
                let escrowed = rows
                    .iter()
                    .find(|r| r.project_id == project_id)
                    .and_then(|r| r.key.as_ref())
                    .and_then(|k| open_wrap(&ak, WrapUse::Escrow(project_id), k))
                    .filter(|o| o.typed);
                candidates.extend(escrowed.map(|o| (o.key, false)));
            }
            Err(e) => unanswered |= !answered(&e),
        }
        if let Some(own) = own_keys(account, &ak, false) {
            match calls.rotation_boxes().await {
                Ok(boxes) => {
                    for b in boxes.iter().filter(|b| b.project_id == project_id) {
                        candidates.extend(open_box(&own.x25519, &own.kem_seed, project_id, account.id, b).map(|k| (k, true)));
                    }
                }
                Err(e) => unanswered |= !answered(&e),
            }
        }
    }
    let chain_seen = read_from_ls().projects.iter().find(|p| p.project_id == project_id).map_or(0, |p| p.chain_seen);
    for (candidate, from_box) in candidates {
        if candidate == held {
            continue;
        }
        scope_key(Some(&candidate));
        let served = match calls.project(project_id).await {
            Ok(served) => served,
            Err(e) => {
                unanswered |= !answered(&e);
                continue;
            }
        };
        if !may_switch(&held, &candidate, &served, chain_seen) {
            continue;
        }
        let opened = crate::rotation::chain_len(&candidate, &served);
        let mut switched = false;
        update_ls(ls_ctx, |state| switched = switch_local(state, project_id, &held, &candidate, served.key_epoch, opened));
        if let (true, true, Some(account), Some(ak)) = (switched, from_box, account, account_key) {
            let user_id = read_from_ls().projects.iter().find(|p| p.project_id == project_id).and_then(|p| p.user_id);
            scope_key(Some(&candidate));
            let written = upsert_account_project(Json(UpsertAccountProject {
                claim_tag: None,
                project_id,
                user_id,
                key: wrap_key(&ak, WrapUse::Escrow(project_id), &candidate),
                claim_label: crate::crypto::claim_label(account, &ak, &candidate),
                claim_token: Some(claim_token(&candidate).to_vec()),
                amk_epoch: crate::auth::account_key::held_amk_epoch(),
            }))
            .await;
            crate::auth::account_key::note(&written);
            let _ = drop_rotation_box(Json(ProjectRef { project_id })).await;
        }
        return Adopted::Switched;
    }
    if unanswered {
        return Adopted::Retry;
    }
    // Nothing of the project stays on screen or on disk for a device the new key did not reach. The
    // held key stays: it is what a new link's row must name to replace it (§8.4).
    let mut marked = false;
    update_ls(ls_ctx, |state| marked = mark_lost(state, project_id, &held));
    if marked {
        Adopted::NoKey
    } else {
        Adopted::Switched
    }
}

fn mark_lost(state: &mut LocalStorageState, project_id: Uuid, held: &[u8; 32]) -> bool {
    let still = holds(state, project_id, held);
    if still {
        mark_rotated(state, project_id);
    }
    still
}

/// A project whose new key did not reach this device: its caches go, its held key and its row on
/// the list stay, and the row opens T10 (D14).
pub fn mark_rotated(state: &mut LocalStorageState, project_id: Uuid) {
    if let Some(entry) = state.projects.iter_mut().find(|p| p.project_id == project_id) {
        entry.key_rotated = true;
        entry.cached_project = None;
        entry.cached_users = None;
        entry.cached_expenses = None;
        entry.cached_payments = None;
        entry.cached_data_version = None;
    }
}

/// Which of the projects the account no longer lists a rotation removed it from, rather than a
/// leave: the batch sync answers `rotated` for the token this device holds (D14, D17). Entries
/// already marked need no request.
pub async fn rotated_among(state: &LocalStorageState, left: &[Uuid]) -> Result<Vec<Uuid>, ServerFnError> {
    let unmarked: Vec<Uuid> =
        left.iter().copied().filter(|id| !state.projects.iter().any(|p| p.project_id == *id && p.key_rotated)).collect();
    if unmarked.is_empty() {
        return Ok(vec![]);
    }
    let (_, syncs) = crate::expenses::helpers::my_spending::sync_all(unmarked).await?;
    Ok(rotated_ids(&syncs))
}

/// This member's directory entry under `project_key`, from the keypair this device holds: the halves
/// the account key opens, and only while the server serves those same halves. Never from the served
/// `Account` alone, which would let a server have the member vouch for keys the server chose and
/// get the next key boxed to itself (security review 2026-11-02 H1).
pub fn own_member_key_entry(project_key: &[u8; 32], account: &Account, account_key: &[u8; 32], raw_ok: bool) -> Option<EncryptedPair> {
    let own = own_keys(account, account_key, raw_ok)?;
    member_key_entry(project_key, account.id, &own.x25519_public, &own.kem_public)
}

/// What `LocalStorageProject.member_key_for` remembers of the keys an entry vouched for.
pub fn member_key_stamp(own: &crate::friends::friends_service::OwnKeys) -> String {
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
    use sha2::{Digest, Sha256};
    URL_SAFE_NO_PAD.encode(Sha256::new().chain_update(&own.x25519_public).chain_update(&own.kem_public).finalize())
}

/// Whether the entry on record covers this epoch and these keys.
pub fn member_key_current(entry: &crate::common::local_storage::LocalStorageProject, key_epoch: i32, stamp: &str) -> bool {
    entry.member_key_at == Some(key_epoch) && entry.member_key_for.as_deref() == Some(stamp)
}

/// This member's directory entry, written from a project open once per key epoch and per keypair,
/// so a later rotation can box the new key to them. Nothing is written, and nothing is marked,
/// while the served keypair is not this device's.
pub async fn ensure_member_key(project_id: Uuid, account: &Account, account_key: &[u8; 32], raw_ok: bool, key_epoch: i32) {
    let state = read_from_ls();
    let Some(entry) = state.projects.iter().find(|p| p.project_id == project_id) else { return };
    let Some(pk) = key_of(entry) else { return };
    let Some(own) = own_keys(account, account_key, raw_ok) else { return };
    let stamp = member_key_stamp(&own);
    if member_key_current(entry, key_epoch, &stamp) {
        return;
    }
    let Some(member_key) = member_key_entry(&pk, account.id, &own.x25519_public, &own.kem_public) else { return };
    scope(project_id);
    if set_member_key(Json(SetMemberKey { project_id, member_key })).await.is_ok() {
        let mut state = read_from_ls();
        if let Some(e) = state.projects.iter_mut().find(|p| p.project_id == project_id) {
            e.member_key_at = Some(key_epoch);
            e.member_key_for = Some(stamp);
        }
        crate::common::local_storage::write_to_ls(&state);
    }
}

pub fn is_key_rotated(e: &ServerFnError) -> bool {
    matches!(e, ServerFnError::ServerError { message, code: 403, .. } if message == errors::PROJECT_KEY_ROTATED)
}

/// The projects a batch sync answered as rotated (D17).
pub fn rotated_ids(syncs: &[ProjectSync]) -> Vec<Uuid> {
    syncs.iter().filter_map(|s| s.rotated).collect()
}

/// Rotated projects the list keeps a row for, though no key reached this device: the row opens the
/// page that says so (artboard T10). Nothing of the project is left to name it by.
pub fn lost_projects(state: &LocalStorageState, listed: &[Uuid]) -> Vec<Uuid> {
    state.projects.iter().filter(|p| p.key_rotated && !listed.contains(&p.project_id)).map(|p| p.project_id).collect()
}

/// A box addressed to the account when it replaces its keypair (backlog 33.2, H2), and its key when
/// that may take the escrow's place (`may_escrow`).
#[derive(Debug, Clone, PartialEq)]
pub struct Drained {
    pub project_id: Uuid,
    pub key_epoch: i32,
    pub key: Option<[u8; 32]>,
}

/// Every box addressed to the account, opened with the keypair it is about to replace: nothing
/// opens them once the replacement commits. `held` is the key the account holds for each project.
/// A call with no answer stops the replacement rather than strand a box.
pub async fn drain_boxes(
    account: &Account,
    account_key: &[u8; 32],
    raw_ok: bool,
    held: &std::collections::HashMap<Uuid, [u8; 32]>,
) -> Result<Vec<Drained>, ServerFnError> {
    let own = own_keys(account, account_key, raw_ok);
    let mut drained = Vec::new();
    for b in rotation_boxes().await? {
        let opened = own.as_ref().and_then(|own| open_box(&own.x25519, &own.kem_seed, b.project_id, account.id, &b));
        let key = match opened {
            Some(key) => {
                scope_key(Some(&key));
                match get_project(b.project_id).await {
                    Ok(served) => Some(key).filter(|key| may_escrow(held.get(&b.project_id), key, &served)),
                    Err(e) if answered(&e) => None,
                    Err(e) => return Err(e),
                }
            }
            None => None,
        };
        drained.push(Drained { project_id: b.project_id, key_epoch: b.key_epoch, key });
    }
    Ok(drained)
}

/// What `adopt_all` did: whether any project switched, so the list syncs again under the new
/// keys, and the projects to try again.
#[derive(Debug, Default, PartialEq)]
pub struct AdoptedAll {
    pub switched: bool,
    pub retry: Vec<Uuid>,
}

/// D17: every rotated project switched through a box or the escrow when one passes §8.4.
pub async fn adopt_all(ls_ctx: Signal<LocalStorageState>, ids: &[Uuid], holder: &Holder) -> AdoptedAll {
    let mut all = AdoptedAll::default();
    for id in ids {
        match adopt(ls_ctx, *id, holder).await {
            Adopted::Switched => all.switched = true,
            Adopted::Retry => all.retry.push(*id),
            Adopted::NoKey | Adopted::Deferred => {}
        }
    }
    all
}

#[cfg(test)]
#[path = "rotation_scan_tests.rs"]
mod scan_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::local_storage::LocalStorageProject;
    use crate::common::test_fixtures::make_user;
    use crate::crypto::{encrypt_json, generate_key};
    use shared::UserPayload;

    fn member(k1: &[u8; 32], user_id: Option<i32>, entry: bool) -> RotationMember {
        let account_id = Uuid::new_v4();
        let (x, kem) = (vec![1u8; 32], vec![2u8; shared::KEM_PUBLIC_KEY_LENGTH]);
        RotationMember {
            claim_tag: None,
            claim_tag_by: None,
            account_id,
            user_id,
            member_key: entry.then(|| member_key_entry(k1, account_id, &x, &kem)).flatten(),
            public_key: Some(x),
            kem_public_key: Some(kem),
        }
    }

    /// I12, SPEC §15.9.5 Q5: a switch adds the old key to the previous ones and drops none.
    #[test]
    fn a_switch_adds_the_old_key_and_keeps_the_earlier_ones() {
        let project_id = Uuid::new_v4();
        let (k0, k1, k2) = (generate_key(), generate_key(), generate_key());
        let mut state = LocalStorageState {
            projects: vec![LocalStorageProject {
                project_id,
                encryption_key: Some(key_to_fragment(&k1)),
                previous_keys: vec![(0, key_to_fragment(&k0))],
                ..Default::default()
            }],
            ..Default::default()
        };
        switch_local(&mut state, project_id, &k1, &k2, 2, 2);
        assert_eq!(state.projects[0].previous_keys, vec![(0, key_to_fragment(&k0)), (1, key_to_fragment(&k1))]);
    }

    fn hidden(k1: &[u8; 32], id: i32, name: &str) -> User {
        User { id, payload: encrypt_json(k1, &UserPayload { name: name.into(), removed: true, extra: Default::default() }).unwrap(), ..Default::default() }
    }

    #[test]
    fn every_member_whose_entry_checks_gets_the_key_but_me_and_whoever_leaves() {
        let k1 = generate_key();
        let (me, lea, paul, old_client) = (member(&k1, Some(1), true), member(&k1, Some(2), true), member(&k1, Some(3), true), member(&k1, Some(4), false));
        let members = vec![me.clone(), lea, paul, old_client];
        assert_eq!(audience(&k1, &[], &members, me.account_id, None).boxed, 2);
        assert_eq!(audience(&k1, &[], &members, me.account_id, Some(2)).boxed, 1, "Léa leaves with the commit");
        assert_eq!(audience(&k1, &[], &members, me.account_id, Some(9)).boxed, 2, "a participant no account claims");
    }

    #[test]
    fn the_link_goes_to_participants_no_account_claims_neither_hidden_nor_removed() {
        let k1 = generate_key();
        let me = member(&k1, Some(1), true);
        let users = vec![make_user(&k1, 1, "Marie"), make_user(&k1, 2, "Tom"), make_user(&k1, 3, "Sam"), hidden(&k1, 4, "Hugo"), make_user(&k1, 5, "Léa")];
        let by_link = |removee| audience(&k1, &users, std::slice::from_ref(&me), me.account_id, removee).by_link;
        assert_eq!(by_link(None), vec!["Tom", "Sam", "Léa"]);
        assert_eq!(by_link(Some(5)), vec!["Tom", "Sam"]);
    }

    /// Security review 2026-11-02 H1, the reproduction inverted: the entry vouches for the halves
    /// the account key opens, and for nothing when a served half is not one of them.
    #[test]
    fn the_directory_entry_comes_from_the_devices_own_keys_or_not_at_all() {
        use crate::crypto::{public_key_of, wrap_kem_seed, wrap_key, WrapUse};
        use crate::hybrid::{generate_kem_seed, kem_public_key};
        let (k1, k2, ak) = (generate_key(), generate_key(), generate_key());
        let (x, seed) = (generate_key(), generate_kem_seed());
        let me = Uuid::new_v4();
        let genuine = Account {
            id: me,
            public_key: Some(public_key_of(&x)),
            kem_public_key: Some(kem_public_key(&seed)),
            private_key: wrap_key(&ak, WrapUse::PrivateKey, &x),
            kem_private_key: wrap_kem_seed(&ak, &seed),
            ..Default::default()
        };
        let entry = own_member_key_entry(&k1, &genuine, &ak, false).unwrap();
        let member = RotationMember { claim_tag: None, claim_tag_by: None, account_id: me, user_id: None, public_key: genuine.public_key.clone(), kem_public_key: genuine.kem_public_key.clone(), member_key: Some(entry) };
        let (to_x, to_kem) = recipient_keys(&k1, &member).expect("the admin boxes to the device's own keys");
        let sealed = seal_box(&to_x, &to_kem, Uuid::nil(), me, 1, &k2).unwrap();
        let boxed = shared::RotationBox { project_id: Uuid::nil(), key_epoch: 1, sealed };
        assert_eq!(open_box(&x, &seed, Uuid::nil(), me, &boxed), Some(k2), "and the member opens the box");

        let (server_x, server_seed) = (generate_key(), generate_kem_seed());
        let both = Account { public_key: Some(public_key_of(&server_x)), kem_public_key: Some(kem_public_key(&server_seed)), ..genuine.clone() };
        assert_eq!(own_member_key_entry(&k1, &both, &ak, false), None, "no entry vouches for keys the device does not hold");
        let kem_only = Account { kem_public_key: Some(kem_public_key(&server_seed)), ..genuine.clone() };
        assert_eq!(own_member_key_entry(&k1, &kem_only, &ak, false), None, "nor for a substituted ML-KEM half alone");

        let stamp = member_key_stamp(&own_keys(&genuine, &ak, false).unwrap());
        let mut on_record = LocalStorageProject { member_key_at: Some(1), member_key_for: Some(stamp.clone()), ..Default::default() };
        assert!(member_key_current(&on_record, 1, &stamp));
        assert!(!member_key_current(&on_record, 2, &stamp), "a new epoch is written again");
        on_record.member_key_for = Some("another keypair".into());
        assert!(!member_key_current(&on_record, 1, &stamp), "a new keypair is written again");
    }

    /// Backlog 33.20: each box names the keys it is sealed to, which the commit compares with the
    /// recipient's keys as they are then; a member whose entry does not check gets none.
    #[test]
    fn each_box_names_the_keys_it_is_sealed_to() {
        use crate::crypto::public_key_of;
        use crate::hybrid::{generate_kem_seed, kem_public_key};
        let (k1, k2, project_id) = (generate_key(), generate_key(), Uuid::new_v4());
        let (x, seed) = (generate_key(), generate_kem_seed());
        let (me, lea) = (Uuid::new_v4(), Uuid::new_v4());
        let (public_key, kem) = (public_key_of(&x), kem_public_key(&seed));
        let lea_member = RotationMember {
            claim_tag: None,
            claim_tag_by: None,
            account_id: lea,
            user_id: Some(2),
            member_key: member_key_entry(&k1, lea, &public_key, &kem),
            public_key: Some(public_key.clone()),
            kem_public_key: Some(kem.clone()),
        };
        let unchecked = member(&k1, Some(3), false);
        let boxes = seal_boxes(&k1, &[lea_member, unchecked], me, &[], project_id, 2, &k2);
        assert_eq!(boxes.len(), 1);
        assert_eq!(boxes[0].box_key_hash.as_deref(), Some(shared::box_key_hash(&public_key, &kem).as_slice()));
        let boxed = shared::RotationBox { project_id, key_epoch: 2, sealed: boxes[0].sealed.clone() };
        assert_eq!(open_box(&x, &seed, project_id, lea, &boxed), Some(k2));
    }

    /// A switch clears the member-key mark: the entry for the new epoch is written by the next
    /// project open, from the keys the device holds then.
    #[test]
    fn a_switch_forgets_the_member_key_mark_and_keeps_the_chain_it_opened() {
        let (k1, k2) = (generate_key(), generate_key());
        let id = Uuid::new_v4();
        let mut state = LocalStorageState::default();
        state.projects.push(LocalStorageProject {
            project_id: id,
            encryption_key: Some(key_to_fragment(&k1)),
            admin: true,
            member_key_at: Some(1),
            member_key_for: Some("stamp".into()),
            chain_seen: 1,
            ..Default::default()
        });
        switch_local(&mut state, id, &k1, &k2, 2, 2);
        let entry = &state.projects[0];
        assert_eq!((entry.member_key_at, entry.member_key_for.as_deref(), entry.chain_seen), (None, None, 2));
        assert_eq!(key_of(entry), Some(k2));
        assert!(entry.key_opened);
    }

    /// Two adoptions of one rotation (the list and the page, or two tabs) each read K1 before their
    /// requests; the one that lands second must find K2 held and leave it alone.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn an_adoption_that_read_a_key_since_replaced_changes_nothing() {
        crate::common::test_fixtures::with_data_dir("stale_adoption", |_| {
            let (k1, k2) = (generate_key(), generate_key());
            let id = Uuid::new_v4();
            let mut state = LocalStorageState::default();
            state.projects.push(LocalStorageProject { project_id: id, encryption_key: Some(key_to_fragment(&k1)), ..Default::default() });
            switch_local(&mut state, id, &k1, &k2, 2, 1);
            state.projects[0].cached_data_version = Some(5);
            let switched = state.clone();

            switch_local(&mut state, id, &k1, &k2, 2, 1);
            assert_eq!(state.projects, switched.projects, "a second switch from K1");
            mark_lost(&mut state, id, &k1);
            assert_eq!(state.projects, switched.projects, "a no-key verdict reached under K1");
        });
    }

    #[test]
    fn a_member_whose_entry_does_not_check_gets_the_link() {
        let k1 = generate_key();
        let (me, paul, old_client) = (member(&k1, Some(1), true), member(&k1, Some(2), true), member(&k1, Some(3), false));
        let users = vec![make_user(&k1, 1, "Marie"), make_user(&k1, 2, "Paul"), make_user(&k1, 3, "Tom")];
        let audience = audience(&k1, &users, &[me.clone(), paul, old_client], me.account_id, None);
        assert_eq!((audience.boxed, audience.by_link), (1, vec!["Tom".to_string()]));
    }

    #[test]
    fn a_removee_an_account_claims_leaves_through_the_commit_else_by_hiding() {
        let k1 = generate_key();
        let lea = member(&k1, Some(2), false);
        assert_eq!(claimant(std::slice::from_ref(&lea), 2), Some(lea.account_id));
        assert_eq!(claimant(&[lea], 3), None);
    }

    /// D10 and the commit check (rotation_repository::swap_all): junk in a project set is listed
    /// as set aside. A membership blob is re-sealed only when it is the rotater's own (M1); another
    /// account's, or junk, is left out of both lists for the commit to clear.
    #[test]
    fn a_rotation_restages_only_the_rotaters_own_membership_blob() {
        let (k1, k2, other) = (generate_key(), generate_key(), generate_key());
        let (me, them) = (Uuid::from_u128(1), Uuid::from_u128(2));
        let row = |id: &str, key: &[u8; 32]| RotationRow { id: id.into(), payload: encrypt(key, "x").unwrap() };
        for table in ["claim_labels", "payment_methods"] {
            let page = vec![row(&me.to_string(), &k1), row(&them.to_string(), &k1), row("junk", &other)];
            let (staged, quarantine) = restage_page(table, page, None, me, &k1, &k2).unwrap();
            assert_eq!(staged.iter().map(|r| r.id.clone()).collect::<Vec<_>>(), vec![me.to_string()], "{table}");
            assert!(quarantine.is_empty(), "{table}");
        }
        let (staged, quarantine) = restage_page("expenses", vec![row("1", &k1), row("2", &other)], None, me, &k1, &k2).unwrap();
        assert_eq!((staged.len(), quarantine), (1, vec![QuarantinedRow { table: "expenses".into(), id: "2".into() }]));
        assert!(restage_page("projects", vec![row("p", &other)], None, me, &k1, &k2).is_err(), "a wrong key stops the scan");
    }

    #[test]
    fn signed_out_is_an_answer_and_no_account_yet_is_not() {
        let account = Account { id: Uuid::from_u128(7), ..Default::default() };
        let key = Some(generate_key());
        assert_eq!(Holder::of(false, None, key), Holder::Unknown, "me() in flight or failed");
        assert_eq!(Holder::of(true, None, key), Holder::SignedOut, "me() answered: no session");
        assert_eq!(Holder::of(true, Some(account.clone()), key), Holder::Account(Box::new(account.clone()), key));
        assert_eq!(Holder::of(false, Some(account.clone()), key), Holder::Account(Box::new(account), key), "a login sets the account before me() answers");
    }

    /// The race of 2026-11-20: the list's sync answered `rotated` before `me()` had, and the
    /// device was marked T10 with its box unopened. Unknown leaves the entry as it was; signed out
    /// marks it as before. An account's escrow and boxes need the server: key-lifecycle.spec.ts.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_device_is_marked_rotated_only_once_it_is_known_to_hold_no_account() {
        use crate::common::test_fixtures::with_data_dir;
        use crate::common::write_to_ls;
        use std::cell::Cell;
        use std::future::Future;
        use std::rc::Rc;
        use std::task::{Context, Poll, Waker};

        type Seen = Option<(Adopted, bool, Option<i64>)>;

        #[component]
        fn Harness(holder: Holder, project: Uuid, out: Rc<Cell<Seen>>) -> Element {
            let ls_ctx = use_context_provider(|| Signal::new(read_from_ls()));
            let mut adopting = std::pin::pin!(adopt(ls_ctx, project, &holder));
            let Poll::Ready(adopted) = adopting.as_mut().poll(&mut Context::from_waker(Waker::noop())) else {
                panic!("no request may be sent without an account");
            };
            let entry = read_from_ls().projects.into_iter().find(|p| p.project_id == project).unwrap();
            out.set(Some((adopted, entry.key_rotated, entry.cached_data_version)));
            rsx! {}
        }

        let run = |holder: Holder| {
            with_data_dir("adopt_holder", |_| {
                let project = Uuid::from_u128(42);
                let mut state = LocalStorageState::default();
                state.projects.push(LocalStorageProject {
                    project_id: project,
                    encryption_key: Some(key_to_fragment(&generate_key())),
                    cached_data_version: Some(3),
                    ..Default::default()
                });
                write_to_ls(&state);
                let out = Rc::new(Cell::new(None));
                VirtualDom::new_with_props(Harness, HarnessProps { holder, project, out: out.clone() }).rebuild_in_place();
                out.get()
            })
        };
        assert_eq!(run(Holder::Unknown), Some((Adopted::Deferred, false, Some(3))), "nothing marked, nothing dropped");
        assert_eq!(run(Holder::SignedOut), Some((Adopted::NoKey, true, None)), "a link-only device still lands on T10");
    }

    #[derive(Clone)]
    struct Stub {
        projects: Result<Vec<AccountProject>, u16>,
        boxes: Result<Vec<RotationBox>, u16>,
        project: Result<ProjectDto, u16>,
    }

    fn status(code: u16) -> ServerFnError {
        ServerFnError::ServerError { message: errors::PROJECT_KEY_ROTATED.into(), code, details: None }
    }

    impl AdoptCalls for Stub {
        async fn account_projects(&self) -> Result<Vec<AccountProject>, ServerFnError> {
            self.projects.clone().map_err(status)
        }
        async fn rotation_boxes(&self) -> Result<Vec<RotationBox>, ServerFnError> {
            self.boxes.clone().map_err(status)
        }
        async fn project(&self, _: Uuid) -> Result<ProjectDto, ServerFnError> {
            self.project.clone().map_err(status)
        }
    }

    /// Bob holds K1; the admin rotated to K2, boxed it to him and serves the row K2 opens, naming K1.
    struct Rotated {
        project: Uuid,
        k1: [u8; 32],
        k2: [u8; 32],
        ak: [u8; 32],
        holder: Holder,
        boxed: RotationBox,
        served: ProjectDto,
    }

    fn rotated() -> Rotated {
        use crate::crypto::{public_key_of, wrap_kem_seed};
        use crate::hybrid::{generate_kem_seed, kem_public_key};
        let (project, k1, k2, ak) = (Uuid::from_u128(42), generate_key(), generate_key(), generate_key());
        let (x, seed) = (generate_key(), generate_kem_seed());
        let account = Account {
            id: Uuid::from_u128(7),
            public_key: Some(public_key_of(&x)),
            kem_public_key: Some(kem_public_key(&seed)),
            private_key: wrap_key(&ak, WrapUse::PrivateKey, &x),
            kem_private_key: wrap_kem_seed(&ak, &seed),
            ..Default::default()
        };
        let sealed = seal_box(&public_key_of(&x), &kem_public_key(&seed), project, account.id, 1, &k2).unwrap();
        let mut served = crate::common::test_fixtures::make_project(&k1, project, "Voyage", "EUR");
        let chained = chained_payload(&k1, &decrypt(&k1, &served.payload).unwrap()).unwrap();
        served.payload = encrypt(&k2, &chained).unwrap();
        served.key_epoch = 1;
        Rotated { project, k1, k2, ak, holder: Holder::Account(Box::new(account), Some(ak)), boxed: RotationBox { project_id: project, key_epoch: 1, sealed }, served }
    }

    fn escrow(r: &Rotated, key: &[u8; 32]) -> AccountProject {
        AccountProject {
            claim_tag: None,
            claim_tag_by: None,
            project_id: r.project,
            user_id: None,
            key: wrap_key(&r.ak, WrapUse::Escrow(r.project), key),
            claim_verifier_seeded: true,
            payment_methods_shared: false,
            history_has_actors: None,
            admin: false,
        }
    }

    /// One adoption against `stub`, polled once: every answer is ready, and a request outside the
    /// stub would leave it pending. What it answered, and the entry it left.
    #[cfg(not(target_arch = "wasm32"))]
    fn adopt_against(r: &Rotated, stub: Stub) -> (Adopted, LocalStorageProject) {
        use crate::common::test_fixtures::with_data_dir;
        use crate::common::write_to_ls;
        use std::future::Future;
        use std::task::{Context, Poll, Waker};
        with_data_dir("adopt_against", |_| {
            let mut state = LocalStorageState::default();
            state.projects.push(LocalStorageProject {
                project_id: r.project,
                encryption_key: Some(key_to_fragment(&r.k1)),
                cached_data_version: Some(3),
                ..Default::default()
            });
            write_to_ls(&state);
            fn app() -> Element {
                rsx! {}
            }
            let mut dom = VirtualDom::new(app);
            dom.rebuild_in_place();
            let adopted = dom.in_scope(ScopeId::APP, || {
                let ls_ctx = Signal::new(read_from_ls());
                let mut adopting = std::pin::pin!(adopt_through(&stub, ls_ctx, r.project, &r.holder));
                let Poll::Ready(adopted) = adopting.as_mut().poll(&mut Context::from_waker(Waker::noop())) else {
                    panic!("a request outside the stub");
                };
                adopted
            });
            (adopted, read_from_ls().projects.into_iter().find(|p| p.project_id == r.project).unwrap())
        })
    }

    /// 33.2 H1, I4: a call that got no answer is no proof that no key reached this device. The
    /// project keeps its key, its cache and its row, and adoption runs again.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_failed_call_marks_nothing_and_asks_again() {
        let r = rotated();
        let answering = Stub { projects: Ok(vec![]), boxes: Ok(vec![r.boxed.clone()]), project: Ok(r.served.clone()) };
        for code in [500, 502, 503, 408, 429] {
            for (point, stub) in [
                ("account projects", Stub { projects: Err(code), boxes: Ok(vec![]), ..answering.clone() }),
                ("rotation boxes", Stub { boxes: Err(code), ..answering.clone() }),
                ("project", Stub { project: Err(code), ..answering.clone() }),
            ] {
                let (adopted, entry) = adopt_against(&r, stub);
                assert_eq!(adopted, Adopted::Retry, "{point} {code}");
                assert!(!entry.key_rotated, "{point} {code}: not marked lost");
                assert_eq!(entry.cached_data_version, Some(3), "{point} {code}: the cache stays");
                assert_eq!(key_of(&entry), Some(r.k1), "{point} {code}: the held key stays");
            }
        }
    }

    /// A refusal is an answer: once every call answered and no candidate passes, the project is
    /// marked lost as before.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn every_call_answered_and_no_key_passing_marks_the_project_lost() {
        let r = rotated();
        let stale_escrow = Ok(vec![escrow(&r, &r.k1)]);
        for (case, stub) in [
            ("nothing for this account", Stub { projects: Ok(vec![]), boxes: Ok(vec![]), project: Err(500) }),
            ("only the key held, escrowed", Stub { projects: stale_escrow, boxes: Ok(vec![]), project: Err(500) }),
            ("boxes refused", Stub { projects: Ok(vec![]), boxes: Err(401), project: Ok(r.served.clone()) }),
            ("the box key refused", Stub { projects: Ok(vec![]), boxes: Ok(vec![r.boxed.clone()]), project: Err(403) }),
        ] {
            let (adopted, entry) = adopt_against(&r, stub);
            assert_eq!(adopted, Adopted::NoKey, "{case}");
            assert!(entry.key_rotated, "{case}");
            assert_eq!(entry.cached_data_version, None, "{case}");
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_escrow_switches_the_device_though_the_boxes_call_failed() {
        let r = rotated();
        let (adopted, entry) = adopt_against(&r, Stub { projects: Ok(vec![escrow(&r, &r.k2)]), boxes: Err(500), project: Ok(r.served.clone()) });
        assert_eq!(adopted, Adopted::Switched);
        assert_eq!(key_of(&entry), Some(r.k2));
        assert!(!entry.key_rotated);
    }

    fn settle_commit(r: &Rotated, committed: Result<(), ServerFnError>, project: Result<ProjectDto, u16>) -> Result<(), ServerFnError> {
        use std::future::Future;
        use std::task::{Context, Poll, Waker};
        let stub = Stub { projects: Ok(vec![]), boxes: Ok(vec![]), project };
        let mut settling = std::pin::pin!(commit_settled(&stub, committed, r.project, &r.k2, &[0, 0]));
        let Poll::Ready(settled) = settling.as_mut().poll(&mut Context::from_waker(Waker::noop())) else {
            panic!("a request outside the stub");
        };
        settled
    }

    /// Backlog 33.35: a commit that landed though its answer was lost (a 500 after the commit, a
    /// timeout) is done once the project row, read with the new key's token, opens under it: the
    /// device switches instead of aborting and telling the admin it failed.
    #[test]
    fn a_commit_whose_answer_was_lost_counts_once_the_new_key_opens_the_project() {
        let r = rotated();
        let timeout = ServerFnError::Request(dioxus::fullstack::RequestError::Timeout("after 30s".into()));
        for lost in [status(500), status(503), timeout] {
            assert!(settle_commit(&r, Err(lost), Ok(r.served.clone())).is_ok());
        }
    }

    #[test]
    fn a_commit_the_project_does_not_show_stays_failed() {
        let r = rotated();
        let mut under_k1 = r.served.clone();
        under_k1.payload = encrypt(&r.k1, "{}").unwrap();
        for (case, project) in [("the new token refused", Err(403)), ("no answer, three times", Err(500)), ("another key's row", Ok(under_k1))] {
            assert!(matches!(settle_commit(&r, Err(status(500)), project), Err(ServerFnError::ServerError { code: 500, .. })), "{case}");
        }
        assert!(matches!(settle_commit(&r, Err(status(409)), Ok(r.served.clone())), Err(ServerFnError::ServerError { code: 409, .. })), "a refusal is an answer");
    }

    #[test]
    fn three_names_at_most_then_how_many_more() {
        let names: Vec<String> = (0..30).map(|i| format!("P{i}")).collect();
        assert_eq!(first_names(&names), (&names[..3], 27));
        assert_eq!(first_names(&names[..3]), (&names[..3], 0));
        assert_eq!(first_names(&names[..1]), (&names[..1], 0));
        assert_eq!(first_names(&[]), (&[][..], 0));
    }

    #[test]
    fn the_shown_link_never_carries_the_key() {
        let key = generate_key();
        let id = Uuid::parse_str("8c1e2f3a-0000-4000-8000-000000000000").unwrap();
        let url = crate::common::share_link_for(id, &key);
        let shown = short_link(&url);
        let fragment = key_to_fragment(&key);
        assert_eq!(shown, format!("counted.fr/projects/8c1e…#{}…", &fragment[..4]));
        assert!(!shown.contains(&fragment[..8]));
    }

    #[test]
    fn a_rotated_project_keeps_its_row_until_a_key_reaches_it() {
        let syncs = vec![
            ProjectSync { claim_secret_hash: None, claims: None, data_version: -1, project: None, users: None, expenses: None, payments: None, recurring: None, server_date: None, server_time: None, rotated: Some(Uuid::from_u128(1)) },
            ProjectSync { claim_secret_hash: None, claims: None, data_version: 3, project: None, users: None, expenses: None, payments: None, recurring: None, server_date: None, server_time: None, rotated: None },
        ];
        assert_eq!(rotated_ids(&syncs), vec![Uuid::from_u128(1)]);
        let mut state = LocalStorageState::default();
        for (n, rotated) in [(1, true), (2, false), (3, true)] {
            state.projects.push(LocalStorageProject { project_id: Uuid::from_u128(n), key_rotated: rotated, ..Default::default() });
        }
        assert_eq!(lost_projects(&state, &[Uuid::from_u128(2)]), vec![Uuid::from_u128(1), Uuid::from_u128(3)]);
        assert_eq!(lost_projects(&state, &[Uuid::from_u128(3)]), vec![Uuid::from_u128(1)], "listed again once switched");
    }
}
