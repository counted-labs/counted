//! The client's 24-hour cache of the InforEuro rate table.
//!
//! **A key of its own, not a field on `LocalStorageState`.** That store is rewritten wholesale on
//! every project sync - serialising every cached row of every project - and a rate table has
//! nothing to do with a project. Keeping it separate means a refresh here does not rewrite the hot
//! blob, and a project sync does not rewrite the rates.
//!
//! Only read when the expense form is on a currency other than the project's, so a single-currency
//! user never causes a fetch, of either kind.

use serde::{Deserialize, Serialize};
use shared::time::DateTime;
use std::collections::HashMap;

use super::persist;

const KEY: &str = "counted_fx_rates";
const LABEL: &str = "fx rates";

/// How long a stored table is served without asking the server again. The table changes once a
/// month; a day is what keeps the month rollover from lagging noticeably on a device.
const MAX_AGE_SECONDS: i64 = 24 * 60 * 60;

/// `fetched_at` is a Unix timestamp in seconds, not a `DateTime`: it is only ever compared
/// against "now" for an age, and a plain integer survives a clock format change.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(default)]
pub struct CachedFx {
    /// The first day of the month the rates are valid for. Shown to the user, so they can see
    /// which month they are converting at.
    pub day: String,
    pub base: String,
    pub rates: HashMap<String, f64>,
    pub fetched_at: i64,
    /// Every month the server holds, by its first day (`2026-11-01`).
    pub months: HashMap<String, HashMap<String, f64>>,
}

pub fn read_fx() -> Option<CachedFx> {
    let cached: CachedFx = persist::read_json(KEY);
    (!cached.rates.is_empty()).then_some(cached)
}

pub fn write_fx(value: &CachedFx) {
    persist::write_json(KEY, LABEL, value);
}

pub fn clear_fx() {
    persist::remove_store(KEY);
}

/// Seconds since the Unix epoch, on wasm and native alike.
pub fn now_seconds() -> i64 {
    DateTime::now_utc().unix_secs()
}

/// True when the table is recent enough to use without asking the server.
///
/// A `fetched_at` in the future - a device whose clock was wrong when it wrote, then corrected -
/// reads as stale rather than as fresh forever.
pub fn is_fresh(cached: &CachedFx, now: i64) -> bool {
    let age = now - cached.fetched_at;
    (0..=MAX_AGE_SECONDS).contains(&age)
}

/// The rate to convert `from` into `to`. `None` when either currency is missing from the table or
/// the quotient is not a usable rate.
pub fn cross_rate(cached: &CachedFx, from: &str, to: &str) -> Option<f64> {
    shared::cross_rate(&cached.rates, from, to)
}

/// The rate of `month`'s own table, the current one when the server holds none for it.
pub fn rate_in_month(cached: &CachedFx, month: shared::time::Date, from: &str, to: &str) -> Option<f64> {
    let day = format!("{:04}-{:02}-01", month.year(), month.month());
    match cached.months.get(&day) {
        Some(rates) => shared::cross_rate(rates, from, to),
        None => cross_rate(cached, from, to),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> CachedFx {
        CachedFx {
            day: "2026-09-04".to_string(),
            base: "EUR".to_string(),
            rates: [("EUR", 1.0), ("USD", 1.1622), ("GBP", 0.85898)]
                .into_iter()
                .map(|(c, r)| (c.to_string(), r))
                .collect(),
            fetched_at: 1_000_000,
            months: HashMap::new(),
        }
    }

    #[test]
    fn fresh_within_the_window_stale_outside_it() {
        let t = table();
        assert!(is_fresh(&t, 1_000_000));
        assert!(is_fresh(&t, 1_000_000 + MAX_AGE_SECONDS));
        assert!(!is_fresh(&t, 1_000_000 + MAX_AGE_SECONDS + 1));
    }

    /// A clock that was wrong on write and right on read must not pin the cache as fresh forever.
    #[test]
    fn a_future_timestamp_reads_as_stale() {
        let t = table();
        assert!(!is_fresh(&t, 999_999));
    }

    #[test]
    fn cross_rate_delegates_and_rejects_unknowns() {
        let t = table();
        assert_eq!(cross_rate(&t, "EUR", "USD"), Some(1.1622));
        assert!(cross_rate(&t, "EUR", "JPY").is_none());
    }

    #[test]
    fn a_month_converts_at_its_own_table_and_falls_back_to_the_current_one() {
        let mut t = table();
        t.months.insert("2026-10-01".to_string(), [("EUR".to_string(), 1.0), ("USD".to_string(), 1.5)].into_iter().collect());
        let october = shared::time::Date::parse_ymd("2026-10-17").unwrap();
        let june = shared::time::Date::parse_ymd("2026-06-03").unwrap();
        assert_eq!(rate_in_month(&t, october, "EUR", "USD"), Some(1.5));
        assert_eq!(rate_in_month(&t, june, "EUR", "USD"), Some(1.1622));
        assert!(rate_in_month(&t, october, "EUR", "GBP").is_none(), "a month's table never borrows a currency from another");
    }

    /// An old blob, or one with fields we no longer write, must not take the cache down - the
    /// worst case is a refetch.
    #[test]
    fn deserialises_a_partial_blob() {
        let c: CachedFx = serde_json::from_str(r#"{"day":"2026-09-04"}"#).unwrap();
        assert!(c.rates.is_empty());
        assert_eq!(c.fetched_at, 0);
    }
}
