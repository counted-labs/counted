//! A gain counts against whoever received the money (SPEC 15.9.6), in every project but the
//! account's personal one, whose gains are income. What one payment row moves a balance by, and the
//! writer that puts the key, with the claim tag secret of backlog 25.18, in every project this
//! device opens.

use shared::{ProjectDto, ProjectPayload};
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use uuid::Uuid;

use crate::common::local_storage::{claim_secret_pin, pin_claim_secret, read_from_ls, write_to_ls};
use crate::decrypted::DecryptedPayment;

/// Between two writes of the home's batch: each is two requests, and nginx takes 10 a second.
const PACE_MS: u32 = 1_000;

/// Before the first write: someone going from page to page starts none, so the writer adds nothing
/// to the requests of browsing, which already come in bursts near that limit.
const SETTLE_MS: u32 = 3_000;

thread_local! {
    static CLAIMED: RefCell<HashSet<Uuid>> = RefCell::new(HashSet::new());
    static BATCH: Cell<bool> = const { Cell::new(false) };
}

/// The payer side is owed and the debtor side owes; `reversed` for a gain under the rule, whose
/// payer side received money that belongs to the debtor side.
pub fn balance_delta(p: &DecryptedPayment, reversed: bool) -> f64 {
    let credit = if p.is_debt { -p.amount } else { p.amount };
    if reversed { -credit } else { credit }
}

/// A key is still to write: a project `key` opens, not read-only, whose row lacks the gain rule,
/// or a claim tag secret or its stored hash (`pin` this device's, `stored` the server's). Every one, the personal project and those without a gain included, so the
/// write tells nothing.
pub fn due(key: &[u8; 32], project: &ProjectDto, pin: Option<[u8; 32]>, stored: Option<[u8; 32]>) -> bool {
    !project.read_only
        && crate::crypto::decrypt_json::<ProjectPayload>(key, &project.payload).is_ok_and(|p| {
            !p.gains_debit_receiver()
                || crate::common::claim_tags::secret_write(false, p.claim_tag_secret(), pin, stored) != crate::common::claim_tags::SecretWrite::Nothing
        })
}

/// One writer at a time per project, and none again this session once one landed or found the key
/// there. Dropped before that - a refusal, or its task cancelled with the page that started it - it
/// frees the project, so the next sync tries again.
struct Claim {
    project_id: Uuid,
    settled: bool,
}

impl Claim {
    fn of(project_id: Uuid) -> Option<Self> {
        CLAIMED.with(|c| c.borrow_mut().insert(project_id)).then_some(Claim { project_id, settled: false })
    }
}

impl Drop for Claim {
    fn drop(&mut self) {
        if !self.settled {
            CLAIMED.with(|c| c.borrow_mut().remove(&self.project_id));
        }
    }
}

/// The home's batch runs alone: a list sync that comes while one is writing starts no second one,
/// which would double the pace.
struct Batch;

impl Batch {
    fn start() -> Option<Self> {
        BATCH.with(|b| !b.replace(true)).then_some(Batch)
    }
}

impl Drop for Batch {
    fn drop(&mut self) {
        BATCH.with(|b| b.set(false));
    }
}

/// The open project's write. True when it landed.
pub async fn write_due(project_id: Uuid, key: [u8; 32]) -> bool {
    write_each(vec![(project_id, key)], false).await
}

/// The home's writes, into each project it synced that this device still holds under the key it
/// had at the sync: one left or re-keyed while the batch ran is skipped.
pub async fn write_batch(projects: Vec<(Uuid, [u8; 32])>) -> bool {
    let Some(_alone) = Batch::start() else { return false };
    write_each(projects, true).await
}

