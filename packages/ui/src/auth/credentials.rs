//! The password stays here. Both entry points turn it into what the server is allowed to see -
//! a login proof - and into the account key, which never leaves the client at all.

use api::auth::auth_controller::{
    delete_account_with_proof, login, login_salt, logout, me, register, rewrap_private_key, set_keypair, verify_email,
    verify_email_salt,
};
use dioxus::fullstack::Json;
use dioxus::prelude::{ReadableExt, ServerFnError};
use shared::{
    errors, Account, DeleteAccount, EncryptedPair, Keypair, LoginPayload, LoginSalt, LoginSaltPayload,
    RegisterPayload, VerifyEmailPayload, VerifyEmailSaltPayload, AUTH_VERSION_CURRENT,
    LOGIN_SALT_LENGTH, MAX_PASSWORD_LENGTH, MIN_PASSWORD_LENGTH,
};

use crate::auth::account_key::{held_at, is_securing, marked_key, master_key, rewound, securing_error_for, usable};
use crate::auth::identity_key::ensure_identity_key;
use crate::held_writes::securing_at_sign_in;
use crate::common::request_once;
use crate::common::{flush_session, read_from_ls, write_to_ls};
use crate::crypto::{
    derive_account_key_v1, derive_login_proof, generate_kdf_salt, generate_keypair,
    open_wrap, public_key_of, wrap_key, WrapUse,
};

/// Length bounds moved off the server when it stopped seeing the password. The HTML `minlength`
/// on the form is a hint, not enforcement; this is the check.
pub fn password_error_key(password: &str) -> Option<&'static str> {
    if password.len() < MIN_PASSWORD_LENGTH {
        return Some("error-password-too-short");
    }
    if password.len() > MAX_PASSWORD_LENGTH {
        return Some("error-invalid-password");
    }
    None
}

/// Asks for the salt, derives the proof, signs in, then derives the account key from the salt
/// the account carries.
///
/// `lang` is read by the caller rather than here: `i18n::current_lang()` consumes the Dioxus
/// context and panics outside a scope that holds it.
pub async fn sign_in(
    email: String,
    password: &str,
    lang: String,
) -> Result<(Account, [u8; 32]), ServerFnError> {
    let salt = checked(login_salt(Json(LoginSaltPayload { email: email.clone() })).await?)?;
    let forms = password_forms(password);
    let mut tried = forms.iter().peekable();
    let (account, password) = loop {
        let Some(form) = tried.next() else { return Err(ServerFnError::new(errors::INVALID_CREDENTIALS)) };
        let proof = login_proof(salt.auth_version, form, salt.salt.clone()).await?;
        match login(Json(LoginPayload { email: email.clone(), proof, lang: Some(lang.clone()) })).await {
            Ok(account) => break (account, form),
            Err(e) if tried.peek().is_some() && is_invalid_credentials(&e) => continue,
            Err(e) => return Err(e),
        }
    };
    flush_session();
    let account_key = account_key_of(&account, password).await?;
    let account = ensure_keypair(account, &account_key).await;
    let account = ensure_kem_key(account, &account_key).await;
    let account = ensure_identity_key(account, &account_key).await;
    Ok((account, account_key))
}

/// Gives an account its ML-KEM-768 key, the post-quantum half of its hybrid keypair, at the first
/// start with its master key (docs/plans/key-lifecycle.md §7). Write-once server-side, so the
/// account is re-read afterwards; any failure leaves it for the next start.
pub async fn ensure_kem_key(account: Account, master: &[u8; 32]) -> Account {
    if !may_create_kem_key(&account) {
        return account;
    }
    let seed = crate::hybrid::generate_kem_seed();
    let Some(private_key) = crate::crypto::wrap_kem_seed(master, &seed) else { return account };
    let keypair = shared::KemKeypair {
        public_key: crate::hybrid::kem_public_key(&seed),
        private_key,
        amk_epoch: Some(account.amk_epoch),
        amk_account: Some(account.id),
    };
    let sent = api::auth::auth_controller::set_kem_key(Json(keypair)).await;
    crate::auth::account_key::note(&sent);
    if sent.is_err() {
        return account;
    }
    reread(account, me().await.ok().flatten())
}

