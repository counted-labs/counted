//! A panic outside a render reaches no error boundary: the process ends, and the next start says so.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

const MARK: &str = "stopped";

/// A panic something caught leaves the app running past this, and takes its mark back. A debug build
/// writes its backtrace for 10 s before it aborts.
const SURVIVED_AFTER: Duration = Duration::from_secs(20);

static STOPPED_LAST_TIME: OnceLock<bool> = OnceLock::new();

/// Once per process, before anything can panic. The mark holds nothing: neither message nor place.
pub fn install(dir: &Path) {
    let mark = dir.join(MARK);
    let _ = STOPPED_LAST_TIME.set(take(&mark));
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        leave(mark.clone(), SURVIVED_AFTER);
        before(info);
    }));
}

pub fn stopped_last_time() -> bool {
    STOPPED_LAST_TIME.get().copied().unwrap_or(false)
}

/// On Android a panic in a task unwinds out of the event loop, whose thread alone ends: the page stays
/// on screen and answers nothing. Aborted, it closes and the store's crash report counts it.
pub fn or_abort(run: impl FnOnce()) {
    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)).is_err() {
        std::process::abort();
    }
}

fn take(mark: &Path) -> bool {
    std::fs::remove_file(mark).is_ok()
}

fn leave(mark: PathBuf, survived_after: Duration) {
    if std::fs::write(&mark, b"1").is_err() {
        return;
    }
    let _ = std::thread::Builder::new().spawn(move || {
        std::thread::sleep(survived_after);
        take(&mark);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mark(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("counted-fault-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir.join(MARK)
    }

    #[test]
    fn a_process_that_ended_is_told_once() {
        let mark = mark("ended");
        leave(mark.clone(), Duration::from_secs(3600));
        assert!(take(&mark));
        assert!(!take(&mark));
    }

    #[test]
    fn a_panic_the_app_survived_is_not_told() {
        let mark = mark("survived");
        leave(mark.clone(), Duration::ZERO);
        let gone = (0..100).any(|_| {
            std::thread::sleep(Duration::from_millis(20));
            !mark.exists()
        });
        assert!(gone);
    }
}
