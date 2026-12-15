//! Deep links from the OS (App/Universal Links and `counted://`). See docs/deep-links.md.
//!
//! The platform half - Android intent over JNI, tao events before the UI exists - is in
//! `packages/mobile/src/main.rs`. [`DeepLinkListener`] is the navigation half, and must render
//! *inside* the `Router`: `use_navigator` walks ancestors, so the Router's own parent cannot see
//! it. `AppLayout` renders it, like `NavigationSync`.

use dioxus::prelude::*;

/// Consumes the URL the OS started the activity with. Android only - iOS gets URLs from tao
/// directly. Provided per entry point like `NativeClipboardReader`, since the JNI call lives in
/// the platform crate.
///
/// A newtype, not a bare `Arc<dyn Fn…>`: that alias is structurally identical to
/// `NativeClipboardReader` and Dioxus contexts are keyed by type, so the two would share a slot
/// and whichever was provided second would silently win.
#[derive(Clone)]
pub struct NativeDeepLinkReader(pub std::sync::Arc<dyn Fn() -> Option<String> + Send + Sync>);

/// Set by `counted://add` (the Android launcher shortcut, or an iOS Shortcuts action): the projects
/// page opens the personal expense form once it knows whether there is a personal project.
pub static QUICK_ADD: GlobalSignal<bool> = Signal::global(|| false);

/// The address an invitation link carried into the app (mobile runs on MemoryHistory, so the
/// register page has no fragment of its own to read).
pub static INVITED_EMAIL: GlobalSignal<Option<String>> = Signal::global(|| None);

/// The invited address, once: from the app's deep link on mobile, from the `#e=` fragment on the
/// web, which then leaves the address bar. Call after hydration.
pub fn take_invited_email() -> Option<String> {
    if let Some(email) = INVITED_EMAIL.write().take() {
        return Some(email);
    }
    #[cfg(target_arch = "wasm32")]
    {
        let hash = web_sys::window().and_then(|w| w.location().hash().ok()).unwrap_or_default();
        let email = crate::common::invited_email_from_fragment(&hash);
        if !hash.is_empty() {
            crate::common::web_dom::clear_hash();
        }
        email
    }
    #[cfg(not(target_arch = "wasm32"))]
    None
}

#[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
fn is_quick_add(url: &str) -> bool {
    url.split(['?', '#']).next().is_some_and(|u| u.trim_end_matches('/') == "counted://add")
}

#[cfg(any(target_os = "android", target_os = "ios"))]
static PENDING_DEEP_LINKS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// True once [`DeepLinkListener`] is mounted and handling tao events itself.
///
/// A handoff, not a guard: `dioxus_desktop::launch` dispatches registered wry handlers
/// (`App::tick`) *before* the config's `custom_event_handler`, so both see the same event, listener
/// first. Before mount only `main()`'s handler exists and buffers; after mount it stands down.
#[cfg(any(target_os = "android", target_os = "ios"))]
static LISTENER_ACTIVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether the mounted listener has taken over event handling. Called by the platform crate.
#[cfg(any(target_os = "android", target_os = "ios"))]
pub fn deep_link_listener_active() -> bool {
    LISTENER_ACTIVE.load(std::sync::atomic::Ordering::Relaxed)
}

/// Records a URL handed to the app by the OS. Safe to call before the UI exists.
#[cfg(any(target_os = "android", target_os = "ios"))]
pub fn push_deep_link(url: String) {
    tracing::info!("deep link received: {}", loggable(&url));
    if let Ok(mut q) = PENDING_DEEP_LINKS.lock() {
        q.push(url);
    }
}

/// Everything before the `#`, minus any verify-email token. **Never log a share link whole**: the
/// fragment is the project's unrotatable E2EE key (docs/e2ee.md), and logcat / os_log is readable
/// by a bug report, anyone holding the device, and on older Android any app with log access. The
/// URL carries the project id, so logging both halves hands over the whole capability. A
/// verify-email token mints a session on its own.
///
/// Not behind the mobile `cfg` its call sites are: gated, only an android/iOS bundle would compile
/// it and the tests below could never run.
#[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
fn loggable(url: &str) -> &str {
    const VERIFY: &str = "/verify-email/";
    let url = url.split('#').next().unwrap_or("");
    let url = url.to_ascii_lowercase().find("%23").map_or(url, |at| &url[..at]);
    match url.find(VERIFY) {
        Some(i) => &url[..i + VERIFY.len()],
        None => url,
    }
}

#[cfg(any(target_os = "android", target_os = "ios"))]
fn take_deep_links() -> Vec<String> {
    PENDING_DEEP_LINKS.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default()
}

