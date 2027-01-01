//! A write the user may press again after an answer that never came (backlog 33.36): the same
//! request goes again under the same `Idempotency-Key` until an answer settles it, and the server
//! answers the replay of one that landed as it answered the first. A settled answer is
//! acknowledged, so the server forgets it.
//!
//! The key rides in the server-function client's global headers, read when the request is built on
//! its first poll (see `project_token`), and is taken out again right after that poll.
//!
//! A request that holds no secret is also stored, so a reload or a restarted app sends it again
//! under the same key (backlog 33.58): in the tab's sessionStorage on web, in the sealed store on
//! native, beside the account it was sent for and gone with that account's session. One that holds
//! a key, a password, a proof or a token stays in memory only: [`Retained`] says which is which.

use api::auth::auth_controller::acknowledge_request;
use dioxus::fullstack::{Json, ServerFnError};
use sha2::{Digest, Sha256};
use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::future::Future;
use std::rc::Rc;
use uuid::Uuid;

use super::persist;

pub const HEADER: &str = "idempotency-key";

pub type Action = [u8; 32];

type Kept = (Uuid, Rc<dyn Any>, bool, Option<Uuid>);

const STORE: &str = "counted_request_once";

/// `counted-db-sweep` deletes an unacknowledged outcome once it is 30 days old, at its daily run: past
/// 32 days the server answers the kept id as a new one, so keeping it saves nothing.
const KEPT_SECS: i64 = 32 * 24 * 3600;

/// Whether a kept request may be stored beyond memory. Every kept type is named here, so a new flow
/// cannot store a secret by default.
pub trait Retained: Clone + 'static {
    const ACROSS_RELOAD: bool = false;
    fn stored(&self) -> Option<String> {
        None
    }
    fn restored(_: &str) -> Option<Self> {
        None
    }
}

macro_rules! in_memory {
    ($($t:ty),* $(,)?) => { $(impl Retained for $t {})* };
}

macro_rules! across_reload {
    ($($t:ty),* $(,)?) => { $(impl Retained for $t {
        const ACROSS_RELOAD: bool = true;
        fn stored(&self) -> Option<String> {
            serde_json::to_string(self).ok()
        }
        fn restored(json: &str) -> Option<Self> {
            serde_json::from_str(json).ok()
        }
    })* };
}

in_memory!(
    (shared::VerifyEmailPayload, usize),
    (shared::CompleteRecovery, [u8; 32]),
    (shared::RequestReset, [u8; 32], [u8; 32]),
    shared::CancelReset,
    (shared::UndoReset, [u8; 32]),
    shared::ClaimCreator,
    shared::UpdatePaymentMethods,
);

across_reload!(
    Uuid,
    shared::RevokeAdmin,
    shared::ProjectRef,
    Vec<shared::EditableUser>,
    shared::EditableRecurringExpense,
    shared::DeleteRecurringExpenseRequest,
    shared::UpdatePreferences,
);

#[derive(serde::Serialize, serde::Deserialize, Default)]
pub(crate) struct Stored {
    owner: Option<Uuid>,
    kept: std::collections::BTreeMap<String, (Uuid, String, i64)>,
}

fn named(action: &Action) -> String {
    action.iter().map(|b| format!("{b:02x}")).collect()
}

fn owner() -> Option<Uuid> {
    super::read_from_ls().account_key_owner
}

fn now() -> i64 {
    shared::time::DateTime::now_utc().unix_secs()
}

fn swept(at: i64, now: i64) -> bool {
    now - at > KEPT_SECS
}

fn restored<T: Retained>(action: &Action) -> Option<(Uuid, T)> {
    let stored: Stored = persist::read_session_json(STORE);
    let (id, json, at) = stored.kept.get(&named(action))?;
    (stored.owner == owner() && !swept(*at, now())).then(|| T::restored(json).map(|r| (*id, r))).flatten()
}

#[cfg(any(all(test, not(target_arch = "wasm32")), fuzzing))]
fn unnamed(name: &str) -> Option<Action> {
    let mut action = [0; 32];
    for (i, b) in action.iter_mut().enumerate() {
        *b = u8::from_str_radix(name.get(2 * i..2 * i + 2)?, 16).ok()?;
    }
    (named(&action) == name).then_some(action)
}