/// One at a time, the first once the page has been still for a moment, then paced. A rate-limited
/// answer ends the batch; the demo's projects are never written.
async fn write_each(projects: Vec<(Uuid, [u8; 32])>, held_only: bool) -> bool {
    if crate::common::persist::is_demo() {
        return false;
    }
    let mut landed = false;
    let mut first = true;
    for (project_id, key) in projects {
        let Some(mut claim) = Claim::of(project_id) else { continue };
        crate::common::sleep(if first { SETTLE_MS } else { PACE_MS }).await;
        first = false;
        if held_only && crate::common::project_key(project_id) != Some(key) {
            continue;
        }
        let state = read_from_ls();
        let entry = state.projects.iter().find(|p| p.project_id == project_id);
        let pinned = entry.and_then(|p| claim_secret_pin(p, &key));
        let stored = entry.and_then(|p| p.claim_secret_hash).map(|h| h.0);
        match crate::common::write_payload_keys(project_id, key, pinned, stored).await {
            Ok(written) => {
                landed |= written.landed;
                claim.settled = true;
                if let Some(secret) = written.claim_tag_secret {
                    pin_in_store(project_id, &key, &secret);
                }
            }
            Err(e) if crate::common::is_rate_limited(&e) => break,
            Err(_) => {}
        }
    }
    landed
}

/// Straight into the device store, as `held_rpk::store`: the next `update_ls` reads it back.
fn pin_in_store(project_id: Uuid, key: &[u8; 32], secret: &[u8; 32]) {
    let mut state = read_from_ls();
    let before = state.clone();
    pin_claim_secret(&mut state, project_id, key, secret, false);
    if state != before {
        write_to_ls(&state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_fixtures::{make_project, test_key};
    use crate::crypto::encrypt_padded_json;

    fn row(payload: &ProjectPayload, read_only: bool) -> ProjectDto {
        let k = test_key();
        ProjectDto { payload: encrypt_padded_json(&k, payload).unwrap(), read_only, ..make_project(&k, Uuid::nil(), "Trip", "EUR") }
    }

    #[test]
    fn the_keys_are_due_on_every_project_without_them_that_the_key_opens_and_may_write() {
        let k = test_key();
        let older = ProjectPayload { name: "Trip".into(), currency: "EUR".into(), description: None, status: None, extra: Default::default() };
        let mut personal = older.clone();
        personal.extra.insert("kind".into(), "personal".into());
        let hash = |p: &ProjectPayload| Some(shared::claim_tag::claim_secret_hash(&p.claim_tag_secret().unwrap()));
        assert!(due(&k, &row(&older, false), None, None));
        assert!(due(&k, &row(&personal, false), None, None), "the personal project too");
        assert!(!due(&k, &row(&older, true), None, None), "read-only");
        assert!(!due(&[9; 32], &row(&older, false), None, None), "another key");
        let mut written = older.clone();
        written.take_gain_rule();
        assert!(due(&k, &row(&written, false), None, None), "the gain rule alone");
        written.take_claim_tag_secret(None);
        assert!(!due(&k, &row(&written, false), None, hash(&written)));
        assert!(due(&k, &row(&written, false), None, None), "backlog 25.30: the secret's hash still to name");
        assert!(due(&k, &row(&written, false), Some([0xe; 32]), None), "a pinned secret to write back");
        assert!(!due(&k, &row(&written, false), None, Some([0xe; 32])), "nothing to write against the stored hash");
        let mut secret_only = older.clone();
        secret_only.take_claim_tag_secret(None);
        assert!(due(&k, &row(&secret_only, false), None, hash(&secret_only)));
        let created = ProjectPayload::new_project("Trip".into(), "EUR".into(), None);
        assert!(!due(&k, &row(&created, false), None, hash(&created)));
    }

    /// A claim dropped unsettled, as when its task is cancelled mid-write, frees the project; a
    /// settled one holds it for the session.
    #[test]
    fn a_claim_dropped_unsettled_frees_the_project_and_a_settled_one_keeps_it() {
        let id = Uuid::new_v4();
        let claim = Claim::of(id).unwrap();
        assert!(Claim::of(id).is_none());
        drop(claim);
        let mut claim = Claim::of(id).unwrap();
        claim.settled = true;
        drop(claim);
        assert!(Claim::of(id).is_none());
    }

    #[test]
    fn one_batch_at_a_time_and_the_next_once_it_ended() {
        let batch = Batch::start().unwrap();
        assert!(Batch::start().is_none());
        drop(batch);
        assert!(Batch::start().is_some());
    }
}
