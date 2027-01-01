//! Everything the friends pages decide, with no rendering in it: what a friend row shows, what a
//! request sends, how a boxed project key is opened and kept. See `docs/plans/friends.md`.

use api::friends::friends_controller::{
    accept_request, delete_request, friends_in_projects, get_friends, remove_friend, request_by_email,
    request_from_project, update_friend_pins,
};
use api::friends::invitations_controller::{delete_invitation, get_invitations, invite_batch};
use api::projects::projects_controller::get_projects_by_ids;
use dioxus::fullstack::Json;
use dioxus::prelude::{ReadableExt, ServerFnError, Signal};
use shared::{
    Account, BatchProject, CreatableProjectInvitation, EncryptedPair, Friend, FriendRequestByEmail,
    FriendRequestFromProject, FriendsView, ProjectDto, ProjectPeople, ProjectInvitation, UpdateFriendPins,
};
use uuid::Uuid;

use crate::common::{adopt_project_key, answered, is_invitation_gone_error, is_rate_limited, recent, update_ls_if_changed, LocalStorageState};
use crate::crypto::{
    claim_token, decrypt, encrypt_padded_json_within, key_fingerprint, open_kem_seed, open_wrap, public_key_of,
    unwrap_key, WrapUse,
};
use crate::hybrid::{kem_public_key, open_auth, seal_auth, KEM_SEED_LENGTH};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde::{Deserialize, Serialize};
use shared::time::DateTime;
use shared::HybridBox;
use super::friend_names::{open_friend_name, open_request_name};
use super::name_exchange::{self, NamesDue};
use super::shown_name::shown_name;
use std::collections::BTreeMap;
use crate::decrypted::decrypt_project;
use super::friend_pins;

const INVITE_CONTEXT: &[u8] = b"counted-invite-v1";

/// What a hybrid invitation box holds: the key, and which project, sender and recipient it is for,
/// so a box re-served for another project or account is refused (security-fixes §5), and from
/// backlog 25.64 the entity id of the participant the sender preselects (SPEC 15.2).
#[derive(Serialize, Deserialize)]
struct InviteKey {
    #[serde(rename = "use")]
    use_: String,
    project: Uuid,
    from: Uuid,
    to: Uuid,
    key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    participant: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FriendRow {
    pub id: Uuid,
    pub account_id: Uuid,
    pub email: String,
    /// The name they chose, once they sent it and it may be shown.
    pub name: Option<String>,
    /// `None` when the friend has not logged in on a build that makes a keypair yet - they cannot
    /// be invited until they do.
    pub fingerprint: Option<String>,
    /// The server now serves a key other than the one this device first saw: nothing is boxed to
    /// it or opened from it until the codes are compared again.
    pub key_changed: bool,
    /// The key now served when `key_changed`: its code is shown, and "The code matches" pins it
    /// once read out by the friend (docs/plans/key-lifecycle.md §7).
    pub new_key: Option<Vec<u8>>,
    /// The ML-KEM key now served, pinned with `new_key`. The code covers only the X25519 key.
    pub new_kem_key: Option<Vec<u8>>,
    /// The identity key now served, its `keys_sig` verifying over `new_key` and `new_kem_key`
    /// (SPEC 9.2), pinned with them.
    pub new_identity_key: Option<Vec<u8>>,
    /// The served identity key does not sign the served encryption keys: no comparison can vouch
    /// for them, so nothing is offered but removal.
    pub unsigned: bool,
    /// The device pinned the F2a floor: a new identity key's code is the 128-bit one.
    pub f2a_floor: bool,
    /// The opt-in Verified mark (SPEC 9.2), synced: any change of key is compared again.
    pub verified: bool,
    /// The synced record holds a pin for this friend, so the mark can be set.
    pub verifiable: bool,
    /// The friend QR (SPEC 9.2), once this row and the account's own show the 128-bit code.
    pub qr: Option<String>,
    /// The key the shown code and QR are over: Verified marks the pin only while it holds that key.
    pub compared: Option<friend_pins::Compared>,
}

impl FriendRow {
    /// What the row is titled with: their name, else their address.
    pub fn shown(&self) -> &str {
        self.name.as_deref().unwrap_or(&self.email)
    }

    pub fn named_address(&self) -> String {
        named_address(self.name.as_deref(), &self.email)
    }

    pub fn new_fingerprint(&self) -> Option<String> {
        match self.new_identity_key.as_deref().filter(|_| self.f2a_floor) {
            Some(identity) => Some(crate::v2_identity::friend_code(identity)),
            None => self.new_key.as_deref().map(key_fingerprint),
        }
    }

    /// Only the ML-KEM half changed: the X25519 key is still the pinned one, so the code reads as
    /// before and comparing it proves nothing. A rotation replaces both halves and a KEM key is
    /// written once, so this is never a legitimate change and is never trusted.
    pub fn kem_only_change(&self) -> bool {
        self.key_changed && self.fingerprint.is_some()
    }
}

/// Someone in the middle of a sentence: a name is never said without its address.
pub fn named_address(name: Option<&str>, email: &str) -> String {
    name.map(|n| format!("{n}, {email}")).unwrap_or_else(|| email.to_string())
}

#[derive(Debug, Clone, PartialEq)]
pub struct RequestRow {
    pub id: Uuid,
    pub email: String,
    pub name: Option<String>,
    pub created_at: DateTime,
}

impl RequestRow {
    pub fn shown(&self) -> &str {
        self.name.as_deref().unwrap_or(&self.email)
    }

