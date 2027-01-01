//! Getting back into an account (docs/plans/key-lifecycle.md §6): with the recovery key, without it
//! after a delay, cancelling a reset, and undoing one with the old password.

use shared::time::DateTime;
use api::auth::auth_controller::{
    cancel_reset as post_cancel_reset, complete_recovery, forgot_password, login_salt, recovery_start, recovery_wrap,
    request_reset as post_request_reset, retired_generation, undo_reset as post_undo_reset,
};
use dioxus::fullstack::Json;
use dioxus::prelude::ServerFnError;
use shared::{
    errors, Account, CancelReset, CompleteRecovery, ForgotPassword, LoginSaltPayload, NewPublicKeys, RecoveryStart, RecoveryWrapRequest,
    RequestReset, ResetToken, RetiredGeneration, RetiredProof, UndoReset, AUTH_VERSION_CURRENT,
};

use crate::auth::account_key::rewound;
use crate::auth::credentials::{account_key, checked, login_proof, nfc, password_forms};
use crate::auth::recovery_key;
use crate::common::request_once;
use crate::common::{read_from_ls, refused};
use crate::held_writes::until_not_held;
use crate::crypto::{
    encrypt_padded_json, generate_kdf_salt, generate_key, generate_keypair, open_amk, open_recovery, public_key_of, unwrap_key, wrap_amk,
    wrap_kem_seed, wrap_key, WrapUse,
};
use crate::hybrid::{generate_kem_seed, kem_public_key};

pub async fn send_reset_link(email: String) -> Result<(), ServerFnError> {
    forgot_password(Json(ForgotPassword { email: email.trim().to_string(), lang: crate::i18n::try_current_lang() })).await
}

pub async fn start(token: String) -> Result<RecoveryStart, ServerFnError> {
    recovery_start(Json(ResetToken { token })).await
}

fn pinned_epoch(account: uuid::Uuid) -> Option<i32> {
    read_from_ls().amk_epoch_pins.get(&account).copied()
}

/// SPEC 15.10.7 A5 (backlog 0.118): an account served below this device's pin is the account fault.
/// A recovery, a reset or an undo from here would write a new epoch on top of the rewind, so none
/// is sent and no key is kept. A device with no pin cannot tell.
fn refuse_rewound(served: i32, pinned: Option<i32>) -> Result<(), ServerFnError> {
    if rewound(served, pinned) {
        return Err(crate::server_fault::fault_error());
    }
    Ok(())
}

/// A recovered master key must open the private key whose public half came with it, as at sign-in.
fn checks_out(master: &[u8; 32], public_key: Option<&Vec<u8>>, private_key: Option<&shared::EncryptedPair>) -> bool {
    match (public_key, private_key) {
        (Some(public), Some(wrapped)) => unwrap_key(master, WrapUse::PrivateKey, wrapped, false).is_some_and(|sk| &public_key_of(&sk) == public),
        _ => false,
    }
}

/// Plan §6.2: the link and the key, then a new password over the same master key. Nothing is
/// re-encrypted. When the key opens a generation a compromise rotation retired, that generation
/// comes back as the current one, sent again in place while the server holds it back (backlog 0.56),
/// `on_held` told at each hold. Returns the signed-in account and its master key.
pub async fn recover_with_key(
    token: String,
    start: &RecoveryStart,
    key_text: &str,
    new_password: &str,
    on_held: impl FnMut(),
) -> Result<(Account, [u8; 32]), ServerFnError> {
    recover(token, start, pinned_epoch(start.account_id), key_text, new_password, on_held).await
}