/// Navigates to any deep link the OS handed the app. Drains at two points, since a link can arrive
/// on either side of this component's lifetime: on mount (cold start, buffered by `main()`) and
/// from its own tao subscription thereafter.
#[cfg(any(target_os = "android", target_os = "ios"))]
#[component]
pub fn DeepLinkListener() -> Element {
    use crate::common::{adopt_project_key, parse_invite_link, parse_project_link, parse_verify_email_link, LocalStorageState};
    use crate::route::Route;
    use std::sync::atomic::Ordering;

    let nav = use_navigator();
    let ls_ctx = use_context::<Signal<LocalStorageState>>();
    let reader = use_context::<Option<NativeDeepLinkReader>>();

    let drain = use_callback(move |_: ()| {
        for url in take_deep_links() {
            if let Some(token) = parse_verify_email_link(&url) {
                nav.push(Route::VerifyEmailPage { token });
                continue;
            }
            if let Some(email) = parse_invite_link(&url) {
                *INVITED_EMAIL.write() = Some(email);
                nav.push(Route::RegisterPage {});
                continue;
            }
            if is_quick_add(&url) {
                *QUICK_ADD.write() = true;
                nav.push(Route::ProjectsPage {});
                continue;
            }
            let Some((project_id, key)) = parse_project_link(&url) else {
                // The Android app-link filter claims every path on counted.fr, so any other URL is
                // expected - leave the user put. Still stripped: a rejected URL can carry a
                // fragment anyway.
                tracing::info!("ignoring a deep link the app does not handle: {}", loggable(&url));
                continue;
            };
            // The key must be in local storage before navigating: mobile runs on MemoryHistory, so
            // ExpensesPage has no URL fragment to recover it from. A link whose key does not open
            // a project already held still navigates, on the held key, and so does a link that
            // lost its key: the page opens on the held key or asks for the full link.
            spawn(async move {
                if let Some(key) = key {
                    adopt_project_key(ls_ctx, project_id, key).await;
                }
                nav.push(Route::ExpensesPage { project_id });
            });
        }
    });

    use_effect(move || {
        drain.call(());
        LISTENER_ACTIVE.store(true, Ordering::Relaxed);
    });

    dioxus::mobile::use_wry_event_handler(move |event, _| {
        use dioxus::mobile::tao::event::Event;
        match event {
            // iOS delivers both counted:// (application:openURL:) and universal links
            // (application:continueUserActivity:) here - see tao's ios/view.rs.
            Event::Opened { urls } => {
                for url in urls {
                    push_deep_link(url.to_string());
                }
                drain.call(());
            }
            // Android has no equivalent event, so the intent is read on every resume.
            Event::Resumed => {
                if let Some(read) = reader.as_ref() {
                    if let Some(url) = (read.0)() {
                        push_deep_link(url);
                    }
                }
                drain.call(());
            }
            _ => {}
        }
    });

    rsx! {}
}

/// No-op on web and desktop - links there are just navigations.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[component]
pub fn DeepLinkListener() -> Element {
    rsx! {}
}

#[cfg(test)]
mod tests {
    use super::{is_quick_add, loggable};

    #[test]
    fn only_counted_add_is_a_quick_add() {
        assert!(is_quick_add("counted://add"));
        assert!(is_quick_add("counted://add/"));
        assert!(is_quick_add("counted://add?from=shortcut"));
        assert!(!is_quick_add("https://counted.fr/add"));
        assert!(!is_quick_add("counted://projects/add"));
        assert!(!is_quick_add("counted://address"));
    }

    #[test]
    fn a_share_link_loses_its_key() {
        let key = "u9Xk3vQ2mNp7bRt5wYz8aCd1eFg4hJk6lMn0oPq2rSt";
        assert_eq!(
            loggable(&format!("https://counted.fr/projects/{}#{key}", uuid::Uuid::nil())),
            format!("https://counted.fr/projects/{}", uuid::Uuid::nil())
        );
        assert!(!loggable(&format!("counted://projects/x#{key}")).contains(key));
    }

    #[test]
    fn a_verify_email_link_loses_its_token() {
        let token = "deadbeef".repeat(8);
        let url = format!("https://counted.fr/verify-email/{token}");
        let logged = loggable(&url);
        assert!(!logged.contains(&token), "{logged}");
        assert_eq!(logged, "https://counted.fr/verify-email/");
    }

    #[test]
    fn an_invite_link_loses_its_address() {
        assert_eq!(loggable("https://counted.fr/register#e=bob@y.io"), "https://counted.fr/register");
    }

    #[test]
    fn a_url_without_a_fragment_is_unchanged() {
        assert_eq!(loggable("https://counted.fr/help"), "https://counted.fr/help");
    }

    #[test]
    fn only_the_first_hash_matters() {
        // Splitting on the first '#' makes it irrelevant that base64url cannot contain one.
        assert_eq!(loggable("https://counted.fr/p/1#a#b"), "https://counted.fr/p/1");
    }

    #[test]
    fn a_percent_encoded_hash_loses_its_key() {
        let key = "u9Xk3vQ2mNp7bRt5wYz8aCd1eFg4hJk6lMn0oPq2rSt";
        assert_eq!(loggable(&format!("https://counted.fr/projects/x%23{key}")), "https://counted.fr/projects/x");
        assert_eq!(loggable(&format!("https://counted.fr/projects/x%23{key}#{key}")), "https://counted.fr/projects/x");
    }

    #[test]
    fn a_bare_fragment_yields_nothing() {
        assert_eq!(loggable("#secretkey"), "");
    }
}
