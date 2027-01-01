use api::projects::projects_controller::{get_project, update_project_by_id};
use dioxus::fullstack::Json;
use dioxus::prelude::*;
use shared::{EditableProject, ProjectDto, ProjectPayload};
use uuid::Uuid;

use super::error_utils::{is_project_stale_error, is_stale_rev_error};
use super::claim_tags::SecretWrite;
use super::offline_queue::Build;
use std::cell::RefCell;

const ATTEMPTS: usize = 3;

/// Whether a write names the `rev` of the row it was built on (SPEC 15.9.3). `Legacy` is for the
/// replay of an `edit_project` entry 3.4.0 queued, which keeps sending none (SPEC 15.9.5).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Revision {
    Named,
    Legacy,
}

/// Builds the edit from the project as stored now, not as the page last saw it, and writes it only
/// if nothing replaced that row in between - otherwise rereads and builds again. `expected_rev`
/// names the row read a moment ago, never the one the user saw: what `edit` sets is written over
/// whatever another device put there since, so each caller sets only what its user changed.
pub async fn update_project_fresh(
    project_id: Uuid,
    edit: impl Fn(&ProjectDto) -> Result<EditableProject, String>,
) -> Result<ProjectDto, ServerFnError> {
    fresh(&Live { key: None }, project_id, Revision::Named, edit).await
}

/// [`update_project_fresh`] with `key`'s token on both requests, the key `edit` seals under: a
/// switch between them cannot pair this payload with another key's token.
pub async fn update_project_fresh_under(
    project_id: Uuid,
    key: [u8; 32],
    edit: impl Fn(&ProjectDto) -> Result<EditableProject, String>,
) -> Result<ProjectDto, ServerFnError> {
    fresh(&Live { key: Some(key) }, project_id, Revision::Named, edit).await
}

/// The replay of an `edit_project` entry under `key`'s token, the row read last kept in `seen`:
/// 3.4.1 names the `rev` of the row it is built on (owner's decision, 2026-11-25), 3.4.0 sends what
/// it always sent, with none (SPEC 15.9.5).
pub async fn replay_project_edit(
    build: Build,
    project_id: Uuid,
    key: [u8; 32],
    seen: &RefCell<Option<ProjectDto>>,
    edit: impl Fn(&ProjectDto) -> Result<EditableProject, String>,
) -> Result<ProjectDto, ServerFnError> {
    replayed(&Live { key: Some(key) }, build, project_id, seen, edit).await
}

/// What the payload writer ended on: whether its write landed, and the claim tag secret of the row
/// it last read or wrote.
#[derive(Debug, PartialEq)]
pub struct PayloadKeys {
    pub landed: bool,
    pub claim_tag_secret: Option<[u8; 32]>,
}

/// SPEC 15.9.6 and backlog 25.18 S1, S3: `true` into the payload of a project that lacks the gain
/// rule, and the claim tag secret `claim_tags::secret_write` decides against the pin and the
/// `stored` hash, with its hash named, on the row read a moment ago. Online only, never queued: no history line, no status,
/// nothing a member is shown. Not landed when there was nothing to write - a read-only project, or
/// the keys already there, written by another device that won the race, whose secret it returns.
/// Any refusal but a stale one ends it, a key change under way included: the next sync tries again.
/// Nothing in a manifested project, which refuses every v1 write of its row from below F2b (SPEC
/// 15.5) and takes no claim tag secret back (SPEC 15.2.1).
pub async fn write_payload_keys(project_id: Uuid, key: [u8; 32], manifested: bool, pinned: Option<[u8; 32]>, stored: Option<[u8; 32]>) -> Result<PayloadKeys, ServerFnError> {
    payload_keys(&Live { key: Some(key) }, project_id, &key, manifested, pinned, stored).await
}

