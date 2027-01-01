use crate::common::{local_time, persist};
use serde::{Deserialize, Serialize};
use shared::time::{Date, DateTime};
use std::sync::{Arc, OnceLock};

const STORE: &str = "counted_evening_reminder";
const UNANSWERED: i64 = 3;
const OFFER_DAYS: usize = 3;
pub const DEFAULT_TIME: (u8, u8) = (21, 0);

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ReminderState {
    #[serde(default)]
    pub on: bool,
    #[serde(default)]
    pub time: Option<(u8, u8)>,
    #[serde(default)]
    pub since: Option<String>,
    #[serde(default)]
    pub last_entry: Option<String>,
    #[serde(default)]
    pub offered: bool,
}

impl ReminderState {
    pub fn time(&self) -> (u8, u8) {
        self.time.unwrap_or(DEFAULT_TIME)
    }

    fn anchor(&self) -> Option<Date> {
        let day = |s: &Option<String>| s.as_deref().and_then(Date::parse_ymd);
        day(&self.last_entry).max(day(&self.since))
    }

    pub fn offer_due(&self, entry_days: usize) -> bool {
        !self.offered && !self.on && entry_days >= OFFER_DAYS
    }

    fn saw_entry(&mut self, day: Date) {
        if self.last_entry.as_deref().and_then(Date::parse_ymd).is_none_or(|last| day > last) {
            self.last_entry = Some(day.ymd());
        }
    }

    pub fn plan(&self, today: Date, now: (u8, u8)) -> (ReminderPlan, bool) {
        let Some(anchor) = self.anchor().filter(|_| self.on) else { return (ReminderPlan::Off, false) };
        let (hour, minute) = self.time();
        let days = upcoming(anchor, today, now >= (hour, minute));
        if days.is_empty() {
            return (ReminderPlan::Off, true);
        }
        (ReminderPlan::On { hour, minute, anchor, days }, false)
    }
}

fn upcoming(anchor: Date, today: Date, past_time: bool) -> Vec<Date> {
    (1..=UNANSWERED)
        .filter_map(|n| anchor.checked_add_days(n))
        .filter(|d| *d > today || (*d == today && !past_time))
        .collect()
}