#[cfg(any(all(test, not(target_arch = "wasm32")), fuzzing))]
pub(crate) fn read_store() -> Stored {
    let stored: Stored = persist::read_session_json(STORE);
    for action in stored.kept.keys().filter_map(|name| unnamed(name)) {
        let _ = (
            restored::<Uuid>(&action),
            restored::<shared::RevokeAdmin>(&action),
            restored::<shared::ProjectRef>(&action),
            restored::<Vec<shared::EditableUser>>(&action),
            restored::<shared::EditableRecurringExpense>(&action),
            restored::<shared::DeleteRecurringExpenseRequest>(&action),
            restored::<shared::UpdatePreferences>(&action),
        );
    }
    stored
}

fn store(action: &Action, id: Uuid, json: String, owner: Option<Uuid>) {
    let mut stored: Stored = persist::read_session_json(STORE);
    if stored.owner != owner {
        stored = Stored { owner, ..Stored::default() };
    }
    let now = now();
    stored.kept.retain(|_, (.., at)| !swept(*at, now));
    stored.kept.insert(named(action), (id, json, now));
    persist::write_session_json(STORE, &stored);
}

fn unstore(action: &Action) {
    let mut stored: Stored = persist::read_session_json(STORE);
    if stored.kept.remove(&named(action)).is_none() {
        return;
    }
    if stored.kept.is_empty() {
        persist::remove_session_store(STORE);
    } else {
        persist::write_session_json(STORE, &stored);
    }
}

/// At a sign-out or an erase: what this account sent goes with its session.
pub fn forget_all() {
    KEPT.with(|k| k.borrow_mut().clear());
    persist::remove_session_store(STORE);
}

thread_local! {
    static KEPT: RefCell<HashMap<Action, Kept>> = RefCell::new(HashMap::new());
}

/// One user action, named by what it asks: a press with the same inputs is the same action.
pub fn action(parts: &[&[u8]]) -> Action {
    let mut hash = Sha256::new();
    for part in parts {
        hash.update((part.len() as u64).to_be_bytes());
        hash.update(part);
    }
    hash.finalize().into()
}

/// The request this action sent last without an answer, and its id.
pub fn kept<T: Retained>(action: &Action) -> Option<(Uuid, T)> {
    let owner = owner();
    let held = KEPT.with(|k| k.borrow().get(action).filter(|(.., by)| *by == owner).map(|(id, request, ..)| request.downcast_ref::<T>().map(|r| (*id, r.clone()))));
    match held {
        Some(held) => held,
        None if T::ACROSS_RELOAD => restored(action),
        None => None,
    }
}

/// Drops what `action` kept, as an answer that settles it would.
pub fn discard(action: &Action) {
    forget(action);
}

fn forget(action: &Action) {
    let stored = KEPT.with(|k| k.borrow_mut().remove(action)).is_none_or(|(_, _, stored, _)| stored);
    if stored {
        unstore(action);
    }
}

/// No answer that settles the action: a dropped connection, a timeout, a 5xx. A held write (503
/// `NOT_DURABLE`) wrote nothing, and is sent again as it is.
fn unanswered(e: &ServerFnError) -> bool {
    match e {
        ServerFnError::ServerError { code, .. } => *code >= 500,
        _ => true,
    }
}

thread_local! {
    static ANSWERED: RefCell<Vec<Uuid>> = const { RefCell::new(Vec::new()) };
}

/// One acknowledgement for every answer of the next second, so a burst of writes never doubles
/// against nginx's `req_limit` (backlog 33.72).
const ACK_WINDOW_MS: u32 = 1_000;

fn queue_ack(id: Uuid) -> bool {
    ANSWERED.with(|a| {
        let mut a = a.borrow_mut();
        a.push(id);
        a.len() == 1
    })
}

fn acknowledge(id: Uuid) {
    if dioxus::core::Runtime::try_current().is_none() || !queue_ack(id) {
        return;
    }
    dioxus::core::spawn_forever(async move {
        super::sleep(ACK_WINDOW_MS).await;
        let request_ids = ANSWERED.with(|a| std::mem::take(&mut *a.borrow_mut()));
        let _ = acknowledge_request(Json(shared::RequestAck { request_ids, request_id: None })).await;
    });
}

