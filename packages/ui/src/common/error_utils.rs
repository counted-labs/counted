use dioxus::fullstack::{RequestError, ServerFnError};
use crate::tid;

/// Every error the API can return, mapped to the message shown for it.
///
/// `shared::errors` documents its constants as values the client matches on - they are already
/// codes in all but name, so translating them needs no wire change and no server change. Anything
/// not listed here renders `error-generic`, which also means raw server text can never reach the
/// DOM.
const KEYS: &[(&str, &str)] = &[
    (shared::errors::INVALID_EMAIL, "error-invalid-email"),
    (shared::errors::INVALID_PASSWORD, "error-invalid-password"),
    (shared::errors::PASSWORD_TOO_SHORT, "error-password-too-short"),
    (shared::errors::INVALID_KDF_SALT, "error-invalid-kdf-salt"),
    (shared::errors::INVALID_LOGIN_PROOF, "error-invalid-password"),
    (shared::errors::CLIENT_OUTDATED, "error-client-outdated"),
    (shared::errors::INVALID_LINK, "error-invalid-link"),
    (shared::errors::BATCH_TOO_LARGE, "error-batch-too-large"),
    (shared::errors::MIXED_PROJECT_BATCH, "error-mixed-project-batch"),
    (shared::errors::INVALID_PAYLOAD, "error-invalid-payload"),
    (shared::errors::PAYERS_REQUIRED, "error-payers-required"),
    (shared::errors::DEBTORS_REQUIRED, "error-debtors-required"),
    (shared::errors::DUPLICATE_PARTICIPANT, "error-duplicate-participant"),
    (shared::errors::PARTICIPANT_NOT_IN_PROJECT, "error-participant-not-in-project"),
    (shared::errors::TOO_MANY_PARTICIPANTS, "error-too-many-participants"),
    (shared::errors::INVALID_PUBLIC_KEY, "error-invalid-public-key"),
    (shared::errors::INVALID_CREDENTIALS, "error-invalid-credentials"),
    (shared::errors::UNAUTHENTICATED, "error-unauthenticated"),
    (shared::errors::EMAIL_NOT_VERIFIED, "error-email-not-verified"),
    (shared::errors::CLAIM_PROOF_INVALID, "error-claim-proof-invalid"),
    (shared::errors::PROJECT_READ_ONLY, "error-generic"),
    (shared::errors::PROJECT_NOT_FOUND, "error-project-not-found"),
    (shared::errors::EXPENSE_NOT_FOUND, "error-expense-not-found"),
    (shared::errors::USER_NOT_FOUND, "error-user-not-found"),
    (shared::errors::TRICOUNT_NOT_FOUND, "error-tricount-not-found"),
    (shared::errors::TOO_MANY_MEMBERS, "error-too-many-members"),
    (shared::errors::IDENTITY_TAKEN, "error-identity-taken"),
    (shared::errors::USER_HAS_PAYMENTS, "error-user-has-payments"),
    (shared::errors::PAYMENT_METHODS_STALE, "error-payment-methods-stale"),
    (shared::errors::DISPLAY_NAME_STALE, "error-display-name-stale"),
    (shared::errors::RESEND_COOLDOWN, "error-resend-cooldown"),
    (shared::errors::SELF_FRIEND_REQUEST, "error-self-friend-request"),
    (shared::errors::NOT_A_FRIEND, "error-not-a-friend"),
    (shared::errors::FRIEND_HAS_NO_KEY, "error-friend-has-no-key"),
    (shared::errors::FRIEND_REQUEST_NOT_FOUND, "error-friend-request-not-found"),
    (shared::errors::INVITATION_NOT_FOUND, "error-invitation-not-found"),
    (shared::errors::TOO_MANY_FRIEND_REQUESTS, "error-too-many-friend-requests"),
    (shared::errors::TOO_MANY_INVITATIONS, "error-too-many-invitations"),
    (shared::errors::INVALID_OCCURRENCES, "error-generic"),
    (shared::errors::OCCURRENCE_IN_FUTURE, "error-recurring-clock"),
    (shared::errors::PARTICIPANT_NOT_IN_RECURRING, "error-participant-not-in-project"),
    (shared::errors::RECURRING_NOT_FOUND, "error-recurring-not-found"),
    (shared::errors::RECURRING_STALE, "error-recurring-stale"),
    (shared::errors::TOO_MANY_RECURRING, "error-too-many-recurring"),
    (shared::errors::USER_IN_RECURRING, "error-user-in-recurring"),
    (shared::errors::ACCOUNT_KEY_CHANGED, "error-account-key-changed"),
    (crate::auth::account_key::ACCOUNT_SECURING, "security-securing"),
    (shared::errors::ROTATION_INCOMPLETE, "error-rotation-incomplete"),
    (shared::errors::BOXES_PENDING, "error-rotation-incomplete"),
    (shared::errors::BOX_KEY_UNKNOWN, "error-rotation-rows-changed"),
    (shared::errors::KEY_LIFECYCLE_UNAVAILABLE, "error-key-lifecycle-unavailable"),
    (shared::errors::RESET_PENDING, "error-reset-pending"),
    (shared::errors::RESET_UNDOABLE, "login-reset-undoable"),
    (shared::errors::RESET_BLOCKS_KEY_CHANGE, "error-reset-blocks-key-change"),
    (shared::errors::RESET_DROPPED, "pending-reset-cancelled"),
    (shared::errors::ACCOUNT_DISABLED, "error-account-disabled"),
    (shared::errors::DELETION_HELD, "error-deletion-held"),
    (shared::errors::RECOVERY_KEY_INVALID, "error-recovery-key-invalid"),
    (shared::errors::RECOVERY_KEY_HELD, "error-recovery-key-held"),
    (shared::errors::PROJECT_KEY_REQUIRED, "error-project-key-required"),
    (shared::errors::NOT_PROJECT_ADMIN, "error-not-project-admin"),
    (shared::errors::USER_NOT_CLAIMED, "error-user-not-claimed"),
    (shared::errors::PROJECT_KEY_ROTATED, "error-project-key-rotated"),
    (shared::errors::PROJECT_ROTATING, "error-project-rotating"),
    (shared::errors::ROTATION_EXPIRED, "error-rotation-expired"),
    (shared::errors::ROTATION_ROWS_CHANGED, "error-rotation-rows-changed"),
    (shared::errors::USER_NOT_ADMIN, "error-user-not-admin"),
    (shared::errors::CREATOR_PROOF_INVALID, "error-creator-proof-invalid"),
    (shared::errors::PROJECT_HAS_ADMIN, "error-project-has-admin"),
    (shared::errors::STALE_REV, "error-stale-rev"),
    (shared::errors::REV_REQUIRED, "error-rev-required"),
    (shared::errors::FORMAT_NEWER, "error-generic"),
    (crate::server_fault::SERVER_FAULT, "fault-title"),
    (crate::rotation_flow::CLAIMS_RESET_FIRST, "claims-reset-first"),
    (crate::rotation_flow::CLAIMS_UNSYNCED, "claims-unsynced"),
    (crate::rotation_flow::CLAIMS_READABLE, "claims-readable"),
];

