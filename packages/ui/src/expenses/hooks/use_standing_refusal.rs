use dioxus::prelude::*;

use crate::expenses::helpers::expense_form_helpers::UserEntry;
use crate::expenses::helpers::expense_modal_helpers::{standing_refusal, FormError};

/// The refusal to show, and the one answered since the press cleared from `error_msg`, so it
/// does not come back unpressed when its field goes wrong again (backlog 32.53).
pub fn use_standing_refusal(error_msg: Signal<Option<String>>, payers: Signal<Vec<UserEntry>>, debtors: Signal<Vec<UserEntry>>, rate_known: bool) -> Option<String> {
    let refusal = standing_refusal(error_msg(), &payers.read(), &debtors.read(), rate_known, FormError::message);
    let answered = error_msg.peek().clone().filter(|_| refusal.is_none());
    use_effect(use_reactive!(|answered| {
        let mut error_msg = error_msg;
        if answered.is_some() && *error_msg.peek() == answered {
            error_msg.set(None);
        }
    }));
    refusal
}
