//! What the signed-in project list read under [`REUSE_MS`] ago for one account, so a remount within
//! that window sends none of it again (backlog 0.823, 0.850). Every value is the server's answer as
//! it came, opened again by the reader. [`forget_all`] drops every one, and every read still in
//! flight: an answer is kept only if nothing was forgotten since its request left.
use std::cell::{Cell, RefCell};
use std::thread::LocalKey;
use uuid::Uuid;

pub const REUSE_MS: i64 = 30_000;

/// Client-side only: the server's thread serves every visitor.
const REUSES: bool = cfg!(any(target_arch = "wasm32", target_os = "android", target_os = "ios"));

#[cfg(test)]
thread_local! {
    pub static REUSES_IN_THIS_TEST: Cell<bool> = const { Cell::new(false) };
}

pub fn reuses() -> bool {
    #[cfg(test)]
    if REUSES_IN_THIS_TEST.get() {
        return true;
    }
    REUSES
}

pub struct Recent<T> {
    account: Uuid,
    at_ms: i64,
    epoch: u64,
    value: T,
}

pub type Slot<T> = LocalKey<RefCell<Option<Recent<T>>>>;

thread_local! {
    static EPOCH: Cell<u64> = const { Cell::new(0) };
}

fn now_ms() -> i64 {
    shared::time::DateTime::now_utc().unix_millis()
}

pub fn epoch() -> u64 {
    EPOCH.with(Cell::get)
}

/// The app back in the foreground, where a push is read, another account or master key, or this
/// device's own write to what is kept.
pub fn forget_all() {
    EPOCH.with(|e| e.set(e.get() + 1));
}

/// The account or master key held before is gone or replaced. One arriving is not: the reads it
/// starts are already in flight when the shell sees it, and a forget would void them.
pub fn holder_left(before: (Option<Uuid>, Option<[u8; 32]>), now: (Option<Uuid>, Option<[u8; 32]>)) -> bool {
    before.0.is_some_and(|a| Some(a) != now.0) || before.1.is_some_and(|k| Some(k) != now.1)
}

/// Taken before a read's request: the window runs from it, and a forget after it voids the answer.
#[derive(Clone, Copy)]
pub struct Since {
    at_ms: i64,
    epoch: u64,
}

pub fn since() -> Since {
    Since { at_ms: now_ms(), epoch: epoch() }
}

impl Since {
    pub fn epoch(self) -> u64 {
        self.epoch
    }
}

/// Only after a read: a reused value kept again would never age.
pub fn keep<T>(slot: &'static Slot<T>, account: Uuid, since: Since, value: T) {
    if reuses() {
        slot.with(|s| *s.borrow_mut() = kept(account, since, epoch(), value));
    }
}

fn kept<T>(account: Uuid, since: Since, epoch: u64, value: T) -> Option<Recent<T>> {
    (since.epoch == epoch).then_some(Recent { account, at_ms: since.at_ms, epoch, value })
}

pub fn reuse<T: Clone>(slot: &'static Slot<T>, account: Option<Uuid>) -> Option<T> {
    if !reuses() {
        return None;
    }
    slot.with(|s| fresh(s.borrow().as_ref(), account, now_ms(), epoch()).cloned())
}

fn fresh<T>(last: Option<&Recent<T>>, account: Option<Uuid>, now_ms: i64, epoch: u64) -> Option<&T> {
    last.filter(|r| account == Some(r.account) && r.epoch == epoch && (0..REUSE_MS).contains(&(now_ms - r.at_ms)))
        .map(|r| &r.value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_is_reused_for_its_account_within_the_window_only() {
        let (account, other) = (Uuid::new_v4(), Uuid::new_v4());
        let last = Recent { account, at_ms: 1_000, epoch: 3, value: 7 };
        assert_eq!(fresh(Some(&last), Some(account), 1_000 + REUSE_MS - 1, 3), Some(&7));
        assert_eq!(fresh(Some(&last), Some(account), 1_000 + REUSE_MS, 3), None, "the window is over");
        assert_eq!(fresh(Some(&last), Some(other), 1_001, 3), None, "another account's answer");
        assert_eq!(fresh(Some(&last), None, 1_001, 3), None, "signed out");
        assert_eq!(fresh(Some(&last), Some(account), 999, 3), None, "a clock moved back");
        assert_eq!(fresh(Some(&last), Some(account), 1_001, 4), None, "forgotten since");
        assert_eq!(fresh::<i32>(None, Some(account), 1_001, 3), None);
    }

    #[test]
    fn signing_out_or_another_key_forgets_and_signing_in_does_not() {
        let (a, b, k, l) = (Some(Uuid::new_v4()), Some(Uuid::new_v4()), Some([1; 32]), Some([2; 32]));
        assert!(!holder_left((None, None), (a, None)), "the session resolved");
        assert!(!holder_left((a, None), (a, k)), "the master key arrived");
        assert!(!holder_left((a, k), (a, k)));
        assert!(holder_left((a, k), (None, k)), "signed out");
        assert!(holder_left((a, k), (b, k)), "another account");
        assert!(holder_left((a, k), (a, l)), "another master key");
        assert!(holder_left((a, k), (a, None)), "the key dropped");
    }

    thread_local! {
        static SLOT: RefCell<Option<Recent<Vec<u8>>>> = const { RefCell::new(None) };
    }

    #[test]
    fn the_server_thread_keeps_nothing() {
        let account = Uuid::new_v4();
        keep(&SLOT, account, since(), vec![1]);
        assert_eq!(reuse(&SLOT, Some(account)), None);
        assert!(SLOT.with(|s| s.borrow().is_none()));
    }

    #[test]
    fn an_answer_whose_request_left_before_a_forget_is_not_kept() {
        let account = Uuid::new_v4();
        let asked = since();
        let kept_now = kept(account, asked, epoch(), 1).unwrap();
        assert_eq!(fresh(Some(&kept_now), Some(account), asked.at_ms + REUSE_MS - 1, epoch()), Some(&1), "the window runs from the request");
        forget_all();
        assert!(kept(account, asked, epoch(), 1).is_none(), "forgotten while in flight");
        assert!(kept(account, since(), epoch(), 1).is_some());
    }
}