async fn recover(
    token: String,
    start: &RecoveryStart,
    pinned: Option<i32>,
    key_text: &str,
    new_password: &str,
    on_held: impl FnMut(),
) -> Result<(Account, [u8; 32]), ServerFnError> {
    refuse_rewound(start.amk_epoch, pinned)?;
    let key = recovery_key::parse(key_text).ok_or_else(|| ServerFnError::new(errors::RECOVERY_KEY_INVALID))?;
    let derived = recovery_key::derive(&key, start.account_id);
    let new_password = nfc(new_password);
    let action = request_once::action(&[b"complete_recovery", token.as_bytes(), &derived.auth, new_password.as_bytes()]);
    let (id, (completed, master)) = match request_once::kept::<(CompleteRecovery, [u8; 32])>(&action) {
        Some(kept) => kept,
        None => (uuid::Uuid::new_v4(), completion(token, start, &derived, &new_password).await?),
    };
    request_once::keep(action, id, (completed.clone(), master));
    let account = until_not_held(|| request_once::sent(action, id, complete_recovery(Json(completed.clone()))), crate::common::sleep, on_held).await?;
    crate::common::flush_session();
    crate::auth::held_rpk::store(&account, &master, &key, true);
    Ok((account, master))
}

/// The completed recovery and the master key it keeps, sent again as they are after an answer that
/// never came: the link the first one consumed would open no wrap a second time (backlog 33.36).
async fn completion(
    token: String,
    start: &RecoveryStart,
    derived: &recovery_key::Derived,
    new_password: &str,
) -> Result<(CompleteRecovery, [u8; 32]), ServerFnError> {
    let wrap = recovery_wrap(Json(RecoveryWrapRequest { token: token.clone(), recovery_auth: derived.auth.to_vec() })).await?;
    let master = open_recovery(&derived.rk_key, start.account_id, &wrap.recovery_wrap)
        .filter(|m| checks_out(m, wrap.public_key.as_ref(), wrap.private_key.as_ref()))
        .ok_or_else(|| ServerFnError::new(errors::RECOVERY_KEY_INVALID))?;

    let new_kdf_salt = generate_kdf_salt();
    let pw_key = account_key(new_password, new_kdf_salt.to_vec()).await?;
    let new_proof = login_proof(AUTH_VERSION_CURRENT, new_password, start.login_salt.clone()).await?;
    let epoch = if wrap.generation.is_some() { start.amk_epoch + 1 } else { start.amk_epoch };
    let amk_wrap = wrap_amk(&pw_key, start.account_id, epoch, &master).ok_or_else(|| ServerFnError::new(errors::INVALID_PAYLOAD))?;

    let completed = CompleteRecovery {
        token,
        recovery_auth: derived.auth.to_vec(),
        new_proof,
        new_kdf_salt: new_kdf_salt.to_vec(),
        amk_wrap,
        expected_amk_epoch: start.amk_epoch,
        generation: wrap.generation,
        lang: crate::i18n::try_current_lang(),
    };
    Ok((completed, master))
}

/// Plan §6.3: a fresh account - new master key, new hybrid keypair, the name given here - that takes
/// effect 72 hours from now unless the owner cancels it. Sent again in place while the server holds
/// it back (backlog 0.78), `on_held` told at each hold. Returns when.
pub async fn request_reset(token: String, start: &RecoveryStart, name: &str, new_password: &str, on_held: impl FnMut()) -> Result<DateTime, ServerFnError> {
    reset(token, start, pinned_epoch(start.account_id), name, new_password, on_held).await
}

async fn reset(
    token: String,
    start: &RecoveryStart,
    pinned: Option<i32>,
    name: &str,
    new_password: &str,
    mut on_held: impl FnMut(),
) -> Result<DateTime, ServerFnError> {
    refuse_rewound(start.amk_epoch, pinned)?;
    let new_password = nfc(new_password);
    let action = request_once::action(&[b"request_reset", token.as_bytes(), name.trim().as_bytes(), new_password.as_bytes()]);
    let (id, (request, pw_key, master)) = match request_once::kept::<(RequestReset, [u8; 32], [u8; 32])>(&action) {
        Some(kept) => kept,
        None => (uuid::Uuid::new_v4(), reset_request(&token, start, name, &new_password).await?),
    };
    let invalid = || ServerFnError::new(errors::INVALID_PAYLOAD);
    request_once::keep(action, id, (request.clone(), pw_key, master));
    match send_reset(request.clone(), |r| request_once::sent(action, id, post_request_reset(Json(r))), crate::common::sleep, &mut on_held).await {
        Err(e) if crate::auth::account_key::is_account_key_changed(&e) => {
            let fresh = self::start(token).await?;
            refuse_rewound(fresh.amk_epoch, pinned)?;
            let amk_wrap = wrap_amk(&pw_key, fresh.account_id, fresh.amk_epoch + 1, &master).ok_or_else(invalid)?;
            let retried = RequestReset { amk_wrap, expected_amk_epoch: Some(fresh.amk_epoch), ..request };
            let id = uuid::Uuid::new_v4();
            request_once::keep(action, id, (retried.clone(), pw_key, master));
            send_reset(retried, |r| request_once::sent(action, id, post_request_reset(Json(r))), crate::common::sleep, &mut on_held).await
        }
        sent => sent,
    }
}

