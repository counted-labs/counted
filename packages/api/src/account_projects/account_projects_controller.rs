use dioxus::fullstack::Json;
use dioxus::prelude::*;
use shared::{AccountProject, BatchUpsertResult, ConvertLegacyClaims, UpsertAccountProject};

#[get("/api/v1/account/projects")]
pub async fn get_account_projects() -> Result<Vec<AccountProject>, ServerFnError> {
    crate::server::account_projects::get_account_projects().await
}

/// Membership is open to any holder of the project id - that is the sharing model. What is not
/// open is the identity: a `user_id` must name a participant of *this* project and, once the
/// project has a verifier, it or a `claim_tag` must come with the token only the project key
/// produces. A tag another account holds as its own is `IDENTITY_TAKEN`, one restaged for another
/// account `IDENTITY_RESTAGED`. See `account_projects_repository::check_claim`.
#[post("/api/v1/account/projects")]
pub async fn upsert_account_project(
    Json(payload): Json<UpsertAccountProject>,
) -> Result<(), ServerFnError> {
    crate::server::account_projects::upsert_account_project(payload).await
}

#[post("/api/v1/account/projects/batch")]
pub async fn batch_upsert_account_projects(
    Json(payload): Json<Vec<UpsertAccountProject>>,
) -> Result<BatchUpsertResult, ServerFnError> {
    crate::server::account_projects::batch_upsert_account_projects(payload).await
}

/// A member's device tags the project's claims still held by `user_id` alone (backlog 25.18 S4): each
/// tag lands once, only on another account's row holding that `user_id` and no tag, stored
/// `converted`, which the claimant's own write replaces. Needs the project token and a membership.
#[post("/api/v1/account/projects/convert")]
pub async fn convert_legacy_claims(
    Json(payload): Json<ConvertLegacyClaims>,
) -> Result<(), ServerFnError> {
    crate::server::account_projects::convert_legacy_claims(payload).await
}