async fn payload_keys<W: ProjectRow>(w: &W, project_id: Uuid, key: &[u8; 32], manifested: bool, pinned: Option<[u8; 32]>, stored: Option<[u8; 32]>) -> Result<PayloadKeys, ServerFnError> {
    if manifested {
        return Ok(PayloadKeys { landed: false, claim_tag_secret: None });
    }
    let mut stale = None;
    for _ in 0..ATTEMPTS {
        let row = w.read(project_id).await?;
        if row.read_only {
            return Ok(PayloadKeys { landed: false, claim_tag_secret: None });
        }
        let mut payload: ProjectPayload = crate::crypto::decrypt_json(key, &row.payload).map_err(ServerFnError::new)?;
        let gain_rule = payload.take_gain_rule();
        let named = match super::claim_tags::secret_write(manifested, payload.claim_tag_secret(), pinned, stored) {
            SecretWrite::Nothing => None,
            SecretWrite::Name(secret) => Some(secret),
            SecretWrite::Write(secret) => {
                use base64::Engine as _;
                payload.extra.insert(shared::CLAIM_TAG_SECRET.into(), base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(secret).into());
                Some(secret)
            }
        };
        let claim_tag_secret = named.or_else(|| {
            super::claim_tags::usable_secret(manifested, payload.claim_tag_secret(), pinned, stored).filter(|s| s.repairs).map(|s| s.secret)
        });
        if !gain_rule && named.is_none() {
            return Ok(PayloadKeys { landed: false, claim_tag_secret });
        }
        let edit = EditableProject {
            claim_secret_hash: named.map(|secret| shared::claim_tag::Bytes32(shared::claim_tag::claim_secret_hash(&secret))),
            id: project_id,
            payload: Some(crate::crypto::encrypt_padded_json(key, &payload).map_err(ServerFnError::new)?),
            status: None,
            history: None,
            expected_iv: None,
            notify_closed: false,
            expected_rev: None,
        };
        match w.write(guarded(edit, &row, Revision::Named)).await {
            Err(e) if is_project_stale_error(&e) || is_stale_rev_error(&e) => stale = Some(e),
            result => return result.map(|_| PayloadKeys { landed: true, claim_tag_secret }),
        }
    }
    Err(stale.unwrap_or_else(|| ServerFnError::new(shared::errors::PROJECT_STALE)))
}

async fn replayed<W: ProjectRow>(
    w: &W,
    build: Build,
    project_id: Uuid,
    seen: &RefCell<Option<ProjectDto>>,
    edit: impl Fn(&ProjectDto) -> Result<EditableProject, String>,
) -> Result<ProjectDto, ServerFnError> {
    let revision = if build >= Build::V341 { Revision::Named } else { Revision::Legacy };
    fresh(w, project_id, revision, |stored| {
        seen.replace(Some(stored.clone()));
        edit(stored)
    })
    .await
}

trait ProjectRow {
    async fn read(&self, id: Uuid) -> Result<ProjectDto, ServerFnError>;
    async fn write(&self, edit: EditableProject) -> Result<ProjectDto, ServerFnError>;
}

struct Live {
    key: Option<[u8; 32]>,
}

impl Live {
    fn scope(&self, id: Uuid) {
        match &self.key {
            Some(key) => crate::common::project_token::scope_key(Some(key)),
            None => crate::common::project_token::scope(id),
        }
    }
}

impl ProjectRow for Live {
    async fn read(&self, id: Uuid) -> Result<ProjectDto, ServerFnError> {
        self.scope(id);
        get_project(id).await
    }

    async fn write(&self, edit: EditableProject) -> Result<ProjectDto, ServerFnError> {
        self.scope(edit.id);
        update_project_by_id(Json(edit)).await
    }
}

/// The write as sent: built on `stored`, it names that row's payload and, unless `Legacy`, its
/// `rev`. A server that serves no `rev` gets none, as 3.4.0 sends.
fn guarded(mut editable: EditableProject, stored: &ProjectDto, revision: Revision) -> EditableProject {
    editable.expected_iv = editable.payload.as_ref().map(|_| stored.payload.iv.clone());
    editable.expected_rev = match revision {
        Revision::Named => stored.rev,
        Revision::Legacy => None,
    };
    editable
}