/// The reset, its password key and its fresh master key, kept together so a press after an answer
/// that never came sends this same reset (backlog 33.36).
async fn reset_request(token: &str, start: &RecoveryStart, name: &str, new_password: &str) -> Result<(RequestReset, [u8; 32], [u8; 32]), ServerFnError> {
    let new_kdf_salt = generate_kdf_salt();
    let pw_key = account_key(new_password, new_kdf_salt.to_vec()).await?;
    let new_proof = login_proof(AUTH_VERSION_CURRENT, new_password, start.login_salt.clone()).await?;
    let master = generate_key();
    let (public_key, private) = generate_keypair();
    let seed = generate_kem_seed();
    let invalid = || ServerFnError::new(errors::INVALID_PAYLOAD);
    let keys = NewPublicKeys { public_key, kem_public_key: kem_public_key(&seed) };
    let identity = crate::auth::identity_key::fresh(start.account_id, &master, &keys.public_key, &keys.kem_public_key).ok_or_else(invalid)?;
    let request = RequestReset {
        token: token.to_string(),
        new_proof,
        new_kdf_salt: new_kdf_salt.to_vec(),
        amk_wrap: wrap_amk(&pw_key, start.account_id, start.amk_epoch + 1, &master).ok_or_else(invalid)?,
        display_name: encrypt_padded_json(&master, &name.trim().to_string()).map_err(ServerFnError::new)?,
        private_key: wrap_key(&master, WrapUse::PrivateKey, &private).ok_or_else(invalid)?,
        kem_private_key: wrap_kem_seed(&master, &seed).ok_or_else(invalid)?,
        keys,
        lang: crate::i18n::try_current_lang(),
        expected_amk_epoch: Some(start.amk_epoch),
        identity: identity.into(),
    };
    Ok((request, pw_key, master))
}

/// The same request, its link token included, each time: a held one wrote nothing and consumed no
/// token.
async fn send_reset<F, W>(
    request: RequestReset,
    mut post: impl FnMut(RequestReset) -> F,
    wait: impl FnMut(u32) -> W,
    on_held: impl FnMut(),
) -> Result<DateTime, ServerFnError>
where
    F: std::future::Future<Output = Result<DateTime, ServerFnError>>,
    W: std::future::Future<Output = ()>,
{
    until_not_held(|| post(request.clone()), wait, on_held).await
}

async fn salt_of(email: &str) -> Result<Vec<u8>, ServerFnError> {
    Ok(checked(login_salt(Json(LoginSaltPayload { email: email.to_string() })).await?)?.salt)
}

/// The password in place when the reset was requested, tried composed then raw like a sign-in.
pub async fn cancel_reset_with_password(email: String, password: &str) -> Result<(), ServerFnError> {
    let salt = salt_of(&email).await?;
    let forms = password_forms(password);
    let mut last = ServerFnError::new(errors::INVALID_CREDENTIALS);
    for form in forms {
        let proof = login_proof(AUTH_VERSION_CURRENT, &form, salt.clone()).await?;
        let cancel = CancelReset { email: email.clone(), proof: Some(proof), recovery_auth: None, lang: crate::i18n::try_current_lang() };
        match request_once::send_same("cancel_reset", cancel, |c| post_cancel_reset(Json(c))).await {
            Ok(()) => return Ok(()),
            Err(e) => last = e,
        }
    }
    Err(last)
}