fn is_network_error(e: &str) -> bool {
    e.contains("error sending request")
        || e.contains("Failed to fetch")
        || e.contains("connection refused")
        || e.contains("timed out")
        || e.contains("network")
        || e.contains("os error")
}

/// The translation key for a server function error.
///
/// Pure, so it is unit-testable without a Dioxus runtime - `error_message` is the half that needs
/// one. Never use `e.to_string()` for either: `ServerFnError`'s `Display` wraps the backend message
/// in `error running server function: {message} (details: {details:#?})`, and the other variants
/// render English crate internals.
pub fn error_key(e: &ServerFnError) -> &'static str {
    match e {
        // Server-side reqwest failures (Tricount import) arrive here with their own network text.
        ServerFnError::ServerError { message, .. } if is_network_error(message) => "error-network",
        ServerFnError::ServerError { code: 429, .. } => "error-rate-limited",
        ServerFnError::ServerError { message, .. } => KEYS
            .iter()
            .find(|(sent, _)| sent == message)
            .map(|(_, key)| *key)
            .unwrap_or("error-generic"),
        ServerFnError::Request(_) if is_certificate_error(e) => "error-certificate",
        ServerFnError::Request(_) => "error-network",
        _ => "error-generic",
    }
}

/// User-facing text for a server function error.
///
/// Safe from a spawned task as well as from a render: dioxus polls a task with its originating
/// scope on the stack, so `tid!`'s `consume_context` resolves either way.
pub fn error_message(e: &ServerFnError) -> String {
    tid!(error_key(e))
}