    pub fn named_address(&self) -> String {
        named_address(self.name.as_deref(), &self.email)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct OutgoingRow {
    pub id: Uuid,
    /// What the requester typed, decrypted with their own key; blank when this device has no key.
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct FriendsLists {
    /// The account these were loaded for: a resource restarted for another account keeps the old
    /// value until the new one lands, and must never show it.
    pub account_id: Option<Uuid>,
    /// This account's own code: what its friends see next to its email, and what they read out.
    /// Computed from the private key this device opened, never from the served public key.
    pub my_fingerprint: Option<String>,
    /// A served public key, X25519 or ML-KEM, is not the one behind this device's private keys.
    pub key_mismatch: bool,
    pub friends: Vec<FriendRow>,
    pub incoming: Vec<RequestRow>,
    pub outgoing: Vec<OutgoingRow>,
    /// The server mails invitations: only then is the checkbox offered.
    pub invite_mail: bool,
}

impl FriendsLists {
    pub fn changed_count(&self) -> usize {
        self.friends.iter().filter(|f| f.key_changed).count()
    }
}

pub fn friend_row(f: &Friend, changed: &[Uuid]) -> FriendRow {
    FriendRow {
        id: f.id,
        account_id: f.account_id,
        email: f.email.clone(),
        name: None,
        fingerprint: f.public_key.as_deref().map(key_fingerprint),
        key_changed: changed.contains(&f.account_id),
        new_key: None,
        new_kem_key: None,
        new_identity_key: None,
        unsigned: false,
        f2a_floor: false,
        verified: false,
        verifiable: false,
        qr: None,
        compared: f.public_key.as_deref().map(|k| friend_pins::Compared::X25519(friend_pins::key_hash(k))),
    }
}

/// After the two friends read the new code to each other: the served keys become the pins. A
/// device cannot tell a rotation from a substitution, so only a person comparing codes can. The
/// 80-bit code does not cover the ML-KEM key: one substituted here leaves this friend's invitations
/// at X25519 strength, never below the classical box (security-fixes §5 c). `identity_key`, the one
/// whose `keys_sig` signs both, is pinned with them; only removing the friend takes its pin off.
pub fn trust_key(state: &mut LocalStorageState, account_id: Uuid, key: &[u8], kem_key: Option<&[u8]>, identity_key: Option<&[u8]>) {
    state.friend_keys.insert(account_id, URL_SAFE_NO_PAD.encode(key));
    if let Some(kem_key) = kem_key {
        state.friend_kem_keys.insert(account_id, URL_SAFE_NO_PAD.encode(kem_key));
    }
    if let Some(identity) = identity_key {
        state.friend_identity_keys.insert(account_id, friend_pins::key_hash(identity));
    }
    if let Some((account, _)) = friend_pins::held_master(state) {
        friend_pins::trusted(state, account, account_id);
    }
}

/// `true` when `served` differs from this device's pin or from the account's synced one, and then
/// takes it off. Without a local pin, the synced one decides: a matching key is pinned, any other
/// refused. A local pin that differs from the synced one, or that the record holds removed, is
/// flagged too, but stays the pin.
fn pin(pins: &mut BTreeMap<Uuid, String>, synced: Option<&str>, removed_in_sync: bool, account_id: Uuid, served: &mut Option<Vec<u8>>) -> bool {
    let Some(key) = served.as_deref() else { return false };
    let encoded = URL_SAFE_NO_PAD.encode(key);
    let differs_from_synced = synced.is_some_and(|h| h != friend_pins::key_hash(key));
    let changed = match pins.get(&account_id) {
        Some(pinned) => *pinned != encoded || differs_from_synced || removed_in_sync,
        None if differs_from_synced => true,
        None => {
            pins.insert(account_id, encoded);
            false
        }
    };
    if changed {
        *served = None;
    }
    changed
}

/// Whether the served `keys_sig` signs the served encryption keys under the served identity key
/// (SPEC 9.2); `None` for a friend served no identity key.
pub fn keys_signed(friend: &Friend) -> Option<bool> {
    let identity = friend.identity_public_key.as_deref()?;
    Some(match (&friend.public_key, &friend.kem_public_key, &friend.keys_sig) {
        (Some(x25519), Some(kem), Some(sig)) => shared::account_keys::keys_sig_verifies(friend.account_id, x25519, kem, identity, sig),
        _ => false,
    })
}

fn withhold(friend: &mut Friend) -> bool {
    friend.public_key = None;
    friend.kem_public_key = None;
    true
}

/// Differs from this device's pin or from the synced one, as [`pin`] judges, without pinning.
fn moved(pins: &BTreeMap<Uuid, String>, synced: Option<&str>, account_id: Uuid, served: Option<&[u8]>) -> bool {
    let Some(key) = served else { return false };
    let differs_from_synced = synced.is_some_and(|h| h != friend_pins::key_hash(key));
    pins.get(&account_id).is_some_and(|p| *p != URL_SAFE_NO_PAD.encode(key)) || differs_from_synced
}

/// Pins each friend's X25519 and ML-KEM keys the first time they are served, and takes off a key
/// that differs from its pin, returning those friends. Both keys are written once and only a
/// verified account can be a friend, so a changed key is the server's substitution: without its
/// key, the friend is neither boxed to nor opened from.
/// `account`, the account whose synced pins this device merged, when it holds its master key.
///
/// From the F2a build the identity key is pinned the same way, on first sight over the keys
/// already pinned (SPEC 9.2, a formula change is not a key change), and the encryption keys are
/// taken only under its `keys_sig`. A new identity key, or none once one was pinned, is held until
/// the code matches. New encryption keys under the pinned identity key are taken with no prompt
/// only once the code shown covers that key, from the F2a floor, and never for a Verified friend.
pub fn pin_keys(state: &mut LocalStorageState, account: Option<Uuid>, friends: &mut [Friend]) -> Vec<Uuid> {
    let mut changed = Vec::new();
    for friend in friends {
        let id = friend.account_id;
        let synced = account.and_then(|a| friend_pins::synced_pin(state, a, id)).cloned().unwrap_or_default();
        let removed = account.is_some_and(|a| friend_pins::removed_in_sync(state, a, id));
        let pinned_identity = state.friend_identity_keys.get(&id).cloned();
        let held = match keys_signed(friend) {
            None if pinned_identity.is_some() || synced.identity.is_some() => withhold(friend),
            None => pin_both(state, &synced, removed, friend),
            Some(false) => withhold(friend),
            Some(true) => {
                let served = friend_pins::key_hash(friend.identity_public_key.as_deref().unwrap_or_default());
                let identity_moved = match &pinned_identity {
                    Some(local) => *local != served || synced.identity.as_ref().is_some_and(|s| *s != served) || removed,
                    None => synced.identity.as_ref().is_some_and(|s| *s != served),
                };
                let covered = state.f2a_floor && (pinned_identity.is_some() || synced.identity.is_some());
                if identity_moved {
                    withhold(friend)
                } else if covered {
                    take_signed(state, account, &synced, friend)
                } else {
                    let held = pin_both(state, &synced, removed, friend);
                    if held && pinned_identity.is_none() {
                        withhold(friend)
                    } else {
                        state.friend_identity_keys.insert(id, served);
                        held
                    }
                }
            }
        };
        if held {
            changed.push(id);
        }
    }
    changed
}

fn pin_both(state: &mut LocalStorageState, synced: &friend_pins::FriendPin, removed: bool, friend: &mut Friend) -> bool {
    let x25519_changed = pin(&mut state.friend_keys, synced.x25519.as_deref(), removed, friend.account_id, &mut friend.public_key);
    let kem_changed = pin(&mut state.friend_kem_keys, synced.kem.as_deref(), removed, friend.account_id, &mut friend.kem_public_key);
    x25519_changed || kem_changed
}

/// The encryption keys under the identity key the code covers: taken, the record following, but
/// for a friend marked Verified, who is compared again.
fn take_signed(state: &mut LocalStorageState, account: Option<Uuid>, synced: &friend_pins::FriendPin, friend: &mut Friend) -> bool {
    let id = friend.account_id;
    let keys_moved = moved(&state.friend_keys, synced.x25519.as_deref(), id, friend.public_key.as_deref())
        || moved(&state.friend_kem_keys, synced.kem.as_deref(), id, friend.kem_public_key.as_deref());
    let holder = friend_pins::held_master(state).map(|(a, _)| a);
    if keys_moved && holder.is_some_and(|a| friend_pins::is_verified(state, a, id)) {
        return withhold(friend);
    }
    let (Some(x25519), Some(kem), Some(identity)) = (&friend.public_key, &friend.kem_public_key, &friend.identity_public_key) else {
        return withhold(friend);
    };
    let known = !keys_moved && state.friend_keys.contains_key(&id) && state.friend_kem_keys.contains_key(&id) && state.friend_identity_keys.contains_key(&id);
    if known {
        return false;
    }
    state.friend_keys.insert(id, URL_SAFE_NO_PAD.encode(x25519));
    state.friend_kem_keys.insert(id, URL_SAFE_NO_PAD.encode(kem));
    state.friend_identity_keys.insert(id, friend_pins::key_hash(identity));
    if let (true, Some(account)) = (keys_moved, account) {
        friend_pins::trusted(state, account, id);
    }
    false
}

/// What a device does with the friends list it is served: the account's synced pins merged first,
/// so a new device trusts no served key the record does not vouch for, then every key checked,
/// then what this device pinned queued for the record. Returns the friends whose key changed.
/// A record that does not open adds nothing and is queued nothing, the list possibly another
/// account's (backlog 0.1047), its keys still checked against the pins this device opened before.
pub fn check_served(state: &mut LocalStorageState, held: Option<(Uuid, [u8; 32])>, view: &mut FriendsView) -> Vec<Uuid> {
    let Some((account, master)) = held else { return pin_keys(state, None, &mut view.friends) };
    let remote = friend_pins::open(&master, account, view.pins.as_ref());
    if let Some(remote) = &remote {
        friend_pins::absorb(state, account, remote);
    }
    let synced = state.friend_pins.get(&account).cloned();
    let changed = pin_keys(state, Some(account), &mut view.friends);
    let ids: Vec<Uuid> = view.friends.iter().map(|f| f.account_id).collect();
    match (remote, synced) {
        (Some(remote), _) => {
            friend_pins::reconcile(state, account, &ids);
            let vouched: Vec<(Uuid, Uuid)> = view.friends.iter().filter(|f| state.friends_vouched.contains(&f.id)).map(|f| (f.id, f.account_id)).collect();
            let marked = friend_pins::mark_mine(state, account, &remote, &vouched.iter().map(|(_, a)| *a).collect::<Vec<_>>());
            state.friends_vouched.retain(|id| !vouched.iter().any(|(f, a)| f == id && marked.contains(a)));
        }
        (None, Some(synced)) => {
            state.friend_pins.insert(account, synced);
        }
        (None, None) => {
            state.friend_pins.remove(&account);
        }
    }
    changed
}

/// The friends list checked, the friends whose key changed, and the list as served.
async fn pinned_view(ls_ctx: Signal<LocalStorageState>) -> Result<(FriendsView, Vec<Uuid>, Vec<Friend>), ServerFnError> {
    let since = recent::since();
    let mut view = get_friends().await?;
    let served = view.friends.clone();
    let held = friend_pins::held_master(&ls_ctx.peek());
    let mut changed = Vec::new();
    update_ls_if_changed(ls_ctx, |state| changed = check_served(state, held, &mut view));
    if let Some((account, master)) = held {
        write_pins(&mut Served(ls_ctx), account, master, view.pins.clone()).await;
        if let Some(pins) = settled_pins(&ls_ctx.peek(), account) {
            recent::keep(&LAST_CHECKED, account, since, Checked { view: view.clone(), changed: changed.clone(), served: served.clone(), pins });
        }
    }
    Ok((view, changed, served))
}

/// The friends list this device last checked and wrote the pin record for, with the pins as the
/// write left them: a page or sheet opened within [`recent::REUSE_MS`] takes it instead of reading
/// and rewriting both again (backlog 0.823, 0.850). The record is written at every check, a change
/// or none, so the server cannot tell a compared code from a load (37.36): the check is skipped
/// whole, never the write alone, and only while this device's pins are as that check left them.
#[derive(Clone)]
struct Checked {
    view: FriendsView,
    changed: Vec<Uuid>,
    served: Vec<Friend>,
    pins: PinState,
}

type PinState = (Option<friend_pins::PinSync>, BTreeMap<Uuid, String>, BTreeMap<Uuid, String>, BTreeMap<Uuid, String>, bool);

fn pin_state(state: &LocalStorageState, account: Uuid) -> PinState {
    (state.friend_pins.get(&account).cloned(), state.friend_keys.clone(), state.friend_kem_keys.clone(), state.friend_identity_keys.clone(), state.f2a_floor)
}

/// `None` while a change waits for the record: a write the device owes is never reused away.
fn settled_pins(state: &LocalStorageState, account: Uuid) -> Option<PinState> {
    let pins = pin_state(state, account);
    pins.0.as_ref().is_none_or(|s| s.pending.is_empty()).then_some(pins)
}

thread_local! {
    static LAST_CHECKED: std::cell::RefCell<Option<recent::Recent<Checked>>> = const { std::cell::RefCell::new(None) };
}

fn still_checked(state: &LocalStorageState, kept: impl FnOnce(Uuid) -> Option<Checked>) -> Option<Checked> {
    let (account, _) = friend_pins::held_master(state)?;
    kept(account).filter(|c| c.pins == pin_state(state, account))
}

fn checked_recently(ls_ctx: Signal<LocalStorageState>) -> Option<Checked> {
    still_checked(&ls_ctx.peek(), |account| recent::reuse(&LAST_CHECKED, Some(account)))
}

trait PinStore {
    fn state(&self) -> LocalStorageState;
    fn update(&mut self, f: impl FnOnce(&mut LocalStorageState));
    async fn put(&mut self, pins: EncryptedPair, expected_iv: Option<String>, amk_epoch: i32, amk_account: Option<Uuid>) -> Result<(), ServerFnError>;
    async fn fetch(&mut self) -> Result<Option<EncryptedPair>, ServerFnError>;
    async fn session(&mut self) -> Result<Option<Uuid>, ServerFnError>;
}

struct Served(Signal<LocalStorageState>);

impl PinStore for Served {
    fn state(&self) -> LocalStorageState {
        self.0.peek().clone()
    }

    fn update(&mut self, f: impl FnOnce(&mut LocalStorageState)) {
        update_ls_if_changed(self.0, f)
    }

    async fn put(&mut self, pins: EncryptedPair, expected_iv: Option<String>, amk_epoch: i32, amk_account: Option<Uuid>) -> Result<(), ServerFnError> {
        let sent = update_friend_pins(Json(UpdateFriendPins { pins, expected_iv, amk_epoch: Some(amk_epoch), amk_account })).await;
        crate::auth::account_key::note(&sent);
        sent
    }

    async fn fetch(&mut self) -> Result<Option<EncryptedPair>, ServerFnError> {
        get_friends().await.map(|v| v.pins)
    }

    async fn session(&mut self) -> Result<Option<Uuid>, ServerFnError> {
        api::auth::auth_controller::me().await.map(|signed_in| signed_in.map(|a| a.id))
    }
}

/// Writes the record while it is still the one this device merged, at every friends list and
/// with nothing to change too, so a compared code or a Verified mark looks like any load (backlog
/// 37.36). When another device wrote in between, merges what landed and writes again, at most
/// [`PIN_WRITE_TRIES`] times while the stored record keeps moving (backlog 37.39): a refusal over the
/// same record is the server's word, and the next friends list tries again. Nothing is written once
/// `master` is not the key held, the record then written by the next list under the key held then.
async fn write_pins(store: &mut impl PinStore, account: Uuid, master: [u8; 32], mut stored: Option<EncryptedPair>) {
    let mut session_is_ours = None;
    for _ in 0..PIN_WRITE_TRIES {
        let Some(remote) = remote_of(store, account, &master, stored.as_ref(), &mut session_is_ours).await else { return };
        let state = store.state();
        let Some(amk_epoch) = crate::auth::account_key::epoch_of(&state, &master) else { return };
        let out = friend_pins::compose(&state, account, &remote);
        let before = state.friend_pins.get(&account).cloned().unwrap_or_default();
        let Ok(pins) = friend_pins::seal(&master, account, &out) else { return };
        let expected_iv = stored.as_ref().map(|p| p.iv.clone());
        match store.put(pins, expected_iv, amk_epoch, Some(account)).await {
            Ok(()) => return store.update(|state| friend_pins::written(state, account, &before, &out)),
            Err(e) if is_friend_pins_stale(&e) => {
                let Ok(fresh) = store.fetch().await else { return };
                if fresh == stored {
                    return;
                }
                let Some(remote) = remote_of(store, account, &master, fresh.as_ref(), &mut session_is_ours).await else { return };
                store.update(|state| friend_pins::absorb(state, account, &remote));
                stored = fresh;
            }
            Err(_) => return,
        }
    }
}

/// The stored record as this device writes over it. One `master` does not open counts as absent, and
/// an absent one is written only while the session, asked once per write, is still `account`'s, not
/// one another tab moved (backlogs 0.1047, 0.1048).
async fn remote_of(
    store: &mut impl PinStore,
    account: Uuid,
    master: &[u8; 32],
    stored: Option<&EncryptedPair>,
    session_is_ours: &mut Option<bool>,
) -> Option<friend_pins::FriendPins> {
    if let Some(remote) = stored.and_then(|pair| friend_pins::open(master, account, Some(pair))) {
        return Some(remote);
    }
    let ours = match *session_is_ours {
        Some(ours) => ours,
        None => *session_is_ours.insert(matches!(store.session().await, Ok(Some(id)) if id == account)),
    };
    ours.then(friend_pins::FriendPins::default)
}

const PIN_WRITE_TRIES: usize = 3;

fn is_friend_pins_stale(e: &ServerFnError) -> bool {
    matches!(e, ServerFnError::ServerError { code: 409, message, .. } if message == shared::errors::FRIEND_PINS_STALE)
}

/// The only way the friends list is read: every key checked against this device's pins, or the
/// list [`Checked`] recently. The friends page's `load` always reads it again.
pub async fn get_pinned_friends(ls_ctx: Signal<LocalStorageState>) -> Result<(FriendsView, Vec<Uuid>), ServerFnError> {
    if let Some(c) = checked_recently(ls_ctx) {
        return Ok((c.view, c.changed));
    }
    pinned_view(ls_ctx).await.map(|(view, changed, _)| (view, changed))
}

/// `raw_ok` is `LocalStorageState::raw_wraps_ok` for the account; `changed` comes from [`pin_keys`].
pub fn to_lists(
    view: &FriendsView,
    changed: &[Uuid],
    account_key: Option<&[u8; 32]>,
    account: Option<&Account>,
    raw_ok: bool,
) -> FriendsLists {
    let key_mismatch = account.zip(account_key).is_some_and(|(a, k)| served_keys_mismatch(a, k, raw_ok));
    let my_private = account.zip(account_key).filter(|_| !key_mismatch).and_then(|(a, k)| my_private_key(a, k, raw_ok));
    FriendsLists {
        account_id: account.map(|a| a.id),
        my_fingerprint: my_private.map(|p| key_fingerprint(&public_key_of(&p))),
        key_mismatch,
        friends: view.friends.iter().map(|f| friend_row(f, changed)).collect(),
        incoming: view.incoming.iter().map(|r| RequestRow { id: r.id, email: r.requester_email.clone(), name: None, created_at: r.created_at }).collect(),
        outgoing: view
            .outgoing
            .iter()
            .map(|o| OutgoingRow {
                id: o.id,
                label: account_key.and_then(|k| decrypt(k, &o.label).ok()).map(read_label).unwrap_or_default(),
            })
            .collect(),
        invite_mail: view.invite_mail,
    }
}

pub async fn load(
    ls_ctx: Signal<LocalStorageState>,
    account_key: Option<[u8; 32]>,
    account: Account,
    raw_ok: bool,
    reuse: bool,
) -> Result<(FriendsLists, Option<NamesDue>), ServerFnError> {
    let held_for = |_: &Checked| friend_pins::held_master(&ls_ctx.peek()).is_some_and(|(a, _)| a == account.id);
    let kept = reuse.then(|| checked_recently(ls_ctx)).flatten().filter(held_for);
    let read = kept.is_none();
    let (view, changed, served) = match kept {
        Some(c) => (c.view, c.changed, c.served),
        None => pinned_view(ls_ctx).await?,
    };
    if read {
        update_ls_if_changed(ls_ctx, |state| name_exchange::prune(state, &view));
    }
    let served: BTreeMap<Uuid, Friend> = served.into_iter().map(|f| (f.account_id, f)).collect();
    let mut lists = to_lists(&view, &changed, account_key.as_ref(), Some(&account), raw_ok);
    let state = crate::common::read_from_ls();
    for row in lists.friends.iter_mut().filter(|r| r.key_changed) {
        let Some(served) = served.get(&row.account_id) else { continue };
        held_row(row, served, &state);
    }
    show_v2_codes(&mut lists, &served, &account, &state);
    show_marks(&mut lists, &state);
    let own = account_key.and_then(|k| Some((k, own_keys(&account, &k, raw_ok)?)));
    if let Some((_, own)) = &own {
        show_names(&mut lists, &view, own, account.id, &state);
    }
    let now = DateTime::now_utc().unix_millis();
    let due = own.filter(|_| read).and_then(|(key, own)| name_exchange::due(&view, &changed, &own, &account, &key, &state, now));
    Ok((lists, due))
}

/// The names this device opens and may show, friends then sorted by what their row is titled with.
/// The name of a request is anyone's word, so a Verified friend never wears it.
pub fn show_names(lists: &mut FriendsLists, view: &FriendsView, own: &OwnKeys, me: Uuid, state: &LocalStorageState) {
    for row in lists.friends.iter_mut() {
        let Some(friend) = view.friends.iter().find(|f| f.id == row.id) else { continue };
        let sent = || open_friend_name(own, me, friend, state.friend_keys.get(&friend.account_id)?);
        let asked = || open_request_name(own, me, friend.id, friend.request_name.as_ref().filter(|_| !row.verified)?);
        row.name = sent().or_else(asked).and_then(|n| shown_name(&n));
    }
    for row in lists.incoming.iter_mut() {
        let request = view.incoming.iter().find(|r| r.id == row.id).and_then(|r| r.name.as_ref());
        row.name = request.and_then(|n| open_request_name(own, me, row.id, n)).and_then(|n| shown_name(&n));
    }
    lists.friends.sort_by_cached_key(|f| (f.shown().to_lowercase(), f.email.clone()));
}

/// From the F2a floor (SPEC 9.2 "When the shape changes"), the 128-bit code of each identity key
/// this device pinned, the account's own included; the 80-bit code stays for everyone else.
pub fn show_v2_codes(lists: &mut FriendsLists, served: &BTreeMap<Uuid, Friend>, account: &Account, state: &LocalStorageState) {
    if !state.f2a_floor {
        return;
    }
    let own = account
        .identity_key
        .as_ref()
        .filter(|_| lists.my_fingerprint.is_some())
        .map(|own| own.identity_public_key.as_slice())
        .filter(|own| state.identity_pins.get(&account.id).is_some_and(|p| p.epoch == account.amk_epoch && p.key == crate::auth::identity_key::key_hash(own)));
    if let Some(own) = own {
        lists.my_fingerprint = Some(crate::v2_identity::friend_code(own));
    }
    for row in lists.friends.iter_mut() {
        row.f2a_floor = true;
        let Some(friend) = served.get(&row.account_id).filter(|_| !row.key_changed && !row.unsigned) else { continue };
        let Some(identity) = friend.identity_public_key.as_deref().filter(|_| keys_signed(friend) == Some(true)) else { continue };
        let hash = friend_pins::key_hash(identity);
        if state.friend_identity_keys.get(&row.account_id) == Some(&hash) {
            row.fingerprint = Some(crate::v2_identity::friend_code(identity));
            row.qr = own.map(|own| crate::v2_identity::friend_qr(own, identity));
            row.compared = Some(friend_pins::Compared::Identity(hash));
        }
    }
}

/// The Verified mark of each friend, from the record this device last merged.
pub fn show_marks(lists: &mut FriendsLists, state: &LocalStorageState) {
    let Some((account, _)) = friend_pins::held_master(state) else { return };
    for row in lists.friends.iter_mut() {
        row.verified = friend_pins::is_verified(state, account, row.account_id);
        row.verifiable = friend_pins::synced_pin(state, account, row.account_id).is_some();
    }
}

/// The Verified mark set or cleared from `row`'s sheet: set only on the key that sheet showed.
pub fn mark_row(state: &mut LocalStorageState, row: &FriendRow, verified: bool) -> bool {
    let Some((account, _)) = friend_pins::held_master(state) else { return false };
    friend_pins::mark_verified(state, account, row.account_id, verified, row.compared.as_ref())
}

/// A removed friend's pins, so one added again is pinned afresh (SPEC 9.2).
pub fn forget_pins(state: &mut LocalStorageState, account_id: Uuid) {
    state.friend_keys.remove(&account_id);
    state.friend_kem_keys.remove(&account_id);
    state.friend_identity_keys.remove(&account_id);
}

/// What a held row offers to compare: the served keys, the identity key only when its `keys_sig`
/// signs them, and nothing (`unsigned`, removal only) where no comparison can tell a substitute:
/// keys it does not sign, no identity key served once one was pinned, or before the floor a new
/// identity key over the pinned X25519 key, whose 80-bit code is the one already compared.
pub fn held_row(row: &mut FriendRow, served: &Friend, state: &LocalStorageState) {
    let id = served.account_id;
    let synced = friend_pins::held_master(state).and_then(|(a, _)| friend_pins::synced_pin(state, a, id)).and_then(|p| p.identity.clone());
    let pinned = state.friend_identity_keys.get(&id).cloned().or(synced);
    let signed = keys_signed(served);
    let same_x25519 = served.public_key.as_ref().is_some_and(|k| state.friend_keys.get(&id) == Some(&URL_SAFE_NO_PAD.encode(k)));
    let new_identity = served.identity_public_key.as_deref().is_some_and(|k| pinned.as_ref().is_some_and(|p| *p != friend_pins::key_hash(k)));
    row.unsigned = signed == Some(false) || (signed.is_none() && pinned.is_some()) || (new_identity && same_x25519 && !state.f2a_floor);
    if row.unsigned {
        return;
    }
    row.new_key = served.public_key.clone();
    row.new_kem_key = served.kem_public_key.clone();
    row.new_identity_key = served.identity_public_key.clone().filter(|_| signed == Some(true));
}

/// A label is a JSON string, so a co-member's participant name never decrypts as a bare key
/// fragment (audit 2026-10-19 L1); labels written before typed wraps are the bare text.
fn write_label(account_key: &[u8; 32], text: &str) -> Result<shared::EncryptedPair, ServerFnError> {
    encrypt_padded_json_within(account_key, &text, shared::MAX_FRIEND_LABEL_LENGTH).map_err(ServerFnError::new)
}

pub(super) fn read_label(plain: String) -> String {
    serde_json::from_str::<String>(&plain).unwrap_or(plain)
}

/// The address a sent request can be announced to. A request by email is labelled with the address
/// typed; one made from a project carries the participant's name, and its target has an account.
pub fn notify_address(label: &str) -> Option<&str> {
    let label = label.trim();
    let (local, domain) = label.split_once('@')?;
    let printable = !label.chars().any(|c| c.is_whitespace() || c.is_control());
    (printable && !local.is_empty() && !domain.is_empty() && !domain.contains('@')).then_some(label)
}

/// Fluent wraps every placeable in U+2068/U+2069: pasted into another app, they would sit inside the
/// address the friend has to sign up with.
pub fn plain_message(text: &str) -> String {
    text.replace(['\u{2068}', '\u{2069}'], "")
}

/// The response is the same whether or not the address has an account; so is what this returns.
/// `send_mail` also asks the server to email an invitation; `lang` picks its language.
pub async fn add_by_email(email: &str, account_key: &[u8; 32], send_mail: bool, lang: String) -> Result<(), ServerFnError> {
    let request = by_email(&crate::common::read_from_ls(), email, account_key, send_mail, lang);
    crate::auth::account_key::note(&request);
    let request = request?;
    let sent = once_more_unanswered(|| request_by_email(Json(request.clone())), crate::common::sleep(RESEND_WAIT_MS)).await;
    crate::auth::account_key::note(&sent);
    recent::forget_all();
    sent
}

fn by_email(state: &LocalStorageState, email: &str, account_key: &[u8; 32], send_mail: bool, lang: String) -> Result<FriendRequestByEmail, ServerFnError> {
    let email = email.trim().to_string();
    let label = write_label(account_key, &email)?;
    let (amk_epoch, amk_account) = crate::auth::account_key::amk_named_in(state, account_key)?;
    Ok(FriendRequestByEmail { email, label, amk_epoch, amk_account, send_mail, lang: Some(lang) })
}

const RESEND_WAIT_MS: u32 = 1_000;

/// A request that got no answer is sent once more (backlog 33.49): the server keeps a by-email
/// request once and mails its invitation once per sender and address, so a resend sends what a
/// first attempt kept after a 500 still owes, and never twice.
async fn once_more_unanswered<F: std::future::Future<Output = Result<(), ServerFnError>>>(
    mut send: impl FnMut() -> F,
    wait: impl std::future::Future<Output = ()>,
) -> Result<(), ServerFnError> {
    let sent = send().await;
    match &sent {
        Err(e) if !answered(e) && !is_rate_limited(e) => {
            wait.await;
            send().await
        }
        _ => sent,
    }
}

pub async fn add_from_project(
    project_id: Uuid,
    user_id: i32,
    participant_name: &str,
    account_key: &[u8; 32],
) -> Result<(), ServerFnError> {
    let label = write_label(account_key, participant_name)?;
    let claim_tag = crate::common::claim_tags::in_store(project_id, Some(user_id), crate::common::claim_tags::held_tag);
    let (amk_epoch, amk_account) = crate::auth::account_key::amk_named_for(account_key)?;
    let sent = request_from_project(Json(FriendRequestFromProject { claim_tag, project_id, user_id: Some(user_id), label, amk_epoch, amk_account })).await;
    crate::auth::account_key::note(&sent);
    recent::forget_all();
    sent
}

pub async fn accept(ls_ctx: Signal<LocalStorageState>, id: Uuid) -> Result<(), ServerFnError> {
    name_exchange::vouch(ls_ctx, [id]);
    let sent = crate::common::request_once::send_same("accept_request", id, accept_request).await;
    recent::forget_all();
    sent
}

pub async fn decline_or_withdraw(id: Uuid) -> Result<(), ServerFnError> {
    let sent = crate::common::request_once::send_same("delete_request", id, delete_request).await;
    recent::forget_all();
    sent
}

/// Drops the pin too, so the friend added again is pinned afresh: the way out once codes compared
/// in person match.
pub async fn remove(ls_ctx: Signal<LocalStorageState>, id: Uuid, account_id: Uuid) -> Result<(), ServerFnError> {
    let sent = remove_friend(id).await;
    recent::forget_all();
    removal_done(sent)?;
    update_ls_if_changed(ls_ctx, |state| {
        forget_pins(state, account_id);
        if let Some((account, _)) = friend_pins::held_master(state) {
            friend_pins::forgotten(state, account, account_id);
        }
    });
    Ok(())
}

/// A 404 means no friendship is left: an earlier delivery whose answer was lost removed it, or the
/// friend did.
fn removal_done(sent: Result<(), ServerFnError>) -> Result<(), ServerFnError> {
    match sent {
        Err(ServerFnError::ServerError { code: 404, message, .. }) if message == shared::errors::FRIEND_REQUEST_NOT_FOUND => Ok(()),
        sent => sent,
    }
}

type InProjects = recent::Recent<(BatchProject, Vec<ProjectPeople>)>;

thread_local! {
    static IN_PROJECTS: std::cell::RefCell<Option<InProjects>> = const { std::cell::RefCell::new(None) };
}

/// Who takes part in the projects `asked`, those this device holds with the account, read once within
/// [`recent::REUSE_MS`] for the same projects under the same keys.
pub async fn people_in_projects(asked: BatchProject, account: Uuid, reuse: bool) -> Result<Vec<ProjectPeople>, ServerFnError> {
    if asked.ids.is_empty() {
        return Ok(Vec::new());
    }
    let since = recent::since();
    let kept = reuse.then(|| recent::reuse(&IN_PROJECTS, Some(account))).flatten().filter(|(a, _)| *a == asked);
    if let Some((_, found)) = kept {
        return Ok(found);
    }
    let found = friends_in_projects(Json(asked.clone())).await?;
    recent::keep(&IN_PROJECTS, account, since, (asked, found.clone()));
    Ok(found)
}

/// This account's private key, opened with the account key. `None` for an account with no keypair
/// yet, when `account_key` does not open it, or when the served `public_key` is not its own: a
/// server that hands this account someone else's public key and that account this one's can make
/// both codes match, so nothing is boxed or opened then (audit 2026-10-19 M2).
/// An untyped wrap is refused once this device has seen a typed one (`raw_ok`, audit L1).
pub fn my_private_key(account: &Account, account_key: &[u8; 32], raw_ok: bool) -> Option<[u8; 32]> {
    let private = unwrap_key(account_key, WrapUse::PrivateKey, account.private_key.as_ref()?, raw_ok)?;
    (account.public_key.as_deref() == Some(public_key_of(&private).as_slice())).then_some(private)
}

pub fn served_key_mismatch(account: &Account, account_key: &[u8; 32], raw_ok: bool) -> bool {
    account
        .private_key
        .as_ref()
        .and_then(|wrapped| unwrap_key(account_key, WrapUse::PrivateKey, wrapped, raw_ok))
        .is_some_and(|private| account.public_key.as_deref() != Some(public_key_of(&private).as_slice()))
}

/// The ML-KEM seed the account key opens, only if it expands to the encapsulation key the server
/// serves for the account.
fn my_kem_seed(account: &Account, account_key: &[u8; 32]) -> Option<[u8; KEM_SEED_LENGTH]> {
    let seed = open_kem_seed(account_key, account.kem_private_key.as_ref()?)?;
    (account.kem_public_key.as_deref() == Some(kem_public_key(&seed).as_slice())).then_some(seed)
}

/// Both halves of the account's keypair as this device holds them, each equal to the half the
/// server serves. Anything that vouches for the account's public keys (the member-key directory
/// entry, docs/plans/key-lifecycle.md §8.5) or opens a box with them derives them from here, never
/// from the served `Account`: a server that hands this device substituted public halves gets no
/// entry under the project key, and so no box sealed to keys it holds (security review 2026-11-02 H1).
#[derive(Clone, PartialEq, Debug)]
pub struct OwnKeys {
    pub x25519: [u8; 32],
    pub kem_seed: [u8; KEM_SEED_LENGTH],
    pub x25519_public: Vec<u8>,
    pub kem_public: Vec<u8>,
}

pub fn own_keys(account: &Account, account_key: &[u8; 32], raw_ok: bool) -> Option<OwnKeys> {
    let x25519 = my_private_key(account, account_key, raw_ok)?;
    let kem_seed = my_kem_seed(account, account_key)?;
    Some(OwnKeys { x25519, kem_seed, x25519_public: public_key_of(&x25519), kem_public: kem_public_key(&kem_seed) })
}

/// The served keypair is not this device's: a half the account key opens differs from the half the
/// server serves. Shown wherever the account is used, not only on the friends page.
pub fn served_keys_mismatch(account: &Account, account_key: &[u8; 32], raw_ok: bool) -> bool {
    let kem_mismatch = account
        .kem_private_key
        .as_ref()
        .and_then(|wrapped| open_kem_seed(account_key, wrapped))
        .is_some_and(|seed| account.kem_public_key.as_deref() != Some(kem_public_key(&seed).as_slice()));
    served_key_mismatch(account, account_key, raw_ok) || kem_mismatch
}

pub fn private_key_is_typed(account: &Account, account_key: &[u8; 32]) -> bool {
    account
        .private_key
        .as_ref()
        .and_then(|wrapped| open_wrap(account_key, WrapUse::PrivateKey, wrapped))
        .is_some_and(|u| u.typed)
}

/// A friend to invite, and the participant created for them when there is one: its row, and the
/// entity id it is bound to, which the invitation seals.
#[derive(Debug, Clone, PartialEq)]
pub struct Invitee {
    pub friend: Friend,
    pub user_id: Option<i32>,
    pub participant: Option<Uuid>,
}

impl Invitee {
    pub fn of(friend: Friend, key: &[u8; 32], created: Option<&shared::User>) -> Self {
        let participant = created.and_then(|u| crate::entity_ids::bound_eid(key, u));
        Invitee { friend, user_id: created.map(|u| u.id), participant }
    }
}

/// Who sends invitations from this device, and the master key its own copies are sealed under.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sender {
    pub account_id: Uuid,
    pub private: [u8; 32],
    pub master: [u8; 32],
}

pub fn sender(account: &Account, account_key: &[u8; 32], state: &LocalStorageState) -> Option<Sender> {
    let private = my_private_key(account, account_key, state.raw_wraps_ok(account.id))?;
    Some(Sender { account_id: account.id, private, master: *account_key })
}

/// What was not sent: `failed` can be sent again; `waiting` friends have no ML-KEM key yet, which
/// they make by opening Counted once, and get no classical box in its place.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Unsent {
    pub failed: Vec<Invitee>,
    pub waiting: Vec<Invitee>,
}

impl Unsent {
    pub fn is_empty(&self) -> bool {
        self.failed.is_empty() && self.waiting.is_empty()
    }
}

#[derive(Debug, PartialEq)]
pub enum Unboxed {
    Failed,
    Waiting,
}

/// The project key for one friend, in the hybrid box only, whatever the server reports (SPEC 14.3):
/// sealed to both pinned keys and typed with project, sender and recipient, and the participant
/// preselected for them.
pub fn box_for(sender: &Sender, project_id: Uuid, friend: &Friend, project_key: &[u8; 32], participant: Option<Uuid>) -> Result<HybridBox, Unboxed> {
    let public = friend.public_key.as_deref().ok_or(Unboxed::Failed)?;
    let kem = friend.kem_public_key.as_deref().ok_or(Unboxed::Waiting)?;
    let plaintext = invite_plaintext(project_id, sender.account_id, friend.account_id, project_key, participant).ok_or(Unboxed::Failed)?;
    seal_auth(&sender.private, public, kem, INVITE_CONTEXT, &plaintext).ok_or(Unboxed::Failed)
}

fn invite_plaintext(project: Uuid, from: Uuid, to: Uuid, project_key: &[u8; 32], participant: Option<Uuid>) -> Option<Vec<u8>> {
    let participant = participant.map(|p| p.hyphenated().to_string());
    serde_json::to_vec(&InviteKey { use_: "invite".into(), project, from, to, key: URL_SAFE_NO_PAD.encode(project_key), participant }).ok()
}

/// One friend's invitation as sent: the box, the participant's row the server still checks until
/// S6, and the copy for this account's devices, bound to the project and the invitee. No clear
/// claim tag.
fn invitation_for(sender: &Sender, project_id: Uuid, invitee: &Invitee, hybrid: HybridBox) -> CreatableProjectInvitation {
    let to = invitee.friend.account_id;
    let sender_copy = invitee.participant.and_then(|p| super::invite_participant::seal_copy(&sender.master, project_id, to, p));
    CreatableProjectInvitation { claim_tag: None, to_account_id: to, key: None, hybrid: Some(hybrid), user_id: invitee.user_id, sender_copy }
}

/// One invitation per friend, each carrying the key boxed to that friend, all in one request.
/// Returns those that were not sent - no private key on this device, no key on theirs, a refusal,
/// or a request that failed as a whole.
pub async fn invite_each(
    ls_ctx: Signal<LocalStorageState>,
    project_id: Uuid,
    invitees: &[Invitee],
    sender: Option<Sender>,
    project_key: &[u8; 32],
) -> Unsent {
    let Some(sender) = sender else {
        return Unsent { failed: invitees.to_vec(), waiting: Vec::new() };
    };
    name_exchange::vouch(ls_ctx, invitees.iter().map(|i| i.friend.id));
    let (mut boxed, mut unsent) = (Vec::new(), Unsent::default());
    for invitee in invitees {
        let hybrid = match box_for(&sender, project_id, &invitee.friend, project_key, invitee.participant) {
            Ok(sealed) => sealed,
            Err(Unboxed::Failed) => {
                unsent.failed.push(invitee.clone());
                continue;
            }
            Err(Unboxed::Waiting) => {
                unsent.waiting.push(invitee.clone());
                continue;
            }
        };
        let invitation = invitation_for(&sender, project_id, invitee, hybrid);
        // One by one, a friend named twice kept the later invitation; the batch refuses a repeat.
        boxed.retain(|b: &CreatableProjectInvitation| b.to_account_id != invitation.to_account_id);
        boxed.push(invitation);
    }
    if boxed.is_empty() {
        return unsent;
    }
    crate::common::project_token::scope(project_id);
    let refused: Vec<Uuid> = match invite_batch(project_id, Json(boxed)).await {
        Ok(refused) => refused,
        Err(_) => invitees.iter().map(|i| i.friend.account_id).collect(),
    };
    let failed = invitees.iter().filter(|i| unsent.failed.contains(i) || (refused.contains(&i.friend.account_id) && !unsent.waiting.contains(i)));
    Unsent { failed: failed.cloned().collect(), waiting: unsent.waiting }
}

pub fn invitee_emails(invitees: &[Invitee]) -> String {
    invitees.iter().map(|i| i.friend.email.as_str()).collect::<Vec<_>>().join(", ")
}

/// An invitation this device managed to open: the key is real, so the project name can be shown
/// before anything is accepted.
#[derive(Debug, Clone, PartialEq)]
pub struct OpenedInvitation {
    pub invitation: ProjectInvitation,
    /// `None` when the box did not open - the row can only be declined.
    pub project_key: Option<[u8; 32]>,
    pub project_name: Option<String>,
    /// The entity id of the participant the box names, from a sender of backlog 25.64 on.
    pub participant: Option<Uuid>,
}

/// What a box that opens gives: the key, the sender's email and the participant it preselects.
#[derive(Debug, PartialEq)]
pub struct Unsealed {
    pub key: [u8; 32],
    pub from_email: String,
    pub participant: Option<Uuid>,
}

/// What opens invitations on this device: the X25519 key, and the ML-KEM seed once the account has
/// one. Both are the halves the account key opens, each equal to the one the server serves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Opener {
    pub account_id: Uuid,
    pub x25519: [u8; 32],
    pub kem_seed: Option<[u8; KEM_SEED_LENGTH]>,
}

pub fn opener(account: &Account, account_key: &[u8; 32], raw_ok: bool) -> Option<Opener> {
    let x25519 = my_private_key(account, account_key, raw_ok)?;
    Some(Opener { account_id: account.id, x25519, kem_seed: my_kem_seed(account, account_key) })
}

/// The key and the email of the friend whose public key opens the box. Only a friend's key, the one
/// whose code the user can compare: the sender key served with the invitation is the server's word
/// alone, and a box under a key of its own would otherwise open. Only the hybrid box, whatever the
/// server reports (SPEC 14.3), and only if it names this project, that friend as sender and this
/// account as recipient. A participant named in any form but an entity id's refuses the box.
pub fn open_invitation(inv: &ProjectInvitation, opener: &Opener, friends: &[Friend]) -> Option<Unsealed> {
    let sender = friends.iter().find(|f| f.public_key.as_deref() == Some(inv.from_public_key.as_slice()))?;
    let (None, Some(sealed)) = (&inv.key, &inv.hybrid) else {
        return None;
    };
    let plaintext = open_auth(&opener.x25519, opener.kem_seed.as_ref()?, &inv.from_public_key, INVITE_CONTEXT, sealed)?;
    let typed: InviteKey = serde_json::from_slice(&plaintext).ok()?;
    let fits = typed.use_ == "invite" && typed.project == inv.project_id && typed.from == sender.account_id && typed.to == opener.account_id;
    if !fits {
        return None;
    }
    let participant = match typed.participant.as_deref() {
        Some(p) => Some(shared::entity::entity_id(p)?),
        None => None,
    };
    let key = URL_SAFE_NO_PAD.decode(typed.key).ok()?.try_into().ok()?;
    Some(Unsealed { key, from_email: sender.email.clone(), participant })
}

/// The invitations as served and the projects read for them, opened again at each reuse.
#[derive(Clone)]
struct Invited {
    invitations: Vec<ProjectInvitation>,
    batch: (Vec<Uuid>, Vec<Option<Vec<u8>>>),
    projects: Vec<ProjectDto>,
}

thread_local! {
    static INVITED: std::cell::RefCell<Option<recent::Recent<Invited>>> = const { std::cell::RefCell::new(None) };
}

/// The projects read for the same boxes opened the same way: a friend's key checked differently
/// since opens other boxes, whose projects are read again.
fn kept_projects(kept: Option<&Invited>, batch: &BatchProject) -> Option<Vec<ProjectDto>> {
    kept.filter(|k| k.batch.0 == batch.ids && k.batch.1 == batch.tokens).map(|k| k.projects.clone())
}

/// `reuse`: the invitations read for `account` within [`recent::REUSE_MS`] stand, until an
/// accept or a decline forgets them.
pub async fn load_invitations(
    ls_ctx: Signal<LocalStorageState>,
    account: Uuid,
    opener: Option<Opener>,
    reuse: bool,
) -> Result<Vec<OpenedInvitation>, ServerFnError> {
    let since = recent::since();
    let kept = reuse.then(|| recent::reuse(&INVITED, Some(account))).flatten();
    let invitations = match &kept {
        Some(k) => k.invitations.clone(),
        None => get_invitations().await?,
    };
    let served = invitations.clone();
    let friends = match opener.is_some() && !invitations.is_empty() {
        true => get_pinned_friends(ls_ctx).await?.0.friends,
        false => Vec::new(),
    };
    let unsealed: Vec<(ProjectInvitation, Option<Unsealed>)> = invitations
        .into_iter()
        .map(|mut invitation| {
            let opened = opener.and_then(|o| open_invitation(&invitation, &o, &friends));
            if let Some(o) = &opened {
                invitation.from_email = o.from_email.clone();
            }
            (invitation, opened)
        })
        .collect();
    let boxed: Vec<(ProjectInvitation, Option<[u8; 32]>)> = unsealed.iter().map(|(i, o)| (i.clone(), o.as_ref().map(|o| o.key))).collect();
    let batch = opened_batch(&boxed);
    let projects = match kept_projects(kept.as_ref(), &batch) {
        Some(projects) => projects,
        None if batch.ids.is_empty() => Vec::new(),
        None => match get_projects_by_ids(Json(batch.clone())).await {
            Ok(projects) => projects,
            Err(_) => return Ok(opened_all(unsealed, &[])),
        },
    };
    if kept.is_none() {
        recent::keep(&INVITED, account, since, Invited { invitations: served, batch: (batch.ids, batch.tokens), projects: projects.clone() });
    }
    Ok(opened_all(unsealed, &projects))
}

fn opened_all(unsealed: Vec<(ProjectInvitation, Option<Unsealed>)>, projects: &[ProjectDto]) -> Vec<OpenedInvitation> {
    unsealed
        .into_iter()
        .map(|(invitation, opened)| {
            let participant = opened.as_ref().and_then(|o| o.participant);
            OpenedInvitation { participant, ..opened_invitation(invitation, opened.map(|o| o.key), projects) }
        })
        .collect()
}

/// The invited projects, each with the token of the key its box holds: that key is not in the store
/// yet, and from `KEY_LIFECYCLE_FROM` the batch drops a project whose token does not match.
fn opened_batch(boxed: &[(ProjectInvitation, Option<[u8; 32]>)]) -> BatchProject {
    let mut opened: Vec<(Uuid, [u8; 32])> = boxed.iter().filter_map(|(i, k)| k.map(|k| (i.project_id, k))).collect();
    opened.sort_by_key(|(id, _)| *id);
    opened.dedup_by_key(|(id, _)| *id);
    let (ids, tokens) = opened.iter().map(|(id, k)| (*id, Some(claim_token(k).to_vec()))).unzip();
    BatchProject { ids, tokens }
}

/// A box that opens is not a key that decrypts: one holding a wrong key used to show Accept with a
/// blank name. Unreachable projects keep the key - accepting still proves it before it can replace
/// one already held.
fn opened_invitation(invitation: ProjectInvitation, boxed: Option<[u8; 32]>, projects: &[ProjectDto]) -> OpenedInvitation {
    let (project_key, project_name) = match boxed {
        Some(k) => match projects.iter().find(|p| p.id == invitation.project_id) {
            Some(p) => match decrypt_project(&k, p) {
                Ok(d) => (Some(k), Some(d.name)),
                Err(_) => (None, None),
            },
            None => (Some(k), None),
        },
        None => (None, None),
    };
    OpenedInvitation { invitation, project_key, project_name, participant: None }
}

/// Accepting is a local act: the key goes into the store exactly as a pasted share link's would -
/// through [`adopt_project_key`], so it cannot replace a held key it does not prove - and
/// `ExpensesPage` takes it from there (membership, escrow, the identity picker). The key is written
/// before the row is deleted - a delete that fails leaves the invitation visible, and accepting it
/// again is harmless. A row already gone by then, withdrawn or accepted on another device, is done.
pub async fn accept_invitation(
    ls_ctx: Signal<LocalStorageState>,
    invitation: &ProjectInvitation,
    project_key: &[u8; 32],
) -> Result<(), ServerFnError> {
    adopt_project_key(ls_ctx, invitation.project_id, *project_key).await;
    after_adoption(decline_invitation(invitation.id).await)
}

fn after_adoption(deleted: Result<(), ServerFnError>) -> Result<(), ServerFnError> {
    match deleted {
        Err(e) if is_invitation_gone_error(&e) => Ok(()),
        done => done,
    }
}

pub async fn decline_invitation(id: Uuid) -> Result<(), ServerFnError> {
    let sent = crate::common::request_once::send_same("delete_invitation", id, delete_invitation).await;
    recent::forget_all();
    sent
}

#[cfg(any(test, fuzzing))]
const HOSTILE_PROJECT: Uuid = Uuid::from_u128(1);
#[cfg(any(test, fuzzing))]
const HOSTILE_FROM: Uuid = Uuid::from_u128(2);
#[cfg(any(test, fuzzing))]
const HOSTILE_TO: Uuid = Uuid::from_u128(3);

/// Bytes a hostile server or friend controls, through what the opening device does with them:
/// `raw` as the served box itself, otherwise as the plaintext of a box that does open under the
/// pinned keys, so the typed checks of [`open_invitation`] run on it. Fixed keys, so a crash
/// replays.
#[cfg(any(test, fuzzing))]
pub(crate) fn open_hostile(raw: bool, data: &[u8]) -> Option<[u8; 32]> {
    let (sender, recipient, seed) = ([1u8; 32], [2u8; 32], [3u8; KEM_SEED_LENGTH]);
    let (from_public, to_public, to_kem) = (public_key_of(&sender), public_key_of(&recipient), kem_public_key(&seed));
    let sealed = match raw {
        true => {
            let byte = |i: usize| data.get(i).copied().unwrap_or(0) as usize;
            let kem_len = if byte(1) % 2 == 0 { shared::KEM_CIPHERTEXT_LENGTH } else { byte(1) * 5 };
            let mut rest = data.get(3..).unwrap_or_default();
            let mut take = |n: usize| {
                let (head, tail) = rest.split_at(n.min(rest.len()));
                rest = tail;
                head.to_vec()
            };
            let (ephemeral, kem_ct, nonce) = (take(byte(0) % 40), take(kem_len), take(byte(2) % 30));
            HybridBox { ephemeral, kem_ct, nonce, ct: rest.to_vec() }
        }
        false => seal_auth(&sender, &to_public, &to_kem, INVITE_CONTEXT, data)?,
    };
    let inv = ProjectInvitation {
        claim_tag: None,
        id: Uuid::nil(),
        project_id: HOSTILE_PROJECT,
        from_email: String::new(),
        from_public_key: from_public.clone(),
        key: None,
        hybrid: Some(sealed),
        created_at: shared::time::DateTime::default(),
        user_id: None,
    };
    let friend = Friend { id: Uuid::nil(), account_id: HOSTILE_FROM, email: String::new(), public_key: Some(from_public), ..Default::default() };
    let opener = Opener { account_id: HOSTILE_TO, x25519: recipient, kem_seed: Some(seed) };
    open_invitation(&inv, &opener, &[friend]).map(|o| o.key)
}

#[cfg(test)]
#[path = "friend_identity_tests.rs"]
mod identity_tests;

#[cfg(test)]
mod tests {
    #[test]
    fn a_checked_list_is_reused_only_while_the_pins_are_as_its_write_left_them() {
        use super::{friend_pins, settled_pins, still_checked, Checked};
        let (account, friend) = (uuid::Uuid::new_v4(), uuid::Uuid::new_v4());
        let mut state = crate::common::LocalStorageState {
            account_key_owner: Some(account),
            account_key: Some(crate::crypto::key_to_fragment(&crate::crypto::generate_key())),
            ..Default::default()
        };
        state.friend_keys.insert(friend, "a".into());
        let checked = Checked { view: shared::FriendsView::default(), changed: vec![friend], served: vec![], pins: settled_pins(&state, account).unwrap() };
        let asked = std::cell::Cell::new(None);
        let reused = still_checked(&state, |a| {
            asked.set(Some(a));
            Some(checked.clone())
        });
        assert_eq!(reused.map(|c| c.changed), Some(vec![friend]));
        assert_eq!(asked.get(), Some(account), "kept for the account whose master key is held");
        assert!(still_checked(&crate::common::LocalStorageState::default(), |_| Some(checked.clone())).is_none(), "no master key held");

        let mut trusted = state.clone();
        trusted.friend_keys.insert(friend, "b".into());
        assert!(still_checked(&trusted, |_| Some(checked.clone())).is_none(), "a key trusted since");

        let mut marked = state.clone();
        marked.friend_pins.entry(account).or_default().seen.insert(friend, friend_pins::FriendPin { gen: 1, x25519: Some("h".into()), ..Default::default() });
        assert!(friend_pins::mark_verified(&mut marked, account, friend, true, Some(&friend_pins::Compared::X25519("h".into()))));
        assert!(still_checked(&marked, |_| Some(checked.clone())).is_none(), "a Verified mark set since");
        assert!(settled_pins(&marked, account).is_none(), "a change the record still owes is never kept");
    }