/// Deletes the account behind the password's proof, tried composed then raw like a sign-in
/// (security review 2026-11-02 L3), with the recovery key once a hold asked for it (backlog 0.68,
/// 0.94).
pub async fn delete_with_password(account: &Account, password: &str, key_text: Option<&str>) -> Result<(), ServerFnError> {
    let recovery_auth = match key_text {
        Some(text) => {
            let key = crate::auth::recovery_key::parse(text).ok_or_else(|| ServerFnError::new(errors::RECOVERY_KEY_INVALID))?;
            Some(crate::auth::recovery_key::derive(&key, account.id).auth.to_vec())
        }
        None => None,
    };
    let salt = checked(login_salt(Json(LoginSaltPayload { email: account.email.clone() })).await?)?;
    let mut last = ServerFnError::new(errors::INVALID_CREDENTIALS);
    for form in password_forms(password) {
        let proof = login_proof(salt.auth_version, &form, salt.salt.clone()).await?;
        let request = DeleteAccount { proof, recovery_auth: recovery_auth.clone(), lang: crate::i18n::try_current_lang() };
        match delete_account_with_proof(Json(request)).await {
            Ok(()) => return Ok(()),
            Err(e) if is_invalid_credentials(&e) => last = e,
            Err(e) => return Err(e),
        }
    }
    Err(last)
}

/// Docs/plans/key-lifecycle.md §4, D3: every new password is NFC-normalised before derivation.
pub fn nfc(password: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    password.nfc().collect()
}

/// What a typed password is tried as: its NFC form, then, only when that differs, the raw form a
/// password set before D3 was derived from.
pub fn password_forms(password: &str) -> Vec<String> {
    let normal = nfc(password);
    if normal == password {
        vec![normal]
    } else {
        vec![normal, password.to_string()]
    }
}

fn is_invalid_credentials(e: &ServerFnError) -> bool {
    matches!(e, ServerFnError::ServerError { message, .. } if message == errors::INVALID_CREDENTIALS)
}

pub fn is_deletion_held(e: &ServerFnError) -> bool {
    matches!(e, ServerFnError::ServerError { message, .. } if message == errors::DELETION_HELD)
}

/// The mailed link plus the password: the link alone no longer signs anyone in. Ends exactly
/// where `sign_in` does, with the session and the account key both on this device. A press after an
/// answer that never came sends the same proof again: the link it consumed serves no salt any more
/// (backlog 33.36).
pub async fn verify_and_sign_in(
    token: String,
    password: &str,
) -> Result<(Account, [u8; 32]), ServerFnError> {
    let forms = password_forms(password);
    let action = request_once::action(&[b"verify_email", token.as_bytes(), password.as_bytes()]);
    let (account, password) = match request_once::kept::<(VerifyEmailPayload, usize)>(&action) {
        Some((id, (payload, form))) => (request_once::sent(action, id, verify_email(Json(payload))).await?, &forms[form]),
        None => verify_with(action, &token, &forms).await?,
    };
    flush_session();
    let account_key = account_key_of(&account, password).await?;
    let account = ensure_keypair(account, &account_key).await;
    let account = ensure_kem_key(account, &account_key).await;
    let account = ensure_identity_key(account, &account_key).await;
    Ok((account, account_key))
}

async fn verify_with<'a>(action: request_once::Action, token: &str, forms: &'a [String]) -> Result<(Account, &'a String), ServerFnError> {
    let salt = checked(verify_email_salt(Json(VerifyEmailSaltPayload { token: token.to_string() })).await?)?;
    let mut tried = forms.iter().enumerate().peekable();
    loop {
        let Some((index, form)) = tried.next() else { return Err(ServerFnError::new(errors::INVALID_CREDENTIALS)) };
        let payload = VerifyEmailPayload { token: token.to_string(), proof: login_proof(salt.auth_version, form, salt.salt.clone()).await? };
        let id = uuid::Uuid::new_v4();
        request_once::keep(action, id, (payload.clone(), index));
        match request_once::sent(action, id, verify_email(Json(payload))).await {
            Ok(account) => return Ok((account, form)),
            Err(e) if tried.peek().is_some() && is_invalid_credentials(&e) => continue,
            Err(e) => return Err(e),
        }
    }
}