/// Plan §6.3: the old password, if it had been in place 72 hours when the reset was requested,
/// brings the previous account back - memberships, keys and data. Its master key is opened here and
/// wrapped again at the current epoch plus one, so devices that switched to the reset never take it
/// for an older key. Sent again in place while the server holds it back (backlog 0.56), `on_held`
/// told at each hold, and made again once from a fresh read when the epoch moved (backlog 0.79).
pub async fn undo_reset(email: String, password: &str, mut on_held: impl FnMut()) -> Result<(Account, [u8; 32]), ServerFnError> {
    let salt = salt_of(&email).await?;
    for form in password_forms(password) {
        let proof = login_proof(AUTH_VERSION_CURRENT, &form, salt.clone()).await?;
        let action = request_once::action(&[b"undo_reset", email.as_bytes(), &proof]);
        if let Some((id, (undo, master))) = request_once::kept::<(UndoReset, [u8; 32])>(&action) {
            let account = until_not_held(|| request_once::sent(action, id, post_undo_reset(Json(undo.clone()))), crate::common::sleep, &mut on_held).await?;
            crate::common::flush_session();
            return Ok((account, master));
        }
        let Ok(retired) = retired_generation(Json(RetiredProof { email: email.clone(), proof: proof.clone() })).await else { continue };
        let pw_key = account_key(&form, retired.kdf_salt.clone()).await?;
        let mut read = Some(retired);
        let undone = match until_not_held(|| undo_with(action, email.clone(), proof.clone(), pw_key, read.take()), crate::common::sleep, &mut on_held).await {
            Err(e) if crate::auth::account_key::is_account_key_changed(&e) => {
                until_not_held(|| undo_with(action, email.clone(), proof.clone(), pw_key, None), crate::common::sleep, &mut on_held).await
            }
            sent => sent,
        }?;
        crate::common::flush_session();
        return Ok(undone);
    }
    Err(ServerFnError::new(errors::INVALID_CREDENTIALS))
}

/// One undo, from the retired generation `read` or, when sent again, read afresh, so the wrap is
/// made at the epoch in place then. Kept with its master key until answered: once it lands the
/// retired generation is gone, so a press after a lost answer sends this same undo (backlog 33.36).
async fn undo_with(action: request_once::Action, email: String, proof: Vec<u8>, pw_key: [u8; 32], read: Option<RetiredGeneration>) -> Result<(Account, [u8; 32]), ServerFnError> {
    let retired = match read {
        Some(retired) => retired,
        None => retired_generation(Json(RetiredProof { email: email.clone(), proof: proof.clone() })).await?,
    };
    let pinned = pinned_epoch(retired.account_id);
    let (undo, master) = undo_request(email, proof, &pw_key, &retired, pinned, crate::i18n::try_current_lang())?;
    let id = uuid::Uuid::new_v4();
    request_once::keep(action, id, (undo.clone(), master));
    let account = request_once::sent(action, id, post_undo_reset(Json(undo))).await?;
    Ok((account, master))
}

/// The undo of `retired` and the master key it brings back, wrapped at the current epoch plus one.
fn undo_request(
    email: String,
    proof: Vec<u8>,
    pw_key: &[u8; 32],
    retired: &RetiredGeneration,
    pinned: Option<i32>,
    lang: Option<String>,
) -> Result<(UndoReset, [u8; 32]), ServerFnError> {
    refuse_rewound(retired.current_amk_epoch, pinned)?;
    let master = match &retired.amk_wrap {
        None => *pw_key,
        Some(wrap) => open_amk(pw_key, retired.account_id, retired.amk_epoch, wrap).ok_or_else(|| refused(errors::ACCOUNT_KEY_CHANGED, 409))?,
    };
    if retired.public_key.is_some() && !checks_out(&master, retired.public_key.as_ref(), retired.private_key.as_ref()) {
        return Err(refused(errors::ACCOUNT_KEY_CHANGED, 409));
    }
    let epoch = retired.current_amk_epoch + 1;
    let amk_wrap = wrap_amk(pw_key, retired.account_id, epoch, &master).ok_or_else(|| refused(errors::INVALID_PAYLOAD, 400))?;
    let undo = UndoReset {
        email,
        proof,
        generation: retired.generation,
        amk_wrap,
        lang,
        expected_amk_epoch: Some(retired.current_amk_epoch),
    };
    Ok((undo, master))
}