/// True when the server reports the project no longer exists - drives the "retirer de ma liste"
/// recovery instead of a dead-end error alert.
pub fn is_project_gone_error(e: &ServerFnError) -> bool {
    matches!(
        e,
        ServerFnError::ServerError { message, code, .. }
            if *code == 404 && message == shared::PROJECT_NOT_FOUND
    )
}


/// True when another account already claims the participant this device tried to become - drives
/// dropping the local `user_id` and reopening the "who am I?" picker.
///
/// Matches on the message **and** the 409, like `is_project_gone_error`: an internal failure that
/// happened to carry this text must not make a device forget which participant it is.
pub fn is_identity_taken_error(e: &ServerFnError) -> bool {
    matches!(
        e,
        ServerFnError::ServerError { message, code, .. }
            if *code == 409 && message == shared::errors::IDENTITY_TAKEN
    )
}

/// Another account's row holds the claim tag as `restaged` (backlog 25.39): the device keeps its
/// identity and tries again at its next sync.
pub fn is_identity_restaged_error(e: &ServerFnError) -> bool {
    matches!(
        e,
        ServerFnError::ServerError { message, code, .. }
            if *code == 409 && message == shared::errors::IDENTITY_RESTAGED
    )
}

/// True when the server refused an identity claim for want of the project key. Matched by code
/// and message together, like `is_identity_taken_error`.
pub fn is_claim_proof_error(e: &ServerFnError) -> bool {
    matches!(
        e,
        ServerFnError::ServerError { message, code, .. }
            if *code == 403 && message == shared::errors::CLAIM_PROOF_INVALID
    )
}

/// True when the server refused a `user_id` because that participant is no longer in the project -
/// removed by another member since this device picked it. Code and message together, as above.
pub fn is_participant_gone_error(e: &ServerFnError) -> bool {
    matches!(
        e,
        ServerFnError::ServerError { message, code, .. }
            if *code == 400 && message == shared::errors::PARTICIPANT_NOT_IN_PROJECT
    )
}

/// True when `PUT /auth/payment-methods` found the stored blob no longer the one the caller
/// derived its write from: another device saved in between. Code and message together, as above.
/// Another member edited or materialized the rule first: resync, never retry.
pub fn is_recurring_stale_error(e: &ServerFnError) -> bool {
    matches!(
        e,
        ServerFnError::ServerError { message, code, .. }
            if *code == 409 && message == shared::errors::RECURRING_STALE
    )
}

pub fn is_id_taken_error(e: &ServerFnError) -> bool {
    matches!(
        e,
        ServerFnError::ServerError { message, code, .. }
            if *code == 409 && message == shared::errors::ID_TAKEN
    )
}

pub fn is_invitation_gone_error(e: &ServerFnError) -> bool {
    matches!(
        e,
        ServerFnError::ServerError { message, code, .. }
            if *code == 404 && message == shared::errors::INVITATION_NOT_FOUND
    )
}

pub fn is_project_stale_error(e: &ServerFnError) -> bool {
    matches!(
        e,
        ServerFnError::ServerError { message, code, .. }
            if *code == 409 && message == shared::errors::PROJECT_STALE
    )
}

/// The row is no longer the one the write named (SPEC 15.9.3): read it again.
pub fn is_stale_rev_error(e: &ServerFnError) -> bool {
    matches!(
        e,
        ServerFnError::ServerError { message, code, .. }
            if *code == 409 && message == shared::errors::STALE_REV
    )
}

/// The server wants `expected_rev` this write did not carry. Never retried: only an update helps.
pub fn is_rev_required_error(e: &ServerFnError) -> bool {
    matches!(
        e,
        ServerFnError::ServerError { message, code, .. }
            if *code == 409 && message == shared::errors::REV_REQUIRED
    )
}

pub fn is_preferences_stale_error(e: &ServerFnError) -> bool {
    matches!(
        e,
        ServerFnError::ServerError { message, code, .. }
            if *code == 409 && message == shared::errors::PREFERENCES_STALE
    )
}

pub fn is_payment_methods_stale_error(e: &ServerFnError) -> bool {
    matches!(
        e,
        ServerFnError::ServerError { message, code, .. }
            if *code == 409 && message == shared::errors::PAYMENT_METHODS_STALE
    )
}