/// The served salt, refused unless it is the current scheme's: a v1 answer for a v2 account makes
/// the proof about five times cheaper to guess offline, and no v1 account is left (audit
/// 2026-10-19 L2). A salt that is not 16 bytes would panic Argon2, which freezes wasm (I1).
pub(crate) fn checked(salt: LoginSalt) -> Result<LoginSalt, ServerFnError> {
    if salt.auth_version != AUTH_VERSION_CURRENT || salt.salt.len() != LOGIN_SALT_LENGTH {
        return Err(ServerFnError::new(errors::INVALID_CREDENTIALS));
    }
    Ok(salt)
}

/// The account master key the password opens, checked against the served private key and this
/// device's pinned epoch (docs/plans/key-lifecycle.md §3). A marked wrap also ends the session it
/// opened, so no session without a key stays on the device (backlog 0.552 (b2)).
async fn account_key_of(account: &Account, password: &str) -> Result<[u8; 32], ServerFnError> {
    if account.kdf_salt.len() != LOGIN_SALT_LENGTH {
        return Err(ServerFnError::new(errors::INVALID_PAYLOAD));
    }
    let pw_key = account_key(password, account.kdf_salt.clone()).await?;
    let mut state = read_from_ls();
    let pinned = state.amk_epoch_pins.get(&account.id).copied();
    let key = sign_in_key(account, &pw_key, pinned, &held_at(&state, account.id, account.amk_epoch));
    match &key {
        Err(e) if is_securing(e) => {
            let _ = logout().await;
        }
        Ok(master) => {
            securing_at_sign_in(&mut state, account, pinned, marked_key(account, &pw_key).is_some(), crate::held_writes::HELD_PASSWORD.peek().as_ref(), master);
            write_to_ls(&state);
        }
        Err(_) => {}
    }
    key
}

/// `ACCOUNT_KEY_CHANGED` only when the password opens no master key at the served epoch; one that
/// opens but opens no served private key is the server fault of SPEC 15.8.1, and so is an epoch
/// below this device's pin (SPEC 15.10.7 A5).
/// A marked wrap answers "Securing...", no key kept (backlog 0.552 (b2)), but on a pinned device
/// that already `held` its key at the served epoch, which signs in on it to finish (SPEC 7.5 "The held
/// key", backlogs 37.137 (ii+), 37.140).
pub(crate) fn sign_in_key(account: &Account, pw_key: &[u8; 32], pinned: Option<i32>, held: &[[u8; 32]]) -> Result<[u8; 32], ServerFnError> {
    if rewound(account.amk_epoch, pinned) {
        return Err(crate::server_fault::fault_error());
    }
    if let Some(old) = marked_key(account, pw_key) {
        return match pinned.is_some() && held.contains(&old) {
            true if usable(account, &old) => Ok(old),
            true => Err(crate::server_fault::fault_error()),
            false => Err(securing_error_for(account)),
        };
    }
    let master = master_key(account, pw_key, pinned).ok_or_else(|| ServerFnError::new(errors::ACCOUNT_KEY_CHANGED))?;
    if !usable(account, &master) {
        return Err(crate::server_fault::fault_error());
    }
    Ok(master)
}

/// Seeds the keypair of an account that predates it, or re-wraps an untyped private key typed
/// (audit 2026-10-19 L1). The server keeps the first keypair it is given, so the
/// account is re-read afterwards rather than trusted: another device may have won. Any failure
/// leaves the account as it was - the next login tries again.
pub async fn ensure_keypair(account: Account, account_key: &[u8; 32]) -> Account {
    let sent = match account.public_key {
        None if !may_create_keypair(&account) => return account,
        None => match new_keypair(account_key, Some(account.amk_epoch)) {
            Some(keypair) => set_keypair(Json(Keypair { amk_account: Some(account.id), ..keypair })).await,
            None => return account,
        },
        Some(_) => match typed_rewrap(&account, account_key) {
            Some(keypair) => rewrap_private_key(Json(keypair)).await,
            None => return account,
        },
    };
    crate::auth::account_key::note(&sent);
    if sent.is_err() {
        return account;
    }
    reread(account, me().await.ok().flatten())
}