/// A device that saw `membership_epoch` move since it last synced must push its projects back: a
/// reset retired the memberships, and an absent row no longer means "left elsewhere".
pub fn memberships_reset(state: &crate::common::LocalStorageState, account: &Account) -> bool {
    state.membership_epochs.get(&account.id).copied().unwrap_or(0) != account.membership_epoch
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_recovered_key_must_open_the_served_private_key() {
        let (master, sk) = (generate_key(), generate_key());
        let wrapped = wrap_key(&master, WrapUse::PrivateKey, &sk);
        assert!(checks_out(&master, Some(&public_key_of(&sk)), wrapped.as_ref()));
        assert!(!checks_out(&generate_key(), Some(&public_key_of(&sk)), wrapped.as_ref()));
        assert!(!checks_out(&master, Some(&public_key_of(&generate_key())), wrapped.as_ref()));
        assert!(!checks_out(&master, None, None));
    }

    fn status(message: &str, code: u16) -> ServerFnError {
        ServerFnError::ServerError { message: message.into(), code, details: None }
    }

    /// Backlog 0.78: a reset requested without the recovery key is sent again in place, the same
    /// request and link token each time, while the server holds it back; a refusal is its answer.
    #[test]
    fn a_held_reset_request_is_sent_again_with_the_same_token() {
        use std::{future::Future, task::{Context, Poll, Waker}};
        let request = RequestReset {
            token: "ab".repeat(32),
            new_proof: vec![4; 32],
            new_kdf_salt: vec![6; 16],
            amk_wrap: shared::EncryptedPair { ct: "w".into(), iv: "i".into() },
            display_name: shared::EncryptedPair { ct: "n".into(), iv: "i".into() },
            private_key: shared::EncryptedPair { ct: "p".into(), iv: "i".into() },
            kem_private_key: shared::EncryptedPair { ct: "k".into(), iv: "i".into() },
            keys: NewPublicKeys { public_key: vec![1; 32], kem_public_key: vec![2; 8] },
            lang: None,
            expected_amk_epoch: Some(3),
            identity: Default::default(),
        };
        let at = DateTime::from_unix_millis(1_000_000).unwrap();
        let run = |answers: Vec<Result<DateTime, ServerFnError>>| {
            let answers = std::cell::RefCell::new(answers.into_iter());
            let (sent, waits, held) = (std::cell::RefCell::new(Vec::new()), std::cell::RefCell::new(Vec::new()), std::cell::Cell::new(0));
            let future = send_reset(
                request.clone(),
                |r: RequestReset| {
                    sent.borrow_mut().push((r.token, r.new_proof));
                    std::future::ready(answers.borrow_mut().next().expect("a send past the stub"))
                },
                |ms| {
                    waits.borrow_mut().push(ms);
                    std::future::ready(())
                },
                || held.set(held.get() + 1),
            );
            let Poll::Ready(out) = std::pin::pin!(future).poll(&mut Context::from_waker(Waker::noop())) else { panic!("waited") };
            (out, sent.into_inner(), waits.into_inner(), held.get())
        };

        let (out, sent, waits, held) = run(vec![Err(status(errors::NOT_DURABLE, 503)), Err(status(errors::PINNED_WRITES_FROZEN, 409)), Ok(at)]);
        assert_eq!(out.ok(), Some(at));
        assert_eq!(sent, vec![(request.token.clone(), request.new_proof.clone()); 3]);
        assert_eq!((waits, held), (vec![60_000, 120_000], 2));

        let (out, sent, _, held) = run(vec![Err(status(errors::NOT_DURABLE, 503)), Err(status(errors::INVALID_LINK, 400))]);
        assert!(matches!(out, Err(ServerFnError::ServerError { code: 400, .. })));
        assert_eq!((sent.len(), held), (2, 1));

        let (out, sent, _, held) = run(vec![Err(status(errors::INVALID_LINK, 400))]);
        assert!(out.is_err());
        assert_eq!((sent.len(), held), (1, 0));
    }

    fn first_poll<T>(future: impl std::future::Future<Output = T>) -> Option<T> {
        use std::task::{Context, Poll, Waker};
        match std::pin::pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(out) => Some(out),
            Poll::Pending => None,
        }
    }

    fn start_at(epoch: i32) -> RecoveryStart {
        RecoveryStart { account_id: uuid::Uuid::from_u128(9), login_salt: vec![1; 16], amk_epoch: epoch, has_recovery_key: true, pending_reset_at: None }
    }

    fn assert_fault<T: std::fmt::Debug>(out: Option<Result<T, ServerFnError>>) {
        let error = out.expect("answered before any request").unwrap_err();
        assert!(crate::server_fault::is_server_fault(&error), "{error:?}");
        assert_eq!(crate::common::error_key(&error), "fault-title");
    }

    /// SPEC 15.10.7 A5 (backlog 0.118): on a device pinned above the served `amk_epoch`, recovering
    /// with the key and requesting a reset answer the account fault before anything is derived or
    /// sent, whatever key is typed. With no pin, or a pin at or below the served epoch, recovery goes
    /// on as before: a key that does not parse is still refused as invalid, before any request.
    #[test]
    fn a_recovery_or_a_reset_below_the_pinned_epoch_is_a_server_fault_and_sends_nothing() {
        let token = "ab".repeat(32);
        for key in ["not a key", &crate::auth::recovery_key::encode(&generate_key())] {
            assert_fault(first_poll(recover(token.clone(), &start_at(1), Some(2), key, "a new password", || ())));
        }
        assert_fault(first_poll(reset(token.clone(), &start_at(1), Some(2), "Ana", "a new password", || ())));
        assert_fault(first_poll(reset(token.clone(), &start_at(0), Some(1), "Ana", "a new password", || ())));

        for pinned in [None, Some(0), Some(1)] {
            let out = first_poll(recover(token.clone(), &start_at(1), pinned, "not a key", "a new password", || ())).expect("no request");
            assert!(matches!(out, Err(ServerFnError::ServerError { ref message, .. }) if message == errors::RECOVERY_KEY_INVALID), "{pinned:?}: {out:?}");
        }
        for pinned in [None, Some(1), Some(3)] {
            assert!(refuse_rewound(3, pinned).is_ok(), "{pinned:?}");
        }
        assert!(crate::server_fault::is_server_fault(&refuse_rewound(3, Some(4)).unwrap_err()));
    }

    fn retired_at(current: i32, pw_key: &[u8; 32], master: &[u8; 32]) -> RetiredGeneration {
        let id = uuid::Uuid::from_u128(9);
        let sk = generate_key();
        RetiredGeneration {
            account_id: id,
            generation: 4,
            amk_epoch: 1,
            current_amk_epoch: current,
            kdf_salt: vec![2; 16],
            amk_wrap: wrap_amk(pw_key, id, 1, master),
            display_name: shared::EncryptedPair { ct: "n".into(), iv: "i".into() },
            public_key: Some(public_key_of(&sk)),
            private_key: wrap_key(master, WrapUse::PrivateKey, &sk),
        }
    }

    /// SPEC 15.10.7 A5 (backlog 0.118): undoing a reset on a device pinned above the served epoch is
    /// the account fault, even with the password that opens the retired generation: no undo is built
    /// and no key handed back. With no pin, or a pin at or below the served epoch, the undo is made at
    /// the served epoch plus one, as before.
    #[test]
    fn an_undo_below_the_pinned_epoch_is_a_server_fault_and_builds_nothing() {
        let (pw, master) = (generate_key(), generate_key());
        let retired = retired_at(2, &pw, &master);
        for key in [pw, generate_key()] {
            assert_fault(Some(undo_request("a@b.c".into(), vec![1; 32], &key, &retired, Some(3), None)));
        }

        for pinned in [None, Some(1), Some(2)] {
            let (undo, opened) = undo_request("a@b.c".into(), vec![1; 32], &pw, &retired, pinned, None).expect("built");
            assert_eq!(opened, master, "{pinned:?}");
            assert_eq!(undo.expected_amk_epoch, Some(2));
            assert_eq!(open_amk(&pw, retired.account_id, 3, &undo.amk_wrap), Some(master));
        }
        let wrong = undo_request("a@b.c".into(), vec![1; 32], &generate_key(), &retired, None, None).unwrap_err();
        assert!(crate::auth::account_key::is_account_key_changed(&wrong), "{wrong:?}");
    }

    /// Backlog 0.1055: an undone reset, or a recovery with a retired generation, brings that
    /// generation's keypair back with its master key wrapped unmarked at the current epoch plus one,
    /// above a pin past epoch 0. A sign-in on it keeps "Securing...": no keypair was replaced.
    #[test]
    fn a_restored_generation_keeps_securing_its_keypair_not_replaced() {
        use crate::auth::credentials::sign_in_key;
        use crate::held_writes::securing_at_sign_in;
        let (pw, recovered_pw, master) = (generate_key(), generate_key(), generate_key());
        let retired = retired_at(3, &pw, &master);
        let id = retired.account_id;
        let served = |epoch: i32, amk_wrap: Option<shared::EncryptedPair>| Account {
            id,
            amk_epoch: epoch,
            amk_wrap,
            public_key: retired.public_key.clone(),
            private_key: retired.private_key.clone(),
            ..Default::default()
        };
        let (undo, _) = undo_request("a@b.c".into(), vec![1; 32], &pw, &retired, Some(2), None).expect("built");
        for (typed, wrap) in [(pw, Some(undo.amk_wrap)), (recovered_pw, wrap_amk(&recovered_pw, id, 4, &master))] {
            let mut state = crate::common::LocalStorageState::default();
            securing_at_sign_in(&mut state, &served(2, crate::crypto::wrap_amh(&pw, id, 2, &master)), Some(2), true, None, &master);
            assert_eq!(state.securing, vec![id]);
            let restored = served(4, wrap);
            let key = sign_in_key(&restored, &typed, Some(2), &[]).expect("signs in on the restored generation");
            assert_eq!(key, master);
            securing_at_sign_in(&mut state, &restored, Some(2), false, None, &key);
            assert_eq!(state.securing, vec![id], "the retired keypair is back, none replaced");
        }
    }

    /// Backlog 0.552 (b2), 37.135: the generation a compromise rotation retired may hold the marked
    /// wrap of its gap, the old master key under the new password. Undoing to it would bring that
    /// key back, so no undo is built.
    #[test]
    fn a_retired_marked_wrap_is_never_restored() {
        let (pw, master) = (generate_key(), generate_key());
        let mut retired = retired_at(2, &pw, &master);
        retired.amk_wrap = crate::crypto::wrap_amh(&pw, retired.account_id, 1, &master);
        let refused = undo_request("a@b.c".into(), vec![1; 32], &pw, &retired, None, None).unwrap_err();
        assert!(crate::auth::account_key::is_account_key_changed(&refused), "{refused:?}");
    }

    #[test]
    fn a_moved_membership_epoch_means_push_not_forget() {
        let account = Account { id: uuid::Uuid::from_u128(1), membership_epoch: 1, ..Default::default() };
        let mut state = crate::common::LocalStorageState::default();
        assert!(memberships_reset(&state, &account));
        state.membership_epochs.insert(account.id, 1);
        assert!(!memberships_reset(&state, &account));
        assert!(!memberships_reset(&crate::common::LocalStorageState::default(), &Account::default()));
    }
}
