use dioxus::fullstack::ServerFnError;
use shared::SaveAnswer;
use std::collections::HashSet;
use std::future::Future;
use uuid::Uuid;

use super::error_utils::refusal_message;
use super::local_storage::{reads_newer_format, LocalStorageState};
use super::write_fresh::ATTEMPTS;

/// What a build below F2b sends as `perProject` (SPEC 15.8.2 "A save's answer per project").
pub const PER_PROJECT: Option<u8> = Some(1);

#[derive(Debug, PartialEq)]
pub enum SaveRead {
    /// Every copy landed, or a server that stores no manifest answered v1's `null`, all or none.
    Landed,
    /// Each project whose copy did not land, its answer read as a write of that project alone.
    NotLanded(Vec<(Uuid, ServerFnError)>),
    /// A project named twice, or one the save could neither write nor clear: every copy pending.
    Malformed,
}

pub fn read_answer(answer: Option<SaveAnswer>, could_touch: &[Uuid]) -> SaveRead {
    let Some(answer) = answer else { return SaveRead::Landed };
    let mut named = HashSet::new();
    if !answer.projects.iter().all(|p| could_touch.contains(&p.project_id) && named.insert(p.project_id)) {
        return SaveRead::Malformed;
    }
    if answer.projects.is_empty() {
        return SaveRead::Landed;
    }
    SaveRead::NotLanded(
        answer.projects.into_iter().map(|p| (p.project_id, ServerFnError::ServerError { message: p.message, code: p.code, details: p.details })).collect(),
    )
}

/// The save sent again while its answer is malformed, as `STALE_REV` is (`write_fresh::ATTEMPTS`).
pub async fn send_save<F, Fut>(could_touch: &[Uuid], mut send: F) -> Result<SaveRead, ServerFnError>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<Option<SaveAnswer>, ServerFnError>>,
{
    for _ in 1..ATTEMPTS {
        match read_answer(send().await?, could_touch) {
            SaveRead::Malformed => {}
            read => return Ok(read),
        }
    }
    Ok(read_answer(send().await?, could_touch))
}

/// The message for the first project whose copy did not land.
pub fn not_landed_message(not_landed: &[(Uuid, ServerFnError)], state: &LocalStorageState) -> Option<String> {
    let (project, e) = not_landed.first()?;
    Some(refusal_message(e, reads_newer_format(state, *project)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::ProjectAnswer;
    use std::cell::Cell;

    const P: Uuid = Uuid::from_u128(0x0562_0000_0000_4000_8000_0000_0000_00a1);
    const Q: Uuid = Uuid::from_u128(0x0562_0000_0000_4000_8000_0000_0000_00a2);
    const STRANGER: Uuid = Uuid::from_u128(0x0562_0000_0000_4000_8000_0000_0000_00a3);

    fn object(project_id: Uuid, code: u16, message: &str) -> ProjectAnswer {
        ProjectAnswer { project_id, code, message: message.into(), details: None }
    }

    fn answer(projects: Vec<ProjectAnswer>) -> Option<SaveAnswer> {
        Some(SaveAnswer { projects })
    }

    fn now<F: Future>(f: F) -> F::Output {
        use std::task::{Context, Poll, Waker};
        match std::pin::pin!(f).poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(v) => v,
            Poll::Pending => panic!("the fake server never waits"),
        }
    }

    /// SPEC 15.8.2 "A save's answer per project": the wire as written there, `null` from a server
    /// that stores no manifest, and `perProject` sent from this build, absent from an older one.
    #[test]
    fn the_answer_and_the_request_read_as_the_spec_writes_them() {
        let wire = r#"{"projects":[{"projectId":"05620000-0000-4000-8000-0000000000a1","code":409,"message":"FORMAT_NEWER"}]}"#;
        assert_eq!(serde_json::from_str::<Option<SaveAnswer>>(wire).unwrap(), answer(vec![object(P, 409, shared::errors::FORMAT_NEWER)]));
        assert_eq!(serde_json::from_str::<Option<SaveAnswer>>("null").unwrap(), None);
        let copies = shared::PublishDistinctions { copies: vec![], per_project: PER_PROJECT };
        assert_eq!(serde_json::to_value(&copies).unwrap(), serde_json::json!({ "copies": [], "perProject": 1 }));
        let older: shared::PublishDistinctions = serde_json::from_str(r#"{"copies":[]}"#).unwrap();
        assert_eq!(older.per_project, None);
        assert_eq!(serde_json::to_value(&older).unwrap(), serde_json::json!({ "copies": [] }));
    }

    /// SPEC 15.5 and 15.8.2: a v1 payment-method or badge save lands in every project but those the
    /// answer names, each read as a write of that project alone, `FORMAT_NEWER` included.
    #[test]
    fn a_save_is_answered_per_manifested_project() {
        let touched = [P, Q];
        assert_eq!(read_answer(None, &touched), SaveRead::Landed, "v1's null, all or none");
        assert_eq!(read_answer(answer(vec![]), &touched), SaveRead::Landed);
        let read = read_answer(answer(vec![object(P, 409, shared::errors::FORMAT_NEWER), object(Q, 403, shared::errors::PROJECT_KEY_ROTATED)]), &touched);
        let SaveRead::NotLanded(not_landed) = read else { panic!("{read:?}") };
        assert_eq!(not_landed.iter().map(|(p, _)| *p).collect::<Vec<_>>(), vec![P, Q]);
        assert!(crate::common::error_utils::is_format_newer_error(&not_landed[0].1));
        assert_eq!(crate::common::error_utils::error_key(&not_landed[1].1), "error-project-key-rotated");
    }

    #[test]
    fn an_answer_naming_a_project_twice_or_one_the_save_could_not_touch_is_malformed() {
        let newer = |p| object(p, 409, shared::errors::FORMAT_NEWER);
        assert_eq!(read_answer(answer(vec![newer(P), newer(P)]), &[P, Q]), SaveRead::Malformed);
        assert_eq!(read_answer(answer(vec![newer(STRANGER)]), &[P, Q]), SaveRead::Malformed);
    }

    /// A malformed answer leaves every copy pending and the save is sent again, at most as often as
    /// a `STALE_REV` write; a refusal of the request is no answer per project.
    #[test]
    fn a_malformed_answer_sends_the_save_again_within_the_attempts() {
        let sent = Cell::new(0);
        let malformed_once = || {
            sent.set(sent.get() + 1);
            let first = sent.get() == 1;
            async move { Ok(answer(if first { vec![object(STRANGER, 409, "x")] } else { vec![] })) }
        };
        assert_eq!(now(send_save(&[P], malformed_once)), Ok(SaveRead::Landed));
        assert_eq!(sent.get(), 2);
        sent.set(0);
        let always = || {
            sent.set(sent.get() + 1);
            async { Ok(answer(vec![object(STRANGER, 409, "x")])) }
        };
        assert_eq!(now(send_save(&[P], always)), Ok(SaveRead::Malformed));
        assert_eq!(sent.get(), crate::common::write_fresh::ATTEMPTS);
        sent.set(0);
        let stale = crate::common::refused(shared::errors::PAYMENT_METHODS_STALE, 409);
        let refused = || {
            sent.set(sent.get() + 1);
            let stale = stale.clone();
            async move { Err(stale) }
        };
        assert_eq!(now(send_save(&[P], refused)), Err(stale.clone()));
        assert_eq!(sent.get(), 1);
    }
}