    #[test]
    fn invitations_reuse_the_projects_read_for_the_same_boxes_only() {
        use super::{kept_projects, Invited};
        let (project, other) = (uuid::Uuid::new_v4(), uuid::Uuid::new_v4());
        let kept = Invited { invitations: vec![], batch: (vec![project], vec![Some(vec![1])]), projects: vec![] };
        let batch = |ids: Vec<uuid::Uuid>, token: u8| shared::BatchProject { ids, tokens: vec![Some(vec![token])] };
        assert!(kept_projects(Some(&kept), &batch(vec![project], 1)).is_some());
        assert!(kept_projects(Some(&kept), &batch(vec![other], 1)).is_none(), "another box opened");
        assert!(kept_projects(Some(&kept), &batch(vec![project], 2)).is_none(), "another key in the box");
        assert!(kept_projects(None, &batch(vec![project], 1)).is_none());
    }

    /// The key is held once the delete runs: a row the sender withdrew, or another of this account's
    /// devices accepted first, is an accept that landed, not "This invitation no longer exists".
    #[test]
    fn an_invitation_gone_after_adoption_is_accepted() {
        let error = |message: &str, code: u16| ServerFnError::ServerError { message: message.into(), code, details: None };
        assert!(super::after_adoption(Err(error(shared::errors::INVITATION_NOT_FOUND, 404))).is_ok());
        assert!(super::after_adoption(Err(error(shared::errors::INVITATION_NOT_FOUND, 500))).is_err());
        assert!(super::after_adoption(Err(error(shared::errors::PROJECT_NOT_FOUND, 404))).is_err());
        assert!(super::after_adoption(Ok(())).is_ok());
    }