async fn under_key<F: Future>(id: Uuid, call: F) -> F::Output {
    let before = dioxus::fullstack::get_request_headers();
    let mut headers = before.clone();
    if let Ok(value) = id.to_string().parse() {
        headers.insert(HEADER, value);
    }
    dioxus::fullstack::set_request_headers(headers);
    let mut call = std::pin::pin!(call);
    let mut restore = Some(before);
    std::future::poll_fn(move |cx| {
        let polled = call.as_mut().poll(cx);
        if let Some(headers) = restore.take() {
            dioxus::fullstack::set_request_headers(headers);
        }
        polled
    })
    .await
}

/// Sends `request` under `id`, kept for the next press while no answer settles it.
pub async fn send<T, R, F>(action: Action, id: Uuid, request: T, post: impl FnOnce(T) -> F) -> Result<R, ServerFnError>
where
    T: Retained,
    F: Future<Output = Result<R, ServerFnError>>,
{
    keep(action, id, request.clone());
    sent(action, id, post(request)).await
}

/// `call` under `id`, for an action whose request was kept with [`keep`].
pub async fn sent<R, F>(action: Action, id: Uuid, call: F) -> Result<R, ServerFnError>
where
    F: Future<Output = Result<R, ServerFnError>>,
{
    let result = under_key(id, call).await;
    settle(action, id, &result);
    result
}

/// [`send`] for a request built the same from the same inputs: the request names the action, and
/// only its id is kept.
pub async fn send_same<T, R, F>(route: &str, request: T, post: impl FnOnce(T) -> F) -> Result<R, ServerFnError>
where
    T: Retained + serde::Serialize,
    F: Future<Output = Result<R, ServerFnError>>,
{
    let action = action(&[route.as_bytes(), &serde_json::to_vec(&request).unwrap_or_default()]);
    let id = kept::<T>(&action).map_or_else(Uuid::new_v4, |(id, _)| id);
    send(action, id, request, post).await
}

/// For a flow that sends more than the request it keeps, such as the key it opened beside it.
pub fn keep<T: Retained>(action: Action, id: Uuid, value: T) {
    let json = value.stored();
    let owner = owner();
    KEPT.with(|k| k.borrow_mut().insert(action, (id, Rc::new(value), json.is_some(), owner)));
    if let Some(json) = json {
        store(&action, id, json, owner);
    }
}

