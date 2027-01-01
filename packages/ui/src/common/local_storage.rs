use dioxus::prelude::{ReadableExt, Signal, WritableExt};
use serde::{Deserialize, Serialize};
use shared::{Expense, Payment, ProjectDto, User};
use uuid::Uuid;

use super::persist::{read_json_or, write_json};
use crate::crypto::key_from_fragment;

pub const LS_KEY: &str = "counted_local_storage";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct LocalStorageState {
    pub projects: Vec<LocalStorageProject>,
    #[serde(default)]
    pub onboarding_seen: bool,
    /// The user unticked "Also email them an invitation": the box starts unticked from then on.
    #[serde(default)]
    pub invite_mail_off: bool,
    /// Invisible to SSR like `onboarding_seen` - read it post-mount or hydration breaks.
    #[serde(default)]
    pub show_archived: bool,
    /// Signed out, the personal sheet sent the user to sign up or in: the projects page reopens it
    /// once, at the next sign-in on this device. Local only, never in a link or a mail. Left out
    /// while false, so a store that never used it writes what it wrote before (the frozen goldens).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub personal_after_sign_in: bool,
    /// Push permission was asked once for a device without an account (anonymous-reminders.md §3.7).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub push_asked: bool,
    /// The sheet that says where the old dock's tabs went (dock-places.md §3.7): `false` until it
    /// is closed, `true` from the start for a device that never had them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dock_notice_seen: Option<bool>,
    #[serde(default)]
    pub cached_projects_list: Option<Vec<ProjectDto>>,
    /// Base64url account key derived from the password at login. Persisted because `me()` restores
    /// the session from the cookie without the password, and reloads still decrypt the display name.
    #[serde(default)]
    pub account_key: Option<String>,
    /// Chosen UI language, or `None` to follow `Accept-Language`. Invisible to SSR like
    /// `onboarding_seen` - the *cookie* is what the server reads; this is the native store and the
    /// recovery path when the cookie is cleared. Applied post-mount, never on the first render.
    #[serde(default)]
    pub language: Option<String>,
    /// This device's copy of `Preferences.personal_project`, so the pure helpers that see only
    /// this state can tell the account's personal project without the account key.
    #[serde(default)]
    pub personal_project: Option<Uuid>,
    /// The account that named `personal_project`. `None` for one kept before owners were recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub personal_project_owner: Option<Uuid>,
    /// Accounts this device has opened a typed key wrap for. Untyped wraps are refused for them
    /// from then on, whatever the server serves (audit 2026-10-19 L1).
    #[serde(default)]
    pub typed_wrap_accounts: Vec<Uuid>,
    /// Each friend's public key as this device first saw it, base64url by account id. A keypair is
    /// written once, so a different key served later is a substitution (`friends_service::pin_keys`).
    #[serde(default)]
    pub friend_keys: std::collections::BTreeMap<Uuid, String>,
    /// Each friend's ML-KEM key as this device first saw it, pinned like `friend_keys`.
    #[serde(default)]
    pub friend_kem_keys: std::collections::BTreeMap<Uuid, String>,
    /// Each friend's account identity key as this device pinned it, SHA-256 base64url by account id
    /// (SPEC 9.2): the friend's encryption keys are taken only under its `keys_sig`.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub friend_identity_keys: std::collections::BTreeMap<Uuid, String>,
    /// The server reported the F2a floor once (`Account.f2a_floor`), never unset: from then the
    /// friend codes cover the identity keys (SPEC 9.2, 15.10 "Floors").
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub f2a_floor: bool,
    /// Per account, the synced friend pins as this device last merged them and what it has to
    /// write (`friends::friend_pins`).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub friend_pins: std::collections::BTreeMap<Uuid, crate::friends::friend_pins::PinSync>,
    /// Friendships and received requests the user accepted, compared or invited from here, until the
    /// next friends read marks them in the friend record (`friends::name_exchange`).
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub friends_vouched: std::collections::BTreeSet<Uuid>,
    /// When this device last put the user's name on each request they sent, in Unix milliseconds.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub names_asked: std::collections::BTreeMap<Uuid, i64>,
    /// The account `account_key` belongs to, and the master-key epoch it is. `None` for a key
    /// remembered before either was recorded: the session's account, at epoch 0.
    #[serde(default)]
    pub account_key_owner: Option<Uuid>,
    #[serde(default)]
    pub account_key_epoch: Option<i32>,
    /// The highest master-key epoch this device has opened, per account. A lower one served later
    /// is refused (docs/plans/key-lifecycle.md §3).
    #[serde(default)]
    pub amk_epoch_pins: std::collections::BTreeMap<Uuid, i32>,
    /// Per account, the own pin of its identity key (`auth::identity_key`, SPEC 15.8.1).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub identity_pins: std::collections::BTreeMap<Uuid, crate::auth::identity_key::IdentityPin>,
    /// Account keys a later sign-in replaced, by account, so another account signing in on a
    /// shared device never uses them. They open what a reset retired (plan §6.4).
    #[serde(default)]
    pub previous_account_keys: std::collections::BTreeMap<Uuid, Vec<PreviousAccountKey>>,
    /// `Account.membership_epoch` as of this device's last full push, per account. Until it
    /// matches, an absent membership means a reset retired it, not a leave elsewhere.
    #[serde(default)]
    pub membership_epochs: std::collections::BTreeMap<Uuid, i32>,
    /// Project creations sent whose outcome this device does not know yet (`project_create`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pending_creations: Vec<PendingCreation>,
    /// Key changes the server held back (SPEC 15.10.7 A1, A4), sent again by `held_writes`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub held_rotations: Vec<crate::held_writes::HeldRotation>,
    /// Accounts whose password changed while their key rotation waits (SPEC 7.5, A4): Security
    /// reads "Securing..." until it lands.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub securing: Vec<Uuid>,
    /// The public key served when "Securing..." was marked, per account (backlog 0.1055).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub securing_keys: std::collections::BTreeMap<Uuid, crate::held_writes::SecuringKey>,
    /// Accounts whose password change the server held back at epoch 0 (SPEC 7.5, A4, backlog 0.60):
    /// Password reads "Pending" while this run holds its secrets, "To redo" once they are gone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub password_held: Vec<Uuid>,
    /// Accounts whose recovery-key save the server held back (backlog 0.56): the Recovery key row
    /// reads "Pending" while this run holds the key, "To redo" once it is gone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recovery_held: Vec<Uuid>,
    /// Accounts the server served below this device's pin, and since when, in Unix seconds
    /// (`server_fault`, SPEC 15.10.7 A5).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub account_faults: std::collections::BTreeMap<Uuid, i64>,
    /// Per account, the recovery signing key's public half sealed under the master key
    /// (`auth::held_rpk`, SPEC 15.8.4).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub held_rpk: std::collections::BTreeMap<Uuid, shared::EncryptedPair>,
    /// The undelivered security notices served when this device last dismissed their banner
    /// (`auth::undelivered_notices`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dismissed_notices: Vec<shared::UndeliveredNotice>,
    /// The own categories this user counts together in the all-projects statistics.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub category_groups: crate::categories::groups::CategoryGroups,
}

/// A creation that may have landed: its id, its key as `encryption_key` holds one, the creator
/// secret of a creator without an account, the account it was sent under (`None` without one) and
/// when it was last sent, in Unix milliseconds. Kept in this store, as the project keys are.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PendingCreation {
    pub project_id: Uuid,
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub creator_secret: Option<String>,
    #[serde(default)]
    pub account: Option<Uuid>,
    #[serde(default)]
    pub sent_at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PreviousAccountKey {
    pub key: String,
    pub epoch: i32,
}

const PREVIOUS_KEYS_KEPT: usize = 3;

impl LocalStorageState {
    /// Sets the held account key, moving a different one this device held for the same account to
    /// [`Self::previous_account_keys`] rather than dropping it.
    pub fn remember_account_key(&mut self, account: Uuid, epoch: i32, key: String) {
        self.set_aside_account_key(Some(&key));
        if let Some(kept) = self.previous_account_keys.get_mut(&account) {
            kept.retain(|p| p.key != key);
        }
        self.account_key = Some(key);
        self.account_key_owner = Some(account);
        self.account_key_epoch = Some(epoch);
        let pin = self.amk_epoch_pins.entry(account).or_insert(epoch);
        *pin = (*pin).max(epoch);
    }

    /// Drops the held key into [`Self::previous_account_keys`]: a key the account no longer uses,
    /// which may still open what a reset retired.
    pub fn set_aside_account_key(&mut self, replaced_by: Option<&String>) {
        let (Some(old), Some(owner)) = (self.account_key.take(), self.account_key_owner) else { return };
        if Some(&old) == replaced_by {
            return;
        }
        let kept = self.previous_account_keys.entry(owner).or_default();
        kept.retain(|p| p.key != old);
        kept.push(PreviousAccountKey { key: old, epoch: self.account_key_epoch.unwrap_or(0) });
        if kept.len() > PREVIOUS_KEYS_KEPT {
            kept.remove(0);
        }
        self.account_key_epoch = None;
    }

    pub fn held_amk_epoch(&self) -> i32 {
        self.account_key_epoch.unwrap_or(0)
    }

    pub fn raw_wraps_ok(&self, account_id: Uuid) -> bool {
        !self.typed_wrap_accounts.contains(&account_id)
    }

    pub fn saw_typed_wrap(&mut self, account_id: Uuid) {
        if self.raw_wraps_ok(account_id) {
            self.typed_wrap_accounts.push(account_id);
        }
    }
}

