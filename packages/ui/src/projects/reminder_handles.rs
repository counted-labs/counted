//! A device without an account publishes, per project and only when that project opens, a handle
//! for its push token sealed under the project key; a sender reads the target tag's slots at the
//! press (docs/plans/anonymous-reminders.md §3).
use std::cell::{Cell, RefCell};

use api::reminders::reminders_controller::{delete_handle_slot, handle_slots, issue_reminder_handle, put_handle_slot};
use dioxus::{fullstack::Json, prelude::*};
use serde::{Deserialize, Serialize};
use shared::claim_tag::Bytes32;
use shared::reminder_handle::{hour_of, solve_pow, POW_BITS};
use shared::{DeleteHandleSlot, EncryptedPair, HandleRow, HandleSlot, IssueReminderHandle, ProjectTag, PushPlatform, PutHandleSlot, SentHandle};
use uuid::Uuid;

use crate::common::push::{parse_push_token, take_push_proof};
use crate::common::{key_of, native_push, read_from_ls, read_push_token, sleep, update_ls, LocalStorageState};
use crate::crypto::{decrypt_json, encrypt_padded_json_from};

const USE: &str = "reminder-handle";
const PROOF_POLL_MS: u32 = 1000;
const PROOF_POLL_ROUNDS: u32 = 30;
/// The largest base64 ciphertext whose decoded length fits `MAX_HANDLE_SLOT_LENGTH`: every slot is
/// padded to it, so its length tells no platform.
const SLOT_CT_B64: usize = shared::MAX_HANDLE_SLOT_LENGTH / 3 * 4;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
struct Slot {
    #[serde(rename = "use")]
    use_: String,
    project: Uuid,
    tag: Bytes32,
    id: Uuid,
    handle: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HeldHandle {
    pub id: Uuid,
    pub secret: Bytes32,
    pub tag: Bytes32,
    pub kid: u8,
    pub token_hash: String,
    pub key_hash: String,
}

impl HeldHandle {
    pub fn row(&self) -> HandleRow {
        HandleRow { id: self.id, secret: self.secret }
    }

