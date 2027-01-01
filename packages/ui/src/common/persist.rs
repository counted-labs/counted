//! The one place that knows how a store is persisted: `localStorage` on web, a JSON file
//! under the data dir on native. `local_storage` and `offline_queue` both go through here.

use serde::{de::DeserializeOwned, Serialize};

/// `COUNTED_DATA_DIR`, else `HOME`, else the working directory. Also used by the export
/// helper - every native path in the app resolves from here.
#[cfg(not(target_arch = "wasm32"))]
pub fn data_dir() -> std::path::PathBuf {
    #[cfg(test)]
    assert!(super::holds_env_lock(), "a test reached the data dir without env_lock or with_data_dir");
    let dir = std::env::var("COUNTED_DATA_DIR")
        .or_else(|_| std::env::var("HOME"))
        .unwrap_or_else(|_| ".".to_string());
    std::path::PathBuf::from(dir)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn file_for(key: &str) -> std::path::PathBuf {
    data_dir().join(format!("{key}.json"))
}

#[cfg(target_arch = "wasm32")]
const DEMO_FLAG: &str = "counted_demo";
#[cfg(target_arch = "wasm32")]
const DEMO_PATH: &str = "/demo";

#[cfg(target_arch = "wasm32")]
fn session_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.session_storage().ok().flatten()
}

/// The `/demo` sandbox. A tab in it keeps every store in sessionStorage under the same keys, so the
/// visitor's own projects, keys and account are neither read nor written, and closing the tab
/// erases the demo. Always false off the web: the demo is web-only.
pub fn is_demo() -> bool {
    #[cfg(target_arch = "wasm32")]
    return session_storage().is_some_and(|s| s.get_item(DEMO_FLAG).ok().flatten().is_some());
    #[cfg(not(target_arch = "wasm32"))]
    false
}

/// Must run before launch: the first render already reads the stores.
#[cfg(target_arch = "wasm32")]
pub fn enter_demo_if_requested() {
    let on_demo = web_sys::window().and_then(|w| w.location().pathname().ok()).is_some_and(|p| p == DEMO_PATH);
    if let (true, Some(s)) = (on_demo, session_storage()) {
        let _ = s.set_item(DEMO_FLAG, "1");
    }
}

/// Wipes the sandbox, flag included. The caller reloads, so every context re-reads the real stores.
#[cfg(target_arch = "wasm32")]
pub fn clear_demo() {
    if let Some(s) = session_storage() {
        let _ = s.clear();
    }
}

#[cfg(target_arch = "wasm32")]
pub fn web_storage() -> Option<web_sys::Storage> {
    match is_demo() {
        true => session_storage(),
        false => web_sys::window()?.local_storage().ok().flatten(),
    }
}

/// A store that ends with the tab on web, in sessionStorage whatever the demo flag says. Native has
/// no tab: it is a store as [`read_json`] keeps it, so its owner deletes it with the session.
pub fn read_session_json<T: DeserializeOwned + Default>(key: &str) -> T {
    #[cfg(target_arch = "wasm32")]
    return session_storage()
        .and_then(|s| s.get_item(key).ok().flatten())
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default();
    #[cfg(not(target_arch = "wasm32"))]
    read_json(key)
}

pub fn write_session_json<T: Serialize>(key: &str, value: &T) -> bool {
    #[cfg(target_arch = "wasm32")]
    return serde_json::to_string(value).ok().zip(session_storage()).is_some_and(|(json, s)| s.set_item(key, &json).is_ok());
    #[cfg(not(target_arch = "wasm32"))]
    write_json(key, key, value)
}

pub fn remove_session_store(key: &str) {
    #[cfg(target_arch = "wasm32")]
    if let Some(s) = session_storage() {
        let _ = s.remove_item(key);
    }
    #[cfg(not(target_arch = "wasm32"))]
    remove_store(key);
}

// Storage the browser refuses (cookies blocked): the stores last as long as the page.
#[cfg(target_arch = "wasm32")]
thread_local! {
    static PAGE_ONLY: std::cell::RefCell<std::collections::HashMap<String, String>> = Default::default();
}