pub fn is_format_newer_error(e: &ServerFnError) -> bool {
    matches!(e, ServerFnError::ServerError { message, code: 409, .. } if message == shared::errors::FORMAT_NEWER)
}

/// SPEC 15.9.5 Q4 (backlog 0.566 (a')): "update the app" for a `FORMAT_NEWER` only when the
/// device's own read of the project shows a newer format, never on the server's answer alone.
pub fn refusal_key(e: &ServerFnError, reads_newer: bool) -> &'static str {
    match reads_newer && is_format_newer_error(e) {
        true => "error-rev-required",
        false => error_key(e),
    }
}

pub fn refusal_message(e: &ServerFnError, reads_newer: bool) -> String {
    tid!(refusal_key(e, reads_newer))
}

/// True when the server refused this build outright - drives the blocking update screen.
///
/// Matched on the 426 alone, unlike the pairs above: nothing else in the stack emits that status,
/// and the gate answers from a layer *in front of* the server functions, so its body is not a
/// contract this side should depend on. The same message with a 400 is the login form telling a
/// pre-header build off, which stays a form error.
pub fn is_client_outdated_error(e: &ServerFnError) -> bool {
    matches!(e, ServerFnError::ServerError { code: 426, .. })
}

/// True when the account exists but has not confirmed its email - drives the "resend the link"
/// affordance on the login page.
///
/// Tests the error rather than the rendered message: that message is translated now, so
/// `contains(EMAIL_NOT_VERIFIED)` would only ever match in English.
pub fn is_email_not_verified(e: &ServerFnError) -> bool {
    matches!(e, ServerFnError::ServerError { message, .. } if message == shared::EMAIL_NOT_VERIFIED)
}

/// True when the request never reached the server - drives the offline cache fallbacks.
///
/// Tests the error rather than the rendered message, for the same reason as above.
pub fn is_offline_error(e: &ServerFnError) -> bool {
    matches!(e, ServerFnError::Request(_)) || is_network_error(&e.to_string())
}

/// A deploy or an outage in front of the app: no reason to drop what the device has saved.
pub fn is_server_down(e: &ServerFnError) -> bool {
    matches!(e, ServerFnError::ServerError { code: 502..=504, .. })
}

/// The server's certificate was refused: the phone's date is wrong, or something between the phone and
/// the server presents its own. Also offline ([`is_offline_error`]), and phones only: a browser does
/// not say why a request failed. The text is rustls's, put in `Connect` by `vendor/dioxus-fullstack`.
pub fn is_certificate_error(e: &ServerFnError) -> bool {
    matches!(e, ServerFnError::Request(RequestError::Connect(cause)) if cause.starts_with("invalid peer certificate"))
}

/// Whether the server answered: a refusal is an answer, a failed request, a 5xx, a timeout or a
/// rate limit is not.
pub fn answered(e: &ServerFnError) -> bool {
    is_pinned_hold(e) || matches!(e, ServerFnError::ServerError { code: 400..=499, .. }) && !matches!(e, ServerFnError::ServerError { code: 408 | 429, .. })
}

/// A refusal made on the device, which counts as an answer: a 500 from `ServerFnError::new` would
/// read as a lost one, and be sent again (backlog 0.75).
pub fn refused(message: &str, code: u16) -> ServerFnError {
    ServerFnError::ServerError { message: message.into(), code, details: None }
}

/// A key change the server holds back, nothing written (SPEC 15.10.7 A1, A4): shown as queued, never
/// as an error, and sent again on its own, but a routine password change past epoch 0 (backlog 0.801 (b)).
pub fn is_pinned_hold(e: &ServerFnError) -> bool {
    matches!(e, ServerFnError::ServerError { message, code: 503, .. } if message == shared::errors::NOT_DURABLE)
        || matches!(e, ServerFnError::ServerError { message, code: 409, .. } if message == shared::errors::PINNED_WRITES_FROZEN)
}

pub const HOLD_RETRY_MAX_MS: u32 = 900_000;