    use shared::time::DateTime;
    use super::*;

    #[test]
    fn a_hostile_invitation_opens_only_as_the_typed_plaintext_it_must_be() {
        let key = [9u8; 32];
        let typed = |project: Uuid, from: Uuid, to: Uuid, use_: &str| {
            serde_json::to_vec(&InviteKey { use_: use_.into(), project, from, to, key: URL_SAFE_NO_PAD.encode(key), participant: None }).unwrap()
        };
        assert_eq!(open_hostile(false, &typed(HOSTILE_PROJECT, HOSTILE_FROM, HOSTILE_TO, "invite")), Some(key));
        assert_eq!(open_hostile(false, &typed(Uuid::from_u128(9), HOSTILE_FROM, HOSTILE_TO, "invite")), None, "another project");
        assert_eq!(open_hostile(false, &typed(HOSTILE_PROJECT, HOSTILE_TO, HOSTILE_TO, "invite")), None, "another sender");
        assert_eq!(open_hostile(false, &typed(HOSTILE_PROJECT, HOSTILE_FROM, HOSTILE_FROM, "invite")), None, "another recipient");
        assert_eq!(open_hostile(false, &typed(HOSTILE_PROJECT, HOSTILE_FROM, HOSTILE_TO, "escrow")), None, "another use");
        for data in [&b""[..], b"{}", b"\xff\xfe", &[0u8; 2000]] {
            assert_eq!(open_hostile(false, data), None);
            assert_eq!(open_hostile(true, data), None);
        }
    }
    use crate::crypto::{encrypt, generate_key, generate_keypair};
    use shared::OutgoingFriendRequest;

