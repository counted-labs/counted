use api::recurring::recurring_controller::{delete_recurring_expense, edit_recurring_expense};
use shared::time::Date;
use dioxus::fullstack::Json;
use dioxus::prelude::*;
use shared::{DeleteRecurringExpenseRequest, HistoryAction};
use uuid::Uuid;

use super::model::{DecryptedRule, RecurringPayload, Side, Template};
use super::requests::{edit_request, history};
use super::schedule::{nth_date, resume_index};
use crate::common::{error_message, is_recurring_stale_error, request_once, Flash};
use crate::tid;

pub fn paused(p: &RecurringPayload) -> RecurringPayload {
    RecurringPayload { paused: true, ..p.clone() }
}

pub fn resumed(p: &RecurringPayload, today: Date) -> RecurringPayload {
    RecurringPayload { paused: false, next: resume_index(&p.rule, p.next, today), ..p.clone() }
}

/// The date of the last occurrence already written, which a re-anchored rule must stay after: an
/// occurrence on a date already written has its `client_op_id` taken, and the server leaves it out.
pub fn last_written(p: &RecurringPayload) -> Option<Date> {
    p.next.checked_sub(1).and_then(|n| nth_date(&p.rule, n))
}

pub fn next_on_is_valid(p: &RecurringPayload, next_on: Date) -> bool {
    last_written(p).is_none_or(|last| next_on > last)
}

/// The template repriced at `rate`. Exact sides become proportional weights, since their old
/// amounts no longer add up to the new total.
pub fn with_rate(t: &Template, rate: f64) -> Template {
    let Some(source_amount) = t.source_amount else { return t.clone() };
    let weights = |s: &Side| Side { exact: false, entries: s.entries.clone() };
    Template {
        amount: shared::convert_to_project(source_amount, rate),
        rate: Some(rate),
        rate_ack: None,
        payers: if t.payers.exact { weights(&t.payers) } else { t.payers.clone() },
        debtors: if t.debtors.exact { weights(&t.debtors) } else { t.debtors.clone() },
        ..t.clone()
    }
}

pub fn rate_kept(t: &Template, rate: f64) -> Template {
    Template { rate_ack: Some(rate), ..t.clone() }
}

/// The history line a save writes: pausing and resuming are named, anything else is an edit.
pub fn change_key(before: &RecurringPayload, after: &RecurringPayload) -> &'static str {
    match (before.paused, after.paused) {
        (false, true) => "history-recurring-paused",
        (true, false) => "history-recurring-resumed",
        _ => "history-recurring-edited",
    }
}

/// Saves `payload` over `rule`, then resyncs either way: on success to show it, on a 409 because
/// another member's version is the one to show. `actor` signs the history row.
pub fn save_rule(
    key: [u8; 32],
    project_id: Uuid,
    rule: DecryptedRule,
    payload: RecurringPayload,
    actor: Option<i32>,
    mut flash: Signal<Option<Flash>>,
    on_done: impl FnOnce() + 'static,
) {
    let action = request_once::action(&[b"save_rule", rule.id.as_bytes(), &rule.version.to_be_bytes(), rule.iv.as_bytes(), &serde_json::to_vec(&payload).unwrap_or_default()]);
    let (id, req) = match request_once::kept(&action) {
        Some(kept) => kept,
        None => {
            let summary = tid!(change_key(&rule.payload, &payload), name: payload.template.name.clone());
            match edit_request(&key, project_id, &rule, &payload, history(&key, actor, summary, HistoryAction::Updated)) {
                Ok(r) => (Uuid::new_v4(), r),
                Err(e) => {
                    flash.set(Some(Flash::err(e)));
                    return;
                }
            }
        }
    };
    spawn(async move {
        crate::common::project_token::scope(req.project_id);
        let sent = request_once::send(action, id, req, |r| edit_recurring_expense(Json(r))).await;
        crate::common::recent::forget_all();
        match sent {
            Ok(_) => {}
            Err(e) if is_recurring_stale_error(&e) => {
                flash.set(Some(Flash::err(tid!("error-recurring-stale"))))
            }
            Err(e) => flash.set(Some(Flash::err(error_message(&e)))),
        }
        on_done();
    });
}