#[derive(Clone, Debug, PartialEq)]
pub enum ReminderPlan {
    Off,
    On { hour: u8, minute: u8, anchor: Date, days: Vec<Date> },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Schedule {
    pub plan: ReminderPlan,
    pub title: String,
    pub text: String,
    pub ask: bool,
}

pub type ReminderScheduler = Arc<dyn Fn(Schedule) + Send + Sync + 'static>;

static SCHEDULER: OnceLock<ReminderScheduler> = OnceLock::new();

pub fn set_reminder_scheduler(scheduler: ReminderScheduler) {
    let _ = SCHEDULER.set(scheduler);
}

pub fn reminders_supported() -> bool {
    SCHEDULER.get().is_some()
}

pub fn read() -> ReminderState {
    if !reminders_supported() {
        return ReminderState::default();
    }
    persist::read_json(STORE)
}

fn schedule(plan: ReminderPlan, ask: bool) -> Schedule {
    Schedule { plan, title: crate::tid!("evening-reminder-title"), text: crate::tid!("evening-reminder-text"), ask }
}

fn apply(mut state: ReminderState, ask: bool) -> ReminderState {
    let Some(run) = SCHEDULER.get() else { return state };
    let now = local_time::to_local(DateTime::now_utc());
    let (plan, paused) = state.plan(now.date(), (now.hour() as u8, now.minute() as u8));
    if paused {
        state.on = false;
    }
    persist::write_json(STORE, "evening reminder", &state);
    run(schedule(plan, ask));
    state
}

pub fn update(f: impl FnOnce(&mut ReminderState)) -> ReminderState {
    let mut state = read();
    f(&mut state);
    apply(state, false)
}

pub fn switch(on: bool) -> ReminderState {
    let mut state = read();
    state.offered = true;
    state.on = on;
    if on {
        state.since = Some(local_time::today().ymd());
    }
    apply(state, on)
}

pub fn parse_time(value: &str) -> Option<(u8, u8)> {
    let (h, m) = value.split_once(':')?;
    let (h, m) = (h.parse::<u8>().ok()?, m.get(..2)?.parse::<u8>().ok()?);
    (h < 24 && m < 60).then_some((h, m))
}

pub fn format_time((hour, minute): (u8, u8)) -> String {
    format!("{hour:02}:{minute:02}")
}

pub fn note_entry(day: Date) -> ReminderState {
    seen(Some(day))
}

pub fn seen(last: Option<Date>) -> ReminderState {
    update(|s| {
        if let Some(day) = last {
            s.saw_entry(day.min(local_time::today()));
        }
    })
}

pub fn clear() {
    let Some(run) = SCHEDULER.get() else { return };
    persist::remove_store(STORE);
    run(schedule(ReminderPlan::Off, false));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(s: &str) -> Date {
        Date::parse_ymd(s).unwrap()
    }

    fn on(last_entry: Option<&str>, since: &str) -> ReminderState {
        ReminderState { on: true, since: Some(since.into()), last_entry: last_entry.map(Into::into), ..Default::default() }
    }

    fn days(plan: &ReminderPlan) -> Vec<String> {
        match plan {
            ReminderPlan::On { days, .. } => days.iter().map(|d| d.ymd()).collect(),
            ReminderPlan::Off => vec![],
        }
    }

    #[test]
    fn it_fires_on_the_three_days_after_the_last_entry_and_never_on_a_day_with_one() {
        let s = on(Some("2026-12-16"), "2026-12-01");
        let (plan, paused) = s.plan(day("2026-12-16"), (20, 0));
        assert_eq!(days(&plan), ["2026-12-17", "2026-12-18", "2026-12-19"]);
        assert!(!paused);
        let (plan, _) = s.plan(day("2026-12-17"), (20, 0));
        assert_eq!(days(&plan), ["2026-12-17", "2026-12-18", "2026-12-19"]);
        let (plan, _) = s.plan(day("2026-12-17"), (21, 0));
        assert_eq!(days(&plan), ["2026-12-18", "2026-12-19"]);
    }

    #[test]
    fn three_unanswered_and_it_pauses() {
        let s = on(Some("2026-12-16"), "2026-12-01");
        assert!(!s.plan(day("2026-12-19"), (20, 59)).1);
        assert_eq!(s.plan(day("2026-12-19"), (21, 0)), (ReminderPlan::Off, true));
        assert_eq!(s.plan(day("2026-12-25"), (8, 0)), (ReminderPlan::Off, true));
    }

    #[test]
    fn switched_on_after_a_long_gap_it_counts_from_that_day() {
        let s = on(Some("2026-11-02"), "2026-12-16");
        assert_eq!(days(&s.plan(day("2026-12-16"), (22, 0)).0), ["2026-12-17", "2026-12-18", "2026-12-19"]);
    }

    #[test]
    fn an_older_entry_never_moves_the_anchor_back() {
        let mut s = on(Some("2026-12-16"), "2026-12-01");
        s.saw_entry(day("2026-12-10"));
        assert_eq!(s.last_entry.as_deref(), Some("2026-12-16"));
        s.saw_entry(day("2026-12-18"));
        assert_eq!(s.last_entry.as_deref(), Some("2026-12-18"));
    }

    #[test]
    fn the_picker_value_reads_with_or_without_seconds_and_nothing_else() {
        assert_eq!(parse_time("21:00"), Some((21, 0)));
        assert_eq!(parse_time("07:45:00"), Some((7, 45)));
        assert_eq!(parse_time("24:00"), None);
        assert_eq!(parse_time(""), None);
        assert_eq!(format_time((7, 5)), "07:05");
    }

    #[test]
    fn off_holds_nothing_and_the_offer_comes_once_after_three_days() {
        let off = ReminderState { last_entry: Some("2026-12-16".into()), ..Default::default() };
        assert_eq!(off.plan(day("2026-12-17"), (8, 0)), (ReminderPlan::Off, false));
        assert!(!off.offer_due(2));
        assert!(off.offer_due(3));
        assert!(!ReminderState { offered: true, ..off.clone() }.offer_due(9));
        assert!(!ReminderState { on: true, ..off }.offer_due(9));
    }
}
