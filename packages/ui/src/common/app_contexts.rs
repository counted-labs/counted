use api::auth::auth_controller::me;
use dioxus::prelude::*;
use shared::Account;
use uuid::Uuid;

use crate::friends::friends_service::Unsent;
use super::{is_client_outdated_error, read_from_ls, read_queue, LocalStorageState, Queue};
use crate::crypto::key_from_fragment;
use crate::i18n::{set_language, use_init_locale};
use crate::tid;

/// A one-off message raised from anywhere and rendered once, by `AppLayout`. It carries its own
/// severity: a failure raised through here has to read as a failure, not as a green confirmation.
#[derive(Clone, PartialEq, Debug)]
pub struct Flash {
    pub msg: String,
    pub kind: FlashKind,
    /// Takes back what the message tells. Its toast stays until it is tapped or another one comes,
    /// and comes back after a failure or a warning.
    pub undo: Option<Undo>,
}

/// Bumped when the session ends: a toast on screen must not write its undo into the next one.
static ENDED_SESSIONS: GlobalSignal<u32> = Signal::global(|| 0);

pub fn drop_undos() {
    *ENDED_SESSIONS.write() += 1;
}

pub fn ended_sessions() -> u32 {
    ENDED_SESSIONS()
}

/// Two are equal only when they are the same closure.
#[derive(Clone)]
pub struct Undo(std::rc::Rc<dyn Fn()>);

impl Undo {
    pub fn run(&self) {
        (self.0)()
    }
}

impl PartialEq for Undo {
    fn eq(&self, other: &Self) -> bool {
        std::rc::Rc::ptr_eq(&self.0, &other.0)
    }
}

impl std::fmt::Debug for Undo {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("Undo")
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum FlashKind {
    Success,
    Error,
    /// Worth knowing, nothing failed: a budget nearly or over spent.
    Warning,
    /// Neither a success nor a failure: no icon, no haptic, read politely.
    Neutral,
}

impl Flash {
    pub fn ok(msg: impl Into<String>) -> Self {
        Self { msg: msg.into(), kind: FlashKind::Success, undo: None }
    }

    /// `undo` must not hold a callback of the page raising it: the toast outlives the page.
    pub fn undoable(msg: impl Into<String>, undo: impl Fn() + 'static) -> Self {
        Self { undo: Some(Undo(std::rc::Rc::new(undo))), ..Self::ok(msg) }
    }

    pub fn err(msg: impl Into<String>) -> Self {
        Self { msg: msg.into(), kind: FlashKind::Error, undo: None }
    }

    pub fn warn(msg: impl Into<String>) -> Self {
        Self { msg: msg.into(), kind: FlashKind::Warning, undo: None }
    }