    fn friend(public_key: Option<Vec<u8>>) -> Friend {
        Friend { id: Uuid::new_v4(), account_id: Uuid::new_v4(), email: "bob@x.io".into(), public_key, ..Default::default() }
    }

    fn sends(answers: Vec<Result<(), ServerFnError>>) -> (Result<(), ServerFnError>, usize) {
        use std::{future::Future, task::{Context, Poll, Waker}};
        let answers = std::cell::RefCell::new(answers.into_iter());
        let sent = std::cell::Cell::new(0);
        let future = once_more_unanswered(
            || {
                sent.set(sent.get() + 1);
                std::future::ready(answers.borrow_mut().next().expect("a send past the stub"))
            },
            std::future::ready(()),
        );
        let Poll::Ready(out) = std::pin::pin!(future).poll(&mut Context::from_waker(Waker::noop())) else { panic!("waited") };
        (out, sent.get())
    }

    /// Backlog 33.49: a friend request by email with no answer, a 5xx or none at all, is sent once
    /// more, and only once; an answered 4xx, a 429 among them, is the request's own answer.
    #[test]
    fn an_unanswered_friend_request_is_sent_once_more() {
        let answer = |code: u16, message: &str| ServerFnError::ServerError { message: message.into(), code, details: None };
        let (out, sent) = sends(vec![Err(answer(500, shared::errors::INTERNAL)), Ok(())]);
        assert!(out.is_ok());
        assert_eq!(sent, 2);
        let (out, sent) = sends(vec![Err(ServerFnError::Request(dioxus::fullstack::RequestError::Timeout("after 30s".into()))), Ok(())]);
        assert!(out.is_ok(), "no answer at all");
        assert_eq!(sent, 2);
        let (out, sent) = sends(vec![Err(answer(502, "x")), Err(answer(504, "x"))]);
        assert!(matches!(out, Err(ServerFnError::ServerError { code: 504, .. })));
        assert_eq!(sent, 2, "once more, not until it lands");
        for refused in [answer(400, shared::errors::SELF_FRIEND_REQUEST), answer(429, shared::errors::TOO_MANY_FRIEND_REQUESTS), answer(409, shared::errors::ACCOUNT_KEY_CHANGED)] {
            let (out, sent) = sends(vec![Err(refused.clone())]);
            assert_eq!(out.err(), Some(refused));
            assert_eq!(sent, 1);
        }
        assert_eq!(sends(vec![Ok(())]).1, 1);
    }

    #[test]
    fn a_friend_already_gone_counts_as_removed() {
        let answer = |code: u16, message: &str| Err(ServerFnError::ServerError { message: message.into(), code, details: None });
        assert!(removal_done(Ok(())).is_ok());
        assert!(removal_done(answer(404, shared::errors::FRIEND_REQUEST_NOT_FOUND)).is_ok(), "an earlier delivery landed, or the friend left first");
        assert!(removal_done(answer(404, shared::errors::USER_NOT_FOUND)).is_err());
        assert!(removal_done(answer(500, shared::errors::INTERNAL)).is_err());
        assert!(removal_done(answer(401, shared::errors::UNAUTHENTICATED)).is_err());
    }

    #[test]
    fn only_an_address_label_can_be_notified() {
        assert_eq!(notify_address(" tom.bernard@gmail.com "), Some("tom.bernard@gmail.com"));
        for label in ["Tom", "", "@x.io", "tom@", "a@b@c", "tom bernard@x.io", "tom@x.io\u{0}"] {
            assert_eq!(notify_address(label), None, "{label:?}");
        }
    }

    #[test]
    fn the_message_carries_no_isolation_marks() {
        assert_eq!(plain_message("sur https://counted.fr avec \u{2068}tom@x.io\u{2069} :"), "sur https://counted.fr avec tom@x.io :");
    }

    /// The message goes through the user's messaging app: never a project link or key, in any
    /// language, and always the site and the address to sign up with.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn every_notify_message_names_the_site_and_the_address_and_no_project() {
        for (code, _) in crate::i18n::SUPPORTED {
            let text = crate::i18n::locale_text(code);
            let line = text
                .lines()
                .find(|l| l.starts_with("friends-notify-message ="))
                .unwrap_or_else(|| panic!("{code}: friends-notify-message missing"));
            assert!(line.contains("https://counted.fr "), "{code}: {line}");
            assert!(line.contains("{ $email }"), "{code}: {line}");
            assert!(!line.contains('#') && !line.contains("/projects"), "{code}: {line}");
        }
    }

    #[test]
    fn a_friend_without_a_key_has_no_fingerprint() {
        assert_eq!(friend_row(&friend(None), &[]).fingerprint, None);
        let (public, _) = generate_keypair();
        assert_eq!(friend_row(&friend(Some(public.clone())), &[]).fingerprint, Some(key_fingerprint(&public)));
    }

    #[test]
    fn outgoing_labels_decrypt_with_the_account_key_and_blank_without() {
        let account_key = generate_key();
        let view = FriendsView {
            friends: vec![],
            incoming: vec![],
            outgoing: vec![OutgoingFriendRequest {
                id: Uuid::new_v4(),
                label: encrypt(&account_key, "carol@x.io").unwrap(),
                created_at: DateTime::default(),
            }],
            ..Default::default()
        };
        assert_eq!(to_lists(&view, &[], Some(&account_key), None, true).outgoing[0].label, "carol@x.io");
        assert_eq!(to_lists(&view, &[], None, None, true).outgoing[0].label, "");
        assert_eq!(to_lists(&view, &[], Some(&generate_key()), None, true).outgoing[0].label, "");
    }

    #[test]
    fn a_label_reads_back_in_either_form() {
        let account_key = generate_key();
        let typed = write_label(&account_key, "Carol \"C\"").unwrap();
        let bare = encrypt(&account_key, "Carol \"C\"").unwrap();
        for label in [typed, bare] {
            assert_eq!(read_label(decrypt(&account_key, &label).unwrap()), "Carol \"C\"");
        }
    }

    /// Audit 2026-10-19 L1: once this device has seen a typed wrap for the account, a server that
    /// serves an untyped one - a planted label, another row - gets nothing boxed or opened.
    #[test]
    fn a_device_that_saw_a_typed_wrap_refuses_an_untyped_private_key() {
        let account_key = generate_key();
        let (public, private) = generate_keypair();
        let account = account_with(&account_key, public, &private);

        assert_eq!(my_private_key(&account, &account_key, true), Some(private));
        assert_eq!(my_private_key(&account, &account_key, false), None);
        assert!(!private_key_is_typed(&account, &account_key));

        let typed = Account {
            private_key: crate::crypto::wrap_key(&account_key, WrapUse::PrivateKey, &private),
            ..account
        };
        assert_eq!(my_private_key(&typed, &account_key, false), Some(private));
        assert!(private_key_is_typed(&typed, &account_key));
    }

    /// Security review 2026-11-02 H1: the keys this device vouches for are the ones its account key
    /// opens, and only while the server serves those same halves. A substituted half, X25519 or
    /// ML-KEM, yields no keys at all.
    #[test]
    fn own_keys_are_the_opened_halves_and_only_while_the_served_ones_match() {
        let account_key = generate_key();
        let (public, private) = generate_keypair();
        let seed = crate::hybrid::generate_kem_seed();
        let mut account = Account {
            private_key: crate::crypto::wrap_key(&account_key, WrapUse::PrivateKey, &private),
            kem_public_key: Some(crate::hybrid::kem_public_key(&seed)),
            kem_private_key: crate::crypto::wrap_kem_seed(&account_key, &seed),
            ..account_with(&account_key, public.clone(), &private)
        };
        let own = own_keys(&account, &account_key, false).unwrap();
        assert_eq!((own.x25519, own.kem_seed), (private, seed));
        assert_eq!((own.x25519_public.as_slice(), own.kem_public.as_slice()), (public.as_slice(), account.kem_public_key.as_deref().unwrap()));
        assert!(!served_keys_mismatch(&account, &account_key, false));

        let (other_public, _) = generate_keypair();
        account.public_key = Some(other_public);
        assert_eq!(own_keys(&account, &account_key, false), None, "a substituted X25519 half");
        assert!(served_keys_mismatch(&account, &account_key, false));

        account.public_key = Some(public);
        account.kem_public_key = Some(crate::hybrid::kem_public_key(&crate::hybrid::generate_kem_seed()));
        assert_eq!(own_keys(&account, &account_key, false), None, "a substituted ML-KEM half");
        assert!(served_keys_mismatch(&account, &account_key, false));

        account.kem_public_key = None;
        account.kem_private_key = None;
        assert_eq!(own_keys(&account, &account_key, false), None, "no ML-KEM key yet");
        assert!(!served_keys_mismatch(&account, &account_key, false), "nothing served, nothing to mismatch");
    }

    fn account_with(account_key: &[u8; 32], public_key: Vec<u8>, private: &[u8; 32]) -> Account {
        Account {
            id: Uuid::nil(),
            email: "me@x.io".into(),
            display_name: EncryptedPair { ct: String::new(), iv: String::new() },
            created_at: DateTime::default(),
            email_verified: true,
            kdf_salt: vec![0; 16],
            kdf_version: 1,
            preferences: None,
            payment_methods: None,
            public_key: Some(public_key),
            private_key: crate::crypto::wrap_key_untyped(account_key, WrapUse::PrivateKey, private),
            ..Default::default()
        }
    }

    /// What makes the check possible at all: Alice's row for Bob and Bob's own code must be the
    /// same string, or two friends reading their codes to each other can never match.
    #[test]
    fn my_code_is_what_my_friends_see_next_to_my_email() {
        let (bob_pub, bob_priv) = generate_keypair();
        let bobs_key = generate_key();
        let bob = account_with(&bobs_key, bob_pub.clone(), &bob_priv);
        let alices_view = FriendsView { friends: vec![friend(Some(bob_pub))], ..Default::default() };

        let on_alices_page = to_lists(&alices_view, &[], None, None, true).friends[0].fingerprint.clone();
        let on_bobs_page = to_lists(&FriendsView::default(), &[], Some(&bobs_key), Some(&bob), true).my_fingerprint;

        assert!(on_bobs_page.is_some());
        assert_eq!(on_alices_page, on_bobs_page);
    }

    /// Audit 2026-10-19 M2: a server serving Bob a key S as his own made Bob's code S's code, which
    /// it could also hand Alice in place of Bob's.
    #[test]
    fn a_served_public_key_that_is_not_mine_is_flagged_and_nothing_is_boxed() {
        let (_, bob_priv) = generate_keypair();
        let (server_pub, _) = generate_keypair();
        let bobs_key = generate_key();
        let bob = account_with(&bobs_key, server_pub.clone(), &bob_priv);

        let lists = to_lists(&FriendsView::default(), &[], Some(&bobs_key), Some(&bob), true);
        assert!(lists.key_mismatch);
        assert_ne!(lists.my_fingerprint, Some(key_fingerprint(&server_pub)));
        assert_eq!(lists.my_fingerprint, None);
        assert_eq!(my_private_key(&bob, &bobs_key, true), None);
    }

    /// Security review 2026-11-07 M1: the code covers X25519 only, so a substituted ML-KEM half
    /// leaves it unchanged; showing it would let two friends compare equal codes while invitations
    /// to this account are sealed to the server's KEM key.
    #[test]
    fn a_substituted_kem_half_of_mine_is_flagged_and_hides_my_code() {
        let account_key = generate_key();
        let (public, private) = generate_keypair();
        let seed = crate::hybrid::generate_kem_seed();
        let account = Account {
            private_key: crate::crypto::wrap_key(&account_key, WrapUse::PrivateKey, &private),
            kem_public_key: Some(crate::hybrid::kem_public_key(&crate::hybrid::generate_kem_seed())),
            kem_private_key: crate::crypto::wrap_kem_seed(&account_key, &seed),
            ..account_with(&account_key, public, &private)
        };

        let lists = to_lists(&FriendsView::default(), &[], Some(&account_key), Some(&account), false);
        assert!(lists.key_mismatch);
        assert_eq!(lists.my_fingerprint, None);
    }

    #[test]
    fn an_account_without_a_keypair_has_no_code_of_its_own() {
        assert_eq!(to_lists(&FriendsView::default(), &[], None, None, true).my_fingerprint, None);
    }

    fn boxed_invitation(from: &Member, to: &Member, project_key: &[u8; 32]) -> ProjectInvitation {
        let project_id = Uuid::new_v4();
        served(from, project_id, box_for(&sender_of(from), project_id, &to.friend, project_key, None).unwrap())
    }

    #[test]
    fn an_invitation_opens_with_the_senders_public_key_only() {
        let (alice, bob) = (member("alice@x.io"), member("bob@x.io"));
        let project_key = generate_key();
        let inv = boxed_invitation(&alice, &bob, &project_key);
        let friends = [alice.friend];

        assert_eq!(open_invitation(&inv, &bob.opener, &friends), Some(Unsealed { key: project_key, from_email: "alice@x.io".into(), participant: None }));
        assert_eq!(open_invitation(&inv, &member("eve@x.io").opener, &friends), None);
        let swapped = ProjectInvitation { from_public_key: generate_keypair().0, ..inv };
        assert_eq!(open_invitation(&swapped, &bob.opener, &friends), None);
    }

    /// The server boxes a key of its own to Bob and serves its public key as the sender's: it is
    /// no friend's key, so the box stays shut.
    #[test]
    fn an_invitation_from_a_key_no_friend_holds_never_opens() {
        let (server, bob) = (member("server@x.io"), member("bob@x.io"));
        let inv = boxed_invitation(&server, &bob, &generate_key());

        assert_eq!(open_invitation(&inv, &bob.opener, &[friend(Some(generate_keypair().0)), friend(None)]), None);
        assert_eq!(open_invitation(&inv, &bob.opener, &[]), None);
    }