/// How long a held key change waits before it is sent again, after its `refusals`-th refusal in a
/// row: never less than a 503's `Retry-After`, doubled at each refusal up to [`HOLD_RETRY_MAX_MS`],
/// since each try of a project key change reads and seals every row again. `None` for any other
/// error.
pub fn hold_retry_ms(e: &ServerFnError, refusals: u32) -> Option<u32> {
    let first = shared::errors::NOT_DURABLE_RETRY_AFTER_SECS * 1_000;
    is_pinned_hold(e).then(|| first.saturating_mul(1 << (refusals.clamp(1, 8) - 1)).min(HOLD_RETRY_MAX_MS))
}

/// How long a form whose write got no answer waits between reads that check whether it landed:
/// about half a minute in all, enough for a database restart (backlog 33.31).
pub const CONFIRM_WAITS_MS: [u32; 4] = [1_000, 3_000, 8_000, 20_000];

/// True when nginx's `limit_req` refused the request: the server is fine, this client asked too
/// fast. Worth one delayed retry, and never a reason to drop data already on screen.
pub fn is_rate_limited(e: &ServerFnError) -> bool {
    matches!(e, ServerFnError::ServerError { code: 429, .. })
}

/// nginx's general zone drains at 10 requests a second, so two seconds empties a third of the burst.
pub const RATE_LIMIT_RETRY_MS: u32 = 2_000;