    fn current(&self, want: &Wanted) -> bool {
        self.tag == want.tag && self.kid == want.kid && self.token_hash == want.token_hash && self.key_hash == want.key_hash
    }
}

struct Wanted {
    tag: Bytes32,
    kid: u8,
    token_hash: String,
    key_hash: String,
}

thread_local! {
    static BUSY: Cell<bool> = const { Cell::new(false) };
    static PROOF: RefCell<Option<(String, String, u64)>> = const { RefCell::new(None) };
}

fn digest_b64(bytes: &[u8]) -> String {
    use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
    use sha2::{Digest, Sha256};
    B64.encode(Sha256::digest(bytes))
}

fn now_hour() -> u64 {
    hour_of(shared::time::DateTime::now_utc().unix_secs())
}

pub fn seal_slot(key: &[u8; 32], project: Uuid, tag: Bytes32, id: Uuid, handle: &str) -> Result<EncryptedPair, String> {
    encrypt_padded_json_from(key, &Slot { use_: USE.into(), project, tag, id, handle: handle.into() }, 256, SLOT_CT_B64)
}

/// The handles of `tag` a sender may hand the server: a slot naming another project, tag or row,
/// or another use, is not one.
pub fn open_slots(key: &[u8; 32], project: Uuid, tag: Bytes32, slots: &[HandleSlot]) -> Vec<SentHandle> {
    slots
        .iter()
        .filter_map(|s| {
            let opened = decrypt_json::<Slot>(key, &s.slot).ok()?;
            (opened.use_ == USE && opened.project == project && opened.tag == tag && opened.id == s.id).then_some(SentHandle { id: s.id, handle: opened.handle })
        })
        .collect()
}

/// The target tag's handles, read at the press. None on any failure: the press goes on without.
pub async fn handles_for(key: &[u8; 32], project_id: Uuid, tag: Bytes32) -> Vec<SentHandle> {
    crate::common::project_token::scope_key(Some(key));
    match handle_slots(Json(ProjectTag { project_id, claim_tag: tag })).await {
        Ok(slots) => open_slots(key, project_id, tag, &slots),
        Err(_) => Vec::new(),
    }
}

fn wanted(entry: &crate::common::LocalStorageProject, kid: u8, raw_token: &str) -> Option<Wanted> {
    let key = key_of(entry)?;
    let tag = crate::common::claim_tags::tag_for(entry, entry.user_id?)?;
    Some(Wanted { tag, kid, token_hash: digest_b64(raw_token.as_bytes()), key_hash: digest_b64(&key) })
}

/// Run when `project_id` syncs. Signed in: the row goes, the account path rings this device.
/// Without an account: a handle is issued and published when none is, or when the token, the
/// server's key, the project key or the tag moved since. One project, one at a time.
pub async fn refresh(ls_ctx: Signal<LocalStorageState>, project_id: Uuid, kid: Option<u8>, signed_in: bool) {
    if BUSY.get() {
        return;
    }
    let _busy = Busy::take();
    if signed_in {
        forget(ls_ctx, project_id).await;
    } else if let Some(kid) = kid {
        publish(ls_ctx, project_id, kid).await;
    }
}

/// Released however the task ends, a page leaving mid-issue included.
struct Busy;

impl Busy {
    fn take() -> Self {
        BUSY.set(true);
        Busy
    }
}

impl Drop for Busy {
    fn drop(&mut self) {
        BUSY.set(false);
    }
}

async fn forget(ls_ctx: Signal<LocalStorageState>, project_id: Uuid) {
    let state = read_from_ls();
    let Some(entry) = state.projects.iter().find(|p| p.project_id == project_id) else { return };
    let Some(held) = entry.reminder_handle.clone() else { return };
    crate::common::project_token::scope(project_id);
    if delete_handle_slot(Json(DeleteHandleSlot { project_id, row: held.row() })).await.is_ok() {
        update_ls(ls_ctx, |s| {
            if let Some(e) = s.projects.iter_mut().find(|p| p.project_id == project_id) {
                e.reminder_handle = None;
            }
        });
    }
}

async fn publish(ls_ctx: Signal<LocalStorageState>, project_id: Uuid, kid: u8) {
    let Some(push) = native_push() else { return };
    let Some(raw) = read_push_token() else { return };
    let state = read_from_ls();
    let Some(entry) = state.projects.iter().find(|p| p.project_id == project_id) else { return };
    let (Some(member_id), Some(key)) = (entry.anon_member_id, key_of(entry)) else { return };
    let Some(want) = wanted(entry, kid, &raw) else { return };
    if entry.reminder_handle.as_ref().is_some_and(|h| h.current(&want)) {
        return;
    }
    let previous = entry.reminder_handle.as_ref().map(HeldHandle::row);
    let row = HandleRow { id: Uuid::new_v4(), secret: Bytes32(crate::crypto::generate_key()) };
    let (token, keys) = parse_push_token(&raw);
    let request = IssueReminderHandle { project_id, member_id, claim_tag: want.tag, row_id: row.id, platform: push.platform, token, keys, proof: None, pow: None };
    let Some((handle, issued_kid)) = issued(&key, request).await else { return };
    let Ok(slot) = seal_slot(&key, project_id, want.tag, row.id, &handle) else { return };
    crate::common::project_token::scope_key(Some(&key));
    let put = PutHandleSlot { project_id, member_id, claim_tag: want.tag, row: row.clone(), slot, replaces: previous };
    if put_handle_slot(Json(put)).await.is_err() {
        return;
    }
    let held = HeldHandle { id: row.id, secret: row.secret, tag: want.tag, kid: issued_kid, token_hash: want.token_hash, key_hash: want.key_hash };
    update_ls(ls_ctx, |s| {
        if let Some(e) = s.projects.iter_mut().find(|p| p.project_id == project_id) {
            e.reminder_handle = Some(held);
        }
    });
}

/// iOS: the answer. Android: a proof this device received for its endpoint this hour, or else one
/// paid for with the proof of work and read from the verification push.
async fn issued(key: &[u8; 32], mut request: IssueReminderHandle) -> Option<(String, u8)> {
    if request.platform == PushPlatform::Android {
        let hour = now_hour();
        let cached = PROOF.with_borrow(|p| p.as_ref().filter(|(endpoint, _, at)| *endpoint == request.token && hour <= at + 1).map(|(_, proof, _)| proof.clone()));
        request.proof = match cached {
            Some(proof) => Some(proof),
            None => {
                request.pow = Some(solved_pow(request.token.clone(), hour).await);
                crate::common::project_token::scope_key(Some(key));
                issue_reminder_handle(Json(request.clone())).await.ok()?;
                request.pow = None;
                let proof = awaited_proof().await?;
                PROOF.set(Some((request.token.clone(), proof.clone(), hour)));
                Some(proof)
            }
        };
    }
    crate::common::project_token::scope_key(Some(key));
    let answer = issue_reminder_handle(Json(request)).await.ok()?;
    Some((answer.handle?, answer.kid))
}

async fn awaited_proof() -> Option<String> {
    for _ in 0..PROOF_POLL_ROUNDS {
        if let Some(proof) = take_push_proof() {
            return Some(proof);
        }
        sleep(PROOF_POLL_MS).await;
    }
    None
}

async fn solved_pow(endpoint: String, hour: u64) -> u64 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let found = std::sync::Arc::new(std::sync::OnceLock::new());
        let out = found.clone();
        std::thread::spawn(move || {
            let _ = out.set(solve_pow(&endpoint, hour, POW_BITS));
        });
        loop {
            if let Some(nonce) = found.get() {
                return *nonce;
            }
            sleep(50).await;
        }
    }
    #[cfg(target_arch = "wasm32")]
    solve_pow(&endpoint, hour, POW_BITS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::generate_key;

    fn slot(key: &[u8; 32], project: Uuid, tag: Bytes32, id: Uuid) -> HandleSlot {
        HandleSlot { id, slot: seal_slot(key, project, tag, id, "aGFuZGxl").unwrap() }
    }

    #[test]
    fn a_slot_opens_into_its_handle_for_its_project_tag_and_row() {
        let (key, project, tag, id) = (generate_key(), Uuid::new_v4(), Bytes32([7; 32]), Uuid::new_v4());
        let opened = open_slots(&key, project, tag, &[slot(&key, project, tag, id)]);
        assert_eq!(opened, vec![SentHandle { id, handle: "aGFuZGxl".into() }]);
    }

    #[test]
    fn a_slot_moved_to_another_row_tag_project_or_key_is_dropped() {
        let (key, project, tag) = (generate_key(), Uuid::new_v4(), Bytes32([7; 32]));
        let good = slot(&key, project, tag, Uuid::new_v4());
        let moved_row = HandleSlot { id: Uuid::new_v4(), slot: good.slot.clone() };
        let other_tag = slot(&key, project, Bytes32([8; 32]), Uuid::new_v4());
        let other_project = slot(&key, Uuid::new_v4(), tag, Uuid::new_v4());
        let other_key = slot(&generate_key(), project, tag, Uuid::new_v4());
        let opened = open_slots(&key, project, tag, &[good.clone(), moved_row, other_tag, other_project, other_key]);
        assert_eq!(opened.iter().map(|h| h.id).collect::<Vec<_>>(), vec![good.id]);
    }

    #[test]
    fn a_slot_of_another_use_is_dropped() {
        let (key, project, tag, id) = (generate_key(), Uuid::new_v4(), Bytes32([7; 32]), Uuid::new_v4());
        let mut other: serde_json::Value = serde_json::to_value(Slot { use_: USE.into(), project, tag, id, handle: "x".into() }).unwrap();
        other["use"] = "reminder".into();
        let pair = crate::crypto::encrypt_json(&key, &other).unwrap();
        assert!(open_slots(&key, project, tag, &[HandleSlot { id, slot: pair }]).is_empty());
    }

    #[test]
    fn every_slot_has_one_length_that_fits_the_server_cap() {
        use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
        let (key, project, tag) = (generate_key(), Uuid::new_v4(), Bytes32([7; 32]));
        let short = seal_slot(&key, project, tag, Uuid::new_v4(), &"a".repeat(1400)).unwrap();
        let long = seal_slot(&key, project, tag, Uuid::new_v4(), &"a".repeat(1500)).unwrap();
        let (short, long) = (B64.decode(&short.ct).unwrap(), B64.decode(&long.ct).unwrap());
        assert_eq!(short.len(), long.len());
        assert!(long.len() <= shared::MAX_HANDLE_SLOT_LENGTH);
    }

    #[test]
    fn a_handle_held_for_another_token_key_tag_or_server_key_is_issued_again() {
        let held = HeldHandle { id: Uuid::new_v4(), secret: Bytes32([1; 32]), tag: Bytes32([7; 32]), kid: 1, token_hash: "t".into(), key_hash: "k".into() };
        let want = |tag, kid, token: &str, key: &str| Wanted { tag, kid, token_hash: token.into(), key_hash: key.into() };
        assert!(held.current(&want(Bytes32([7; 32]), 1, "t", "k")));
        assert!(!held.current(&want(Bytes32([8; 32]), 1, "t", "k")));
        assert!(!held.current(&want(Bytes32([7; 32]), 2, "t", "k")));
        assert!(!held.current(&want(Bytes32([7; 32]), 1, "u", "k")));
        assert!(!held.current(&want(Bytes32([7; 32]), 1, "t", "l")));
    }
}