/// The stores whose file is there and could not be read or set aside. Nothing is written over one
/// until it reads: it may hold the only copy of a project key.
#[cfg(not(target_arch = "wasm32"))]
static UNREAD: std::sync::Mutex<std::collections::BTreeSet<String>> = std::sync::Mutex::new(std::collections::BTreeSet::new());

#[cfg(not(target_arch = "wasm32"))]
fn mark_unread(name: &str, unread: bool) {
    let mut names = UNREAD.lock().unwrap_or_else(|e| e.into_inner());
    if unread {
        names.insert(name.to_string());
    } else {
        names.remove(name);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn is_unread(name: &str) -> bool {
    UNREAD.lock().unwrap_or_else(|e| e.into_inner()).contains(name)
}

/// The stores of a run whose phone can make no key (`StoreKey::Memory`).
#[cfg(not(target_arch = "wasm32"))]
static RUN_ONLY: std::sync::Mutex<std::collections::BTreeMap<String, Vec<u8>>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

#[cfg(not(target_arch = "wasm32"))]
fn run_only() -> std::sync::MutexGuard<'static, std::collections::BTreeMap<String, Vec<u8>>> {
    RUN_ONLY.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn forget_run() {
    run_only().clear();
}

#[cfg(not(target_arch = "wasm32"))]
fn read_file(name: &str) -> Option<Vec<u8>> {
    if store_seal::state() == StoreKey::Memory {
        return run_only().get(name).cloned();
    }
    let read = std::fs::read(file_for(name));
    mark_unread(name, read.as_ref().is_err_and(|e| e.kind() != std::io::ErrorKind::NotFound));
    read.inspect_err(|e| {
        if e.kind() != std::io::ErrorKind::NotFound {
            dioxus::logger::tracing::error!("counted: {name} could not be read, nothing is written over it: {e}");
        }
    })
    .ok()
}

/// Reads a store, falling back to `T::default()` when there is nothing to read.
///
/// **A parse failure is not the same as an empty store, and used to be indistinguishable from one.**
/// The default was returned silently, and the next `write_json` - which happens constantly - made
/// that loss permanent. Since the E2EE keys share this blob with the cached DTOs, any non-additive
/// change to `ProjectDto`/`User`/`Expense`/`Payment` could take key material with it, with no log
/// and nothing to recover from. So: log it, and on native keep the bytes.
pub fn read_json<T: DeserializeOwned + Default>(key: &str) -> T {
    read_json_or(key, |_| None)
}

/// [`read_json`], where a store that does not parse whole keeps what `salvage` still reads in it.
pub fn read_json_or<T: DeserializeOwned + Default>(key: &str, salvage: fn(serde_json::Value) -> Option<serde_json::Value>) -> T {
    #[cfg(target_arch = "wasm32")]
    {
        let storage = web_storage();
        let raw = match &storage {
            Some(s) => s.get_item(key).ok().flatten(),
            None => PAGE_ONLY.with_borrow(|m| m.get(key).cloned()),
        };
        let Some(raw) = raw else {
            return T::default();
        };
        match serde_json::from_str(&raw) {
            Ok(v) => v,
            Err(e) => {
                // Moved aside like native's rename, so the next write cannot destroy what may be the
                // only copy of a project key. A full quota makes the copy fail; that is logged.
                let quarantine = ASIDE.map(|end| format!("{key}.{end}"));
                let quarantine = match storage.as_ref().map(|s| s.get_item(&quarantine[0])) {
                    Some(Ok(Some(_))) => &quarantine[1],
                    _ => &quarantine[0],
                };
                let kept = storage.as_ref().is_some_and(|s| {
                    s.set_item(quarantine, &raw).is_ok() && s.remove_item(key).is_ok()
                });
                dioxus::logger::tracing::error!(
                    "counted: {key} did not parse ({} chars), starting empty (kept a copy: {kept}): {e}",
                    raw.len()
                );
                let Some((left, value)) = salvaged(raw.as_bytes(), salvage) else {
                    return T::default();
                };
                if let (true, Some(s), Ok(left)) = (kept, &storage, String::from_utf8(left)) {
                    let _ = s.set_item(key, &left);
                }
                value
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        // Bytes, not a string: a sealed file is not UTF-8, and a read that failed on it used to
        // look like an empty store that the next write made permanent.
        let Some(bytes) = read_file(key) else {
            return T::default();
        };
        let state = store_seal::state();
        match loaded(state, key, &bytes) {
            Loaded::Skip => T::default(),
            Loaded::Quarantine(why) => {
                quarantine(state, key, &bytes, why);
                T::default()
            }
            Loaded::Json(json) => match serde_json::from_slice(&json) {
                Ok(v) => {
                    seal_adopted(state, key, &bytes);
                    v
                }
                Err(e) => {
                    quarantine(state, key, &bytes, &e.to_string());
                    let Some((left, value)) = salvaged(&json, salvage) else {
                        return T::default();
                    };
                    write_bytes(state, key, &left);
                    value
                }
            },
        }
    }
}

/// What `salvage` keeps of a store, as bytes to write back and as the value they read to.
fn salvaged<T: DeserializeOwned>(raw: &[u8], salvage: fn(serde_json::Value) -> Option<serde_json::Value>) -> Option<(Vec<u8>, T)> {
    let left = salvage(serde_json::from_slice(raw).ok()?)?;
    let bytes = serde_json::to_vec(&left).ok()?;
    Some((bytes, serde_json::from_value(left).ok()?))
}

#[cfg(not(target_arch = "wasm32"))]
use super::store_seal::{self, StoreKey};

#[cfg(not(target_arch = "wasm32"))]
fn seal_adopted(state: StoreKey, name: &str, bytes: &[u8]) {
    if let StoreKey::Ready { key, .. } = state {
        if !store_seal::is_sealed(bytes) && write_bytes(state, name, bytes) {
            store_seal::unlist(&key, name);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, PartialEq)]
enum Loaded {
    Json(Vec<u8>),
    Quarantine(&'static str),
    Skip,
}

/// What a store file's bytes are worth under the key state: a plain store is adopted only on the
/// launch that made the key, or later if that launch listed it, so a planted one is set aside, not
/// believed.
#[cfg(not(target_arch = "wasm32"))]
fn loaded(state: StoreKey, name: &str, bytes: &[u8]) -> Loaded {
    match state {
        StoreKey::Locked | StoreKey::Lost => Loaded::Skip,
        StoreKey::Plain | StoreKey::Memory if store_seal::is_sealed(bytes) => Loaded::Skip,
        StoreKey::Plain | StoreKey::Memory => Loaded::Json(bytes.to_vec()),
        StoreKey::Ready { key, .. } if store_seal::is_sealed(bytes) => match store_seal::open(&key, name, bytes) {
            Some(json) => Loaded::Json(json),
            None => Loaded::Quarantine("a sealed store did not open"),
        },
        StoreKey::Ready { created: true, .. } => Loaded::Json(bytes.to_vec()),
        StoreKey::Ready { key, created: false } if store_seal::is_listed(&key, name, bytes) => Loaded::Json(bytes.to_vec()),
        StoreKey::Ready { created: false, .. } => Loaded::Quarantine("a plain store where every store is sealed"),
    }
}

/// Moved aside rather than overwritten: whatever is in there may be the only copy of a project key,
/// and the very next write would otherwise destroy it. A plain copy is sealed when a key is ready.
#[cfg(not(target_arch = "wasm32"))]
fn quarantine(state: StoreKey, name: &str, bytes: &[u8], why: &str) {
    let path = file_for(name);
    let aside = Some(path.with_extension("json.corrupt")).filter(|first| !first.exists()).unwrap_or_else(|| path.with_extension("json.corrupt2"));
    let kept = match state {
        StoreKey::Ready { key, .. } if !store_seal::is_sealed(bytes) => store_seal::seal(&key, &format!("{name}.corrupt"), bytes)
            .is_some_and(|sealed| std::fs::write(&aside, sealed).is_ok() && std::fs::remove_file(&path).is_ok()),
        _ => std::fs::rename(&path, &aside).is_ok(),
    };
    mark_unread(name, !kept);
    dioxus::logger::tracing::error!("counted: {} set aside, starting empty (kept a copy: {kept}): {why}", path.display());
}

/// What a copy set aside is named: a second one never replaces the first, which may hold the only
/// copy of a project key.
const ASIDE: [&str; 2] = ["corrupt", "corrupt2"];

/// The copies [`read_json`] set aside, opened. A plain file planted on a sealed phone was sealed as it
/// was set aside, so what is in one is not to be trusted.
pub fn read_quarantine(key: &str) -> Vec<Vec<u8>> {
    ASIDE.iter().filter_map(|end| read_aside(key, end)).collect()
}

fn read_aside(key: &str, end: &str) -> Option<Vec<u8>> {
    #[cfg(target_arch = "wasm32")]
    return web_storage()?.get_item(&format!("{key}.{end}")).ok().flatten().map(String::into_bytes);
    #[cfg(not(target_arch = "wasm32"))]
    {
        let bytes = std::fs::read(file_for(key).with_extension(format!("json.{end}"))).ok()?;
        match store_seal::state() {
            StoreKey::Ready { key: store_key, .. } => {
                store_seal::open(&store_key, &format!("{key}.corrupt"), &bytes).or_else(|| store_seal::open(&store_key, key, &bytes))
            }
            StoreKey::Plain => Some(bytes).filter(|b| !store_seal::is_sealed(b)),
            StoreKey::Memory | StoreKey::Locked | StoreKey::Lost => None,
        }
    }
}

/// Deletes the copy [`read_json`] set aside. It can hold every project key and the account key, so
/// it goes with the session instead of staying for good. Nothing is deleted while the store is
/// locked: an empty session must not reach the files the key would open.
pub fn remove_quarantine(key: &str) {
    #[cfg(target_arch = "wasm32")]
    if let Some(s) = web_storage() {
        for end in ASIDE {
            let _ = s.remove_item(&format!("{key}.{end}"));
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    if store_seal::usable() {
        for end in ASIDE {
            let _ = std::fs::remove_file(file_for(key).with_extension(format!("json.{end}")));
        }
    }
}

pub fn remove_store(key: &str) {
    #[cfg(target_arch = "wasm32")]
    match web_storage() {
        Some(s) => drop(s.remove_item(key)),
        None => PAGE_ONLY.with_borrow_mut(|m| drop(m.remove(key))),
    }
    #[cfg(not(target_arch = "wasm32"))]
    if store_seal::usable() {
        run_only().remove(key);
        let _ = std::fs::remove_file(file_for(key));
    }
    remove_quarantine(key);
}

/// `label` names the store in the serialization error log ("local storage" / "offline queue").
///
/// A failed write is reported on every target. On web that matters more than it looks: localStorage
/// is a hard ~5 MB per origin and `set_item` throws `QuotaExceededError` when it is full, which this
/// used to swallow - leaving a full store indistinguishable from a healthy one, and the offline
/// cache silently frozen at whatever it last managed to save. True when the value reached storage.
pub fn write_json<T: Serialize>(key: &str, label: &str, value: &T) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        let Ok(json) = serde_json::to_string(value) else {
            dioxus::logger::tracing::error!("counted: serialize {label} failed");
            return false;
        };
        let stored = web_storage().map(|s| s.set_item(key, &json));
        match stored {
            Some(Ok(())) => return true,
            Some(Err(e)) => dioxus::logger::tracing::error!(
                "counted: write {label} failed ({} chars): {e:?}",
                json.len()
            ),
            None => {
                dioxus::logger::tracing::error!("counted: no localStorage for {label}, kept with the page");
                PAGE_ONLY.with_borrow_mut(|m| m.insert(key.to_string(), json));
            }
        }
        false
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let state = store_seal::state();
        if !store_seal::usable() {
            dioxus::logger::tracing::error!("counted: {label} not written, the store is locked");
            return false;
        }
        match serde_json::to_vec(value) {
            Ok(json) => write_bytes(state, key, &json),
            Err(e) => {
                dioxus::logger::tracing::error!("counted: serialize {label} failed: {e}");
                false
            }
        }
    }
}

/// A store that is not JSON the app parses (the mobile cookie jar), under the same rules as
/// [`read_json`]: opened when sealed, adopted and sealed on the launch that made the key, set aside
/// when it does not open, nothing while locked.
#[cfg(not(target_arch = "wasm32"))]
pub fn read_raw(name: &str) -> Option<Vec<u8>> {
    let bytes = read_file(name)?;
    let state = store_seal::state();
    match loaded(state, name, &bytes) {
        Loaded::Skip => None,
        Loaded::Quarantine(why) => {
            quarantine(state, name, &bytes, why);
            None
        }
        Loaded::Json(plain) => {
            seal_adopted(state, name, &bytes);
            Some(plain)
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn write_raw(name: &str, bytes: &[u8]) -> bool {
    store_seal::usable() && write_bytes(store_seal::state(), name, bytes)
}

/// Whether a write can reach storage at all; false while the mobile store is locked, or where the
/// browser refuses storage, so a caller's
/// fallback write is not tried either.
pub fn writable() -> bool {
    #[cfg(target_arch = "wasm32")]
    return web_storage().is_some();
    #[cfg(not(target_arch = "wasm32"))]
    store_seal::usable()
}

/// Sealed under the store key when one is ready, plain otherwise.
#[cfg(not(target_arch = "wasm32"))]
fn stored_bytes(state: StoreKey, name: &str, json: &[u8]) -> Option<Vec<u8>> {
    match state {
        StoreKey::Ready { key, .. } => store_seal::seal(&key, name, json),
        StoreKey::Plain => Some(json.to_vec()),
        StoreKey::Locked | StoreKey::Lost | StoreKey::Memory => None,
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_bytes(state: StoreKey, name: &str, json: &[u8]) -> bool {
    if is_unread(name) {
        dioxus::logger::tracing::error!("counted: {name} not written, what is on disk could not be read");
        return false;
    }
    if state == StoreKey::Memory {
        run_only().insert(name.to_string(), json.to_vec());
        return true;
    }
    let path = file_for(name);
    let Some(bytes) = stored_bytes(state, name, json) else {
        return false;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    // Write to a sibling tmp file and rename: an interrupted write leaves the previous contents
    // intact instead of a truncated file. `sync_all` before the rename: otherwise a power loss can
    // persist the rename ahead of the data and leave a zero-length store. The directory sync after
    // it makes the rename itself durable; a platform that cannot open a directory (Windows) skips it.
    let tmp = path.with_extension("json.tmp");
    let res = std::fs::File::create(&tmp)
        .and_then(|mut f| {
            std::io::Write::write_all(&mut f, &bytes)?;
            f.sync_all()
        })
        .and_then(|_| std::fs::rename(&tmp, &path));
    match res {
        Ok(()) => {
            if let Some(dir) = path.parent().and_then(|parent| std::fs::File::open(parent).ok()) {
                let _ = dir.sync_all();
            }
            true
        }
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            dioxus::logger::tracing::error!("counted: write {} failed: {e}", path.display());
            false
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod sealed_tests {
    use super::*;

    const KEY: [u8; 32] = [7; 32];
    const READY: StoreKey = StoreKey::Ready { key: KEY, created: false };
    const CREATED: StoreKey = StoreKey::Ready { key: KEY, created: true };

    #[test]
    fn a_sealed_store_reads_back_under_its_key() {
        let sealed = stored_bytes(READY, "s", b"{\"a\":1}").unwrap();
        assert!(store_seal::is_sealed(&sealed));
        assert_eq!(loaded(READY, "s", &sealed), Loaded::Json(b"{\"a\":1}".to_vec()));
    }

    #[test]
    fn a_plain_store_is_adopted_only_on_the_launch_that_made_the_key() {
        crate::common::test_fixtures::with_data_dir("adopted", |_| {
            assert_eq!(loaded(CREATED, "s", b"{}"), Loaded::Json(b"{}".to_vec()));
            assert!(matches!(loaded(READY, "s", b"{}"), Loaded::Quarantine(_)), "planted after the store was sealed");
        });
    }

    #[test]
    fn a_sealed_store_that_does_not_open_is_set_aside() {
        let mut sealed = stored_bytes(READY, "s", b"{}").unwrap();
        let last = sealed.len() - 1;
        sealed[last] ^= 1;
        assert!(matches!(loaded(READY, "s", &sealed), Loaded::Quarantine(_)));
        let other_store = stored_bytes(READY, "other", b"{}").unwrap();
        assert!(matches!(loaded(READY, "s", &other_store), Loaded::Quarantine(_)), "another store's file");
    }

    #[test]
    fn a_store_that_cannot_be_read_is_not_written_over() {
        crate::common::test_fixtures::with_data_dir("unread", |_| {
            let path = file_for("unread");
            std::fs::create_dir_all(&path).unwrap();
            assert_eq!(read_file("unread"), None);
            assert!(!write_bytes(StoreKey::Plain, "unread", b"{}"), "the file may hold the only copy of a key");
            std::fs::remove_dir(&path).unwrap();
            assert_eq!(read_file("unread"), None);
            assert!(write_bytes(StoreKey::Plain, "unread", b"{}"), "no file is an empty store");
            assert_eq!(read_file("unread"), Some(b"{}".to_vec()));
        });
    }

    #[test]
    fn a_copy_set_aside_is_read_back_whichever_way_it_was_sealed() {
        crate::common::test_fixtures::with_data_dir("aside", |dir| {
            store_seal::install(std::sync::Arc::new(|_| READY));
            for (bytes, opens) in [
                (stored_bytes(READY, "s", b"{").unwrap(), true),
                (stored_bytes(READY, "s.corrupt", b"{").unwrap(), true),
                (stored_bytes(READY, "other", b"{").unwrap(), false),
                (b"{".to_vec(), false),
            ] {
                std::fs::write(dir.join("s.json.corrupt"), bytes).unwrap();
                assert_eq!(read_quarantine("s"), opens.then(|| b"{".to_vec()).into_iter().collect::<Vec<_>>());
            }
            remove_quarantine("s");
            for bytes in [b"1", b"2"] {
                std::fs::write(file_for("s"), bytes).unwrap();
                quarantine(READY, "s", bytes, "test");
            }
            assert_eq!(read_quarantine("s"), [b"1".to_vec(), b"2".to_vec()], "the first is not replaced");
            remove_quarantine("s");
            assert!(read_quarantine("s").is_empty());
            store_seal::uninstall();
        });
    }

    #[test]
    fn nothing_is_read_or_written_while_locked_or_lost() {
        let sealed = stored_bytes(READY, "s", b"{}").unwrap();
        for state in [StoreKey::Locked, StoreKey::Lost] {
            assert_eq!(loaded(state, "s", &sealed), Loaded::Skip);
            assert_eq!(loaded(state, "s", b"{}"), Loaded::Skip);
            assert_eq!(stored_bytes(state, "s", b"{}"), None);
        }
    }

    #[test]
    fn a_plain_build_never_reads_a_sealed_store_and_writes_plain() {
        let sealed = stored_bytes(READY, "s", b"{}").unwrap();
        assert_eq!(loaded(StoreKey::Plain, "s", &sealed), Loaded::Skip);
        assert_eq!(stored_bytes(StoreKey::Plain, "s", b"{}"), Some(b"{}".to_vec()));
    }
}