/// What this device holds, for a page to draw before its sync answers. Read during the first render
/// in the apps, which do not hydrate; in an effect on the web, where the server render holds an
/// empty store and the first client render must match it.
pub fn use_device_cache<T: Default + 'static>(read: impl Fn() -> T + Copy + 'static) -> Signal<T> {
    const ON_FIRST_RENDER: bool = cfg!(any(target_os = "android", target_os = "ios"));
    let mut cached = dioxus::prelude::use_signal(|| if ON_FIRST_RENDER { read() } else { T::default() });
    dioxus::prelude::use_effect(move || {
        if !ON_FIRST_RENDER {
            cached.set(read());
        }
    });
    cached
}

/// False server-side (non-wasm, non-mobile native).
pub fn is_mobile() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|w| w.navigator().user_agent().ok())
            .map(|ua| {
                let ua = ua.to_lowercase();
                ua.contains("android")
                    || ua.contains("iphone")
                    || ua.contains("ipad")
                    || ua.contains("mobile")
            })
            .unwrap_or(false)
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    return true;
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    return false;
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct LocalStorageProject {
    pub project_id: Uuid,
    pub user_id: Option<i32>,
    /// Anonymous membership, set when this device joined without an account. Random and
    /// per-project: a reused id would let the server group a person's projects together. Only ever
    /// sent in a request body - never a URL, which nginx logs.
    #[serde(default)]
    pub anon_member_id: Option<Uuid>,
    /// Where moving `anon_member_id` off the ids copies from before the member hash hold stands
    /// (`member_rotation`, backlog 0.731). Absent in a store from before it: owed.
    #[serde(default, skip_serializing_if = "super::member_rotation::MemberRotation::is_owed")]
    pub member_rotation: super::member_rotation::MemberRotation,
    #[serde(default)]
    pub encryption_key: Option<String>,
    #[serde(default)]
    pub cached_project: Option<ProjectDto>,
    #[serde(default)]
    pub cached_users: Option<Vec<User>>,
    #[serde(default)]
    pub cached_expenses: Option<Vec<Expense>>,
    #[serde(default)]
    pub cached_payments: Option<Vec<Payment>>,
    /// The `data_version` the rows above were written at, sent back on the next open so the server
    /// can answer "unchanged". Absent means "no usable cache", which a truncated cache also
    /// reports - see [`set_project_cache`].
    #[serde(default)]
    pub cached_data_version: Option<i64>,
    /// The account whose `account_projects` row this entry was last seen in. What lets
    /// reconciliation tell "the account never had this" (push it) from "the account left it on
    /// another device" (forget it) - see `account_sync::left_elsewhere`. Keyed by account rather
    /// than a flag so a different account signing in here still inherits the list.
    #[serde(default)]
    pub synced_account: Option<Uuid>,
    /// This device has run `conversion::convert` on the project once: an account holder's devices
    /// convert every project they hold, not only those opened. Goes with that module.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub converted: bool,
    /// `encryption_key` has decrypted this project's row on this device, so no other key replaces
    /// it - see `membership::adoption`. Kept when the caches are dropped; reset with the key.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub key_opened: bool,
    /// The notice explaining that this project's balances changed with the gain rule was dismissed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub gain_rule_notice_seen: bool,
    /// The signed-in account administers this project, as its `account_projects` row last said.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub admin: bool,
    /// Keys this project had before a rotation, by the epoch they served
    /// (docs/plans/key-lifecycle.md §8.6). A switch moves the old key here before replacing it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub previous_keys: Vec<(i32, String)>,
    /// The key epoch this device last wrote its member key entry at, and a digest of the public
    /// keys that entry vouched for and of the project key's claim token
    /// (`rotation_flow::member_key_stamp`): the entry is written again when any changes, so a
    /// keypair rotation or a new project key does not leave a stale entry behind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub member_key_at: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub member_key_for: Option<String>,
    /// The longest `rotatedFrom` chain the held key has opened for this project: the key epoch as
    /// the ciphertext states it. A switch needs a longer one (`rotation::may_switch`). Reset with
    /// the key, like `key_opened`.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub chain_seen: usize,
    /// The key changed and this device found no way to the new one: its caches are gone, and the
    /// page says so until a new link or the account brings the key.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub key_rotated: bool,
    /// The creator secret (D9) of a project this device created signed out, base64. Device-only:
    /// never in a link or a synced payload. Dropped once the server settles it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub creator_secret: Option<String>,
    /// An import this device started and has not finished (docs/plans/json-import.md §3.5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub import_resume: Option<ImportResume>,
    /// The highest `key_epoch` the server served with a row the held key opened. Never lowered
    /// but by a replacement (`server_fault`, SPEC 15.10.7 A5).
    #[serde(default, skip_serializing_if = "is_zero_epoch")]
    pub key_epoch_pin: i32,
    /// The key changes this device made here, newest last, which a fork lists to redo.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub own_changes: Vec<crate::server_fault::Change>,
    /// The server served this project below the pin, since then, in Unix seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fault_since: Option<i64>,
    /// What the server lost of `own_changes`, offered once the project is replaced from a link.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub to_redo: Vec<crate::server_fault::Change>,
    /// Held key changes that landed, each owing its new-link sheet the next time the project opens.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub landed: Vec<crate::held_writes::Landed>,
    /// The claim tag secret this device wrote or first read, `b64url`, by the
    /// `rotation::rotated_from_hash` of the project key it was under (participant-tag.md §2.5).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub claim_secret_pins: std::collections::BTreeMap<String, String>,
    /// A key change's new claim tag secret this device drew, `b64url`, by the `rotated_from_hash` of
    /// the new key, held until a sync serves its hash (backlog 25.18 S5, 25.60 (d)).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub held_claim_secrets: std::collections::BTreeMap<String, String>,
    /// `projects.claim_secret_hash` as the last sync served it (backlog 25.30).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_secret_hash: Option<shared::claim_tag::Bytes32>,
    /// `rotation::rotated_from_hash` of the key held when `claim_secret_hash` was taken in: until it
    /// is the current key's, the hash may be an earlier key's (review of backlog 25.65 (d)).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_secret_hash_key: Option<String>,
    /// The claims list the last sync served, by tag (backlog 25.18 S3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cached_claims: Option<Vec<shared::ProjectClaim>>,
    /// The claim tag on this account's own row and who wrote it, as `AccountProject` last said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own_claim: Option<(shared::claim_tag::Bytes32, shared::claim_tag::ClaimTagBy)>,
    /// This device's reminder handle row here, while it has no account (anonymous-reminders.md §3.2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reminder_handle: Option<crate::projects::reminder_handles::HeldHandle>,
    /// The highest manifest this device accepted here, and the floor a newer writer's manifest left
    /// (SPEC 15.8.2, backlog 0.430): kept when the caches are dropped, gone only with the project or
    /// its replacement from a new link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manifest_pin: Option<crate::v2_manifest::Pin>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manifest_floor: Option<crate::v2_manifest::Pin>,
    /// A manifest neither accepted nor refused at the last read (`Wait` or `Window`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manifest_waiting: Option<crate::manifest_read::Waiting>,
    /// The manifest and `data_version` the cached expense rows were last compared at, with their
    /// digest (backlog 0.822 (c)): kept like the pins, and standing for the rows only while the cache
    /// still hashes to them, so a cache dropped or replaced leaves it naming nothing held.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rows_checked: Option<crate::manifest_rows::RowsChecked>,
}

/// Every id an import sends is drawn from `seed` (base64), so a resume sends the same ones and
/// the server keeps each row once. `digest` is the SHA-256 of the source, which a resume reads again.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImportResume {
    pub seed: String,
    pub digest: String,
    #[serde(default)]
    pub clipboard: bool,
    /// The Tricount link of a Tricount import, which a resume fetches again. Device-only, like the
    /// rest of the record: dropped with it once the import ends.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tricount: Option<String>,
}

/// How many expenses are cached per project. **Web is the only target with a ceiling.**
///
/// localStorage is a hard ~5 MB per origin charged in UTF-16 units, so ASCII JSON costs two bytes
/// per character: a 2000-expense project is ~2.8 MB of JSON, ~5.6 MB of quota - over the wall, and
/// unraisable (IndexedDB/Cache/OPFS have a different quota, unreachable from here). So the web
/// cache is bounded by construction: 300 expenses and their payments is ~450 KB and cannot grow
/// with the project. Native writes a plain file, no quota, caches everything.
#[cfg(target_arch = "wasm32")]
const MAX_CACHED_EXPENSES: usize = 300;
#[cfg(not(target_arch = "wasm32"))]
const MAX_CACHED_EXPENSES: usize = usize::MAX;

/// Whether this device's cache holds a project of `expenses` rows whole, with its version claim.
pub(crate) fn cache_holds(expenses: usize) -> bool {
    #[cfg(target_arch = "wasm32")]
    return expenses <= MAX_CACHED_EXPENSES;
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = expenses;
        true
    }
}

/// Only the tests need the resolved path; the read/write pair goes through `persist` by key.
#[cfg(all(test, not(target_arch = "wasm32")))]
fn storage_file() -> std::path::PathBuf {
    super::persist::file_for(LS_KEY)
}

pub fn read_from_ls() -> LocalStorageState {
    read_json_or(LS_KEY, salvage)
}