    /// SPEC 14.3: a well-formed classical box from a friend no longer opens, whatever the server
    /// reports. The box is the known answer `unbox_project_key` opened to `[7; 32]`.
    #[test]
    fn a_classical_invitation_never_opens() {
        let alice_pub = public_key_of(&[1u8; 32]);
        let alice = friend(Some(alice_pub.clone()));
        let classical = EncryptedPair {
            ct: "D9WCNfn2fqB0KJnUUYlu62jNE+MhMBhBgXxPC38URyIYssGmA5YzUaKbcceqhN1Y4IsojuLVKlXcCjw=".into(),
            iv: "3dibiCBYV3+7yGCn8BBp7Z/4zbNS5lki".into(),
        };
        let inv = ProjectInvitation { from_public_key: alice_pub, key: Some(classical), hybrid: None, ..invitation(Uuid::new_v4()) };
        assert_eq!(open_invitation(&inv, &opener_of([2u8; 32]), &[alice]), None);
    }

    #[test]
    fn a_friends_key_is_pinned_once_served_and_kept() {
        let mut pins = LocalStorageState::default();
        let mut later = friend(None);
        assert!(pin_keys(&mut pins, None, std::slice::from_mut(&mut later)).is_empty());
        assert!(pins.friend_keys.is_empty(), "no key, nothing to pin");

        let (public, _) = generate_keypair();
        later.public_key = Some(public.clone());
        let mut friends = [later.clone()];
        assert!(pin_keys(&mut pins, None, &mut friends).is_empty());
        assert!(pin_keys(&mut pins, None, &mut friends).is_empty());
        assert_eq!(friends[0].public_key, Some(public));
    }

    /// The server swaps Alice's key for one of its own after Bob saw hers: Bob's device takes the
    /// key off, so nothing is boxed to the server's key and its box from "Alice" stays shut.
    #[test]
    fn a_changed_key_is_taken_off_the_friend_and_flagged() {
        let (alice_pub, _) = generate_keypair();
        let (server, bob) = (member("server@x.io"), member("bob@x.io"));
        let alice = Friend { email: "alice@x.io".into(), ..friend(Some(alice_pub)) };
        let mut pins = LocalStorageState::default();
        pin_keys(&mut pins, None, &mut [alice.clone()]);

        let mut served = [Friend { public_key: server.friend.public_key.clone(), ..alice.clone() }];
        assert_eq!(pin_keys(&mut pins, None, &mut served), vec![alice.account_id]);
        assert_eq!(served[0].public_key, None);
        let inv = boxed_invitation(&server, &bob, &generate_key());
        assert_eq!(open_invitation(&inv, &bob.opener, &served), None);

        let view = FriendsView { friends: served.to_vec(), ..Default::default() };
        let row = &to_lists(&view, &[alice.account_id], None, None, true).friends[0];
        assert!(row.key_changed);
        assert_eq!(row.fingerprint, None);
    }

    /// Security review 2026-11-07 H2: a substituted ML-KEM half leaves the code as it was, so the
    /// row must say so instead of offering a comparison that always matches.
    #[test]
    fn a_kem_only_change_is_told_apart_from_an_x25519_change() {
        let (alice_pub, _) = generate_keypair();
        let alice = Friend { kem_public_key: Some(vec![1; 32]), ..friend(Some(alice_pub.clone())) };
        let mut pins = LocalStorageState::default();
        pin_keys(&mut pins, None, &mut [alice.clone()]);

        let mut kem_swapped = [Friend { kem_public_key: Some(vec![2; 32]), ..alice.clone() }];
        assert_eq!(pin_keys(&mut pins, None, &mut kem_swapped), vec![alice.account_id]);
        let view = FriendsView { friends: kem_swapped.to_vec(), ..Default::default() };
        let row = &to_lists(&view, &[alice.account_id], None, None, true).friends[0];
        assert!(row.kem_only_change());

        let (other, _) = generate_keypair();
        let mut x_swapped = [Friend { public_key: Some(other), ..alice.clone() }];
        pin_keys(&mut pins, None, &mut x_swapped);
        let view = FriendsView { friends: x_swapped.to_vec(), ..Default::default() };
        let row = &to_lists(&view, &[alice.account_id], None, None, true).friends[0];
        assert!(row.key_changed && !row.kem_only_change());
    }

    #[test]
    fn an_unpinned_friend_is_pinned_afresh() {
        let (old, _) = generate_keypair();
        let (new, _) = generate_keypair();
        let alice = friend(Some(old));
        let mut pins = LocalStorageState::default();
        pin_keys(&mut pins, None, &mut [alice.clone()]);
        pins.friend_keys.remove(&alice.account_id);

        let mut readded = [Friend { public_key: Some(new.clone()), ..alice }];
        assert!(pin_keys(&mut pins, None, &mut readded).is_empty());
        assert_eq!(readded[0].public_key, Some(new));
    }

    /// Plan §7: once the codes match, the new key is pinned and the friend is trusted again.
    #[test]
    fn a_new_key_trusted_after_comparing_codes_is_kept() {
        let mut pins = LocalStorageState::default();
        let alice = friend(Some(vec![1; 32]));
        pin_keys(&mut pins, None, &mut [alice.clone()]);
        let mut rotated = [Friend { public_key: Some(vec![2; 32]), ..alice.clone() }];
        assert_eq!(pin_keys(&mut pins, None, &mut rotated.clone()), vec![alice.account_id]);

        trust_key(&mut pins, alice.account_id, &[2; 32], None, None);
        assert!(pin_keys(&mut pins, None, &mut rotated).is_empty());
        assert_eq!(rotated[0].public_key, Some(vec![2; 32]));
    }

    /// Backlog 37.32: Bob compared Alice's code on his phone, whose pin the record carries; the
    /// server serves his new laptop a key of its own for Alice. The laptop refuses it and flags her.
    #[test]
    fn a_code_compared_on_one_device_protects_a_new_device() {
        let (account, master) = (Uuid::new_v4(), generate_key());
        let held = Some((account, master));
        let alice = friend(Some(generate_keypair().0));

        let mut phone = LocalStorageState::default();
        let mut view = FriendsView { friends: vec![alice.clone()], ..Default::default() };
        assert!(check_served(&mut phone, held, &mut view).is_empty());
        let record = friend_pins::compose(&phone, account, &friend_pins::FriendPins::default());
        let stored = Some(friend_pins::seal(&master, account, &record).unwrap());

        let substituted = Friend { public_key: Some(generate_keypair().0), ..alice.clone() };
        let mut laptop = LocalStorageState::default();
        let mut view = FriendsView { friends: vec![substituted], pins: stored.clone(), ..Default::default() };
        assert_eq!(check_served(&mut laptop, held, &mut view), vec![alice.account_id]);
        assert_eq!(view.friends[0].public_key, None, "nothing is boxed to the server's key");
        assert!(laptop.friend_keys.is_empty(), "nor is it pinned");

        let mut view = FriendsView { friends: vec![alice.clone()], pins: stored, ..Default::default() };
        assert!(check_served(&mut laptop, held, &mut view).is_empty());
        assert_eq!(view.friends[0].public_key, alice.public_key, "Alice's own key is taken");
    }

    fn holding(account: Uuid, master: &[u8; 32]) -> LocalStorageState {
        LocalStorageState {
            account_key_owner: Some(account),
            account_key: Some(crate::crypto::key_to_fragment(master)),
            ..Default::default()
        }
    }

    /// A device's own pin wins, but a synced pin that differs from it is never silently passed
    /// over: the friend is flagged until the code is compared, and "The code matches" makes this
    /// device's pin the record's.
    #[test]
    fn a_synced_pin_that_differs_from_the_local_one_is_flagged_until_the_code_matches() {
        let (account, master) = (Uuid::new_v4(), generate_key());
        let held = Some((account, master));
        let (old, new) = (generate_keypair().0, generate_keypair().0);
        let alice = friend(Some(old.clone()));

        let mut phone = holding(account, &master);
        check_served(&mut phone, held, &mut FriendsView { friends: vec![alice.clone()], ..Default::default() });
        let mut laptop = holding(account, &master);
        check_served(&mut laptop, held, &mut FriendsView { friends: vec![alice.clone()], ..Default::default() });

        let rotated = Friend { public_key: Some(new.clone()), ..alice.clone() };
        assert_eq!(check_served(&mut phone, held, &mut FriendsView { friends: vec![rotated.clone()], ..Default::default() }), vec![alice.account_id]);
        trust_key(&mut phone, alice.account_id, &new, None, None);
        let record = friend_pins::compose(&phone, account, &friend_pins::FriendPins::default());
        let stored = Some(friend_pins::seal(&master, account, &record).unwrap());

        let mut view = FriendsView { friends: vec![alice.clone()], pins: stored.clone(), ..Default::default() };
        assert_eq!(check_served(&mut laptop, held, &mut view), vec![alice.account_id], "the old key, still the laptop's pin, is flagged");
        assert_eq!(view.friends[0].public_key, None);
        assert_eq!(laptop.friend_keys[&alice.account_id], URL_SAFE_NO_PAD.encode(&old), "and stays its pin");

        let mut view = FriendsView { friends: vec![rotated.clone()], pins: stored.clone(), ..Default::default() };
        assert_eq!(check_served(&mut laptop, held, &mut view), vec![alice.account_id], "the new key is not taken on the record's word");
        trust_key(&mut laptop, alice.account_id, &new, None, None);
        let mut view = FriendsView { friends: vec![rotated], pins: stored, ..Default::default() };
        assert!(check_served(&mut laptop, held, &mut view).is_empty());
        assert_eq!(view.friends[0].public_key, Some(new));
    }

    /// Backlog 37.37: the server replays an older record that holds a removal of Alice and then
    /// serves a key of its own for her. The phone keeps its pins, flags her for the code even while
    /// the served key is still its pin, and refuses the server's key.
    #[test]
    fn a_replayed_removal_keeps_the_pin_flags_the_friend_and_refuses_a_served_key() {
        let (account, master) = (Uuid::new_v4(), generate_key());
        let held = Some((account, master));
        let alice = friend(Some(generate_keypair().0));
        let mut phone = holding(account, &master);
        check_served(&mut phone, held, &mut FriendsView { friends: vec![alice.clone()], ..Default::default() });
        let record = friend_pins::compose(&phone, account, &friend_pins::FriendPins::default());
        let gen = record.friends[&alice.account_id].gen;

        let removal = friend_pins::FriendPin { gen: gen + 5, ..Default::default() };
        let replayed = friend_pins::FriendPins { friends: [(alice.account_id, removal)].into(), ..Default::default() };
        let replayed = Some(friend_pins::seal(&master, account, &replayed).unwrap());
        let mut view = FriendsView { friends: vec![alice.clone()], pins: replayed.clone(), ..Default::default() };
        assert_eq!(check_served(&mut phone, held, &mut view), vec![alice.account_id], "flagged though the key is the pin");
        assert_eq!(phone.friend_keys[&alice.account_id], URL_SAFE_NO_PAD.encode(alice.public_key.as_ref().unwrap()));

        let substituted = Friend { public_key: Some(generate_keypair().0), ..alice.clone() };
        let mut view = FriendsView { friends: vec![substituted], pins: replayed, ..Default::default() };
        assert_eq!(check_served(&mut phone, held, &mut view), vec![alice.account_id]);
        assert_eq!(view.friends[0].public_key, None, "nothing is boxed to the server's key");
        assert_eq!(phone.friend_keys[&alice.account_id], URL_SAFE_NO_PAD.encode(alice.public_key.as_ref().unwrap()), "nor is it pinned");
    }

    /// A record the device cannot open is not trusted: the device keeps to its own pins, as before
    /// the record existed, and queues nothing from a list that may be another account's (backlog 0.1048).
    #[test]
    fn a_record_that_does_not_open_is_not_trusted() {
        let (account, master) = (Uuid::new_v4(), generate_key());
        let alice = friend(Some(generate_keypair().0));
        let forged = friend_pins::FriendPin { gen: 9, x25519: Some(friend_pins::key_hash(&generate_keypair().0)), ..Default::default() };
        let under_another = friend_pins::FriendPins { friends: [(alice.account_id, forged)].into(), ..Default::default() };
        let foreign = friend_pins::seal(&generate_key(), account, &under_another).unwrap();
        let mut device = holding(account, &master);
        let mut view = FriendsView { friends: vec![alice.clone()], pins: Some(foreign), ..Default::default() };

        assert!(check_served(&mut device, Some((account, master)), &mut view).is_empty());
        assert!(device.friend_pins.is_empty(), "nothing taken or queued from it");
        assert_eq!(device.friend_keys[&alice.account_id], URL_SAFE_NO_PAD.encode(alice.public_key.as_ref().unwrap()), "the served key pinned, not the forged one");
    }

    fn invitation(project_id: Uuid) -> ProjectInvitation {
        ProjectInvitation {
            claim_tag: None,
            id: Uuid::new_v4(),
            project_id,
            from_email: "alice@x.io".into(),
            from_public_key: vec![],
            key: Some(EncryptedPair { ct: String::new(), iv: String::new() }),
            hybrid: None,
            created_at: DateTime::default(),
            user_id: None,
        }
    }

    #[test]
    fn invited_projects_are_fetched_with_the_token_of_the_boxed_key() {
        let (opened, sealed, twice) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let (k1, k2) = (generate_key(), generate_key());
        let boxed = vec![
            (invitation(twice), Some(k2)),
            (invitation(opened), Some(k1)),
            (invitation(sealed), None),
            (invitation(twice), Some(k2)),
        ];
        let batch = opened_batch(&boxed);
        let mut expected = vec![(opened, claim_token(&k1).to_vec()), (twice, claim_token(&k2).to_vec())];
        expected.sort();
        let sent: Vec<(Uuid, Vec<u8>)> = batch.ids.into_iter().zip(batch.tokens.into_iter().map(Option::unwrap)).collect();
        assert_eq!(sent, expected);
    }

    fn project(id: Uuid, key: &[u8; 32], name: &str) -> ProjectDto {
        let payload = shared::ProjectPayload {
            name: name.into(),
            currency: "EUR".into(),
            description: None,
            status: None,
            extra: Default::default(),
        };
        ProjectDto { chain: None,
            id,
            payload: crate::crypto::encrypt_json(key, &payload).unwrap(),
            status: shared::ProjectStatus::Ongoing,
            created_at: DateTime::default(),
            has_admin: false,
            key_lifecycle: false,
            key_epoch: 0,
            has_creator_proof: false,
            read_only: false,
            rev: None,
        }
    }

    #[test]
    fn each_invitation_takes_its_own_project_from_the_batch() {
        let (a, b, gone) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let (key_a, key_b) = (generate_key(), generate_key());
        let projects = vec![project(b, &key_b, "Ski"), project(a, &key_a, "Rome")];

        let opened = opened_invitation(invitation(a), Some(key_a), &projects);
        assert_eq!((opened.project_key, opened.project_name.as_deref()), (Some(key_a), Some("Rome")));

        let wrong = opened_invitation(invitation(a), Some(key_b), &projects);
        assert_eq!((wrong.project_key, wrong.project_name), (None, None));

        let missing = opened_invitation(invitation(gone), Some(key_a), &projects);
        assert_eq!((missing.project_key, missing.project_name), (Some(key_a), None));

        let unopened = opened_invitation(invitation(b), None, &projects);
        assert_eq!((unopened.project_key, unopened.project_name), (None, None));
    }

