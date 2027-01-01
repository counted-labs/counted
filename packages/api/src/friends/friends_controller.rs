use dioxus::{fullstack::Json, prelude::*};
use shared::{
    BatchProject, FriendRequestByEmail, FriendRequestFromProject, FriendsView, IssuedRequestKey, LeaveRequestKeys, MemberFriendship,
    ProjectPeople, SealedRequestName, TakeRequestKeys, UpdateFriendNames, UpdateFriendPins,
};
use uuid::Uuid;

/// Always `200 {}`. The address lookup and the insert both run whether or not the address has an
/// account; the only difference between the two cases is a NULL bound to one column. Nothing in
/// the response, the timing or the requester's later views says which it was.
#[post("/api/v1/friends/requests")]
pub async fn request_by_email(
    Json(payload): Json<FriendRequestByEmail>,
) -> Result<(), ServerFnError> {
    crate::server::friends::request_by_email(payload).await
}

/// "Add as friend" on a claimed participant. Nothing to hide here - a claimed participant is
/// visibly an account holder to everyone in the project - but the account id still never crosses
/// the wire: the roster endpoint needs no session, so it is resolved from `(project, user_id)`
/// for a caller who holds the project.
#[post("/api/v1/friends/requests/from-project")]
pub async fn request_from_project(
    Json(payload): Json<FriendRequestFromProject>,
) -> Result<(), ServerFnError> {
    crate::server::friends::request_from_project(payload).await
}

/// Friend, asked by them, or asked from a project, for each other claimed participant of a project
/// the caller holds. A request sent by email never shows: it would say that the address has an
/// account, and which participant it is.
#[get("/api/v1/friends/in-project/{project_id}")]
pub async fn friendships_in_project(project_id: Uuid) -> Result<Vec<MemberFriendship>, ServerFnError> {
    crate::server::friends::friendships_in_project(project_id).await
}

#[get("/api/v1/friends")]
pub async fn get_friends() -> Result<FriendsView, ServerFnError> {
    crate::server::friends::get_friends().await
}

/// The caller's friend-pin record, sealed on its devices (mirror/SPEC.md §9.2): ciphertext in,
/// nothing here reads it. Written only while `expected_iv` is still the stored nonce, 409
/// `FRIEND_PINS_STALE` otherwise.
#[put("/api/v1/friends/pins")]
pub async fn update_friend_pins(Json(payload): Json<UpdateFriendPins>) -> Result<(), ServerFnError> {
    crate::server::friends::update_friend_pins(payload).await
}

/// One single-use public key for each of the caller's sent requests: the recipient's, or a decoy the
/// server makes and drops the secret of. The answer never says which, nor whether the address has an
/// account (docs/plans/friend-names.md §3.2).
#[post("/api/v1/friends/requests/keys")]
pub async fn take_request_keys(Json(payload): Json<TakeRequestKeys>) -> Result<Vec<IssuedRequestKey>, ServerFnError> {
    crate::server::friends::names::take_request_keys(payload).await
}

/// The caller's registered name, sealed to each of those keys. Always `200 {}`.
#[put("/api/v1/friends/requests/names")]
pub async fn put_request_names(Json(payload): Json<Vec<SealedRequestName>>) -> Result<(), ServerFnError> {
    crate::server::friends::names::put_request_names(payload).await
}

/// Single-use public keys the caller leaves for people who will ask it, and for the requests it
/// received with no name.
#[post("/api/v1/friends/requests/stock")]
pub async fn leave_request_keys(Json(payload): Json<LeaveRequestKeys>) -> Result<(), ServerFnError> {
    crate::server::friends::names::leave_request_keys(payload).await
}

/// The caller's registered name, sealed to each friend it is owed to. 409 `DISPLAY_NAME_STALE` once
/// it was edited elsewhere.
#[put("/api/v1/friends/names")]
pub async fn update_friend_names(Json(payload): Json<UpdateFriendNames>) -> Result<(), ServerFnError> {
    crate::server::friends::names::update_friend_names(payload).await
}

/// Which participant each friend, and each person asking to be one, is in the projects the caller
/// is a member of and holds the key of. A request the caller sent never shows.
#[post("/api/v1/friends/in-projects")]
pub async fn friends_in_projects(Json(payload): Json<BatchProject>) -> Result<Vec<ProjectPeople>, ServerFnError> {
    crate::server::friends::names::friends_in_projects(payload).await
}

#[post("/api/v1/friends/requests/{id}/accept")]
pub async fn accept_request(id: Uuid) -> Result<(), ServerFnError> {
    crate::server::friends::accept_request(id).await
}

/// Requester: withdraws. Target: declines - the row stays, marked `rejected`, and the requester
/// keeps seeing it as pending.
#[delete("/api/v1/friends/requests/{id}")]
pub async fn delete_request(id: Uuid) -> Result<(), ServerFnError> {
    crate::server::friends::delete_request(id).await
}

#[delete("/api/v1/friends/{id}")]
pub async fn remove_friend(id: Uuid) -> Result<(), ServerFnError> {
    crate::server::friends::remove_friend(id).await
}