/// A store with one unreadable row held every project key hostage. Field by field, then project by
/// project, what does not read goes and the rest stays.
fn salvage(raw: serde_json::Value) -> Option<serde_json::Value> {
    let serde_json::Value::Object(mut raw) = raw else { return None };
    let projects = raw.remove("projects");
    let mut left = readable_fields(raw, LocalStorageState::default())?;
    let projects = projects.as_ref().and_then(|p| p.as_array()).into_iter().flatten();
    let kept: Vec<_> = projects
        .filter_map(|p| readable_fields(p.as_object()?.clone(), LocalStorageProject::default()))
        .filter(|p| p["project_id"] != serde_json::json!(Uuid::nil()))
        .collect();
    left["projects"] = serde_json::Value::Array(kept);
    Some(left)
}

/// What [`read_from_ls`] keeps of a store that does not parse whole.
#[cfg(any(all(test, not(target_arch = "wasm32")), fuzzing))]
pub(crate) fn salvaged_ls(raw: &[u8]) -> Option<serde_json::Value> {
    let left = salvage(serde_json::from_slice(raw).ok()?)?;
    serde_json::to_value(serde_json::from_value::<LocalStorageState>(left).ok()?).ok()
}

fn readable_fields<T: Serialize + serde::de::DeserializeOwned>(
    raw: serde_json::Map<String, serde_json::Value>,
    empty: T,
) -> Option<serde_json::Value> {
    let empty = serde_json::to_value(empty).ok()?;
    let mut left = empty.clone();
    for (field, value) in raw {
        let mut alone = empty.clone();
        alone[&field] = value.clone();
        match serde_json::from_value::<T>(alone) {
            Ok(_) => left[&field] = value,
            Err(e) => dioxus::logger::tracing::error!("counted: a store field was dropped, {field}: {e}"),
        }
    }
    Some(left)
}

/// The projects whose key is in a copy set aside and not on this device. A copy may have been
/// planted, so a row gives back its key and who this device was in the project, nothing else: no pin,
/// no flag, no account key, and never over a key held here.
pub fn set_aside_projects(state: &LocalStorageState) -> Vec<LocalStorageProject> {
    let mut held: std::collections::HashSet<Uuid> =
        state.projects.iter().filter(|p| key_of(p).is_some() || p.key_rotated).map(|p| p.project_id).collect();
    set_aside_rows()
        .into_iter()
        .filter(|p| held.insert(p.project_id))
        .map(|p| LocalStorageProject {
            project_id: p.project_id,
            encryption_key: p.encryption_key,
            user_id: p.user_id,
            anon_member_id: p.anon_member_id,
            creator_secret: p.creator_secret,
            ..Default::default()
        })
        .collect()
}

fn set_aside_rows() -> Vec<LocalStorageProject> {
    super::persist::read_quarantine(LS_KEY)
        .iter()
        .filter_map(|raw| serde_json::from_value::<LocalStorageState>(salvage(serde_json::from_slice(raw).ok()?)?).ok())
        .flat_map(|old| old.projects)
        .filter(|p| key_of(p).is_some() && !p.key_rotated)
        .collect()
}

/// Puts [`set_aside_projects`] back. The copies go only once their keys are stored.
pub fn restore_set_aside() -> (LocalStorageState, bool) {
    let (state, landed) = write_or_refuse(|state| {
        for back in set_aside_projects(state) {
            match state.projects.iter_mut().find(|p| p.project_id == back.project_id) {
                Some(keyless) => {
                    keyless.encryption_key = back.encryption_key;
                    keyless.key_opened = false;
                    keyless.user_id = keyless.user_id.or(back.user_id);
                    keyless.anon_member_id = keyless.anon_member_id.or(back.anon_member_id);
                    keyless.creator_secret = keyless.creator_secret.take().or(back.creator_secret);
                }
                None => state.projects.push(back),
            }
        }
    });
    if landed {
        remove_quarantined_ls();
    }
    (state, landed)
}

/// A copy whose every project is held here has nothing left to give back; kept, it would offer the
/// ones the person leaves from now on.
pub fn drop_spent_set_aside(state: &LocalStorageState) {
    let rows = set_aside_rows();
    if !rows.is_empty() && rows.iter().all(|row| state.projects.iter().any(|p| p.project_id == row.project_id && key_of(p).is_some())) {
        remove_quarantined_ls();
    }
}

pub fn remove_quarantined_ls() {
    super::persist::remove_quarantine(LS_KEY);
}

/// True when everything but the caches reached storage.
///
/// There is no bound across projects, so enough of them at the per-project ceiling fill the web
/// quota, and a failed write used to lose whatever it carried - a newly joined project's key
/// lived in memory only and was gone on reload. The retry drops every cached row: keys, user ids
/// and anonymous memberships are a few hundred bytes a project, and the caches refill on the next
/// sync.
pub fn write_to_ls(state: &LocalStorageState) -> bool {
    if !over_test_quota(state) && write_json(LS_KEY, "local storage", state) {
        return true;
    }
    if !super::persist::writable() {
        return false;
    }
    let mut lean = state.clone();
    drop_caches(&mut lean);
    write_json(LS_KEY, "local storage without caches", &lean)
}