    #[test]
    fn the_private_key_needs_both_the_blob_and_the_account_key() {
        let account_key = generate_key();
        let (_, private) = generate_keypair();
        let mut account = Account {
            id: Uuid::nil(),
            email: "me@x.io".into(),
            display_name: EncryptedPair { ct: String::new(), iv: String::new() },
            created_at: DateTime::default(),
            email_verified: true,
            kdf_salt: vec![0; 16],
            kdf_version: 1,
            preferences: None,
            payment_methods: None,
            public_key: None,
            private_key: None,
            ..Default::default()
        };
        assert_eq!(my_private_key(&account, &account_key, true), None);
        account.private_key = crate::crypto::wrap_key_untyped(&account_key, WrapUse::PrivateKey, &private);
        account.public_key = Some(public_key_of(&private));
        assert_eq!(my_private_key(&account, &account_key, true), Some(private));
        assert_eq!(my_private_key(&account, &generate_key(), true), None);
    }

    fn opener_of(x25519: [u8; 32]) -> Opener {
        Opener { account_id: Uuid::nil(), x25519, kem_seed: None }
    }

    /// An account as the hybrid tests need it: both private halves, and the friend row others see.
    struct Member {
        opener: Opener,
        friend: Friend,
    }

    fn member(email: &str) -> Member {
        let (public, x25519) = generate_keypair();
        let seed = crate::hybrid::generate_kem_seed();
        let account_id = Uuid::new_v4();
        Member {
            opener: Opener { account_id, x25519, kem_seed: Some(seed) },
            friend: Friend { id: Uuid::new_v4(), account_id, email: email.into(), public_key: Some(public), kem_public_key: Some(crate::hybrid::kem_public_key(&seed)), ..Default::default() },
        }
    }

    fn sender_of(m: &Member) -> Sender {
        Sender { account_id: m.opener.account_id, private: m.opener.x25519, master: [7; 32] }
    }

    fn served(from: &Member, project_id: Uuid, sealed: HybridBox) -> ProjectInvitation {
        ProjectInvitation {
            claim_tag: None,
            id: Uuid::new_v4(),
            project_id,
            from_email: "served@x.io".into(),
            from_public_key: from.friend.public_key.clone().unwrap(),
            key: None,
            hybrid: Some(sealed),
            created_at: DateTime::default(),
            user_id: None,
        }
    }

    /// Security-fixes §5: a hybrid invitation opens for its recipient with the sender's pinned key,
    /// and carries the project key itself.
    #[test]
    fn a_hybrid_invitation_opens_for_its_recipient() {
        let (alice, bob) = (member("alice@x.io"), member("bob@x.io"));
        let (project_id, project_key) = (Uuid::new_v4(), generate_key());
        let sealed = box_for(&sender_of(&alice), project_id, &bob.friend, &project_key, None).unwrap();

        let inv = served(&alice, project_id, sealed);
        assert_eq!(open_invitation(&inv, &bob.opener, std::slice::from_ref(&alice.friend)), Some(Unsealed { key: project_key, from_email: "alice@x.io".into(), participant: None }));
        assert_eq!(open_invitation(&inv, &Opener { kem_seed: None, ..bob.opener }, &[alice.friend]), None, "no ML-KEM seed");
    }

    /// Backlog 25.64: the box plaintext with the preselected participant after `key` (SPEC 15.2).
    #[test]
    fn the_invitation_plaintext_with_a_participant_matches_its_known_answer() {
        let (project, from, to, participant) = (Uuid::from_u128(1), Uuid::from_u128(2), Uuid::from_u128(3), Uuid::from_u128(0xb));
        let with = invite_plaintext(project, from, to, &[9; 32], Some(participant)).unwrap();
        assert_eq!(
            String::from_utf8(with).unwrap(),
            r#"{"use":"invite","project":"00000000-0000-0000-0000-000000000001","from":"00000000-0000-0000-0000-000000000002","to":"00000000-0000-0000-0000-000000000003","key":"CQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQk","participant":"00000000-0000-0000-0000-00000000000b"}"#
        );
        let without = invite_plaintext(project, from, to, &[9; 32], None).unwrap();
        assert!(!String::from_utf8(without).unwrap().contains("participant"), "nothing sealed for a participant with no entity id");
    }

    /// Backlog 25.64: the reader built before it, `InviteKey` without the key, opens the new
    /// plaintext and ignores the participant; the new one reads it, and refuses a box naming one in
    /// any form but an entity id's.
    #[test]
    fn a_sealed_participant_is_ignored_by_the_built_reader_and_read_by_the_new_one() {
        #[derive(Deserialize)]
        struct BuiltInviteKey {
            #[serde(rename = "use")]
            use_: String,
            key: String,
        }
        let (alice, bob) = (member("alice@x.io"), member("bob@x.io"));
        let (project_id, project_key, participant) = (Uuid::new_v4(), generate_key(), Uuid::new_v4());
        let plaintext = invite_plaintext(project_id, alice.opener.account_id, bob.opener.account_id, &project_key, Some(participant)).unwrap();
        let built: BuiltInviteKey = serde_json::from_slice(&plaintext).unwrap();
        assert_eq!((built.use_.as_str(), URL_SAFE_NO_PAD.decode(built.key).unwrap()), ("invite", project_key.to_vec()));

        let sealed = box_for(&sender_of(&alice), project_id, &bob.friend, &project_key, Some(participant)).unwrap();
        let opened = open_invitation(&served(&alice, project_id, sealed), &bob.opener, std::slice::from_ref(&alice.friend));
        assert_eq!(opened, Some(Unsealed { key: project_key, from_email: "alice@x.io".into(), participant: Some(participant) }));

        for bad in ["00000000-0000-0000-0000-000000000000", &participant.simple().to_string(), &participant.hyphenated().to_string().to_uppercase()] {
            let typed = InviteKey { use_: "invite".into(), project: project_id, from: alice.opener.account_id, to: bob.opener.account_id, key: URL_SAFE_NO_PAD.encode(project_key), participant: Some(bad.into()) };
            let to_public = bob.friend.public_key.as_deref().unwrap();
            let sealed = seal_auth(&alice.opener.x25519, to_public, bob.friend.kem_public_key.as_deref().unwrap(), INVITE_CONTEXT, &serde_json::to_vec(&typed).unwrap()).unwrap();
            assert_eq!(open_invitation(&served(&alice, project_id, sealed), &bob.opener, std::slice::from_ref(&alice.friend)), None, "{bad}");
        }
    }

    /// Backlog 25.64: a new invitation sends no clear tag; it seals the participant for the invitee
    /// and, for this account's devices, a copy bound to the project and the invitee (25.69 (b)).
    #[test]
    fn a_new_invitation_carries_no_clear_tag_and_a_copy_for_the_sender() {
        let (alice, bob) = (member("alice@x.io"), member("bob@x.io"));
        let (project_id, participant) = (Uuid::new_v4(), Uuid::new_v4());
        let sender = sender_of(&alice);
        let hybrid = box_for(&sender, project_id, &bob.friend, &generate_key(), Some(participant)).unwrap();
        let invitee = Invitee { friend: bob.friend.clone(), user_id: Some(3), participant: Some(participant) };
        let sent = invitation_for(&sender, project_id, &invitee, hybrid.clone());
        assert_eq!((sent.claim_tag, sent.user_id, sent.to_account_id), (None, Some(3), bob.opener.account_id));
        let copy = sent.sender_copy.clone().expect("a copy");
        assert_eq!(super::super::invite_participant::open_copy(&sender.master, project_id, bob.opener.account_id, &copy), Some(participant));
        let json = serde_json::to_value(&sent).unwrap();
        assert!(json.get("claimTag").is_none() && json.get("id").is_none(), "{json}");

        let unbound = invitation_for(&sender, project_id, &Invitee { participant: None, ..invitee }, hybrid);
        assert_eq!((unbound.claim_tag, unbound.sender_copy, unbound.user_id), (None, None, Some(3)), "a participant created before 3.4.0");
    }

    /// The box names its project, sender and recipient: re-served under another project, to another
    /// account or from another friend, it is refused.
    #[test]
    fn a_hybrid_invitation_for_another_project_sender_or_recipient_is_refused() {
        let (alice, bob) = (member("alice@x.io"), member("bob@x.io"));
        let project_id = Uuid::new_v4();
        let sealed = box_for(&sender_of(&alice), project_id, &bob.friend, &generate_key(), None).unwrap();

        let moved = served(&alice, Uuid::new_v4(), sealed.clone());
        assert_eq!(open_invitation(&moved, &bob.opener, std::slice::from_ref(&alice.friend)), None, "another project");

        let to_another = Opener { account_id: Uuid::new_v4(), ..bob.opener };
        let inv = served(&alice, project_id, sealed);
        assert_eq!(open_invitation(&inv, &to_another, std::slice::from_ref(&alice.friend)), None, "another recipient");

        let renamed = Friend { account_id: Uuid::new_v4(), ..alice.friend.clone() };
        assert_eq!(open_invitation(&inv, &bob.opener, &[renamed]), None, "the key under another account");
    }

    /// Decision b: a friend without an ML-KEM key gets no invitation at all, never a classical box.
    #[test]
    fn a_friend_without_a_kem_key_waits() {
        let (alice, bob) = (member("alice@x.io"), member("bob@x.io"));
        let (project_id, project_key) = (Uuid::new_v4(), generate_key());
        let no_kem = Friend { kem_public_key: None, ..bob.friend.clone() };
        assert_eq!(box_for(&sender_of(&alice), project_id, &no_kem, &project_key, None), Err(Unboxed::Waiting));
        let no_key = Friend { public_key: None, ..bob.friend };
        assert_eq!(box_for(&sender_of(&alice), project_id, &no_key, &project_key, None), Err(Unboxed::Failed));
    }

    /// Plan §5 c: the ML-KEM key is pinned like the X25519 one. A changed one is taken off and
    /// flagged, so nothing is boxed to the substitute.
    #[test]
    fn a_changed_kem_key_is_taken_off_and_nothing_is_boxed() {
        let (alice, bob) = (member("alice@x.io"), member("bob@x.io"));
        let mut state = LocalStorageState::default();
        assert!(pin_keys(&mut state, None, &mut [bob.friend.clone()]).is_empty());
        assert!(state.friend_kem_keys.contains_key(&bob.friend.account_id));

        let substitute = crate::hybrid::kem_public_key(&crate::hybrid::generate_kem_seed());
        let mut served = [Friend { kem_public_key: Some(substitute.clone()), ..bob.friend.clone() }];
        assert_eq!(pin_keys(&mut state, None, &mut served), vec![bob.friend.account_id]);
        assert_eq!(served[0].kem_public_key, None);
        assert!(box_for(&sender_of(&alice), Uuid::new_v4(), &served[0], &generate_key(), None).is_err());

        trust_key(&mut state, bob.friend.account_id, bob.friend.public_key.as_deref().unwrap(), Some(&substitute), None);
        let mut trusted = [Friend { kem_public_key: Some(substitute.clone()), ..bob.friend.clone() }];
        assert!(pin_keys(&mut state, None, &mut trusted).is_empty(), "pinned once the codes were compared");
    }

    #[test]
    fn an_invitation_with_both_forms_or_neither_never_opens() {
        let (alice, bob) = (member("alice@x.io"), member("bob@x.io"));
        let project_id = Uuid::new_v4();
        let hybrid = served(&alice, project_id, box_for(&sender_of(&alice), project_id, &bob.friend, &generate_key(), None).unwrap());
        let both = ProjectInvitation { key: Some(EncryptedPair { ct: "AA==".into(), iv: "AA==".into() }), ..hybrid.clone() };
        let neither = ProjectInvitation { hybrid: None, ..hybrid };

        assert_eq!(open_invitation(&both, &bob.opener, std::slice::from_ref(&alice.friend)), None);
        assert_eq!(open_invitation(&neither, &bob.opener, &[alice.friend]), None);
    }

    fn ready<T>(f: impl std::future::Future<Output = T>) -> T {
        let mut f = std::pin::pin!(f);
        match f.as_mut().poll(&mut std::task::Context::from_waker(std::task::Waker::noop())) {
            std::task::Poll::Ready(v) => v,
            std::task::Poll::Pending => panic!("the fake store never waits"),
        }
    }

    /// One device and the server's slot for its record, swapped only over the nonce the writer
    /// read, as `update_pins` does. `landing` is another device's write that lands just before
    /// this device's next one.
    #[derive(Default)]
    struct FakeStore {
        device: LocalStorageState,
        stored: Option<EncryptedPair>,
        landing: Option<Option<EncryptedPair>>,
        offline: bool,
        refuse: bool,
        alternating: Vec<Option<EncryptedPair>>,
        puts: usize,
        epochs: Vec<i32>,
        fetches: usize,
        session: Option<Option<Uuid>>,
        sessions_asked: usize,
    }

    impl PinStore for FakeStore {
        fn state(&self) -> LocalStorageState {
            self.device.clone()
        }

        fn update(&mut self, f: impl FnOnce(&mut LocalStorageState)) {
            f(&mut self.device)
        }

        async fn put(&mut self, pins: EncryptedPair, expected_iv: Option<String>, amk_epoch: i32, amk_account: Option<Uuid>) -> Result<(), ServerFnError> {
            self.puts += 1;
            self.epochs.push(amk_epoch);
            assert!(self.puts < 50, "a write loop with no bound");
            if self.offline {
                return Err(ServerFnError::new("offline"));
            }
            let session = self.session.unwrap_or_else(|| friend_pins::held_master(&self.device).map(|(account, _)| account));
            if amk_account.is_some_and(|named| Some(named) != session) {
                return Err(ServerFnError::ServerError { message: shared::errors::ACCOUNT_KEY_CHANGED.into(), code: 409, details: None });
            }
            let stale = || Err(ServerFnError::ServerError { message: shared::errors::FRIEND_PINS_STALE.into(), code: 409, details: None });
            if self.refuse {
                return stale();
            }
            if let Some(landed) = self.landing.take() {
                self.stored = landed;
            }
            if self.stored.as_ref().map(|p| &p.iv) != expected_iv.as_ref() {
                return stale();
            }
            self.stored = Some(pins);
            Ok(())
        }

        async fn fetch(&mut self) -> Result<Option<EncryptedPair>, ServerFnError> {
            self.fetches += 1;
            if !self.alternating.is_empty() {
                return Ok(self.alternating[self.fetches % self.alternating.len()].clone());
            }
            Ok(self.stored.clone())
        }

        async fn session(&mut self) -> Result<Option<Uuid>, ServerFnError> {
            self.sessions_asked += 1;
            Ok(self.session.unwrap_or_else(|| friend_pins::held_master(&self.device).map(|(account, _)| account)))
        }
    }

    /// What `pinned_view` does with a friends list served with the stored record.
    fn load_list(store: &mut FakeStore, account: Uuid, master: [u8; 32], friends: &[Friend]) -> Vec<Uuid> {
        let mut view = FriendsView { friends: friends.to_vec(), pins: store.stored.clone(), ..Default::default() };
        let changed = check_served(&mut store.device, Some((account, master)), &mut view);
        ready(write_pins(store, account, master, view.pins.clone()));
        changed
    }

    fn opened(store: &FakeStore, account: Uuid, master: &[u8; 32]) -> friend_pins::FriendPins {
        friend_pins::open(master, account, store.stored.as_ref()).unwrap()
    }

