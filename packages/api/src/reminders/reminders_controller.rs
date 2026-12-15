use dioxus::{fullstack::Json, prelude::*};
use shared::{Reminder, ReminderOutcome, RemindersSeen, SendReminder};

/// Rings the account that claimed `user_id` in a project both hold (backlog 14.6). `Pending` while
/// the last reminder to them there is unopened and no expense changed since: nothing is sent.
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