#[cfg(test)]
thread_local! {
    /// A quota that holds the store without its caches and no more, as a full web quota does.
    pub(crate) static QUOTA_WITHOUT_CACHES: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
fn over_test_quota(state: &LocalStorageState) -> bool {
    QUOTA_WITHOUT_CACHES.with(|quota| quota.get()) && {
        let mut lean = state.clone();
        drop_caches(&mut lean);
        lean != *state
    }
}

#[cfg(not(test))]
fn over_test_quota(_: &LocalStorageState) -> bool {
    false
}

/// Frees what the server can give back, so a write that hit the quota can be tried once more
/// (SPEC §15.9.5 Q2c).
pub fn free_caches() {
    let mut state = read_from_ls();
    drop_caches(&mut state);
    write_json(LS_KEY, "local storage without caches", &state);
}

fn drop_caches(state: &mut LocalStorageState) {
    state.cached_projects_list = None;
    for p in &mut state.projects {
        p.cached_project = None;
        p.cached_users = None;
        p.cached_expenses = None;
        p.cached_payments = None;
        p.cached_data_version = None;
    }
}

/// Only reachable when even the caches-free store did not fit, or storage is gone altogether.
pub(crate) fn report_unsaved() {
    use crate::common::Flash;
    if let Some(mut flash) = dioxus::prelude::try_consume_context::<Signal<Option<Flash>>>() {
        flash.set(Some(Flash::err(crate::tid!("error-storage-full"))));
    }
}

/// Every store mutation goes through here.
///
/// The base is `read_from_ls()`, never the `Signal`: the signal is seeded once at mount
/// (`app_contexts::use_app_contexts`) and never re-read, so any writer that serialised it back to
/// disk overwrote whatever another writer had put there since. That is how project keys and
/// `anon_member_id`s went missing - `use_project_store` wrote a key resolved from a share link to
/// disk alone, and the next signal-based write erased it.
pub fn update_ls(mut ls_ctx: Signal<LocalStorageState>, f: impl FnOnce(&mut LocalStorageState)) {
    let mut state = read_from_ls();
    f(&mut state);
    if !write_to_ls(&state) {
        report_unsaved();
    }
    ls_ctx.set(state);
}

/// [`update_ls`], but writes nothing when the mutation changed nothing.
///
/// Only for the hot paths: serialising the store and notifying every `ls_ctx` reader is expensive
/// at scale, and an unchanged revisit is the common case. `peek` on purpose - subscribing here
/// would re-run the caller's effect on its own write.
pub fn update_ls_if_changed(
    mut ls_ctx: Signal<LocalStorageState>,
    f: impl FnOnce(&mut LocalStorageState),
) {
    let mut state = read_from_ls();
    f(&mut state);
    if state != *ls_ctx.peek() {
        if !write_to_ls(&state) {
            report_unsaved();
        }
        ls_ctx.set(state);
    }
}

/// `f` applied to the stored state, and whether its write landed: for the write of a raised pin
/// (SPEC 15.10.7 "When a pin is written"), after which a caller takes nothing the pin guards when
/// it did not. Unchanged, nothing is written.
pub fn write_or_refuse(f: impl FnOnce(&mut LocalStorageState)) -> (LocalStorageState, bool) {
    let stored = read_from_ls();
    let mut state = stored.clone();
    f(&mut state);
    let landed = state == stored || write_to_ls(&state);
    (state, landed)
}

/// The entry for `project_id`, inserted with defaults if this device has never seen it.
fn entry_mut(state: &mut LocalStorageState, project_id: Uuid) -> &mut LocalStorageProject {
    if let Some(i) = state.projects.iter().position(|p| p.project_id == project_id) {
        return &mut state.projects[i];
    }
    state.projects.push(LocalStorageProject { project_id, ..Default::default() });
    state.projects.last_mut().expect("just pushed")
}

/// Upsert a project entry. Does not overwrite an existing user_id with None.
pub fn upsert_project(state: &mut LocalStorageState, project_id: Uuid, user_id: Option<i32>) {
    let entry = entry_mut(state, project_id);
    if user_id.is_some() {
        entry.user_id = user_id;
    }
}

/// Forget which participant this device is. The one thing [`upsert_project`] deliberately cannot
/// do, and the only way to reopen the "who am I?" picker: `ExpensesPage` shows it exactly when the
/// stored `user_id` is `None`.
///
/// Called when the server refuses a claim because another account holds that participant. Nothing
/// else is touched - the key, the cache and the anonymous membership all stay.
pub fn clear_user_id(state: &mut LocalStorageState, project_id: Uuid) {
    if let Some(entry) = state.projects.iter_mut().find(|p| p.project_id == project_id) {
        entry.user_id = None;
    }
}

/// Record the anonymous membership the server accepted for this device. Creates the entry if absent.
pub fn set_anon_member_id(state: &mut LocalStorageState, project_id: Uuid, member_id: Uuid) {
    entry_mut(state, project_id).anon_member_id = Some(member_id);
}

/// Drops the entry (encryption key included) and its row in the cached list. Without it a stale
/// entry survives and re-adding the share link resurrects a dangling id.
pub fn remove_project(state: &mut LocalStorageState, project_id: Uuid) {
    state.projects.retain(|p| p.project_id != project_id);
    if let Some(ref mut list) = state.cached_projects_list {
        list.retain(|p| p.id != project_id);
    }
}

/// Records that `account_id`'s `account_projects` row for each of these projects exists - at the
/// time of writing. Only touches entries this device holds; it never creates one.
pub fn mark_synced(state: &mut LocalStorageState, project_ids: &[Uuid], account_id: Uuid) {
    for entry in state.projects.iter_mut().filter(|p| project_ids.contains(&p.project_id)) {
        entry.synced_account = Some(account_id);
    }
}

pub fn mark_converted(state: &mut LocalStorageState, project_id: Uuid) {
    if let Some(entry) = state.projects.iter_mut().find(|p| p.project_id == project_id) {
        entry.converted = true;
    }
}

pub fn mark_gain_rule_notice_seen(state: &mut LocalStorageState, project_id: Uuid) {
    if let Some(entry) = state.projects.iter_mut().find(|p| p.project_id == project_id) {
        entry.gain_rule_notice_seen = true;
    }
}

fn is_zero_epoch(n: &i32) -> bool {
    *n == 0
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// Store the base64url-encoded encryption key for a project. Creates the entry if absent.
pub fn upsert_project_key(state: &mut LocalStorageState, project_id: Uuid, key: String) {
    let entry = entry_mut(state, project_id);
    if entry.encryption_key.as_ref() != Some(&key) {
        entry.key_opened = false;
        entry.chain_seen = 0;
    }
    entry.encryption_key = Some(key);
}

/// Sets `key_opened` once the held key decrypts `project`, keeps the longest chain it has
/// opened, and pins the row's claim tag secret if none is pinned for that key and the stored hash,
/// if any, is its (backlog 25.30). No-op if the project entry does not exist.
pub fn mark_key_opened(state: &mut LocalStorageState, project_id: Uuid, project: &ProjectDto) {
    let Some(entry) = state.projects.iter_mut().find(|p| p.project_id == project_id) else { return };
    let Some(key) = key_of(entry) else { return };
    if let Ok(payload) = crate::crypto::decrypt_json::<shared::ProjectPayload>(&key, &project.payload) {
        entry.key_opened = true;
        entry.chain_seen = entry.chain_seen.max(crate::rotation::chain_len(&key, project));
        let stored = entry.claim_secret_hash;
        if let Some(secret) = payload.claim_tag_secret().filter(|s| stored.is_none_or(|h| h.0 == shared::claim_tag::claim_secret_hash(s))) {
            adopt_claim_secret(entry, &key, &secret);
        }
    }
}

pub fn claim_secret_pin(entry: &LocalStorageProject, key: &[u8; 32]) -> Option<[u8; 32]> {
    use base64::Engine as _;
    let pinned = entry.claim_secret_pins.get(&crate::rotation::rotated_from_hash(key))?;
    base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(pinned).ok()?.try_into().ok()
}

/// A secret this device did not write is pinned only where none is: a later one under the same
/// key is another key holder's replacement, which the pin exists to refuse (backlog 25.30).
fn adopt_claim_secret(entry: &mut LocalStorageProject, key: &[u8; 32], secret: &[u8; 32]) {
    use base64::Engine as _;
    entry
        .claim_secret_pins
        .entry(crate::rotation::rotated_from_hash(key))
        .or_insert_with(|| base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(secret));
}

/// The secret a key change of this device holds under `key` until a sync serves its hash.
pub fn held_claim_secret(entry: &LocalStorageProject, key: &[u8; 32]) -> Option<[u8; 32]> {
    use base64::Engine as _;
    let held = entry.held_claim_secrets.get(&crate::rotation::rotated_from_hash(key))?;
    base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(held).ok()?.try_into().ok()
}

/// The stored claim secret hash, taken in under the key the device holds now.
pub fn take_claim_secret_hash(entry: &mut LocalStorageProject, hash: Option<shared::claim_tag::Bytes32>) {
    entry.claim_secret_hash = hash;
    entry.claim_secret_hash_key = key_of(entry).map(|key| crate::rotation::rotated_from_hash(&key));
}

/// A key change's new secret, held under the new `key` until a sync serves its hash.
pub fn hold_claim_secret(state: &mut LocalStorageState, project_id: Uuid, key: &[u8; 32], secret: &[u8; 32]) {
    use base64::Engine as _;
    let Some(entry) = state.projects.iter_mut().find(|p| p.project_id == project_id) else { return };
    entry.held_claim_secrets.insert(crate::rotation::rotated_from_hash(key), base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(secret));
}

/// At a sync serving `served` under `key`: the secret held for that key becomes its pin when
/// `served` is its hash, and is dropped when another hash is served.
pub fn settle_held_claim_secret(entry: &mut LocalStorageProject, key: &[u8; 32], served: Option<shared::claim_tag::Bytes32>) {
    use base64::Engine as _;
    let id = crate::rotation::rotated_from_hash(key);
    let (Some(served), Some(held)) = (served, entry.held_claim_secrets.get(&id)) else { return };
    let held: Option<[u8; 32]> = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(held).ok().and_then(|b| b.try_into().ok());
    if let Some(secret) = held.filter(|s| shared::claim_tag::claim_secret_hash(s) == served.0) {
        entry.claim_secret_pins.insert(id.clone(), base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(secret));
    }
    entry.held_claim_secrets.remove(&id);
}

/// The secret of a project this device just created under `key`, or the one the payload writer
/// ended on: the one it wrote or, refused stale, the one another device wrote first.
pub fn pin_claim_secret(state: &mut LocalStorageState, project_id: Uuid, key: &[u8; 32], secret: &[u8; 32], created: bool) {
    let Some(entry) = state.projects.iter_mut().find(|p| p.project_id == project_id) else { return };
    if created {
        entry.claim_secret_pins.remove(&crate::rotation::rotated_from_hash(key));
    }
    adopt_claim_secret(entry, key, secret);
}

/// The project row this device last saw, from its own entry or the projects list.
pub fn cached_project_row(state: &LocalStorageState, project_id: Uuid) -> Option<&ProjectDto> {
    state
        .projects
        .iter()
        .find(|p| p.project_id == project_id)
        .and_then(|p| p.cached_project.as_ref())
        .or_else(|| state.cached_projects_list.as_ref()?.iter().find(|d| d.id == project_id))
}

/// The decoded per-project encryption key held on this device, if any.
pub fn key_of(entry: &LocalStorageProject) -> Option<[u8; 32]> {
    entry.encryption_key.as_ref().and_then(|k| key_from_fragment(k).ok())
}

/// Whether this device's own read of the project showed a manifest whose MAC holds (SPEC 15.9.5
/// Q4): it keeps a manifest pin or a floor for it (backlog 0.430). No v2 marker is read before F2b.
pub fn reads_newer_format(state: &LocalStorageState, project: Uuid) -> bool {
    state.projects.iter().any(|p| p.project_id == project && manifested(p))
}

/// The `manifested` of the claim tag secret's readers and writer (SPEC 15.2.1, backlog 0.395): this
/// device keeps a manifest pin or floor for the project, never a served answer alone.
pub fn manifested(entry: &LocalStorageProject) -> bool {
    entry.manifest_pin.is_some() || entry.manifest_floor.is_some()
}

pub fn previous_keys_of(entry: &LocalStorageProject) -> Vec<[u8; 32]> {
    entry.previous_keys.iter().filter_map(|(_, k)| key_from_fragment(k).ok()).collect()
}

/// Same, looked up by id. Prefer [`key_of`] when the caller already holds a `read_from_ls()`
/// result - this reads the whole store again.
pub fn project_key(project_id: Uuid) -> Option<[u8; 32]> {
    read_from_ls().projects.iter().find(|p| p.project_id == project_id).and_then(key_of)
}

/// Cache the last-fetched projects list (used for cold-start offline rendering).
pub fn set_cached_projects_list(state: &mut LocalStorageState, list: Vec<ProjectDto>) {
    state.cached_projects_list = Some(list);
}

/// The most recent `max` expenses and their payments. Recency is by id - `expenses.id` is a
/// `SERIAL`, so a higher id is later whatever the user-supplied date says. `None` on truncation,
/// which is how the caller knows the cache no longer covers the whole project.
fn most_recent(
    expenses: Vec<Expense>,
    payments: Vec<Payment>,
    max: usize,
) -> (Vec<Expense>, Vec<Payment>, bool) {
    if expenses.len() <= max {
        return (expenses, payments, true);
    }
    let mut kept = expenses;
    kept.sort_by_key(|e| std::cmp::Reverse(e.id));
    kept.truncate(max);
    let ids: std::collections::HashSet<i32> = kept.iter().map(|e| e.id).collect();
    let payments = payments.into_iter().filter(|p| ids.contains(&p.expense_id)).collect();
    (kept, payments, false)
}

/// No-op if the project entry does not exist.
///
/// `data_version` is the client's claim to hold the whole project, stored only when true: callers
/// pass `None` for patched or cached rows, and truncation drops it here. A false claim gets
/// "unchanged" back forever and never receives the missing rows.
///
/// A held project the cached list lacks is added to it: one made or joined since the list last
/// synced would be missing from an offline start.
pub fn set_project_cache(
    state: &mut LocalStorageState,
    project_id: Uuid,
    project: ProjectDto,
    users: Vec<User>,
    expenses: Vec<Expense>,
    payments: Vec<Payment>,
    data_version: Option<i64>,
) {
    cache_project_within(state, project_id, project, users, expenses, payments, data_version, MAX_CACHED_EXPENSES);
}

#[allow(clippy::too_many_arguments)]
fn cache_project_within(
    state: &mut LocalStorageState,
    project_id: Uuid,
    project: ProjectDto,
    users: Vec<User>,
    expenses: Vec<Expense>,
    payments: Vec<Payment>,
    data_version: Option<i64>,
    max: usize,
) {
    let (expenses, payments, complete) = most_recent(expenses, payments, max);

    if let Some(e) = state.projects.iter_mut().find(|p| p.project_id == project_id) {
        e.cached_project = Some(project.clone());
        e.cached_users = Some(users);
        e.cached_expenses = Some(expenses);
        e.cached_payments = Some(payments);
        e.cached_data_version = data_version.filter(|_| complete);
        let list = state.cached_projects_list.get_or_insert_with(Vec::new);
        if !list.iter().any(|p| p.id == project_id) {
            list.insert(0, project);
        }
    }
}

/// Up to 2 uppercase initials (first + last word); a single-word name yields one.
pub fn initials(name: &str) -> String {
    let mut parts = name.split_whitespace();
    match (parts.next(), parts.next()) {
        (Some(first), Some(last)) => format!(
            "{}{}",
            first.chars().next().unwrap_or_default().to_uppercase(),
            last.chars().next().unwrap_or_default().to_uppercase()
        ),
        (Some(first), None) => first
            .chars()
            .next()
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_default(),
        _ => "?".to_string(),
    }
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_arch = "wasm32"))]
    use shared::time::DateTime;
    use super::*;

    // What survives a full store is exactly what cannot be fetched again.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn an_unreadable_row_does_not_take_the_keys_with_it() {
        use crate::common::test_fixtures::with_data_dir;
        let (id, other) = (Uuid::from_u128(1), Uuid::from_u128(2));
        with_data_dir("salvage", |dir| {
            let raw = serde_json::json!({
                "projects": [
                    { "project_id": id, "user_id": 3, "encryption_key": "k1", "cached_users": [{ "from": "a later version" }] },
                    { "project_id": other, "user_id": null, "encryption_key": "k2" },
                    { "project_id": "not an id", "encryption_key": "k3" },
                ],
                "account_key": "a",
                "cached_projects_list": [{ "from": "a later version" }],
            });
            std::fs::write(storage_file(), raw.to_string()).unwrap();
            let read = read_from_ls();
            let keys: Vec<_> = read.projects.iter().map(|p| (p.project_id, p.encryption_key.as_deref())).collect();
            assert_eq!(keys, [(id, Some("k1")), (other, Some("k2"))]);
            assert_eq!((read.projects[0].user_id, &read.projects[0].cached_users), (Some(3), &None));
            assert_eq!((read.account_key.as_deref(), &read.cached_projects_list), (Some("a"), &None));
            assert_eq!(read_from_ls(), read, "written back at once");
            assert_eq!(std::fs::read(dir.join(format!("{LS_KEY}.json.corrupt"))).unwrap(), raw.to_string().into_bytes());
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_copy_set_aside_gives_back_only_the_projects_missing_here() {
        use crate::common::test_fixtures::with_data_dir;
        let (held, missing, keyless, locked) = (Uuid::from_u128(1), Uuid::from_u128(2), Uuid::from_u128(3), Uuid::from_u128(4));
        let key = |tag: u8| crate::crypto::key_to_fragment(&[tag; 32]);
        with_data_dir("set_aside", |dir| {
            let aside = dir.join(format!("{LS_KEY}.json.corrupt"));
            assert!(set_aside_projects(&LocalStorageState::default()).is_empty(), "no copy");
            let old = serde_json::json!({
                "projects": [
                    { "project_id": held, "user_id": 9, "encryption_key": key(9) },
                    { "project_id": missing, "user_id": 3, "encryption_key": key(2), "cached_users": [{ "from": "a later version" }],
                      "key_opened": true, "fault_since": 5, "key_epoch_pin": 9 },
                    { "project_id": missing, "user_id": 4, "encryption_key": key(4) },
                    { "project_id": keyless, "user_id": 1 },
                    { "project_id": locked, "user_id": 6, "encryption_key": key(6) },
                ],
                "account_key": "planted",
                "language": "de",
            });
            std::fs::write(&aside, old.to_string()).unwrap();
            let now = LocalStorageState {
                projects: vec![
                    LocalStorageProject { project_id: held, user_id: Some(1), encryption_key: Some(key(1)), ..Default::default() },
                    LocalStorageProject { project_id: locked, admin: true, ..Default::default() },
                ],
                ..Default::default()
            };
            assert!(write_to_ls(&now));
            drop_spent_set_aside(&now);
            assert!(aside.exists(), "it still holds projects missing here");
            let (state, landed) = restore_set_aside();
            assert!(landed && !aside.exists(), "the copy goes once its projects are stored");
            let rows: Vec<_> = state.projects.iter().map(|p| (p.project_id, p.user_id, p.encryption_key.clone())).collect();
            assert_eq!(rows, [(held, Some(1), Some(key(1))), (locked, Some(6), Some(key(6))), (missing, Some(3), Some(key(2)))]);
            let back = &state.projects[2];
            assert_eq!((back.key_opened, back.fault_since, back.key_epoch_pin), (false, None, 0), "no flag nor pin of a file that may be planted");
            assert!(state.projects[1].admin);
            assert_eq!((&state.account_key, &state.language), (&None, &None), "nothing else is taken from it");
            assert_eq!(read_from_ls(), state);

            std::fs::write(&aside, serde_json::json!({ "projects": [{ "project_id": held, "user_id": 9, "encryption_key": key(9) }] }).to_string()).unwrap();
            drop_spent_set_aside(&state);
            assert!(!aside.exists(), "a project left later is not offered back");
        });
    }

    #[test]
    fn dropping_caches_keeps_keys_and_memberships() {
        let id = Uuid::new_v4();
        let mut state = LocalStorageState {
            projects: vec![LocalStorageProject {
                project_id: id,
                user_id: Some(3),
                anon_member_id: Some(Uuid::nil()),
                encryption_key: Some("key".into()),
                cached_expenses: Some(vec![]),
                cached_payments: Some(vec![]),
                cached_users: Some(vec![]),
                cached_data_version: Some(7),
                key_opened: true,
                ..Default::default()
            }],
            cached_projects_list: Some(vec![]),
            ..Default::default()
        };
        drop_caches(&mut state);
        assert_eq!(
            state.projects[0],
            LocalStorageProject {
                project_id: id,
                user_id: Some(3),
                anon_member_id: Some(Uuid::nil()),
                encryption_key: Some("key".into()),
                key_opened: true,
                ..Default::default()
            }
        );
        assert!(state.cached_projects_list.is_none());
    }

    /// SPEC 15.10.7 "When a pin is written": a write that must shed data sheds the cached rows and
    /// keeps the pins (backlog 0.430).
    #[test]
    fn dropping_caches_keeps_the_manifest_pin_and_floor() {
        let pin = crate::v2_manifest::Pin { epoch: 2, mepoch: 3, mac: [4; 32], ext: vec![] };
        let floor = crate::v2_manifest::Pin { epoch: 2, mepoch: 5, mac: [6; 32], ext: vec![0, 4, 2, 0, 0, 0, 0] };
        let mut state = LocalStorageState {
            projects: vec![LocalStorageProject {
                project_id: Uuid::new_v4(),
                cached_expenses: Some(vec![]),
                manifest_pin: Some(pin.clone()),
                manifest_floor: Some(floor.clone()),
                ..Default::default()
            }],
            ..Default::default()
        };
        drop_caches(&mut state);
        assert_eq!((state.projects[0].manifest_pin.clone(), state.projects[0].manifest_floor.clone()), (Some(pin), Some(floor)));
        assert!(state.projects[0].cached_expenses.is_none());
    }

    /// I12, SPEC §15.9.5 Q5: the replay reseals a queued entry from the project's previous keys, so
    /// no writer of a project's record may drop them while the device holds the project.
    #[test]
    fn every_writer_of_a_project_keeps_its_previous_keys() {
        let id = Uuid::new_v4();
        let previous = vec![(0, "k0".to_string()), (1, "k1".to_string())];
        let fresh = || LocalStorageState {
            projects: vec![LocalStorageProject {
                project_id: id,
                encryption_key: Some("k2".into()),
                previous_keys: previous.clone(),
                claim_secret_pins: [("h".to_string(), "s".to_string())].into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let row = ProjectDto { id, ..crate::common::test_fixtures::make_project(&[7; 32], id, "Trip", "EUR") };
        type Writer = Box<dyn Fn(&mut LocalStorageState)>;
        let writers: Vec<(&str, Writer)> = vec![
            ("upsert_project", Box::new(move |s| upsert_project(s, id, Some(4)))),
            ("upsert_project_key, same key", Box::new(move |s| upsert_project_key(s, id, "k2".into()))),
            ("upsert_project_key, another key", Box::new(move |s| upsert_project_key(s, id, "k3".into()))),
            ("set_anon_member_id", Box::new(move |s| set_anon_member_id(s, id, Uuid::nil()))),
            ("clear_user_id", Box::new(move |s| clear_user_id(s, id))),
            ("mark_synced", Box::new(move |s| mark_synced(s, &[id], Uuid::nil()))),
            ("mark_converted", Box::new(move |s| mark_converted(s, id))),
            ("mark_key_opened", Box::new(move |s| mark_key_opened(s, id, &row))),
            ("set_project_cache", Box::new(move |s| set_project_cache(s, id, ProjectDto { id, ..crate::common::test_fixtures::make_project(&[7; 32], id, "Trip", "EUR") }, vec![], vec![], vec![], Some(1)))),
            ("set_cached_projects_list", Box::new(|s| set_cached_projects_list(s, vec![]))),
            ("drop_caches", Box::new(drop_caches)),
            ("mark_rotated", Box::new(move |s| crate::rotation_flow::mark_rotated(s, id))),
            ("a round trip through JSON", Box::new(|s| *s = serde_json::from_str(&serde_json::to_string(s).unwrap()).unwrap())),
        ];
        for (name, writer) in writers {
            let mut state = fresh();
            writer(&mut state);
            assert_eq!(state.projects[0].previous_keys, previous, "{name}");
            assert_eq!(state.projects[0].claim_secret_pins.len(), 1, "{name}: the claim secret pins too");
        }
    }

    #[test]
    fn a_key_is_marked_opened_by_its_own_project_only_and_reset_with_a_new_key() {
        use crate::crypto::{encrypt_json, generate_key, key_to_fragment};
        let id = Uuid::new_v4();
        let (good, other) = (generate_key(), generate_key());
        let row = |key: &[u8; 32]| ProjectDto { chain: None,
            id,
            payload: encrypt_json(
                key,
                &shared::ProjectPayload { name: "Trip".into(), currency: "EUR".into(), description: None, status: None, extra: Default::default() },
            )
            .unwrap(),
            status: shared::ProjectStatus::Ongoing,
            created_at: Default::default(),
            has_admin: false,
            key_lifecycle: false,
            key_epoch: 0,
            has_creator_proof: false,
            read_only: false,
            rev: None,
        };
        let mut state = LocalStorageState::default();
        upsert_project_key(&mut state, id, key_to_fragment(&good));

        mark_key_opened(&mut state, id, &row(&other));
        assert!(!state.projects[0].key_opened);
        mark_key_opened(&mut state, id, &row(&good));
        assert!(state.projects[0].key_opened);

        upsert_project_key(&mut state, id, key_to_fragment(&good));
        assert!(state.projects[0].key_opened, "the same key keeps its proof");
        upsert_project_key(&mut state, id, key_to_fragment(&other));
        assert!(!state.projects[0].key_opened);
    }

    /// Backlog 25.30: the first secret read under a key is pinned for that key and a later one
    /// leaves it; another key pins its own, and the old key's pin stays for a row served under it.
    #[test]
    fn the_first_claim_tag_secret_opened_under_a_key_is_pinned_for_that_key() {
        use crate::crypto::{encrypt_padded_json, key_to_fragment};
        let id = Uuid::new_v4();
        let (k1, k2) = ([1; 32], [2; 32]);
        let row = |key: &[u8; 32], secret: Option<[u8; 32]>| {
            let mut payload = shared::ProjectPayload { name: "Trip".into(), currency: "EUR".into(), description: None, status: None, extra: Default::default() };
            payload.take_claim_tag_secret(secret);
            if secret.is_none() {
                payload.extra.remove(shared::CLAIM_TAG_SECRET);
            }
            ProjectDto { payload: encrypt_padded_json(key, &payload).unwrap(), ..crate::common::test_fixtures::make_project(key, id, "Trip", "EUR") }
        };
        let mut state = LocalStorageState::default();
        upsert_project_key(&mut state, id, key_to_fragment(&k1));
        let pin = |state: &LocalStorageState, key| claim_secret_pin(&state.projects[0], key);

        mark_key_opened(&mut state, id, &row(&k1, None));
        assert_eq!(pin(&state, &k1), None, "a row without one pins nothing");
        mark_key_opened(&mut state, id, &row(&k1, Some([0xa; 32])));
        assert_eq!(pin(&state, &k1), Some([0xa; 32]));
        mark_key_opened(&mut state, id, &row(&k1, Some([0xb; 32])));
        assert_eq!(pin(&state, &k1), Some([0xa; 32]), "a replaced secret is not adopted");
        mark_key_opened(&mut state, id, &row(&k2, Some([0xc; 32])));
        assert_eq!(pin(&state, &k2), None, "a row the held key does not open");

        upsert_project_key(&mut state, id, key_to_fragment(&k2));
        mark_key_opened(&mut state, id, &row(&k2, Some([0xc; 32])));
        assert_eq!((pin(&state, &k1), pin(&state, &k2)), (Some([0xa; 32]), Some([0xc; 32])));

        pin_claim_secret(&mut state, id, &k2, &[0xd; 32], false);
        assert_eq!(pin(&state, &k2), Some([0xc; 32]), "the writer's adoption keeps a pin");
        pin_claim_secret(&mut state, id, &k2, &[0xd; 32], true);
        assert_eq!(pin(&state, &k2), Some([0xd; 32]), "a creation pins what it sealed");

        let back: LocalStorageState = serde_json::from_str(&serde_json::to_string(&state).unwrap()).unwrap();
        assert_eq!((pin(&back, &k1), pin(&back, &k2)), (Some([0xa; 32]), Some([0xd; 32])));

        let k3 = [3; 32];
        upsert_project_key(&mut state, id, key_to_fragment(&k3));
        state.projects[0].claim_secret_hash = Some(shared::claim_tag::Bytes32(shared::claim_tag::claim_secret_hash(&[0xe; 32])));
        mark_key_opened(&mut state, id, &row(&k3, Some([0xf; 32])));
        assert_eq!(pin(&state, &k3), None, "a secret the stored hash refuses is never pinned (25.30)");
        mark_key_opened(&mut state, id, &row(&k3, Some([0xe; 32])));
        assert_eq!(pin(&state, &k3), Some([0xe; 32]));
        let stored: LocalStorageProject = serde_json::from_str(r#"{"project_id":"00000000-0000-4000-8000-000000000001","user_id":null}"#).unwrap();
        assert!(stored.claim_secret_pins.is_empty());
        assert!(!serde_json::to_string(&stored).unwrap().contains("claim_secret_pins"), "an entry without a pin writes what it wrote before");
    }

    #[cfg(not(target_arch = "wasm32"))]
    mod native {
        use super::*;
        use shared::{EncryptedPair, ProjectStatus};

        // with_data_dir takes the process-wide env_lock - offline_queue and export set the same
        // COUNTED_DATA_DIR, so a module-local lock would not keep them apart.
        use crate::common::env_lock;
        use crate::common::test_fixtures::with_data_dir;

        #[test]
        fn logout_removes_the_quarantined_copy() {
            with_data_dir("quarantine", |dir| {
                std::fs::write(storage_file(), "{not json").unwrap();
                let _ = read_from_ls();
                let quarantine = dir.join("counted_local_storage.json.corrupt");
                assert!(quarantine.exists());
                remove_quarantined_ls();
                assert!(!quarantine.exists());
            });
        }

        fn make_project_dto(id: Uuid) -> ProjectDto {
            ProjectDto { chain: None,
                id,
                payload: EncryptedPair { ct: "ct".into(), iv: "iv".into() },
                status: ProjectStatus::Ongoing,
                created_at: DateTime::EPOCH,
                has_admin: false,
                key_lifecycle: false,
                key_epoch: 0,
                has_creator_proof: false,
                read_only: false,
                rev: None,
            }
        }

        // The bound is what keeps the web cache away from localStorage's ~5 MB wall however large
        // the project gets. It is `most_recent` that has to be right, not the quota.

        fn ex(id: i32) -> Expense {
            Expense { chain: None,
                id,
                author_id: Some(1),
                project_id: Uuid::nil(),
                created_at: DateTime::EPOCH,
                payload: EncryptedPair { ct: "ct".into(), iv: "iv".into() },
                eid: None,
                rev: None,
            }
        }

        fn pm(id: i32, expense_id: i32) -> Payment {
            Payment {
                id,
                expense_id,
                user_id: 1,
                payload: EncryptedPair { ct: "ct".into(), iv: "iv".into() },
                created_at: DateTime::EPOCH,
            }
        }

        #[test]
        fn a_project_under_the_bound_is_cached_whole_and_stays_complete() {
            let expenses: Vec<Expense> = (1..=10).map(ex).collect();
            let payments: Vec<Payment> = (1..=10).map(|i| pm(i, i)).collect();
            let (e, p, complete) = most_recent(expenses, payments, 300);
            assert_eq!(e.len(), 10);
            assert_eq!(p.len(), 10);
            assert!(complete, "nothing was dropped, so the version may be claimed");
        }

        #[test]
        fn over_the_bound_only_the_newest_survive() {
            let expenses: Vec<Expense> = (1..=500).map(ex).collect();
            let payments: Vec<Payment> = (1..=500).map(|i| pm(i, i)).collect();
            let (e, _p, complete) = most_recent(expenses, payments, 300);

            assert_eq!(e.len(), 300);
            assert!(!complete, "a truncated cache must not claim to be the whole project");
            assert_eq!(e.first().unwrap().id, 500, "newest first");
            assert_eq!(e.last().unwrap().id, 201);
            assert!(e.iter().all(|x| x.id > 200));
        }

        /// A payment whose expense was dropped would be an orphan: it would still count toward the
        /// balances while the row it belongs to is invisible.
        #[test]
        fn payments_of_dropped_expenses_go_with_them() {
            let expenses: Vec<Expense> = (1..=500).map(ex).collect();
            let payments: Vec<Payment> =
                (1..=500).flat_map(|i| [pm(i * 2, i), pm(i * 2 + 1, i)]).collect();
            let (e, p, _) = most_recent(expenses, payments, 300);

            let kept: std::collections::HashSet<i32> = e.iter().map(|x| x.id).collect();
            assert_eq!(p.len(), 600, "two payments per surviving expense");
            assert!(p.iter().all(|x| kept.contains(&x.expense_id)), "no orphaned payments");
        }

        /// Exactly at the bound is not truncation - the off-by-one here would silently disable the
        /// version check for every project of exactly that size.
        #[test]
        fn exactly_at_the_bound_is_still_complete() {
            let expenses: Vec<Expense> = (1..=300).map(ex).collect();
            let (e, _, complete) = most_recent(expenses, vec![], 300);
            assert_eq!(e.len(), 300);
            assert!(complete);
        }

        // `cached_data_version` is a claim: "this device holds every row as of version N". The
        // server takes it at its word and answers "unchanged", sending nothing. Storing it when it
        // is not true is the one failure here that persists across restarts.

        fn entry(state: &LocalStorageState, id: Uuid) -> &LocalStorageProject {
            state.projects.iter().find(|p| p.project_id == id).unwrap()
        }

        fn state_with(id: Uuid) -> LocalStorageState {
            let mut s = LocalStorageState::default();
            upsert_project(&mut s, id, Some(1));
            s
        }

        #[test]
        fn a_complete_cache_claims_its_version() {
            let id = Uuid::from_u128(9);
            let mut s = state_with(id);
            set_project_cache(&mut s, id, make_project_dto(id), vec![], vec![ex(1)], vec![], Some(7));
            assert_eq!(entry(&s, id).cached_data_version, Some(7));
        }

        #[test]
        fn a_held_project_the_cached_list_lacks_is_added_to_it_once() {
            let ids = |s: &LocalStorageState| s.cached_projects_list.as_ref().map(|l| l.iter().map(|p| p.id).collect::<Vec<_>>());
            let (listed, made) = (Uuid::from_u128(8), Uuid::from_u128(9));

            let mut s = state_with(made);
            set_project_cache(&mut s, made, make_project_dto(made), vec![], vec![], vec![], Some(1));
            assert_eq!(ids(&s), Some(vec![made]), "no list was ever synced");

            let mut s = state_with(made);
            set_cached_projects_list(&mut s, vec![make_project_dto(listed)]);
            set_project_cache(&mut s, made, make_project_dto(made), vec![], vec![], vec![], Some(1));
            set_project_cache(&mut s, made, make_project_dto(made), vec![], vec![], vec![], Some(2));
            assert_eq!(ids(&s), Some(vec![made, listed]), "made since the list last synced");

            let mut s = LocalStorageState::default();
            set_project_cache(&mut s, made, make_project_dto(made), vec![], vec![], vec![], Some(1));
            assert_eq!(ids(&s), None, "a project this device does not hold");
        }

        /// Rows carrying a local patch match no server version. Claiming the pre-patch one would
        /// have the server answer "unchanged" and this device would never see its own write again.
        #[test]
        fn rows_with_no_version_claim_none() {
            let id = Uuid::from_u128(9);
            let mut s = state_with(id);
            set_project_cache(&mut s, id, make_project_dto(id), vec![], vec![ex(1)], vec![], None);
            assert_eq!(entry(&s, id).cached_data_version, None);
            assert!(entry(&s, id).cached_expenses.is_some(), "the rows are still cached");
        }

        /// The web bound and the version claim interact: a truncated cache is not the whole project,
        /// so it must withdraw the claim even though the server did give it a version.
        #[test]
        fn a_truncated_cache_withdraws_the_claim() {
            let id = Uuid::from_u128(9);
            let mut s = state_with(id);
            let expenses: Vec<Expense> = (1..=4).map(ex).collect();
            cache_project_within(&mut s, id, make_project_dto(id), vec![], expenses, vec![], Some(7), 3);
            assert_eq!(entry(&s, id).cached_data_version, None);
            assert_eq!(entry(&s, id).cached_expenses.as_ref().unwrap().len(), 3);
        }

        /// Native has no quota, so it caches whole projects and keeps the claim.
        #[cfg(not(target_arch = "wasm32"))]
        #[test]
        fn native_caches_everything_and_keeps_the_claim() {
            let id = Uuid::from_u128(9);
            let mut s = state_with(id);
            let expenses: Vec<Expense> = (1..=5_000).map(ex).collect();
            set_project_cache(&mut s, id, make_project_dto(id), vec![], expenses, vec![], Some(7));
            assert_eq!(entry(&s, id).cached_expenses.as_ref().unwrap().len(), 5_000);
            assert_eq!(entry(&s, id).cached_data_version, Some(7));
        }

        /// The regression that lost project keys.
        ///
        /// `ls_ctx` is seeded once at mount and never re-read, so a writer that serialised the
        /// signal back to disk overwrote whatever another writer had put there since. The key
        /// resolved from a share link was written to disk alone (`use_project_store`), and the
        /// account-projects sync - which runs on every projects-page load while signed in - then
        /// wrote its stale snapshot over it.
        ///
        /// A `VirtualDom` because `update_ls` takes a `Signal`, which needs a runtime to exist.
        #[test]
        fn update_ls_does_not_clobber_a_write_made_behind_the_signal() {
            use dioxus::prelude::*;

            let project = Uuid::parse_str("11111111-2222-3333-4444-555555555555").unwrap();

            let survived = with_data_dir("clobber", |_| {
                #[component]
                fn Harness(project: Uuid, out: std::rc::Rc<std::cell::Cell<bool>>) -> Element {
                    let ls_ctx = use_context_provider(|| Signal::new(read_from_ls()));

                    // Another code path persists a key straight to disk. The signal, captured at
                    // mount, knows nothing about it.
                    let mut on_disk = read_from_ls();
                    upsert_project_key(&mut on_disk, project, "AAAA".to_string());
                    write_to_ls(&on_disk);

                    // Now an unrelated mutation goes through the store, as the account sync does.
                    update_ls(ls_ctx, |state| state.onboarding_seen = true);

                    let after = read_from_ls();
                    out.set(
                        after.onboarding_seen
                            && after
                                .projects
                                .iter()
                                .any(|p| p.project_id == project
                                    && p.encryption_key.as_deref() == Some("AAAA")),
                    );
                    rsx! {}
                }

                write_to_ls(&LocalStorageState::default());
                let out = std::rc::Rc::new(std::cell::Cell::new(false));
                let mut dom = VirtualDom::new_with_props(
                    Harness,
                    HarnessProps { project, out: out.clone() },
                );
                dom.rebuild_in_place();
                out.get()
            });

            assert!(survived, "the key written behind the signal must survive an unrelated write");
        }

        #[test]
        fn test_storage_file_prefers_counted_data_dir() {
            let (path, dir) = with_data_dir("dir_a", |dir| (storage_file(), dir.to_path_buf()));
            assert_eq!(path, dir.join("counted_local_storage.json"));
        }

        #[test]
        fn test_storage_file_falls_back_to_home() {
            let _guard = env_lock();
            std::env::remove_var("COUNTED_DATA_DIR");
            let tmp = std::env::temp_dir().join("counted_test_dir_b");
            std::env::set_var("HOME", tmp.to_str().unwrap());
            let path = storage_file();
            assert_eq!(path, tmp.join("counted_local_storage.json"));
        }

        #[test]
        fn test_native_write_read_roundtrip() {
            let id = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440000").unwrap();
            let loaded = with_data_dir("rw", |_| {
                let state = LocalStorageState {
                    projects: vec![LocalStorageProject {
                        project_id: id,
                        user_id: Some(7),
                        ..Default::default()
                    }],
                    onboarding_seen: true,
                    ..Default::default()
                };
                write_to_ls(&state);
                read_from_ls()
            });

            assert_eq!(loaded.projects.len(), 1);
            assert_eq!(loaded.projects[0].project_id, id);
            assert_eq!(loaded.projects[0].user_id, Some(7));
            assert!(loaded.onboarding_seen);
        }

        #[test]
        fn test_write_creates_missing_dir() {
            // Robustness: write_to_ls must create missing parent dirs (fresh install,
            // data dir not yet created). Without create_dir_all the write silently fails.
            // Points COUNTED_DATA_DIR at a nested path that does not exist yet, so it cannot
            // use with_data_dir (which creates the dir up front).
            let _guard = env_lock();
            let base = std::env::temp_dir().join(format!("counted_missing_dir_test_{}", std::process::id()));
            std::fs::remove_dir_all(&base).ok();
            let nested = base.join("a").join("b");
            std::env::set_var("COUNTED_DATA_DIR", nested.to_str().unwrap());

            let state = LocalStorageState { onboarding_seen: true, ..Default::default() };
            write_to_ls(&state);
            let loaded = read_from_ls();
            let file_exists = nested.join("counted_local_storage.json").exists();

            std::env::remove_var("COUNTED_DATA_DIR");
            std::fs::remove_dir_all(&base).ok();

            assert!(file_exists, "write_to_ls should create missing parent dirs");
            assert!(loaded.onboarding_seen);
        }

        #[test]
        fn test_write_atomic_no_tmp_left() {
            // Robustness: atomic write (tmp + rename) must not leave a .json.tmp behind.
            let (tmp_left, loaded) = with_data_dir("atomic", |dir| {
                let state = LocalStorageState { onboarding_seen: true, ..Default::default() };
                write_to_ls(&state);
                (dir.join("counted_local_storage.json.tmp").exists(), read_from_ls())
            });

            assert!(!tmp_left, "temp file must not remain after atomic write");
            assert!(loaded.onboarding_seen);
        }

        #[test]
        fn test_set_cached_projects_list_roundtrip() {
            let project_id = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440001").unwrap();
            let loaded = with_data_dir("cache_list", |_| {
                let mut state = LocalStorageState::default();
                set_cached_projects_list(&mut state, vec![make_project_dto(project_id)]);
                write_to_ls(&state);
                read_from_ls()
            });

            let cached = loaded.cached_projects_list.unwrap();
            assert_eq!(cached.len(), 1);
            assert_eq!(cached[0].id, project_id);
        }

        #[test]
        fn test_set_project_cache_roundtrip() {
            let project_id = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440002").unwrap();
            let loaded = with_data_dir("cache_project", |_| {
                let mut state = LocalStorageState::default();
                upsert_project(&mut state, project_id, None);
                let dto = make_project_dto(project_id);
                set_project_cache(&mut state, project_id, dto, vec![], vec![], vec![], Some(0));
                write_to_ls(&state);
                read_from_ls()
            });

            let entry = loaded.projects.iter().find(|p| p.project_id == project_id).unwrap();
            assert!(entry.cached_project.is_some());
            assert_eq!(entry.cached_project.as_ref().unwrap().id, project_id);
            assert!(entry.cached_users.as_ref().unwrap().is_empty());
        }

        #[test]
        fn test_remove_project_drops_entry_and_cached_row() {
            // The bug this fixes: after deleting a project the entry survived, so re-opening the
            // share link re-registered a dangling id and the detail page hit a missing row.
            let id_a = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440009").unwrap();
            let id_b = Uuid::parse_str("550e8400-e29b-41d4-a716-44665544000a").unwrap();

            let mut state = LocalStorageState::default();
            upsert_project(&mut state, id_a, None);
            upsert_project_key(&mut state, id_a, "key-a".into());
            upsert_project(&mut state, id_b, None);
            set_cached_projects_list(
                &mut state,
                vec![make_project_dto(id_a), make_project_dto(id_b)],
            );

            remove_project(&mut state, id_a);

            assert!(state.projects.iter().all(|p| p.project_id != id_a));
            assert!(state.projects.iter().any(|p| p.project_id == id_b));
            let list = state.cached_projects_list.as_ref().unwrap();
            assert_eq!(list.len(), 1);
            assert_eq!(list[0].id, id_b);
        }

        #[test]
        fn test_remove_project_is_noop_for_unknown_id() {
            let mut state = LocalStorageState::default();
            let known = Uuid::parse_str("550e8400-e29b-41d4-a716-44665544000b").unwrap();
            let unknown = Uuid::parse_str("550e8400-e29b-41d4-a716-44665544000c").unwrap();
            upsert_project(&mut state, known, None);

            remove_project(&mut state, unknown);

            assert_eq!(state.projects.len(), 1);
        }

        #[test]
        fn test_set_anon_member_id_creates_entry_and_is_scoped_per_project() {
            let a = Uuid::parse_str("550e8400-e29b-41d4-a716-44665544000d").unwrap();
            let b = Uuid::parse_str("550e8400-e29b-41d4-a716-44665544000e").unwrap();
            let member_a = Uuid::new_v4();
            let member_b = Uuid::new_v4();

            let mut state = LocalStorageState::default();
            set_anon_member_id(&mut state, a, member_a);
            set_anon_member_id(&mut state, b, member_b);

            let by = |id: Uuid| {
                state.projects.iter().find(|p| p.project_id == id).unwrap().anon_member_id
            };
            assert_eq!(by(a), Some(member_a));
            assert_eq!(by(b), Some(member_b));
            assert_ne!(by(a), by(b));
        }

        #[test]
        fn test_anon_member_id_defaults_none_for_pre_existing_entries() {
            // Entries written before the field existed must read as "never joined anonymously":
            // a fabricated id would be one the server never recorded, so leaving would delete
            // nothing and the project could never be cleaned up.
            let json = r#"{"projects":[{"project_id":"550e8400-e29b-41d4-a716-44665544000f","user_id":3,"encryption_key":"k"}],"onboarding_seen":true}"#;
            let state: LocalStorageState = serde_json::from_str(json).unwrap();
            assert!(state.projects[0].anon_member_id.is_none());
        }

        #[test]
        fn test_set_project_cache_noop_if_no_entry() {
            let project_id = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440003").unwrap();
            let mut state = LocalStorageState::default();
            set_project_cache(
                &mut state,
                project_id,
                make_project_dto(project_id),
                vec![],
                vec![],
                vec![],
                Some(0),
            );
            assert!(state.projects.is_empty());
        }

        #[test]
        fn test_old_json_without_cache_fields_deserialises() {
            let json = r#"{"projects":[{"project_id":"550e8400-e29b-41d4-a716-446655440004","user_id":null}],"onboarding_seen":false}"#;
            let state: LocalStorageState = serde_json::from_str(json).unwrap();
            assert_eq!(state.projects.len(), 1);
            assert!(state.projects[0].cached_project.is_none());
            assert!(state.cached_projects_list.is_none());
            assert!(state.account_key.is_none());
        }

        #[test]
        fn test_account_key_survives_write_read_cycle() {
            let loaded = with_data_dir("account_key", |_| {
                let mut state = read_from_ls();
                state.account_key = Some("dGVzdC1rZXk".to_string());
                write_to_ls(&state);
                read_from_ls()
            });

            assert_eq!(loaded.account_key.as_deref(), Some("dGVzdC1rZXk"));
        }

        // The fix for the reactive loop: reading state via read_from_ls() instead of the ls_ctx
        // signal breaks the reactive dependency chain. These tests verify that repeated
        // read_from_ls() → mutate → write_to_ls() cycles are stable and idempotent.

        #[test]
        fn test_projects_page_cache_write_via_read_from_ls_is_idempotent() {
            // Simulates what the projects_page resource does after the fix:
            // read_from_ls() → set_cached_projects_list → write_to_ls (no ls_ctx.set).
            // Running this 3 times must not corrupt data or grow the list.
            let id = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440005").unwrap();
            let loaded = with_data_dir("idempotent_list", |_| {
                let dto = make_project_dto(id);
                for _ in 0..3 {
                    let mut state = read_from_ls();
                    set_cached_projects_list(&mut state, vec![dto.clone()]);
                    write_to_ls(&state);
                }
                read_from_ls()
            });

            let list = loaded.cached_projects_list.unwrap();
            assert_eq!(list.len(), 1);
            assert_eq!(list[0].id, id);
        }

        #[test]
        fn test_project_detail_cache_write_via_read_from_ls_preserves_other_projects() {
            // Simulates the expenses_page use_effect after the fix:
            // read_from_ls() → set_project_cache → write_to_ls → ls_ctx.set.
            // Verifies that writing cache for project A does not erase project B's data.
            let id_a = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440006").unwrap();
            let id_b = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440007").unwrap();

            let loaded = with_data_dir("preserve_other", |_| {
                // Both projects are in localStorage (e.g. from account_projects sync)
                let mut initial = LocalStorageState::default();
                upsert_project(&mut initial, id_a, None);
                upsert_project(&mut initial, id_b, None);
                write_to_ls(&initial);

                // Project A's detail page loads: writes cache for A via read_from_ls.
                // Twice, simulating a reactive re-run - it must be idempotent.
                for _ in 0..2 {
                    let mut state = read_from_ls();
                    set_project_cache(
                        &mut state,
                        id_a,
                        make_project_dto(id_a),
                        vec![],
                        vec![],
                        vec![],
                        Some(0),
                    );
                    write_to_ls(&state);
                }
                read_from_ls()
            });

            // A has cache, B still exists and is untouched
            let a = loaded.projects.iter().find(|p| p.project_id == id_a).unwrap();
            let b = loaded.projects.iter().find(|p| p.project_id == id_b).unwrap();
            assert!(a.cached_project.is_some());
            assert!(b.cached_project.is_none());
        }

        #[test]
        fn test_cached_projects_list_visible_to_next_read_from_ls() {
            // After the fix, the projects_page resource writes cache only to disk (no signal update).
            // This test verifies that a subsequent cold-start read_from_ls() sees the cached data,
            // which is the whole point of the cache.
            let id = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440008").unwrap();
            let cold_state = with_data_dir("cold_start", |_| {
                // Session 1: resource succeeds, writes cache to disk
                let mut state = read_from_ls();
                set_cached_projects_list(&mut state, vec![make_project_dto(id)]);
                write_to_ls(&state);

                // Session 2 (cold start): read_from_ls initialises ls_ctx
                read_from_ls()
            });

            assert!(cold_state.cached_projects_list.is_some());
            assert_eq!(cold_state.cached_projects_list.unwrap()[0].id, id);
        }
    }

    #[test]
    fn test_initials_two_words() {
        assert_eq!(initials("Jean Dupont"), "JD");
        assert_eq!(initials("alice bob"), "AB");
    }

    #[test]
    fn test_initials_single_word() {
        assert_eq!(initials("Jean"), "J");
        assert_eq!(initials("j"), "J");
    }

    #[test]
    fn test_initials_empty() {
        assert_eq!(initials(""), "?");
    }

    #[test]
    fn test_initials_ignores_extra_words() {
        // Only first and second word are used
        assert_eq!(initials("Jean Pierre Dupont"), "JP");
    }
}