    pub fn neutral(msg: impl Into<String>) -> Self {
        Self { msg: msg.into(), kind: FlashKind::Neutral, undo: None }
    }
}

/// Invitations the create or edit modal could not send. The modal closes regardless, so it hands
/// them to the project page, which offers to send them again.
#[derive(Clone, PartialEq)]
pub struct InviteRetry {
    pub project_id: Uuid,
    pub unsent: Unsent,
}

/// The invitation just accepted, read once by the "who are you?" picker it leads to: who sent it,
/// and which participant they created for this person.
#[derive(Clone, PartialEq)]
pub struct AcceptedInvite {
    pub project_id: Uuid,
    pub from_email: String,
    pub project_name: Option<String>,
    pub preselection: crate::friends::invite_participant::Preselection,
}

/// Whether `me()` has come back yet, whatever it said.
///
/// `Signal<Option<Account>>` is `None` for an anonymous user *and* while the call is in flight, so
/// a page that renders one thing for each needs this to tell them apart - without it the settings
/// page flashes its sign-in card at someone who is signed in. A newtype rather than a
/// `Signal<bool>`: contexts are keyed by type and that one is already taken by `is_online`.
#[derive(Clone, Copy, PartialEq)]
pub struct AuthResolved(pub bool);

/// `me()` answered in this run, so `Signal<Option<Account>>` says whether a session exists: unlike
/// [`AuthResolved`], false after a failed call. Login and logout keep the account right from then on.
#[derive(Clone, Copy, PartialEq)]
pub struct MeAnswered(pub bool);

/// Bumped by whoever cannot go on until `me()` answers (`rotation_flow::Holder::current`): after a
/// failed boot call it asks again, once per bump, never on a timer.
#[derive(Clone, Copy, PartialEq)]
pub struct MeRetry(pub u32);

/// The server answered `me()`, at boot or after an hour away, with a 426: this build is below its floor. Only a
/// native app can end up here (web sends no version), and `UpdateRequiredScreen` covers the whole
/// app while it is true. Newtype for the same reason as [`AuthResolved`].
#[derive(Clone, Copy, PartialEq)]
pub struct UpdateRequired(pub bool);

/// The current project's E2EE key. A newtype for the same reason as [`AuthResolved`]: bare
/// `Signal<Option<[u8; 32]>>` is the *account* key, so without it, providing the project key above
/// the login or settings pages silently shadows the account key.
#[derive(Clone, Copy)]
pub struct ProjectKey(pub Signal<Option<[u8; 32]>>);

/// Reconciles this device's language with the account's, once `me()` has answered.
///
/// **The account wins on load; any pick pushes up.** No timestamps, no merge - the account's value
/// is the one the user last chose *as a user*, and adopting it is what makes a new device speak the
/// right language after login. When the account has none yet, this device's choice seeds it, which
/// is how an existing account gets its first blob.
///
/// Compares against the stored choice rather than `current_lang()`: the latter subscribes to the
/// locale signal, and this runs inside the effect that calls `me()` - which would then re-fetch the
/// account on every language change.
fn adopt_account_language(auth: Signal<Option<Account>>, account: &Account, key: [u8; 32]) {
    let stored = read_from_ls().language;
    match crate::preferences::account_language(account, &key) {
        Some(code) => {
            if stored.as_deref() != Some(code.as_str()) {
                set_language(&code);
            }
        }
        None => {
            if let Some(local) = stored {
                crate::preferences::push_language(auth, account, key, local);
            }
        }
    }
}

/// Registers every global context shared by all entry points (web, mobile).
/// Call this at the top of the root `app()` component before any other hook.
/// Each entry point then registers only its own platform-specific contexts
/// (e.g. NativeClipboardReader).
pub fn use_app_contexts() {
    // First, and before any conditional hook: `use_init_locale` calls `use_server_cached`, which
    // matches the server's hydration payload by hook order.
    let initial_lang = use_init_locale();

    let ls_state = read_from_ls();
    // The account key is derived from the password at login and persisted; without it a
    // reloaded session cannot decrypt the display name and falls back to the email.
    let restored_key = ls_state
        .account_key
        .as_deref()
        .and_then(|k| key_from_fragment(k).ok());
    let stored_lang = ls_state.language.clone();

    let auth: Signal<Option<Account>> = use_context_provider(|| Signal::new(None));
    let auth_resolved: Signal<AuthResolved> =
        use_context_provider(|| Signal::new(AuthResolved(false)));
    let me_answered: Signal<MeAnswered> = use_context_provider(|| Signal::new(MeAnswered(false)));
    crate::expenses::helpers::my_spending::use_parked_rules_claim(me_answered, auth);
    let mut me_retry: Signal<MeRetry> = use_context_provider(|| Signal::new(MeRetry(0)));
    let mut asking_me = use_signal(|| false);
    let mut me_delay = use_signal(|| ME_RETRY_FIRST_MS);
    let update_required: Signal<UpdateRequired> =
        use_context_provider(|| Signal::new(UpdateRequired(false)));
    let account_enc_key: Signal<Option<[u8; 32]>> =
        use_context_provider(|| Signal::new(restored_key));
    let _flash: Signal<Option<Flash>> = use_context_provider(|| Signal::new(None));
    let _invite_retry: Signal<Option<InviteRetry>> = use_context_provider(|| Signal::new(None));
    let _accepted_invite: Signal<Option<AcceptedInvite>> =
        use_context_provider(|| Signal::new(None));
    let ls_ctx: Signal<LocalStorageState> = use_context_provider(|| Signal::new(ls_state));
    // No Signal<bool> for is_mobile: it would collide with is_online (contexts are keyed by type).
    // Always true on web; updated by DOM events on mobile native.
    // Never false on web: a write the network refuses stays queued and retries on the next write.
    let is_online: Signal<bool> = use_context_provider(|| Signal::new(true));
    // Write queue for every expense add, edit and delete - persisted to localStorage/file; drained at
    // once when online, on reconnect otherwise.
    let _pending_ops: Signal<Queue> =
        use_context_provider(|| Signal::new(read_queue()));
    // Bumped after successful queue replay so child page resources re-execute.
    let _resource_version: Signal<u64> = use_context_provider(|| Signal::new(0u64));
    // Personal badges (docs/plans/gamification.md): this device's copy, read once like the queue.
    let badges: crate::badges::Badges =
        use_context_provider(|| crate::badges::Badges(Signal::new(crate::badges::read_store())));

    // Language, post-mount. Comparing captured values rather than reading the locale signal keeps
    // this effect from re-running on its own write.
    use_effect(move || {
        // An explicit choice wins over anything inferred. On web the server already applied it from
        // the cookie, so this only fires when the cookie was cleared - one repaint, same shape as
        // `onboarding_seen`.
        if let Some(code) = stored_lang.as_deref() {
            if code != initial_lang {
                set_language(code);
            }
        } else {
            // Nothing chosen. On web the server inferred from `Accept-Language` and the first render is
            // already right. Mobile and desktop had no request to infer from, so ask the WebView for the
            // device language - and do not persist it, so it keeps following the device until the user
            // picks something. `device_lang` returns None for a language we do not ship, which leaves
            // the English fallback in place.
            #[cfg(not(target_arch = "wasm32"))]
            {
                let already = initial_lang.clone();
                spawn(async move {
                    if let Some(code) = crate::i18n::device_lang().await {
                        // Re-read rather than trusting the check above: `device_lang` awaits the
                        // WebView, and `me()` can land first and adopt the account's language - which
                        // `set_language` records here. Without this, signing in on a phone whose
                        // system language differs would lose the account's choice to a race.
                        if read_from_ls().language.is_none() && code != already {
                            crate::i18n::apply_inferred_language(code);
                        }
                    }
                });
            }
        }
    });

    use_effect(move || {
        if crate::auth::account_key::ACCOUNT_KEY_STALE() {
            spawn(async move {
                crate::auth::account_key::settle_stale(ls_ctx, account_enc_key, auth).await;
                *crate::auth::account_key::ACCOUNT_KEY_STALE.write() = false;
            });
        }
    });

    use_effect(move || {
        let asked = me_retry().0;
        if *asking_me.peek() || me_answered.peek().0 {
            return;
        }
        asking_me.set(true);
        let mut auth = auth;
        let mut auth_resolved = auth_resolved;
        let mut me_answered = me_answered;
        let mut update_required = update_required;
        let mut account_enc_key = account_enc_key;
        spawn(async move {
            // The demo is anonymous whatever cookie the browser holds: an account would escrow the
            // throwaway project and sync the sandbox's store with the real one.
            if crate::common::persist::is_demo() {
                me_answered.set(MeAnswered(true));
                auth_resolved.set(AuthResolved(true));
                return;
            }
            let re_read = crate::auth::account_key::RE_READS.write().ask();
            match me().await {
                Ok(account) => {
                    let latest = crate::auth::account_key::RE_READS.write().answer(re_read);
                    if let (Some(a), Some(_)) = (&account, account_enc_key.peek().as_ref()) {
                        crate::common::update_ls_if_changed(ls_ctx, |state| {
                            crate::auth::account_key::adopt_owner(state, a.id);
                        });
                    }
                    let followed = account.as_ref().is_some_and(|a| crate::auth::account_key::follows_another(&read_from_ls(), auth.peek().as_ref(), account_enc_key.peek().as_ref(), a));
                    if followed && !latest {
                        asking_me.set(false);
                        me_retry.write().0 += 1;
                        return;
                    }
                    let tab_key = match &account {
                        Some(a) if followed => crate::auth::account_key::follow_session(ls_ctx, account_enc_key, auth, a),
                        _ => account_enc_key(),
                    };
                    let held = match (&account, tab_key) {
                        (Some(a), Some(key)) => {
                            use crate::auth::account_key::{note_fault, reconcile, remember, sign_out_stale, Reconciled};
                            let stored = read_from_ls();
                            let reconciled = reconcile(a, &key, crate::auth::account_key::epoch_of(&stored, &key).unwrap_or(stored.held_amk_epoch()));
                            if reconciled != Reconciled::Lost {
                                note_fault(ls_ctx, a, &reconciled, &key);
                            }
                            match reconciled {
                                Reconciled::Unchanged => Some(key),
                                Reconciled::Rewound | Reconciled::KeypairFault => None,
                                Reconciled::CaughtUp(amk) => {
                                    remember(ls_ctx, a, &amk);
                                    account_enc_key.set(Some(amk));
                                    Some(amk)
                                }
                                Reconciled::Lost if followed => {
                                    account_enc_key.set(None);
                                    None
                                }
                                Reconciled::Lost => match crate::held_writes::landed_before_sign_out(ls_ctx, auth, account_enc_key, a) {
                                    Some(amk) => Some(amk),
                                    None => {
                                        sign_out_stale(ls_ctx, account_enc_key, auth).await;
                                        me_answered.set(MeAnswered(true));
                                        auth_resolved.set(AuthResolved(true));
                                        return;
                                    }
                                },
                            }
                        }
                        _ => None,
                    };
                    let account = match (account, held) {
                        (Some(a), Some(key)) => {
                            let a = crate::auth::credentials::ensure_keypair(a, &key).await;
                            let a = crate::auth::credentials::ensure_kem_key(a, &key).await;
                            let a = crate::auth::identity_key::ensure_identity_key(a, &key).await;
                            let typed = crate::friends::friends_service::private_key_is_typed(&a, &key);
                            crate::common::update_ls_if_changed(ls_ctx, |state| {
                                if typed {
                                    state.saw_typed_wrap(a.id);
                                }
                            });
                            crate::preferences::sync_personal_project(&a, Some(&key), ls_ctx);
                            let a = crate::preferences::name_held_personal(a, key).await;
                            crate::badges::adopt(badges.0, &a, &key);
                            adopt_account_language(auth, &a, key);
                            Some(a)
                        }
                        (Some(a), None) => {
                            crate::preferences::sync_personal_project(&a, None, ls_ctx);
                            Some(a)
                        }
                        (None, _) => None,
                    };
                    auth.set(account);
                    me_answered.set(MeAnswered(true));
                }
                // Only the explicit refusal; offline and server failures leave the app usable.
                Err(e) if is_client_outdated_error(&e) => update_required.set(UpdateRequired(true)),
                // No answer with the network believed there: asked again later. Offline, the
                // reconnect asks.
                Err(_) if *is_online.peek() => {
                    let delay = *me_delay.peek();
                    me_delay.set((delay * 2).min(ME_RETRY_MAX_MS));
                    let mut me_retry = me_retry;
                    spawn(async move {
                        crate::common::sleep(delay).await;
                        if !me_answered.peek().0 {
                            me_retry.write().0 += 1;
                        }
                    });
                }
                Err(_) => {}
            }
            // Set even when the call failed: the page has learned everything it is going to, and
            // leaving it false forever would leave a skeleton spinning behind an offline device.
            if !auth_resolved.peek().0 {
                auth_resolved.set(AuthResolved(true));
            }
            asking_me.set(false);
            if !me_answered.peek().0 && me_retry.peek().0 != asked {
                me_retry.write().0 += 1;
            }
        });
    });

    super::returned::use_returned(super::returned::ACCOUNT_STALE_MS, move || {
        if !me_answered.peek().0 || crate::common::persist::is_demo() {
            return;
        }
        let before = auth.peek().clone();
        if before.is_none() && cfg!(target_arch = "wasm32") {
            return;
        }
        let (mut auth, mut me_answered, mut flash, mut update_required) = (auth, me_answered, _flash, update_required);
        spawn(async move {
            let answer = me().await;
            if matches!(&answer, Err(e) if is_client_outdated_error(e)) {
                #[cfg(not(target_arch = "wasm32"))]
                while a_sheet_is_open().await {
                    crate::common::sleep(SHEET_POLL_MS).await;
                }
                update_required.set(UpdateRequired(true));
                return;
            }
            let Some(before) = before.filter(|b| auth.peek().as_ref() == Some(b)) else { return };
            match answer {
                Ok(None) => {
                    crate::common::claim_tags::forget_tags_sent();
                    crate::expenses::helpers::my_spending::forget_parked_rules();
                    auth.set(None);
                    flash.set(Some(Flash::err(tid!("session-ended"))));
                }
                Ok(Some(account)) if account != before => {
                    me_answered.set(MeAnswered(false));
                    me_retry.write().0 += 1;
                }
                _ => {}
            }
        });
    });

    use_reconnect(is_online, move || {
        if !me_answered.peek().0 {
            me_retry.write().0 += 1;
        }
    });

    #[cfg(any(target_os = "android", target_os = "ios"))]
    use_effect(move || {
        let mut is_online = is_online;
        spawn(async move {
            let mut eval = document::eval(
                "dioxus.send(navigator.onLine ? 'online' : 'offline');
                 window.addEventListener('online',  () => dioxus.send('online'));
                 window.addEventListener('offline', () => dioxus.send('offline'));",
            );
            loop {
                match eval.recv::<String>().await {
                    Ok(msg) => is_online.set(msg == "online"),
                    Err(_) => break,
                }
            }
        });
    });
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    let _ = is_online;

    super::use_enter_advances_focus();
    super::use_push_registration();
}

/// The update screen never covers a form being filled.
#[cfg(not(target_arch = "wasm32"))]
async fn a_sheet_is_open() -> bool {
    document::eval("return !!document.querySelector('.modal.modal-open');").await.is_ok_and(|open| open == true)
}

#[cfg(not(target_arch = "wasm32"))]
const SHEET_POLL_MS: u32 = 2_000;
const ME_RETRY_FIRST_MS: u32 = 5_000;
const ME_RETRY_MAX_MS: u32 = 300_000;

/// Runs `then` each time the network comes back. `is_online` starts `true` on every platform, so
/// the first run is not a return.
pub fn use_reconnect(is_online: Signal<bool>, mut then: impl FnMut() + 'static) {
    let mut was_online = use_signal(|| true);
    use_effect(move || {
        let online = is_online();
        let back = online && !*was_online.peek();
        if *was_online.peek() != online {
            was_online.set(online);
        }
        if back {
            then();
        }
    });
}