pub async fn sign_up(
    email: String,
    password: &str,
    account_key: &[u8; 32],
    display_name: EncryptedPair,
    kdf_salt: [u8; 16],
    had_anonymous_membership: bool,
    lang: String,
) -> Result<(), ServerFnError> {
    let login_salt = generate_kdf_salt();
    let proof = login_proof(AUTH_VERSION_CURRENT, &nfc(password), login_salt.to_vec()).await?;
    register(Json(RegisterPayload {
        email,
        proof,
        login_salt: login_salt.to_vec(),
        display_name,
        kdf_salt: kdf_salt.to_vec(),
        had_anonymous_membership,
        keypair: new_keypair(account_key, None),
        lang: Some(lang),
    }))
    .await
}

pub async fn account_key(password: &str, salt: Vec<u8>) -> Result<[u8; 32], ServerFnError> {
    let password = password.to_owned();
    off_ui_thread(move || derive_account_key_v1(&password, &salt)).await
}

pub(crate) async fn login_proof(auth_version: i16, password: &str, salt: Vec<u8>) -> Result<Vec<u8>, ServerFnError> {
    let password = password.to_owned();
    Ok(off_ui_thread(move || derive_login_proof(auth_version, &password, &salt)).await?.to_vec())
}

/// On both phones the Dioxus event loop is the platform UI thread (see `scan.rs`), and a 64 MiB
/// Argon2id run there freezes the app. WASM has one thread: it yields a frame instead, so the
/// spinner repaints between two runs.
async fn off_ui_thread(
    derive: impl FnOnce() -> Result<[u8; 32], String> + Send + 'static,
) -> Result<[u8; 32], ServerFnError> {
    #[cfg(target_arch = "wasm32")]
    let derived = {
        crate::common::next_paint().await;
        derive()
    };
    #[cfg(not(target_arch = "wasm32"))]
    let derived = {
        use std::sync::{Arc, Mutex};
        type Slot = Arc<Mutex<Option<Result<[u8; 32], String>>>>;
        let slot: Slot = Arc::new(Mutex::new(None));
        let out = slot.clone();
        std::thread::spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(derive))
                .unwrap_or_else(|_| Err("argon2 panicked".to_string()));
            if let Ok(mut guard) = out.lock() {
                *guard = Some(result);
            }
        });
        loop {
            if let Some(done) = slot.lock().ok().and_then(|mut g| g.take()) {
                break done;
            }
            crate::common::sleep(KDF_POLL_MS).await;
        }
    };
    derived.map_err(ServerFnError::new)
}

#[cfg(not(target_arch = "wasm32"))]
const KDF_POLL_MS: u32 = 20;

/// A fresh X25519 keypair, private half wrapped under the account key. `None` only if wrapping
/// fails, in which case the account seeds one at its next login instead.
pub fn new_keypair(account_key: &[u8; 32], amk_epoch: Option<i32>) -> Option<Keypair> {
    let (public_key, private) = generate_keypair();
    Some(Keypair { public_key, private_key: wrap_key(account_key, WrapUse::PrivateKey, &private)?, amk_epoch, amk_account: None })
}

/// SPEC 15.8.1: a key is made only when none is stored for the account, neither its public half
/// nor its wrap. Anything else missing is a server fault (`identity_fault`), never a new key.
pub fn may_create_keypair(account: &Account) -> bool {
    account.public_key.is_none() && account.private_key.is_none()
}

pub fn may_create_kem_key(account: &Account) -> bool {
    account.kem_public_key.is_none() && account.kem_private_key.is_none()
}

/// A half of the account's keypair served without the other, or a wrap the master key does not
/// open: the server lost or altered it (SPEC 15.8.1). A wrap that opens to another public key is
/// the mismatch banner's (security review 2026-11-02 H1).
pub fn identity_fault(account: &Account, master: &[u8; 32], raw_ok: bool) -> bool {
    let x25519 = match (&account.public_key, &account.private_key) {
        (None, None) => false,
        (Some(_), Some(wrapped)) => crate::crypto::unwrap_key(master, WrapUse::PrivateKey, wrapped, raw_ok).is_none(),
        _ => true,
    };
    let kem = match (&account.kem_public_key, &account.kem_private_key) {
        (None, None) => false,
        (Some(_), Some(wrapped)) => crate::crypto::open_kem_seed(master, wrapped).is_none(),
        _ => true,
    };
    x25519 || kem
}