/// The gap between the requests of a loop that may run long: at nginx's drain rate, so however many
/// it sends, the burst it started with never grows.
pub const REQUEST_PACE_MS: u32 = 100;

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus::fullstack::RequestError;

    #[test]
    fn test_server_error_maps_to_the_key_for_the_message_it_sent() {
        assert_eq!(error_key(&ServerFnError::new(shared::errors::INVALID_CREDENTIALS)), "error-invalid-credentials");
        assert_eq!(error_key(&ServerFnError::new(shared::PROJECT_NOT_FOUND)), "error-project-not-found");
    }

    #[test]
    fn test_a_held_replacement_recovery_key_has_its_own_message() {
        assert_eq!(error_key(&with_code(shared::errors::RECOVERY_KEY_HELD, 403)), "error-recovery-key-held");
    }

    /// A key queued after an untrusted compromise rotation emptied the live slot has no previous
    /// key to fall back on (docs/plans/key-lifecycle.md), so the message must not send anyone to one.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn test_the_held_recovery_key_message_never_points_to_a_previous_key() {
        let en = crate::i18n::translate_in("en", "error-recovery-key-held", None).unwrap();
        let fr = crate::i18n::translate_in("fr", "error-recovery-key-held", None).unwrap();
        assert!(!en.to_lowercase().contains("previous"), "{en}");
        assert!(!fr.to_lowercase().contains("précédent"), "{fr}");
        for (code, _) in crate::i18n::SUPPORTED {
            let text = crate::i18n::translate_in(code, "error-recovery-key-held", None).unwrap();
            assert!(!text.contains(':'), "{code}: {text}");
        }
    }

    /// The server's own text must never be shown. An unrecognised message is a message the client
    /// has no translation for, which also means it may be text this client never vetted.
    #[test]
    fn test_unrecognised_server_message_is_generic() {
        assert_eq!(error_key(&ServerFnError::new("relation \"users\" does not exist")), "error-generic");
    }

    #[test]
    fn test_server_error_carrying_network_text_is_humanized() {
        let e = ServerFnError::new("error sending request: connection reset");
        assert_eq!(error_key(&e), "error-network");
    }

    #[test]
    fn test_email_not_verified_is_recognised_by_the_error_not_the_text() {
        let e = ServerFnError::new(shared::EMAIL_NOT_VERIFIED);
        assert!(is_email_not_verified(&e));
        assert_eq!(error_key(&e), "error-email-not-verified");
        assert!(!is_email_not_verified(&ServerFnError::new(shared::errors::INVALID_CREDENTIALS)));
    }

    #[test]
    fn test_request_error_is_network_message() {
        let e = ServerFnError::Request(RequestError::Timeout("after 30s".into()));
        assert_eq!(error_key(&e), "error-network");
        assert!(is_offline_error(&e));
    }

    #[test]
    fn test_deserialization_error_is_generic() {
        let e = ServerFnError::Deserialization("expected `,`".into());
        assert_eq!(error_key(&e), "error-generic");
        assert!(!is_offline_error(&e));
    }

    #[test]
    fn test_plain_server_error_is_not_offline() {
        assert!(!is_offline_error(&ServerFnError::new(shared::errors::INVALID_CREDENTIALS)));
    }

    fn with_code(message: &str, code: u16) -> ServerFnError {
        ServerFnError::ServerError { message: message.into(), code, details: None }
    }

    // What the client decodes from nginx's `limit_req` page (dioxus-fullstack magic.rs): not JSON,
    // so its body becomes the message.
    #[test]
    fn test_a_rate_limited_request_says_so_and_is_not_offline() {
        let e = with_code("HTTP 429: <html><head><title>429 Too Many Requests</title></head></html>", 429);
        assert_eq!(error_key(&e), "error-rate-limited");
        assert!(!is_offline_error(&e));
    }

    // `ServerFnError::new` is a 500. Matching on the message alone would let an internal failure
    // that happens to carry this text trigger the "project deleted" recovery.
    #[test]
    fn test_project_gone_requires_both_the_message_and_a_404() {
        assert!(is_project_gone_error(&with_code(shared::PROJECT_NOT_FOUND, 404)));
        assert!(!is_project_gone_error(&with_code(shared::PROJECT_NOT_FOUND, 500)));
        assert!(!is_project_gone_error(&with_code("Expense not found", 404)));
    }

    /// Same reasoning as above: this one makes a device forget which participant it is, so a 500
    /// that happens to carry the text must not trigger it.
    #[test]
    fn test_identity_taken_requires_both_the_message_and_a_409() {
        let taken = shared::errors::IDENTITY_TAKEN;
        assert!(is_identity_taken_error(&with_code(taken, 409)));
        assert!(!is_identity_taken_error(&with_code(taken, 500)));
        assert!(!is_identity_taken_error(&with_code(shared::errors::TOO_MANY_MEMBERS, 409)));
        assert_eq!(error_key(&with_code(taken, 409)), "error-identity-taken");
    }

    /// Unlisted in `KEYS` on purpose: once the one retry is spent it reads as any failed creation.
    #[test]
    fn test_id_taken_requires_both_the_message_and_a_409() {
        let taken = shared::errors::ID_TAKEN;
        assert!(is_id_taken_error(&with_code(taken, 409)));
        assert!(!is_id_taken_error(&with_code(taken, 500)));
        assert!(!is_id_taken_error(&with_code(shared::errors::IDENTITY_TAKEN, 409)));
        assert_eq!(error_key(&with_code(taken, 409)), "error-generic");
    }

    #[test]
    fn test_invitation_gone_requires_both_the_message_and_a_404() {
        let gone = shared::errors::INVITATION_NOT_FOUND;
        assert!(is_invitation_gone_error(&with_code(gone, 404)));
        assert!(!is_invitation_gone_error(&with_code(gone, 500)));
        assert!(!is_invitation_gone_error(&with_code(shared::errors::PROJECT_NOT_FOUND, 404)));
    }

    #[test]
    fn test_the_two_revision_refusals_are_told_apart_and_need_a_409() {
        let (stale, required) = (shared::errors::STALE_REV, shared::errors::REV_REQUIRED);
        assert!(is_stale_rev_error(&with_code(stale, 409)));
        assert!(!is_stale_rev_error(&with_code(stale, 500)));
        assert!(!is_stale_rev_error(&with_code(required, 409)));
        assert!(!is_stale_rev_error(&with_code(shared::errors::PROJECT_STALE, 409)));
        assert!(is_rev_required_error(&with_code(required, 409)));
        assert!(!is_rev_required_error(&with_code(required, 500)));
        assert!(!is_rev_required_error(&with_code(stale, 409)));
        assert_eq!(error_key(&with_code(stale, 409)), "error-stale-rev");
        assert_eq!(error_key(&with_code(required, 409)), "error-rev-required");
    }

    #[test]
    fn test_claim_proof_requires_both_the_message_and_a_403() {
        let refused = shared::errors::CLAIM_PROOF_INVALID;
        assert!(is_claim_proof_error(&with_code(refused, 403)));
        assert!(!is_claim_proof_error(&with_code(refused, 400)));
        assert!(!is_claim_proof_error(&with_code(shared::errors::EMAIL_NOT_VERIFIED, 403)));
        assert_eq!(error_key(&with_code(refused, 403)), "error-claim-proof-invalid");
    }

    #[test]
    fn a_refused_certificate_names_the_date_and_stays_offline() {
        let e = ServerFnError::Request(RequestError::Connect("invalid peer certificate: NotValidYet".into()));
        assert_eq!(error_key(&e), "error-certificate");
        assert!(is_offline_error(&e));
        assert_eq!(error_key(&ServerFnError::Request(RequestError::Connect("refused".into()))), "error-network");
    }

    #[test]
    fn test_client_outdated_is_the_426_alone() {
        let outdated = shared::errors::CLIENT_OUTDATED;
        assert!(is_client_outdated_error(&with_code(outdated, 426)));
        assert!(is_client_outdated_error(&with_code("whatever the gate says", 426)));
        assert!(!is_client_outdated_error(&with_code(outdated, 400)));
        assert!(!is_offline_error(&with_code(outdated, 426)));
        assert_eq!(error_key(&with_code(outdated, 426)), "error-client-outdated");
    }

    /// SPEC 15.5 and 15.9.5 Q4 (backlog 0.562, 0.566 (a')): a `FORMAT_NEWER` reads as any refusal
    /// for good, and as "update the app" only beside the device's own read of a newer format.
    #[test]
    fn format_newer_shows_the_update_state_only_on_the_device_s_own_read() {
        let newer = with_code(shared::errors::FORMAT_NEWER, 409);
        assert!(is_format_newer_error(&newer));
        assert!(!is_format_newer_error(&with_code(shared::errors::FORMAT_NEWER, 400)));
        assert!(!is_format_newer_error(&with_code(shared::errors::STALE_REV, 409)));
        assert!(answered(&newer) && !is_offline_error(&newer) && !is_client_outdated_error(&newer));
        assert_eq!(error_key(&newer), "error-generic", "the server's answer alone");
        assert_eq!(refusal_key(&newer, false), "error-generic");
        assert_eq!(refusal_key(&newer, true), "error-rev-required");
        for other in [with_code(shared::errors::STALE_REV, 409), with_code(shared::errors::FORMAT_NEWER, 403), with_code("x", 503)] {
            assert_eq!(refusal_key(&other, true), error_key(&other), "{other:?}");
        }
    }

    /// `error_message` calls `tid!` on a value, not a literal, so the crate-wide scanner in `i18n`
    /// does not see these. A typo here would surface as a raw key inside an error alert.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn every_error_key_is_a_known_message() {
        let known = crate::i18n::locale_ids(crate::i18n::FALLBACK);
        for key in KEYS.iter().map(|(_, k)| *k).chain(["error-network", "error-rate-limited", "error-generic"]) {
            assert!(known.contains(key), "{key} is not defined in the fallback locale");
        }
    }

    /// SPEC 15.10.7 (backlog 0.36): a 503 `NOT_DURABLE` or a 409 `PINNED_WRITES_FROZEN` is an answer
    /// that wrote nothing, waited out for `Retry-After` and sent again, never shown as an error.
    #[test]
    fn a_held_key_change_waits_out_its_retry_after() {
        let not_durable = with_code(shared::errors::NOT_DURABLE, 503);
        let frozen = with_code(shared::errors::PINNED_WRITES_FROZEN, 409);
        for held in [&not_durable, &frozen] {
            assert!(is_pinned_hold(held));
            assert!(answered(held), "nothing landed, so nothing to read back");
            assert!(!is_offline_error(held));
        }
        for held in [&not_durable, &frozen] {
            assert_eq!(hold_retry_ms(held, 1), Some(60_000), "Retry-After first");
            assert_eq!(hold_retry_ms(held, 2), Some(120_000));
            assert_eq!(hold_retry_ms(held, 40), Some(HOLD_RETRY_MAX_MS));
        }
        for other in [with_code("x", 503), with_code(shared::errors::NOT_DURABLE, 409), with_code(shared::errors::STALE_REV, 409)] {
            assert!(!is_pinned_hold(&other));
            assert_eq!(hold_retry_ms(&other, 1), None);
        }
    }

    /// Two constants sharing a message would make the mapping order-dependent and silently show
    /// the wrong one.
    #[test]
    fn no_two_errors_send_the_same_message() {
        for (i, (sent, _)) in KEYS.iter().enumerate() {
            assert!(
                !KEYS[i + 1..].iter().any(|(other, _)| other == sent),
                "{sent} is mapped twice"
            );
        }
    }
}