pub fn stop_rule(
    key: [u8; 32],
    project_id: Uuid,
    rule: &DecryptedRule,
    actor: Option<i32>,
    mut flash: Signal<Option<Flash>>,
    on_done: impl FnOnce() + 'static,
) {
    let action = request_once::action(&[b"stop_rule", rule.id.as_bytes()]);
    let (id, req) = request_once::kept(&action).unwrap_or_else(|| {
        let summary = tid!("history-recurring-stopped", name: rule.payload.template.name.clone());
        let req = DeleteRecurringExpenseRequest { id: rule.id, project_id, history: history(&key, actor, summary, HistoryAction::Deleted) };
        (Uuid::new_v4(), req)
    });
    // Forever: the page that asked closes or navigates at once, which would cancel a scoped task.
    dioxus::core::spawn_forever(async move {
        crate::common::project_token::scope(req.project_id);
        let sent = request_once::send(action, id, req, |r| delete_recurring_expense(Json(r))).await;
        crate::common::recent::forget_all();
        if let Err(e) = sent {
            flash.set(Some(Flash::err(error_message(&e))));
        }
        on_done();
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recurring::model::{Ends, Freq, Rule};

    fn d(y: i32, m: u32, day: u32) -> Date {
        Date::from_ymd_opt(y, m, day).unwrap()
    }

    fn payload(next: u32) -> RecurringPayload {
        RecurringPayload {
            template: Template {
                name: "Parking".to_string(),
                expense_type: "expense".to_string(),
                category: None,
                amount: 192.6,
                payers: Side { exact: true, entries: vec![(1, 192.6)] },
                debtors: Side { exact: true, entries: vec![(1, 100.0), (2, 92.6)] },
                source_currency: Some("CHF".to_string()),
                source_amount: Some(180.0),
                rate: Some(1.07),
                rate_ack: None,
                variable: false,
                extra: Default::default(),
            },
            rule: Rule { freq: Freq::Monthly, interval: 1, anchor: d(2026, 3, 5), ends: Ends::Never },
            next,
            paused: true,
            seed: Uuid::nil(),
            author_id: None,
            extra: Default::default(),
        }
    }

    #[test]
    fn a_new_rate_reprices_and_turns_exact_sides_into_weights() {
        let t = with_rate(&payload(0).template, 1.005);
        assert_eq!(t.amount, 180.9);
        assert_eq!(t.rate, Some(1.005));
        assert!(!t.payers.exact && !t.debtors.exact);
        let split = crate::recurring::split::side_amounts(&t.debtors, t.amount, 0);
        assert!(shared::sums_to_total(t.amount, split.iter().map(|(_, a)| *a)));
    }

    #[test]
    fn keeping_the_rate_records_it_and_changes_nothing_else() {
        let t = rate_kept(&payload(0).template, 1.005);
        assert_eq!(t.rate_ack, Some(1.005));
        assert_eq!(t.amount, 192.6);
    }

    #[test]
    fn resuming_unpauses_and_skips_the_missed_dates() {
        let p = resumed(&payload(4), d(2026, 9, 30));
        assert!(!p.paused);
        assert_eq!(nth_date(&p.rule, p.next), Some(d(2026, 10, 5)));
        assert!(paused(&p).paused);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_save_is_named_after_what_changed() {
        let p = payload(3);
        let running = RecurringPayload { paused: false, ..p.clone() };
        assert_eq!(change_key(&running, &p), "history-recurring-paused");
        assert_eq!(change_key(&p, &running), "history-recurring-resumed");
        assert_eq!(change_key(&running, &running), "history-recurring-edited");
        let ids = crate::i18n::locale_ids(crate::i18n::FALLBACK);
        for key in ["history-recurring-paused", "history-recurring-resumed", "history-recurring-edited"] {
            assert!(ids.contains(key), "{key} missing from en.ftl");
        }
    }

    #[test]
    fn the_next_date_must_stay_after_the_last_written_one() {
        let p = payload(7);
        assert_eq!(last_written(&p), Some(d(2026, 9, 5)));
        assert!(!next_on_is_valid(&p, d(2026, 9, 5)));
        assert!(next_on_is_valid(&p, d(2026, 9, 6)));
        assert!(next_on_is_valid(&payload(0), d(2020, 1, 1)));
    }
}
