use dioxus::prelude::*;

/// Bumped by `AppLayout` each time the app comes back to the foreground.
pub static RETURNS: GlobalSignal<u32> = Signal::global(|| 0);

pub const LISTS_STALE_MS: i64 = 60_000;
pub const ACCOUNT_STALE_MS: i64 = 3_600_000;

/// Runs `then` when the app comes back, unless it ran, or this was mounted, less than `every_ms` ago.
pub fn use_returned(every_ms: i64, mut then: impl FnMut() + 'static) {
    let mut last = use_signal(now_ms);
    let mut seen = use_signal(|| *RETURNS.peek());
    use_effect(move || {
        let returns = RETURNS();
        if returns == *seen.peek() {
            return;
        }
        seen.set(returns);
        let now = now_ms();
        if is_due(*last.peek(), now, every_ms) {
            last.set(now);
            then();
        }
    });
}

fn now_ms() -> i64 {
    shared::time::DateTime::now_utc().unix_millis()
}

/// The wall clock: `Instant` stops while a phone sleeps. One that went back is due.
fn is_due(last: i64, now: i64, every_ms: i64) -> bool {
    !(0..every_ms).contains(&(now - last))
}

#[cfg(test)]
mod tests {
    use super::is_due;

    #[test]
    fn a_return_is_due_after_the_window_or_a_clock_that_went_back() {
        assert!(!is_due(1_000, 1_000, 60_000));
        assert!(!is_due(1_000, 60_999, 60_000));
        assert!(is_due(1_000, 61_000, 60_000));
        assert!(is_due(1_000, 500, 60_000));
        assert!(is_due(1_000, 1_000, 0));
    }
}
