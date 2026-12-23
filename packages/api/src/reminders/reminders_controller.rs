use dioxus::{fullstack::Json, prelude::*};
use shared::{
    DeleteHandleSlot, HandleSlot, IssueReminderHandle, IssuedReminderHandle, ProjectTag, TagInboxItem, PutHandleSlot, Reminder, ReminderOutcome, RemindersSeen, SendReminder,
    TagRemindersSeen,
};

/// Rings the account that claimed `user_id` in a project both hold (backlog 14.6). `Pending` while
/// the last reminder to them there is unopened and no expense changed since: nothing is sent.
/// With `handles` or `member_id`, also a participant without an account, or from a sender without
/// one (backlog 14.16): the project token is then required.
#[post("/api/v1/reminders")]
pub async fn send_reminder(Json(payload): Json<SendReminder>) -> Result<ReminderOutcome, ServerFnError> {
    crate::server::reminders::send(payload).await
}

/// The reminders waiting on the caller, sealed under each project's key.
#[get("/api/v1/reminders")]
pub async fn get_reminders() -> Result<Vec<Reminder>, ServerFnError> {
    crate::server::reminders::inbox().await
}

/// Opened: the rows go, and their senders may remind again.
#[post("/api/v1/reminders/seen")]
pub async fn reminders_seen(Json(payload): Json<RemindersSeen>) -> Result<(), ServerFnError> {
    crate::server::reminders::seen(payload.ids).await
}

/// A handle for this device's push token, for one project, tag and row (backlog 14.16). Writes nothing.
#[post("/api/v1/reminders/handle")]
pub async fn issue_reminder_handle(Json(payload): Json<IssueReminderHandle>) -> Result<IssuedReminderHandle, ServerFnError> {
    crate::server::reminder_handles::issue(payload).await
}

/// Stores one handle row of one project, sealed under its key; replaces the device's previous row.
#[put("/api/v1/reminders/handle/slot")]
pub async fn put_handle_slot(Json(payload): Json<PutHandleSlot>) -> Result<(), ServerFnError> {
    crate::server::reminder_handles::put_slot(payload).await
}

/// Deletes the device's own row, named by its id and secret.
#[post("/api/v1/reminders/handle/slot/delete")]
pub async fn delete_handle_slot(Json(payload): Json<DeleteHandleSlot>) -> Result<(), ServerFnError> {
    crate::server::reminder_handles::delete_slot(payload).await
}

/// The handle rows of one tag, read at the press.
#[post("/api/v1/reminders/slots")]
pub async fn handle_slots(Json(payload): Json<ProjectTag>) -> Result<Vec<HandleSlot>, ServerFnError> {
    crate::server::reminder_handles::slots(payload).await
}

/// The reminders waiting on a participant without an account.
#[post("/api/v1/reminders/by-tag")]
pub async fn tag_reminders(Json(payload): Json<Vec<TagInboxItem>>) -> Result<Vec<Reminder>, ServerFnError> {
    crate::server::reminder_handles::tag_inbox(payload).await
}

#[post("/api/v1/reminders/by-tag/seen")]
pub async fn tag_reminders_seen(Json(payload): Json<TagRemindersSeen>) -> Result<(), ServerFnError> {
    crate::server::reminder_handles::tag_seen(payload).await
}