    /// Backlog 37.36: a friends list with nothing to change still reseals the record, under a
    /// fresh nonce and at the same length, so the server cannot tell a compared code or a Verified
    /// mark from a routine load.
    #[test]
    fn every_friends_list_rewrites_the_record_under_a_fresh_nonce() {
        let (account, master) = (Uuid::new_v4(), generate_key());
        let alice = friend(Some(generate_keypair().0));
        let mut phone = FakeStore { device: holding(account, &master), ..Default::default() };
        load_list(&mut phone, account, master, std::slice::from_ref(&alice));
        let first = phone.stored.clone().unwrap();
        assert_eq!(phone.puts, 1);

        assert!(load_list(&mut phone, account, master, std::slice::from_ref(&alice)).is_empty());
        let second = phone.stored.clone().unwrap();
        assert_eq!(phone.puts, 2, "written again with nothing to change");
        assert_ne!(second.iv, first.iv);
        assert_eq!(second.ct.len(), first.ct.len());
        assert_eq!(friend_pins::open(&master, account, Some(&first)), friend_pins::open(&master, account, Some(&second)));

        assert!(friend_pins::mark_verified(&mut phone.device, account, alice.account_id, true, Some(&friend_pins::Compared::X25519(friend_pins::key_hash(alice.public_key.as_ref().unwrap())))));
        load_list(&mut phone, account, master, std::slice::from_ref(&alice));
        assert_eq!(phone.stored.as_ref().unwrap().ct.len(), first.ct.len(), "a Verified mark reseals to the same length");
        assert!(phone.device.friend_pins[&account].pending.is_empty());
    }

    /// Backlog 0.1032: a record sealed under a master key the store replaced while the list loaded
    /// is not written; the next list writes it under the key held then.
    #[test]
    fn a_record_under_a_replaced_master_key_is_not_written() {
        let (account, replaced, current) = (Uuid::new_v4(), generate_key(), generate_key());
        let alice = friend(Some(generate_keypair().0));
        let mut device = holding(account, &replaced);
        device.remember_account_key(account, 2, crate::crypto::key_to_fragment(&current));
        let mut phone = FakeStore { device, ..Default::default() };
        load_list(&mut phone, account, replaced, std::slice::from_ref(&alice));
        assert_eq!((phone.puts, phone.stored.is_none()), (0, true));

        load_list(&mut phone, account, current, std::slice::from_ref(&alice));
        assert_eq!(phone.epochs, vec![2]);
        assert!(friend_pins::open(&current, account, phone.stored.as_ref()).is_some());
    }

    /// Backlog 0.1045: a tab whose cookie another tab moved to B, B's key not stored, is served B's
    /// friends list with no record yet. Once it follows B it holds no key of A, so nothing goes to
    /// B's slot sealed under A's key, which B's devices trust nothing from (0.1048).
    #[test]
    fn a_tab_whose_cookie_names_another_account_writes_no_record_under_the_first_key() {
        let (a, a_key, b, b_key) = (Uuid::new_v4(), generate_key(), Uuid::new_v4(), generate_key());
        let alice = friend(Some(generate_keypair().0));
        let mut tab = FakeStore { device: holding(a, &a_key), ..Default::default() };
        assert_eq!(crate::auth::account_key::follow(&mut tab.device, &Account { id: b, ..Default::default() }), None);
        if let Some((account, master)) = friend_pins::held_master(&tab.device) {
            load_list(&mut tab, account, master, std::slice::from_ref(&alice));
        }
        assert_eq!(tab.puts, 0, "nothing sent once it follows B");
        assert!(tab.stored.is_none() || friend_pins::open(&b_key, b, tab.stored.as_ref()).is_some(), "B's slot holds a record B cannot open");
    }

    /// Backlog 0.1048 (a): a record sealed under A's key already in B's slot counts as absent. B's
    /// devices take nothing from it, check served keys against the pins they opened before, and
    /// reseal their own over it, so B's pins sync again.
    #[test]
    fn a_record_the_held_key_cannot_open_counts_as_absent_and_is_resealed_over() {
        let (a, a_key, b, b_key) = (Uuid::new_v4(), generate_key(), Uuid::new_v4(), generate_key());
        let (alice, carol) = (friend(Some(generate_keypair().0)), friend(Some(generate_keypair().0)));
        let alice_hash = friend_pins::key_hash(alice.public_key.as_ref().unwrap());
        let mut phone = FakeStore { device: holding(b, &b_key), ..Default::default() };
        load_list(&mut phone, b, b_key, std::slice::from_ref(&alice));
        let seen_before = phone.device.friend_pins[&b].seen.clone();

        let forged = friend_pins::FriendPin { gen: 9, x25519: Some(friend_pins::key_hash(&generate_keypair().0)), ..Default::default() };
        let under_a = friend_pins::FriendPins { friends: [(alice.account_id, forged)].into(), ..Default::default() };
        let foreign = Some(friend_pins::seal(&a_key, a, &under_a).unwrap());
        phone.stored = foreign.clone();
        let puts = phone.puts;
        assert!(load_list(&mut phone, b, b_key, &[alice.clone(), carol.clone()]).is_empty());
        assert_eq!(phone.puts - puts, 1, "resealed over the record B cannot open");
        let record = opened(&phone, b, &b_key);
        assert_eq!(record.friends[&alice.account_id], seen_before[&alice.account_id], "B's own pin, not the one under A's key");
        assert_eq!(seen_before[&alice.account_id].x25519, Some(alice_hash));
        assert!(!record.friends.contains_key(&carol.account_id), "nothing queued from a list served with it");
        load_list(&mut phone, b, b_key, &[alice.clone(), carol.clone()]);
        assert!(opened(&phone, b, &b_key).friends[&carol.account_id].is_live(), "the next list syncs again");

        let mut laptop = holding(b, &b_key);
        laptop.friend_pins.insert(b, friend_pins::PinSync { seen: seen_before, ..Default::default() });
        let substituted = Friend { public_key: Some(generate_keypair().0), ..alice.clone() };
        let mut view = FriendsView { friends: vec![substituted], pins: foreign, ..Default::default() };
        assert_eq!(check_served(&mut laptop, Some((b, b_key)), &mut view), vec![alice.account_id], "the pins this device opened before still hold");
        assert_eq!(view.friends[0].public_key, None);
        assert!(!laptop.friend_keys.contains_key(&alice.account_id), "the served key is not pinned on first sight");
    }

    /// Backlogs 0.1047, 0.1048: a record the held key cannot open, or none, is written only while the
    /// session names the account that key is for, asked once per list. A tab another tab moved to B
    /// leaves B's record, or B's empty slot, as it is.
    #[test]
    fn a_record_that_does_not_open_or_is_absent_is_not_written_for_another_session() {
        let (a, a_key, b, b_key) = (Uuid::new_v4(), generate_key(), Uuid::new_v4(), generate_key());
        let alice = friend(Some(generate_keypair().0));
        let b_record = Some(friend_pins::seal(&b_key, b, &friend_pins::FriendPins::default()).unwrap());
        for (stored, session) in [(b_record.clone(), Some(b)), (b_record, None), (None, Some(b))] {
            let mut tab = FakeStore { device: holding(a, &a_key), stored: stored.clone(), session: Some(session), ..Default::default() };
            load_list(&mut tab, a, a_key, std::slice::from_ref(&alice));
            assert_eq!((tab.puts, &tab.stored, tab.sessions_asked), (0, &stored, 1), "B's slot kept, session {session:?}");
        }

        let junk = || Some(friend_pins::seal(&generate_key(), a, &friend_pins::FriendPins::default()).unwrap());
        let mut phone = FakeStore { device: holding(a, &a_key), stored: junk(), refuse: true, alternating: vec![junk(), junk()], ..Default::default() };
        load_list(&mut phone, a, a_key, std::slice::from_ref(&alice));
        assert_eq!((phone.puts, phone.sessions_asked), (PIN_WRITE_TRIES, 1), "records that keep moving and never open: the session asked once");
    }

    /// Backlogs 0.1047, 0.1050: B's slot holds a record sealed under A's key, which A's key opens, so
    /// no session is asked. The write names A, and the server, the session being B's, refuses it.
    #[test]
    fn a_record_written_for_another_session_is_refused_for_the_account_it_names() {
        let (a, a_key, b) = (Uuid::new_v4(), generate_key(), Uuid::new_v4());
        let alice = friend(Some(generate_keypair().0));
        let under_a = Some(friend_pins::seal(&a_key, a, &friend_pins::FriendPins::default()).unwrap());
        let mut tab = FakeStore { device: holding(a, &a_key), stored: under_a.clone(), session: Some(Some(b)), ..Default::default() };
        load_list(&mut tab, a, a_key, std::slice::from_ref(&alice));
        assert_eq!((tab.puts, tab.sessions_asked), (1, 0), "sent unasked, the record opening under A's key");
        assert_eq!(tab.stored, under_a, "B's slot kept as it was");

        let mut own = FakeStore { device: holding(a, &a_key), stored: under_a.clone(), session: Some(Some(a)), ..Default::default() };
        load_list(&mut own, a, a_key, std::slice::from_ref(&alice));
        assert_ne!(own.stored, under_a, "A's own session takes it");
    }

    /// Backlog 0.1047: a tab whose cookie another tab moved to B while the store still holds A's
    /// key (that sign-in stored none, or the store takes no write) sends a friend request under A's
    /// key at A's epoch, which B's may equal: nothing on the device stops it. It names A, so the
    /// server refuses it for B's session.
    #[test]
    fn a_friend_request_under_a_key_names_the_account_it_is_held_for() {
        let (a, a_key) = (Uuid::new_v4(), generate_key());
        let request = by_email(&holding(a, &a_key), " carol@x.io ", &a_key, false, "en".into()).unwrap();
        assert_eq!((request.email.as_str(), request.amk_epoch), ("carol@x.io", Some(0)), "the store holds A's key: it goes out");
        assert_eq!(serde_json::to_value(&request).unwrap()["amkAccount"], serde_json::json!(a));
        assert!(by_email(&holding(a, &generate_key()), "carol@x.io", &a_key, false, "en".into()).is_err(), "a key no longer held sends nothing");
    }

    /// Two devices load the list at once and the phone's "The code matches" lands first: the
    /// laptop's routine rewrite is refused on the nonce, merges what landed and writes again, and
    /// the phone's change stays in the record.
    #[test]
    fn a_rewrite_racing_a_change_from_another_device_keeps_the_change() {
        let (account, master) = (Uuid::new_v4(), generate_key());
        let alice = friend(Some(generate_keypair().0));
        let mut phone = FakeStore { device: holding(account, &master), ..Default::default() };
        load_list(&mut phone, account, master, std::slice::from_ref(&alice));
        let mut laptop = FakeStore { device: holding(account, &master), stored: phone.stored.clone(), ..Default::default() };
        load_list(&mut laptop, account, master, std::slice::from_ref(&alice));
        phone.stored = laptop.stored.clone();

        let new = generate_keypair().0;
        trust_key(&mut phone.device, alice.account_id, &new, None, None);
        let rotated = Friend { public_key: Some(new.clone()), ..alice.clone() };
        load_list(&mut phone, account, master, std::slice::from_ref(&rotated));
        let puts = laptop.puts;
        laptop.landing = Some(phone.stored.clone());

        load_list(&mut laptop, account, master, std::slice::from_ref(&alice));
        assert_eq!(laptop.puts - puts, 2, "refused once on the nonce, then written over what landed");
        let record = opened(&laptop, account, &master);
        assert_eq!(record.friends[&alice.account_id].x25519, Some(friend_pins::key_hash(&new)), "the phone's trust stays");
        assert_eq!(friend_pins::synced_pin(&laptop.device, account, alice.account_id).and_then(|p| p.x25519.clone()), Some(friend_pins::key_hash(&new)));
    }

    /// No write loop: offline, the rewrite is tried once and nothing is cleared; refused over the
    /// record it read, it waits for the next list; a record that does not open is written over once
    /// (backlog 0.1048).
    #[test]
    fn a_rewrite_that_fails_is_tried_once_and_a_record_that_does_not_open_is_written_over() {
        let (account, master) = (Uuid::new_v4(), generate_key());
        let alice = friend(Some(generate_keypair().0));
        let mut phone = FakeStore { device: holding(account, &master), ..Default::default() };
        load_list(&mut phone, account, master, std::slice::from_ref(&alice));
        let stored = phone.stored.clone();

        phone.offline = true;
        assert!(friend_pins::mark_verified(&mut phone.device, account, alice.account_id, true, Some(&friend_pins::Compared::X25519(friend_pins::key_hash(alice.public_key.as_ref().unwrap())))));
        load_list(&mut phone, account, master, std::slice::from_ref(&alice));
        assert_eq!((phone.puts, &phone.stored), (2, &stored));
        assert_eq!(phone.device.friend_pins[&account].pending.get(&alice.account_id), Some(&true), "still queued");

        phone.offline = false;
        phone.refuse = true;
        load_list(&mut phone, account, master, std::slice::from_ref(&alice));
        assert_eq!((phone.puts, &phone.stored), (3, &stored), "refused over the record it read: no second try");

        let mut locked = FakeStore { device: holding(account, &master), stored: Some(EncryptedPair { ct: "AAAA".into(), iv: "AAAA".into() }), ..Default::default() };
        load_list(&mut locked, account, master, std::slice::from_ref(&alice));
        assert_eq!(locked.puts, 1);
        assert!(friend_pins::open(&master, account, locked.stored.as_ref()).is_some());
    }

    /// Backlog 37.38: a replayed removal flags the friend for one friends list, whether or not the
    /// pin written back reaches the server.
    #[test]
    fn a_replayed_removal_flags_one_friends_list_even_offline() {
        let (account, master) = (Uuid::new_v4(), generate_key());
        let alice = friend(Some(generate_keypair().0));
        let mut phone = FakeStore { device: holding(account, &master), ..Default::default() };
        load_list(&mut phone, account, master, std::slice::from_ref(&alice));
        let gen = opened(&phone, account, &master).friends[&alice.account_id].gen;
        let removal = friend_pins::FriendPin { gen: gen + 5, ..Default::default() };
        phone.stored = Some(friend_pins::seal(&master, account, &friend_pins::FriendPins { friends: [(alice.account_id, removal)].into(), ..Default::default() }).unwrap());

        phone.offline = true;
        assert_eq!(load_list(&mut phone, account, master, std::slice::from_ref(&alice)), vec![alice.account_id]);
        assert!(load_list(&mut phone, account, master, std::slice::from_ref(&alice)).is_empty());
        phone.offline = false;
        assert!(load_list(&mut phone, account, master, std::slice::from_ref(&alice)).is_empty());
        assert!(opened(&phone, account, &master).friends[&alice.account_id].is_live(), "the pin is back in the record");
    }
    /// Backlog 37.39: a server alternating two old records refuses every write on the nonce and
    /// serves the other record each time; the rewrite stops after 3 tries, and the next friends list
    /// tries again.
    #[test]
    fn a_rewrite_refused_over_records_that_keep_moving_stops_after_3_tries() {
        let (account, master) = (Uuid::new_v4(), generate_key());
        let alice = friend(Some(generate_keypair().0));
        let old = || friend_pins::seal(&master, account, &friend_pins::FriendPins::default()).ok();
        let mut phone = FakeStore { device: holding(account, &master), stored: old(), refuse: true, alternating: vec![old(), old()], ..Default::default() };
        load_list(&mut phone, account, master, std::slice::from_ref(&alice));
        assert_eq!(phone.puts, 3);
        load_list(&mut phone, account, master, std::slice::from_ref(&alice));
        assert_eq!(phone.puts, 6, "the next list tries again");
    }
}
