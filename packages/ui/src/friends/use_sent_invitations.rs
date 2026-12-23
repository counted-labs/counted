use api::friends::invitations_controller::get_sent_invitations;
use dioxus::prelude::*;
use shared::{Account, SentInvitation};
use uuid::Uuid;

/// This account's pending invitations into `project_id`; none signed out. Read again each time
/// `sent_since` changes.
pub fn use_sent_invitations(project_id: Uuid, sent_since: ReadSignal<u32>) -> Resource<Vec<SentInvitation>> {
    let auth_ctx = use_context::<Signal<Option<Account>>>();
    use_resource(move || {
        let signed_in = auth_ctx.read().is_some();
        sent_since.read();
        async move {
            if !signed_in {
                return Vec::new();
            }
            crate::common::project_token::scope(project_id);
            get_sent_invitations(project_id).await.unwrap_or_default()
        }
    })
}
