use api::auth::auth_controller::{resend_verification, verify_email_salt};
use dioxus::fullstack::Json;
use dioxus::prelude::*;
use shared::{ResendVerificationPayload, VerifyEmailSaltPayload};

use crate::common::error_key;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum LinkState {
    Usable,
    Damaged,
    Dead,
}

pub fn link_is_whole(token: &str) -> bool {
    token.len() == 64 && token.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Damaged is decided locally and renders the same on the server and the client; Dead needs the
/// server, so it is asked after hydration, before anyone types a password for nothing.
pub fn use_link_state(token: String) -> Signal<LinkState> {
    let initial = if link_is_whole(&token) { LinkState::Usable } else { LinkState::Damaged };
    let mut state = use_signal(|| initial);
    use_effect(move || {
        if initial != LinkState::Usable {
            return;
        }
        let token = token.clone();
        spawn(async move {
            if let Err(e) = verify_email_salt(Json(VerifyEmailSaltPayload { token })).await {
                if error_key(&e) == "error-invalid-link" {
                    state.set(LinkState::Dead);
                }
            }
        });
    });
    state
}

pub async fn send_new_link(email: String) -> Result<(), ServerFnError> {
    resend_verification(Json(ResendVerificationPayload { email, lang: crate::i18n::try_current_lang() })).await
}

#[cfg(test)]
mod tests {
    use super::link_is_whole;

    #[test]
    fn only_a_whole_lowercase_token_counts() {
        let t = "ab".repeat(32);
        assert!(link_is_whole(&t));
        assert!(!link_is_whole(&t[..60]));
        assert!(!link_is_whole(&format!("{t}.")));
        assert!(!link_is_whole(&t.to_uppercase()));
        assert!(!link_is_whole(""));
    }
}