fn settle<R>(action: Action, id: Uuid, result: &Result<R, ServerFnError>) {
    match result {
        Err(e) if unanswered(e) => {}
        Ok(_) => {
            forget(&action);
            acknowledge(id);
        }
        Err(_) => forget(&action),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    in_memory!(u8, u32);

    #[test]
    fn only_the_first_answer_of_a_window_sends_and_the_rest_ride_with_it() {
        let (a, b, c) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        assert!(queue_ack(a));
        assert!(!queue_ack(b));
        assert_eq!(ANSWERED.with(|q| std::mem::take(&mut *q.borrow_mut())), vec![a, b]);
        assert!(queue_ack(c), "a new window once the last one was sent");
        ANSWERED.with(|q| q.borrow_mut().clear());
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn refused(code: u16, message: &str) -> ServerFnError {
        ServerFnError::ServerError { message: message.to_string(), code, details: None }
    }

    fn run<F: Future>(f: F) -> F::Output {
        use std::task::{Context, Poll, Waker};
        let mut f = std::pin::pin!(f);
        let Poll::Ready(out) = f.as_mut().poll(&mut Context::from_waker(Waker::noop())) else { panic!("waited") };
        out
    }

    fn one_at_a_time() -> std::sync::MutexGuard<'static, ()> {
        static HEADERS: std::sync::Mutex<()> = std::sync::Mutex::new(());
        HEADERS.lock().unwrap_or_else(|e| e.into_inner())
    }

    #[test]
    fn the_key_rides_on_the_first_poll_only_and_the_other_headers_stay() {
        let _one = one_at_a_time();
        let mut headers = dioxus::fullstack::HeaderMap::new();
        headers.insert("x-project-token", "token".parse().unwrap());
        dioxus::fullstack::set_request_headers(headers);
        let id = Uuid::new_v4();
        let seen = run(under_key(id, async { dioxus::fullstack::get_request_headers() }));
        assert_eq!(seen.get(HEADER).and_then(|v| v.to_str().ok()), Some(id.to_string().as_str()));
        assert_eq!(seen.get("x-project-token").and_then(|v| v.to_str().ok()), Some("token"));
        let after = dioxus::fullstack::get_request_headers();
        assert!(after.get(HEADER).is_none());
        assert_eq!(after.get("x-project-token").and_then(|v| v.to_str().ok()), Some("token"));
        dioxus::fullstack::clear_request_headers();
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_press_after_no_answer_sends_the_same_request_under_the_same_id() {
        let _one = one_at_a_time();
        crate::common::test_fixtures::with_data_dir("request_once_memory", |_| {
            let action = action(&[b"test", b"no answer"]);
            let lost: Result<(), _> = run(send(action, Uuid::from_u128(7), 41u32, |_| async { Err(refused(500, "x")) }));
            assert!(lost.is_err());
            assert_eq!(kept::<u32>(&action), Some((Uuid::from_u128(7), 41)));
            let _ = run(send(action, Uuid::from_u128(7), 41u32, |_| async { Err::<(), _>(ServerFnError::Request(dioxus::fullstack::RequestError::Timeout("after 30s".into()))) }));
            assert_eq!(kept::<u32>(&action), Some((Uuid::from_u128(7), 41)), "a dropped connection settles nothing");
            let _ = run(send(action, Uuid::from_u128(7), 41u32, |_| async { Ok::<(), ServerFnError>(()) }));
            assert_eq!(kept::<u32>(&action), None, "an answer settles it");
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_refusal_settles_the_action_and_a_held_write_stays() {
        let _one = one_at_a_time();
        crate::common::test_fixtures::with_data_dir("request_once_memory", |_| {
            let held = action(&[b"test", b"held"]);
            let _ = run(send(held, Uuid::from_u128(9), 1u8, |_| async { Err::<(), _>(refused(503, shared::errors::NOT_DURABLE)) }));
            assert_eq!(kept::<u8>(&held), Some((Uuid::from_u128(9), 1)));
            for refusal in [refused(401, "nope"), refused(409, "stale"), refused(422, shared::errors::REQUEST_ID_REUSED)] {
                let action = action(&[b"test", refusal.to_string().as_bytes()]);
                let _ = run(send(action, Uuid::new_v4(), 1u8, |_| async move { Err::<(), _>(refusal) }));
                assert_eq!(kept::<u8>(&action), None);
            }
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_same_request_is_the_same_action_and_another_is_not() {
        let _one = one_at_a_time();
        crate::common::test_fixtures::with_data_dir("request_once_memory", |_| {
            let first = run(send_same("route", 5u8, |_| async { Err::<Uuid, _>(refused(502, "x")) }));
            assert!(first.is_err());
            let a = action(&[b"route", &serde_json::to_vec(&5u8).unwrap()]);
            let (id, _) = kept::<u8>(&a).unwrap();
            let again = run(send_same("route", 5u8, |_| async { Err::<(), _>(refused(502, "x")) }));
            assert!(again.is_err());
            assert_eq!(kept::<u8>(&a).map(|(i, _)| i), Some(id));
            let other = action(&[b"route", &serde_json::to_vec(&6u8).unwrap()]);
            assert_ne!(a, other);
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn reload() {
        KEPT.with(|k| k.borrow_mut().clear());
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_key_free_request_outlives_a_reload_until_an_answer_settles_it() {
        let _one = one_at_a_time();
        crate::common::test_fixtures::with_data_dir("request_once", |_| {
            let friend = Uuid::from_u128(11);
            let lost = run(send_same("accept_request", friend, |_| async { Err::<(), _>(refused(502, "x")) }));
            assert!(lost.is_err());
            let a = action(&[b"accept_request", &serde_json::to_vec(&friend).unwrap()]);
            let (id, _) = kept::<Uuid>(&a).unwrap();
            reload();
            assert_eq!(kept::<Uuid>(&a), Some((id, friend)), "the same id after a reload");
            let _ = run(send_same("accept_request", friend, |_| async { Ok::<(), ServerFnError>(()) }));
            reload();
            assert_eq!(kept::<Uuid>(&a), None, "an answer settles it for good");
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_stored_request_goes_with_the_account_it_was_sent_for() {
        use crate::common::{write_to_ls, LocalStorageState};
        let _one = one_at_a_time();
        crate::common::test_fixtures::with_data_dir("request_once_owner", |_| {
            let signed_in = |owner: u128| write_to_ls(&LocalStorageState { account_key_owner: Some(Uuid::from_u128(owner)), ..Default::default() });
            let lost = |action: Action| {
                let _ = run(send(action, Uuid::from_u128(5), shared::ProjectRef { project_id: Uuid::from_u128(6) }, |_| async { Err::<(), _>(refused(502, "x")) }));
            };
            let a = action(&[b"step_down", b"a"]);
            signed_in(1);
            lost(a);
            reload();
            assert!(kept::<shared::ProjectRef>(&a).is_some());
            signed_in(2);
            assert!(kept::<shared::ProjectRef>(&a).is_none(), "another account");
            signed_in(1);
            lost(a);
            forget_all();
            assert!(kept::<shared::ProjectRef>(&a).is_none(), "signed out");
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_stored_request_past_the_server_sweep_is_dropped() {
        let _one = one_at_a_time();
        crate::common::test_fixtures::with_data_dir("request_once_old", |_| {
            let old = action(&[b"update_preferences", b"old"]);
            let friend = Uuid::from_u128(12);
            let swept = shared::time::DateTime::now_utc().unix_secs() - 33 * 24 * 3600;
            let mut stored = Stored::default();
            stored.kept.insert(named(&old), (Uuid::from_u128(1), serde_json::to_string(&friend).unwrap(), swept));
            persist::write_session_json(STORE, &stored);
            assert_eq!(kept::<Uuid>(&old), None, "past the sweep, read");
            let _ = run(send_same("accept_request", friend, |_| async { Err::<(), _>(refused(502, "x")) }));
            let left: Stored = persist::read_session_json(STORE);
            assert!(!left.kept.contains_key(&named(&old)), "past the sweep, dropped by the next store");
            assert_eq!(left.kept.len(), 1);
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_request_held_in_memory_goes_with_the_account_it_was_sent_for() {
        use crate::common::{write_to_ls, LocalStorageState};
        let _one = one_at_a_time();
        crate::common::test_fixtures::with_data_dir("request_once_memory_owner", |_| {
            let signed_in = |owner: u128| write_to_ls(&LocalStorageState { account_key_owner: Some(Uuid::from_u128(owner)), ..Default::default() });
            let a = action(&[b"memory_owner", b"a"]);
            signed_in(1);
            let _ = run(send(a, Uuid::from_u128(3), 4u32, |_| async { Err::<(), _>(refused(502, "x")) }));
            assert_eq!(kept::<u32>(&a), Some((Uuid::from_u128(3), 4)));
            signed_in(2);
            assert_eq!(kept::<u32>(&a), None, "another account");
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_request_that_holds_a_secret_never_leaves_memory() {
        let _one = one_at_a_time();
        crate::common::test_fixtures::with_data_dir("request_once_secret", |dir| {
            let cancel = shared::CancelReset { email: "a@b.c".into(), proof: Some(vec![7; 32]), recovery_auth: None, lang: None };
            let a = action(&[b"cancel_reset", b"a"]);
            let _ = run(send(a, Uuid::from_u128(8), cancel, |_| async { Err::<(), _>(refused(502, "x")) }));
            assert!(kept::<shared::CancelReset>(&a).is_some());
            assert!(!dir.join(format!("{STORE}.json")).exists());
            reload();
            assert!(kept::<shared::CancelReset>(&a).is_none());
        });
        let secrets = [
            <(shared::CompleteRecovery, [u8; 32])>::ACROSS_RELOAD,
            <(shared::RequestReset, [u8; 32], [u8; 32])>::ACROSS_RELOAD,
            <(shared::UndoReset, [u8; 32])>::ACROSS_RELOAD,
            <(shared::VerifyEmailPayload, usize)>::ACROSS_RELOAD,
            shared::ClaimCreator::ACROSS_RELOAD,
            shared::UpdatePaymentMethods::ACROSS_RELOAD,
        ];
        assert_eq!(secrets, [false; 6], "the payment methods' project copies carry claim tokens");
    }
}