async fn fresh<W: ProjectRow>(
    w: &W,
    project_id: Uuid,
    revision: Revision,
    edit: impl Fn(&ProjectDto) -> Result<EditableProject, String>,
) -> Result<ProjectDto, ServerFnError> {
    let mut stale = None;
    for _ in 0..ATTEMPTS {
        let stored = w.read(project_id).await?;
        let editable = guarded(edit(&stored).map_err(ServerFnError::new)?, &stored, revision);
        match w.write(editable).await {
            Err(e) if is_project_stale_error(&e) || is_stale_rev_error(&e) => stale = Some(e),
            result => return result,
        }
    }
    Err(stale.unwrap_or_else(|| ServerFnError::new(shared::errors::PROJECT_STALE)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_fixtures::make_project;
    use shared::{EncryptedPair, ProjectStatus};
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::future::Future;
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    const KEY: [u8; 32] = [7; 32];
    const ID: Uuid = Uuid::from_u128(0x5a1e);
    const SECRET: [u8; 32] = [0x1c; 32];

    fn now<T>(f: impl Future<Output = T>) -> T {
        match pin!(f).poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(v) => v,
            Poll::Pending => panic!("the fake answers at once"),
        }
    }

    fn refusal(message: &str) -> ServerFnError {
        ServerFnError::ServerError { message: message.into(), code: 409, details: None }
    }

    /// The server's row moves to `rev` + 1 on every write it takes; `refusals` answers the next
    /// writes before any lands.
    struct Fake {
        row: RefCell<ProjectDto>,
        refusals: RefCell<VecDeque<ServerFnError>>,
        reads: RefCell<usize>,
        sent: RefCell<Vec<EditableProject>>,
    }

    impl Fake {
        fn new(rev: Option<i64>) -> Self {
            Fake {
                row: RefCell::new(ProjectDto { rev, ..make_project(&KEY, ID, "Trip", "EUR") }),
                refusals: RefCell::new(VecDeque::new()),
                reads: RefCell::new(0),
                sent: RefCell::new(Vec::new()),
            }
        }

        fn refuse(self, refusals: &[&str]) -> Self {
            *self.refusals.borrow_mut() = refusals.iter().map(|m| refusal(m)).collect();
            self
        }

        fn named(&self) -> Vec<(Option<i64>, Option<String>)> {
            self.sent.borrow().iter().map(|e| (e.expected_rev, e.expected_iv.clone())).collect()
        }
    }

    impl ProjectRow for Fake {
        async fn read(&self, _: Uuid) -> Result<ProjectDto, ServerFnError> {
            *self.reads.borrow_mut() += 1;
            Ok(self.row.borrow().clone())
        }

        async fn write(&self, edit: EditableProject) -> Result<ProjectDto, ServerFnError> {
            self.sent.borrow_mut().push(edit.clone());
            let mut row = self.row.borrow_mut();
            if let Some(refused) = self.refusals.borrow_mut().pop_front() {
                row.rev = row.rev.map(|r| r + 1);
                row.payload.iv = format!("{}+", row.payload.iv);
                return Err(refused);
            }
            if let Some(payload) = edit.payload {
                row.payload = payload;
                row.rev = row.rev.map(|r| r + 1);
            }
            Ok(row.clone())
        }
    }

    fn renamed(stored: &ProjectDto) -> Result<EditableProject, String> {
        Ok(EditableProject {
            claim_secret_hash: None,
            id: stored.id,
            payload: Some(EncryptedPair { ct: "ct".into(), iv: format!("new-{}", stored.payload.iv) }),
            status: None,
            history: None,
            expected_iv: None,
            notify_closed: false,
            expected_rev: Some(99),
        })
    }

    #[test]
    fn a_write_names_the_rev_and_the_payload_of_the_row_it_just_read() {
        let w = Fake::new(Some(4));
        let iv = w.row.borrow().payload.iv.clone();
        let landed = now(fresh(&w, ID, Revision::Named, renamed)).unwrap();
        assert_eq!(w.named(), [(Some(4), Some(iv))], "the caller's own expected_rev is never sent");
        assert_eq!(landed.rev, Some(5));
    }

    #[test]
    fn a_status_alone_names_the_rev_and_no_payload() {
        let w = Fake::new(Some(2));
        let status = |stored: &ProjectDto| {
            Ok(EditableProject { status: Some(ProjectStatus::Closed), payload: None, ..renamed(stored)? })
        };
        now(fresh(&w, ID, Revision::Named, status)).unwrap();
        assert_eq!(w.named(), [(Some(2), None)]);
    }

    #[test]
    fn stale_rev_reads_again_and_rebuilds_on_the_new_row() {
        let w = Fake::new(Some(4)).refuse(&[shared::errors::STALE_REV]);
        let first = w.row.borrow().payload.iv.clone();
        now(fresh(&w, ID, Revision::Named, renamed)).unwrap();
        assert_eq!(*w.reads.borrow(), 2);
        let sent = w.sent.borrow();
        assert_eq!((sent[0].expected_rev, sent[1].expected_rev), (Some(4), Some(5)));
        assert_eq!(sent[1].payload.as_ref().unwrap().iv, format!("new-{first}+"), "rebuilt on the row read again");
    }

    #[test]
    fn three_stale_answers_give_up_with_the_refusal() {
        let w = Fake::new(Some(1)).refuse(&[shared::errors::STALE_REV; 3]);
        let e = now(fresh(&w, ID, Revision::Named, renamed)).unwrap_err();
        assert!(crate::common::is_stale_rev_error(&e));
        assert_eq!((*w.reads.borrow(), w.sent.borrow().len()), (3, 3));
    }

    #[test]
    fn rev_required_is_answered_at_once_and_never_retried() {
        let w = Fake::new(Some(1)).refuse(&[shared::errors::REV_REQUIRED]);
        let e = now(fresh(&w, ID, Revision::Legacy, renamed)).unwrap_err();
        assert!(crate::common::is_rev_required_error(&e));
        assert_eq!((*w.reads.borrow(), w.sent.borrow().len()), (1, 1));
        assert_eq!(crate::common::error_key(&e), "error-rev-required");
    }

    #[test]
    fn the_legacy_mode_sends_no_rev_even_when_the_row_has_one() {
        let w = Fake::new(Some(7)).refuse(&[shared::errors::PROJECT_STALE]);
        let iv = w.row.borrow().payload.iv.clone();
        now(fresh(&w, ID, Revision::Legacy, renamed)).unwrap();
        assert_eq!(w.named(), [(None, Some(iv.clone())), (None, Some(format!("{iv}+")))]);
    }

    /// The deployed 1.24.14 serves no `rev`: the write is the one 3.4.0 sends, `expected_iv` alone,
    /// and `PROJECT_STALE` is retried as before.
    #[test]
    fn a_server_that_serves_no_rev_gets_what_3_4_0_sends() {
        let w = Fake::new(None).refuse(&[shared::errors::PROJECT_STALE]);
        let iv = w.row.borrow().payload.iv.clone();
        now(fresh(&w, ID, Revision::Named, renamed)).unwrap();
        assert_eq!(w.named(), [(None, Some(iv.clone())), (None, Some(format!("{iv}+")))]);
        let sent = serde_json::to_value(&w.sent.borrow()[1]).unwrap();
        assert!(sent.get("expectedRev").is_none(), "{sent}");
    }

    /// The owner's decision of 2026-11-25 on the wire: a 3.4.0 replay of an `edit_project` sends
    /// no `expected_rev`, a 3.4.1 one that of the row it read, rebuilt on a stale answer, and both
    /// keep the row read last.
    #[test]
    fn a_replayed_project_edit_names_the_rev_under_3_4_1_only() {
        for (build, named) in [(Build::V340, false), (Build::V341, true)] {
            let w = Fake::new(Some(4)).refuse(&[shared::errors::PROJECT_STALE]);
            let iv = w.row.borrow().payload.iv.clone();
            let seen = RefCell::new(None);
            now(replayed(&w, build, ID, &seen, renamed)).unwrap();
            let revs: Vec<Option<i64>> = w.named().into_iter().map(|(rev, _)| rev).collect();
            assert_eq!(revs, if named { vec![Some(4), Some(5)] } else { vec![None, None] }, "{build:?}");
            assert_eq!(w.named()[0].1, Some(iv), "{build:?}");
            assert_eq!(seen.borrow().as_ref().and_then(|row| row.rev), Some(5), "{build:?}: the row read last");
        }
    }

    fn opened(row: &ProjectDto) -> ProjectPayload {
        crate::crypto::decrypt_json(&KEY, &row.payload).unwrap()
    }

    fn with_payload(w: &Fake, edit: impl FnOnce(&mut ProjectPayload)) {
        let mut row = w.row.borrow_mut();
        let mut payload = opened(&row);
        edit(&mut payload);
        row.payload = crate::crypto::encrypt_padded_json(&KEY, &payload).unwrap();
    }

    /// One write naming the row it read, `true` and a fresh claim tag secret added and everything
    /// else in the payload kept, the status column and the history left alone.
    #[test]
    fn the_gain_rule_and_the_secret_are_written_once_on_the_row_just_read_and_nothing_else_moves() {
        let w = Fake::new(Some(4));
        with_payload(&w, |p| {
            p.status = Some(ProjectStatus::Archived);
            p.extra.insert("emoji".into(), "🎿".into());
            p.extra.insert("fromANewerBuild".into(), serde_json::json!({"a": [1, 2]}));
        });
        let before = opened(&w.row.borrow());
        let iv = w.row.borrow().payload.iv.clone();
        let written = now(payload_keys(&w, ID, &KEY, false, None, None)).unwrap();
        assert_eq!(w.named(), [(Some(4), Some(iv))]);
        let sent = &w.sent.borrow()[0];
        assert_eq!((sent.status.clone(), sent.history.is_none(), sent.notify_closed), (None, true, false));
        let mut after = opened(&w.row.borrow());
        assert!(written.landed);
        assert_eq!(written.claim_tag_secret, after.claim_tag_secret());
        assert!(written.claim_tag_secret.is_some());
        assert!(after.extra.remove(shared::CLAIM_TAG_SECRET).is_some());
        assert_eq!(after.extra.remove(shared::GAINS_DEBIT_RECEIVER), Some(serde_json::Value::Bool(true)));
        assert_eq!(serde_json::to_value(&after).unwrap(), serde_json::to_value(&before).unwrap());
    }

    fn hash(secret: [u8; 32]) -> Option<[u8; 32]> {
        Some(shared::claim_tag::claim_secret_hash(&secret))
    }

    #[test]
    fn nothing_is_written_where_both_keys_are_already_or_the_project_is_read_only() {
        let w = Fake::new(Some(4));
        with_payload(&w, |p| {
            p.extra.insert(shared::GAINS_DEBIT_RECEIVER.into(), serde_json::json!(false));
            p.take_claim_tag_secret(Some(SECRET));
        });
        let found = now(payload_keys(&w, ID, &KEY, false, None, hash(SECRET))).unwrap();
        assert_eq!(found, PayloadKeys { landed: false, claim_tag_secret: Some(SECRET) }, "the row's secret, under the stored hash");
        let refused = now(payload_keys(&w, ID, &KEY, false, None, hash([0xe; 32]))).unwrap();
        assert_eq!(refused, PayloadKeys { landed: false, claim_tag_secret: None }, "nothing to pin against the stored hash");
        let demo = Fake::new(Some(4));
        demo.row.borrow_mut().read_only = true;
        assert_eq!(now(payload_keys(&demo, ID, &KEY, false, None, None)).unwrap(), PayloadKeys { landed: false, claim_tag_secret: None });
        assert!(w.sent.borrow().is_empty() && demo.sent.borrow().is_empty());
    }

    /// 25.30, §2.5: a secret another key holder put in place of this device's pin is replaced by the
    /// pin, and every write of a secret names its hash, beside the payload and the `rev` it read.
    #[test]
    fn a_replaced_secret_is_written_back_from_the_pin_naming_its_hash() {
        let w = Fake::new(Some(4));
        with_payload(&w, |p| {
            p.take_gain_rule();
            p.take_claim_tag_secret(Some([0xe; 32]));
        });
        let iv = w.row.borrow().payload.iv.clone();
        let written = now(payload_keys(&w, ID, &KEY, false, Some(SECRET), hash(SECRET))).unwrap();
        assert_eq!(written, PayloadKeys { landed: true, claim_tag_secret: Some(SECRET) });
        assert_eq!(opened(&w.row.borrow()).claim_tag_secret(), Some(SECRET));
        assert_eq!(w.named(), [(Some(4), Some(iv))]);
        assert_eq!(w.sent.borrow()[0].claim_secret_hash.map(|h| h.0), hash(SECRET));
    }

    /// A row that carries this device's secret while the server stores no hash yet gets it named, in
    /// an edit that rewrites the payload over the `rev` it read (the server pins only beside both).
    #[test]
    fn the_hash_of_the_rows_secret_is_named_where_none_is_stored() {
        let w = Fake::new(Some(4));
        with_payload(&w, |p| {
            p.take_gain_rule();
            p.take_claim_tag_secret(Some(SECRET));
        });
        let before = opened(&w.row.borrow());
        let written = now(payload_keys(&w, ID, &KEY, false, Some(SECRET), None)).unwrap();
        assert_eq!(written, PayloadKeys { landed: true, claim_tag_secret: Some(SECRET) });
        let sent = &w.sent.borrow()[0];
        assert_eq!((sent.claim_secret_hash.map(|h| h.0), sent.expected_rev, sent.payload.is_some()), (hash(SECRET), Some(4), true));
        assert_eq!(serde_json::to_value(opened(&w.row.borrow())).unwrap(), serde_json::to_value(before).unwrap());
        let pinned = Fake::new(Some(4));
        with_payload(&pinned, |p| {
            p.take_gain_rule();
            p.take_claim_tag_secret(Some(SECRET));
        });
        assert_eq!(now(payload_keys(&pinned, ID, &KEY, false, Some(SECRET), hash(SECRET))).unwrap(), PayloadKeys { landed: false, claim_tag_secret: Some(SECRET) });
        assert!(pinned.sent.borrow().is_empty(), "named once");
    }

    /// SPEC 15.5, 15.2.1 (backlog 0.395): a manifested project, read-only from below F2b, gets
    /// nothing from the writer, neither the gain rule nor a claim tag secret or its hash.
    #[test]
    fn a_manifested_project_gets_nothing_written() {
        let w = Fake::new(Some(4));
        assert_eq!(now(payload_keys(&w, ID, &KEY, true, Some(SECRET), None)).unwrap(), PayloadKeys { landed: false, claim_tag_secret: None });
        assert_eq!(now(payload_keys(&w, ID, &KEY, true, None, None)).unwrap(), PayloadKeys { landed: false, claim_tag_secret: None });
        assert!(w.sent.borrow().is_empty(), "nothing is sent");
        assert_eq!(*w.reads.borrow(), 0, "nor read");
    }

    /// participant-tag.md §2.5: a device that pinned a secret for this key writes that one back
    /// where the row has none, never a fresh one.
    #[test]
    fn a_row_without_a_secret_gets_the_one_this_device_pinned() {
        let w = Fake::new(Some(4));
        with_payload(&w, |p| {
            p.take_gain_rule();
        });
        assert_eq!(now(payload_keys(&w, ID, &KEY, false, Some(SECRET), None)).unwrap(), PayloadKeys { landed: true, claim_tag_secret: Some(SECRET) });
        assert_eq!(opened(&w.row.borrow()).claim_tag_secret(), Some(SECRET));
    }

    /// Another device's write lands between the read and the write, which is refused stale.
    struct Interleaved<F: Fn(&mut ProjectPayload)> {
        fake: Fake,
        other: F,
        landed: RefCell<bool>,
    }

    impl<F: Fn(&mut ProjectPayload)> ProjectRow for Interleaved<F> {
        async fn read(&self, id: Uuid) -> Result<ProjectDto, ServerFnError> {
            self.fake.read(id).await
        }

        async fn write(&self, edit: EditableProject) -> Result<ProjectDto, ServerFnError> {
            if self.landed.replace(true) {
                return self.fake.write(edit).await;
            }
            self.fake.sent.borrow_mut().push(edit);
            with_payload(&self.fake, &self.other);
            let mut row = self.fake.row.borrow_mut();
            row.rev = row.rev.map(|r| r + 1);
            Err(refusal(shared::errors::STALE_REV))
        }
    }

    fn interleaved<F: Fn(&mut ProjectPayload)>(other: F) -> Interleaved<F> {
        Interleaved { fake: Fake::new(Some(4)), other, landed: RefCell::new(false) }
    }

    /// Two devices race: the one that loses gets `STALE_REV`, reads again, finds the keys the other
    /// wrote and only names that secret's hash, with nothing to choose; it adopts and pins the
    /// other's secret, so both end on one.
    #[test]
    fn two_devices_writing_a_secret_at_once_end_on_one() {
        let w = interleaved(|p| {
            p.take_gain_rule();
            p.take_claim_tag_secret(Some(SECRET));
        });
        let ended = now(payload_keys(&w, ID, &KEY, false, None, None)).unwrap();
        assert_eq!((*w.fake.reads.borrow(), w.fake.sent.borrow().len()), (2, 2));
        let refused: ProjectPayload = crate::crypto::decrypt_json(&KEY, w.fake.sent.borrow()[0].payload.as_ref().unwrap()).unwrap();
        assert!(refused.claim_tag_secret().is_some_and(|s| s != SECRET), "the loser had drawn its own");
        assert_eq!(w.fake.sent.borrow()[1].claim_secret_hash.map(|h| h.0), hash(SECRET));
        assert_eq!(ended, PayloadKeys { landed: true, claim_tag_secret: Some(SECRET) });
        let row = opened(&w.fake.row.borrow());
        assert!(row.gains_debit_receiver());
        assert_eq!(row.claim_tag_secret(), Some(SECRET));

        let mut state = crate::common::LocalStorageState::default();
        crate::common::local_storage::upsert_project_key(&mut state, ID, crate::crypto::key_to_fragment(&KEY));
        crate::common::local_storage::pin_claim_secret(&mut state, ID, &KEY, &ended.claim_tag_secret.unwrap(), false);
        assert_eq!(crate::common::local_storage::claim_secret_pin(&state.projects[0], &KEY), Some(SECRET));
    }

    /// The race won by a build that writes the gain rule alone: the loser writes its secret on the
    /// new row.
    #[test]
    fn a_stale_answer_from_an_older_writer_writes_the_secret_on_the_new_row() {
        let w = interleaved(|p| {
            p.take_gain_rule();
        });
        let ended = now(payload_keys(&w, ID, &KEY, false, None, None)).unwrap();
        let revs: Vec<Option<i64>> = w.fake.named().into_iter().map(|(rev, _)| rev).collect();
        assert_eq!(revs, [Some(4), Some(5)]);
        assert!(ended.landed);
        assert_eq!(opened(&w.fake.row.borrow()).claim_tag_secret(), ended.claim_tag_secret);
    }

    #[test]
    fn a_stale_answer_from_another_edit_writes_again_on_the_new_row_and_keeps_that_edit() {
        let w = interleaved(|p| p.name = "Renamed".into());
        assert!(now(payload_keys(&w, ID, &KEY, false, None, None)).unwrap().landed);
        let revs: Vec<Option<i64>> = w.fake.named().into_iter().map(|(rev, _)| rev).collect();
        assert_eq!(revs, [Some(4), Some(5)]);
        let after = opened(&w.fake.row.borrow());
        assert_eq!((after.name.as_str(), after.gains_debit_receiver()), ("Renamed", true));
    }

    /// A key change under way, a key the server no longer takes: the writer stops at once and the
    /// next sync tries again.
    #[test]
    fn any_other_refusal_ends_it_without_a_retry() {
        for refused in [shared::errors::PROJECT_ROTATING, shared::errors::PROJECT_KEY_ROTATED, shared::errors::PROJECT_READ_ONLY] {
            let w = Fake::new(Some(4)).refuse(&[refused]);
            assert!(now(payload_keys(&w, ID, &KEY, false, None, None)).is_err(), "{refused}");
            assert_eq!((*w.reads.borrow(), w.sent.borrow().len()), (1, 1), "{refused}");
        }
    }

    #[test]
    fn a_row_the_key_does_not_open_is_never_written() {
        let w = Fake::new(Some(4));
        assert!(now(payload_keys(&w, ID, &[8; 32], false, None, None)).is_err());
        assert!(w.sent.borrow().is_empty());
    }

    #[test]
    fn an_edit_that_cannot_be_built_sends_nothing() {
        let w = Fake::new(Some(1));
        let e = now(fresh(&w, ID, Revision::Named, |_| Err("refused".into()))).unwrap_err();
        assert_eq!(crate::common::error_key(&e), "error-generic");
        assert!(w.sent.borrow().is_empty());
    }
}