/// The same private key wrapped typed, when the stored one is untyped. Not on a device that already
/// refuses untyped wraps for the account, which would turn a served one into a trusted one, nor for
/// a key whose public half is not the served one (M2's warning).
fn typed_rewrap(account: &Account, account_key: &[u8; 32]) -> Option<Keypair> {
    let opened = open_wrap(account_key, WrapUse::PrivateKey, account.private_key.as_ref()?)?;
    let public_key = account.public_key.clone()?;
    if opened.typed || public_key_of(&opened.key) != public_key || !read_from_ls().raw_wraps_ok(account.id) {
        return None;
    }
    Some(Keypair { public_key, private_key: wrap_key(account_key, WrapUse::PrivateKey, &opened.key)?, amk_epoch: Some(account.amk_epoch), amk_account: Some(account.id) })
}

/// The account served back after a write, kept only at the epoch the master key opened: the
/// identity wrap is not bound to an epoch, so an epoch raised here would raise the epoch pin in
/// `note_own` (backlog 0.797).
fn reread(account: Account, fresh: Option<Account>) -> Account {
    match fresh {
        Some(fresh) if fresh.id == account.id && fresh.amk_epoch == account.amk_epoch => fresh,
        _ => account,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::LocalStorageState;
    use crate::crypto::{generate_key, key_to_fragment, wrap_kem_seed};
    use crate::hybrid::{generate_kem_seed, kem_public_key};

    fn keyed(master: &[u8; 32]) -> Account {
        let (sk, seed) = (generate_key(), generate_kem_seed());
        Account {
            public_key: Some(public_key_of(&sk)),
            private_key: wrap_key(master, WrapUse::PrivateKey, &sk),
            kem_public_key: Some(kem_public_key(&seed)),
            kem_private_key: wrap_kem_seed(master, &seed),
            ..Default::default()
        }
    }

    /// Backlog 0.797: the account served back after a key write is kept only for this account at
    /// the epoch opened; another epoch or account keeps the one judged before.
    #[test]
    fn a_reread_at_another_epoch_is_not_taken() {
        let account = Account { id: uuid::Uuid::from_u128(1), amk_epoch: 2, email: "before".into(), ..Default::default() };
        let fresh = Account { email: "after".into(), ..account.clone() };
        assert_eq!(reread(account.clone(), Some(fresh.clone())).email, "after");
        assert_eq!(reread(account.clone(), None).email, "before");
        for other in [Account { amk_epoch: 3, ..fresh.clone() }, Account { amk_epoch: 1, ..fresh.clone() }, Account { id: uuid::Uuid::from_u128(2), ..fresh.clone() }] {
            assert_eq!(reread(account.clone(), Some(other)).email, "before");
        }
    }

    /// SPEC 15.8.1: a key is made only when none is stored for the account. A wrap served without
    /// its public half is a server that lost a column, and a new key would overwrite the wrap.
    #[test]
    fn a_wrap_served_without_its_public_key_makes_no_new_key() {
        let master = generate_key();
        let mut lost = keyed(&master);
        lost.public_key = None;
        lost.kem_public_key = None;
        assert!(!may_create_keypair(&lost));
        assert!(!may_create_kem_key(&lost));
        assert!(identity_fault(&lost, &master, false));
    }

    #[test]
    fn an_account_with_no_key_stored_gets_one() {
        let fresh = Account::default();
        assert!(may_create_keypair(&fresh));
        assert!(may_create_kem_key(&fresh));
        assert!(!identity_fault(&fresh, &generate_key(), true));
    }

    #[test]
    fn a_wrap_that_does_not_open_or_is_missing_is_a_server_fault() {
        let master = generate_key();
        assert!(!identity_fault(&keyed(&master), &master, false), "a healthy account");
        assert!(identity_fault(&keyed(&generate_key()), &master, false), "wraps under another key");
        let mut no_wrap = keyed(&master);
        no_wrap.private_key = None;
        assert!(identity_fault(&no_wrap, &master, false));
        assert!(!may_create_keypair(&no_wrap));
        let mut no_kem_wrap = keyed(&master);
        no_kem_wrap.kem_private_key = None;
        assert!(identity_fault(&no_kem_wrap, &master, false));
        assert!(!may_create_kem_key(&no_kem_wrap));
    }

    /// Accounts from before the ML-KEM key, and the untyped wraps of builds before 3.2.6 on a device
    /// that never saw a typed one, are no fault.
    #[test]
    fn an_account_before_its_kem_key_and_an_untyped_wrap_are_no_fault() {
        let master = generate_key();
        let mut before_kem = keyed(&master);
        before_kem.kem_public_key = None;
        before_kem.kem_private_key = None;
        assert!(!identity_fault(&before_kem, &master, false));
        assert!(may_create_kem_key(&before_kem));
        let sk = generate_key();
        let mut untyped = keyed(&master);
        untyped.public_key = Some(public_key_of(&sk));
        untyped.private_key = crate::crypto::wrap_key_untyped(&master, WrapUse::PrivateKey, &sk);
        assert!(!identity_fault(&untyped, &master, true));
        assert!(identity_fault(&untyped, &master, false), "untyped after a typed one was seen");
    }

    /// SPEC 7.5, 15.8.1 (backlog 0.74): signing in past epoch 0, a private-key wrap that does not
    /// open under the master key the password opens is a server fault; a wrap the password does not
    /// open is a changed key, as before.
    #[test]
    fn signing_in_to_a_broken_keypair_is_a_server_fault_not_a_changed_key() {
        let (pw, amk) = (generate_key(), generate_key());
        let mut account = keyed(&amk);
        account.id = uuid::Uuid::from_u128(7);
        account.amk_epoch = 2;
        account.amk_wrap = crate::crypto::wrap_amk(&pw, account.id, 2, &amk);
        assert_eq!(sign_in_key(&account, &pw, Some(1), &[]).ok(), Some(amk));

        let healthy = account.clone();
        account.private_key = wrap_key(&generate_key(), WrapUse::PrivateKey, &generate_key());
        let faulted = sign_in_key(&account, &pw, Some(1), &[]).unwrap_err();
        assert!(crate::server_fault::is_server_fault(&faulted));
        assert_eq!(crate::common::error_key(&faulted), "fault-title");

        let moved = sign_in_key(&healthy, &generate_key(), Some(1), &[]).unwrap_err();
        assert!(crate::auth::account_key::is_account_key_changed(&moved));

        let mut epoch_zero = keyed(&pw);
        epoch_zero.private_key = wrap_key(&generate_key(), WrapUse::PrivateKey, &generate_key());
        assert_eq!(sign_in_key(&epoch_zero, &pw, None, &[]).ok(), Some(pw), "epoch 0 unchanged");
    }

    /// Backlog 0.552 (b2), 37.135: a wrap marked `amh` holds the master key a compromise rotation is
    /// replacing. Signing in keeps no key from it and says "Securing...", pinned or not; a pin above
    /// it stays the fault, and another password the changed key.
    #[test]
    fn signing_in_on_a_marked_wrap_keeps_no_key_and_says_securing() {
        let (pw, amk) = (generate_key(), generate_key());
        let mut account = keyed(&amk);
        account.id = uuid::Uuid::from_u128(7);
        account.amk_epoch = 2;
        account.amk_wrap = crate::crypto::wrap_amh(&pw, account.id, 2, &amk);

        for pinned in [None, Some(1), Some(2)] {
            let securing = sign_in_key(&account, &pw, pinned, &[]).unwrap_err();
            assert_eq!(crate::common::error_key(&securing), "security-securing", "{pinned:?}");
            assert!(crate::common::answered(&securing));
            assert!(crate::auth::account_key::is_securing(&securing));
        }
        assert!(crate::server_fault::is_server_fault(&sign_in_key(&account, &pw, Some(3), &[]).unwrap_err()));
        let moved = sign_in_key(&account, &generate_key(), None, &[]).unwrap_err();
        assert!(crate::auth::account_key::is_account_key_changed(&moved));
    }

    fn marked_at_2(pw: &[u8; 32], amk: &[u8; 32]) -> Account {
        let mut account = keyed(amk);
        account.id = uuid::Uuid::from_u128(7);
        account.amk_epoch = 2;
        account.amk_wrap = crate::crypto::wrap_amh(pw, account.id, 2, amk);
        account
    }

    /// SPEC 7.5 "The held key" (backlogs 37.140, 37.137 (ii+)): a device that holds the marked
    /// wrap's key at the served epoch signs in on it, its current key after its own session ended,
    /// or the key a sign-out while securing set aside.
    #[test]
    fn a_device_holding_the_marked_key_at_the_served_epoch_signs_in_on_it() {
        let (pw, amk) = (generate_key(), generate_key());
        let account = marked_at_2(&pw, &amk);
        let mut state = LocalStorageState::default();
        state.remember_account_key(account.id, 2, key_to_fragment(&amk));
        assert_eq!(sign_in_key(&account, &pw, Some(2), &held_at(&state, account.id, 2)).ok(), Some(amk), "its own session ended (37.140)");

        state.securing.push(account.id);
        crate::auth::account_key::drop_account_key(&mut state, true);
        assert_eq!(state.account_key, None);
        assert_eq!(sign_in_key(&account, &pw, Some(2), &held_at(&state, account.id, 2)).ok(), Some(amk), "set aside at a sign-out (37.137)");
        let unpinned = sign_in_key(&account, &pw, None, &held_at(&state, account.id, 2)).unwrap_err();
        assert!(crate::auth::account_key::is_securing(&unpinned), "no pin: an earlier gap could not be told apart (g34)");
        state.remember_account_key(account.id, 2, key_to_fragment(&amk));
        assert!(state.previous_account_keys[&account.id].is_empty(), "taken back, no longer set aside");
    }

    /// The same marked wrap to a key the device does not hold, or holds at another epoch, stays
    /// "Securing...", keeping nothing; below the pin it stays the fault, and a held key that opens no
    /// served private key is the keypair fault (ProVerif g31, g34 to g36).
    #[test]
    fn a_marked_wrap_to_another_key_or_epoch_stays_securing() {
        let (pw, amk) = (generate_key(), generate_key());
        let account = marked_at_2(&pw, &amk);
        let securing = |held: &[[u8; 32]], pinned| sign_in_key(&account, &pw, pinned, held).is_err_and(|e| crate::auth::account_key::is_securing(&e));
        assert!(securing(&[generate_key()], Some(2)), "another key");

        let mut state = LocalStorageState::default();
        state.remember_account_key(account.id, 1, key_to_fragment(&amk));
        state.securing.push(account.id);
        crate::auth::account_key::drop_account_key(&mut state, true);
        assert!(held_at(&state, account.id, 2).is_empty());
        assert!(securing(&held_at(&state, account.id, 2), Some(1)), "held at an older epoch");

        let mut other = LocalStorageState::default();
        other.remember_account_key(uuid::Uuid::from_u128(8), 2, key_to_fragment(&amk));
        assert!(held_at(&other, account.id, 2).is_empty(), "another account's key");

        let mut earlier = account.clone();
        earlier.amk_epoch = 1;
        earlier.amk_wrap = crate::crypto::wrap_amh(&pw, account.id, 1, &amk);
        assert!(crate::server_fault::is_server_fault(&sign_in_key(&earlier, &pw, Some(2), &[amk]).unwrap_err()), "an earlier gap below the pin");

        let mut broken = account.clone();
        broken.private_key = wrap_key(&generate_key(), WrapUse::PrivateKey, &generate_key());
        assert!(crate::server_fault::is_server_fault(&sign_in_key(&broken, &pw, Some(2), &[amk]).unwrap_err()));
    }

    /// Backlog 37.137 (iii): "Securing..." at a sign-in carries the served recovery-key flag the login
    /// page picks its way out with.
    #[test]
    fn securing_at_sign_in_names_the_way_out() {
        let (pw, amk) = (generate_key(), generate_key());
        let mut account = marked_at_2(&pw, &amk);
        for has in [false, true] {
            account.has_recovery_key = has;
            let e = sign_in_key(&account, &pw, Some(2), &[]).unwrap_err();
            assert_eq!(crate::auth::account_key::securing_has_recovery_key(&e), Some(has));
        }
        assert_eq!(crate::auth::account_key::securing_has_recovery_key(&ServerFnError::new(errors::INVALID_CREDENTIALS)), None);
    }

    /// SPEC 15.10.7 A5 (backlog 0.116): an `amk_epoch` served below this device's pin is a rollback
    /// or a restore, never a key change: sign-in answers the server fault and keeps no key, whatever
    /// the password opens. A device with no pin cannot tell, and an epoch at or above the pin is
    /// checked as before.
    #[test]
    fn signing_in_below_the_pinned_epoch_is_a_server_fault_not_a_changed_key() {
        let (pw, amk) = (generate_key(), generate_key());
        let mut account = keyed(&amk);
        account.id = uuid::Uuid::from_u128(7);
        account.amk_epoch = 1;
        account.amk_wrap = crate::crypto::wrap_amk(&pw, account.id, 1, &amk);

        for key in [pw, generate_key()] {
            let faulted = sign_in_key(&account, &key, Some(2), &[]).unwrap_err();
            assert!(crate::server_fault::is_server_fault(&faulted), "{faulted:?}");
            assert_eq!(crate::common::error_key(&faulted), "fault-title");
        }
        let mut epoch_zero = keyed(&pw);
        epoch_zero.id = account.id;
        assert!(crate::server_fault::is_server_fault(&sign_in_key(&epoch_zero, &pw, Some(1), &[]).unwrap_err()), "a pin above epoch 0");

        assert_eq!(sign_in_key(&account, &pw, None, &[]).ok(), Some(amk), "a fresh device cannot tell");
        let fresh_moved = sign_in_key(&account, &generate_key(), None, &[]).unwrap_err();
        assert!(crate::auth::account_key::is_account_key_changed(&fresh_moved));

        assert_eq!(sign_in_key(&account, &pw, Some(1), &[]).ok(), Some(amk));
        let moved = sign_in_key(&account, &generate_key(), Some(1), &[]).unwrap_err();
        assert!(crate::auth::account_key::is_account_key_changed(&moved));
    }

    /// Audit 2026-10-19 L2 and I1: a server answering v1, or a salt Argon2 would panic on, gets
    /// the invalid-credentials error and no proof.
    #[test]
    fn only_a_current_sixteen_byte_salt_is_used() {
        let salt = |salt: Vec<u8>, auth_version| LoginSalt { salt, auth_version };

        assert!(checked(salt(vec![1; 16], AUTH_VERSION_CURRENT)).is_ok());
        assert!(checked(salt(vec![1; 16], shared::AUTH_VERSION_LEGACY)).is_err());
        assert!(checked(salt(vec![1; 4], AUTH_VERSION_CURRENT)).is_err());
        assert!(checked(salt(vec![], AUTH_VERSION_CURRENT)).is_err());
    }

    /// D3: a password typed decomposed derives from its composed form first, and its raw form is
    /// tried only when they differ.
    #[test]
    fn a_password_is_tried_composed_then_raw() {
        let decomposed = "café au lait!";
        assert_eq!(password_forms(decomposed), vec!["café au lait!".to_string(), decomposed.to_string()]);
        assert_eq!(password_forms("already composed"), vec!["already composed".to_string()]);
        assert_eq!(nfc("café"), nfc("café"));
    }

    #[test]
    fn password_bounds_are_enforced_client_side() {
        assert_eq!(password_error_key("short"), Some("error-password-too-short"));
        assert_eq!(password_error_key(&"x".repeat(11)), Some("error-password-too-short"));
        assert_eq!(password_error_key(&"x".repeat(12)), None);
        assert_eq!(password_error_key(&"x".repeat(129)), Some("error-invalid-password"));
        assert_eq!(password_error_key("long enough!"), None);
        assert_eq!(password_error_key(&"x".repeat(128)), None);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn password_error_keys_exist_in_the_fallback_locale() {
        let known = crate::i18n::locale_ids(crate::i18n::FALLBACK);
        for key in [password_error_key("s").unwrap(), password_error_key(&"x".repeat(129)).unwrap()] {
            assert!(known.contains(key), "{key} missing from en.ftl");
        }
    }
}
