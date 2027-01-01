//! Deep links from the OS (App/Universal Links and `counted://`). See docs/deep-links.md.
//!
//! The platform half - Android intent over JNI, tao events before the UI exists - is in
//! `packages/mobile/src/main.rs`. [`DeepLinkListener`] is the navigation half, and must render
//! *inside* the `Router`: `use_navigator` walks ancestors, so the Router's own parent cannot see
//! it. `AppLayout` renders it, like `NavigationSync`.

use dioxus::prelude::*;

use crate::common::share_link::percent_decode;

/// Consumes the URL the OS started the activity with. Android only - iOS gets URLs from tao
/// directly. Provided per entry point like `NativeClipboardReader`, since the JNI call lives in
/// the platform crate.
///
/// A newtype, not a bare `Arc<dyn Fn…>`: that alias is structurally identical to
/// `NativeClipboardReader` and Dioxus contexts are keyed by type, so the two would share a slot
/// and whichever was provided second would silently win.
#[derive(Clone)]
pub struct NativeDeepLinkReader(pub std::sync::Arc<dyn Fn() -> Option<String> + Send + Sync>);

/// Set by `counted://add` and `counted://scan` (a launcher shortcut, an iOS Quick Action or a
/// Shortcuts action): the projects page opens the personal expense form, or the camera, once it knows
/// whether there is a personal project. Nothing is saved without the form's own "Ajouter".
pub static QUICK_ADD: GlobalSignal<Option<QuickAdd>> = Signal::global(|| None);

#[derive(Debug, Clone, PartialEq)]
pub enum QuickAdd {
    Form { name: Option<String>, amount: Option<f64> },
    Scan,
}

const LINK_NAME_CHARS: usize = 80;
const LINK_AMOUNT_BYTES: usize = 32;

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
pub(super) fn quick_add(url: &str) -> Option<QuickAdd> {
    let url = url.split('#').next()?;
    let (path, query) = url.split_once('?').unwrap_or((url, ""));
    match path.trim_end_matches('/') {
        "counted://scan" => Some(QuickAdd::Scan),
        "counted://add" => {
            let (mut name, mut amount) = (None, None);
            for (key, value) in query.split('&').filter_map(|pair| pair.split_once('=')) {
                match key {
                    "name" => name = percent_decode(value).as_deref().and_then(link_name),
                    "amount" if value.len() <= LINK_AMOUNT_BYTES => {
                        amount = percent_decode(value).as_deref().and_then(crate::expenses::helpers::expense_form_helpers::parse_amount)
                    }
                    _ => {}
                }
            }
            Some(QuickAdd::Form { name, amount })
        }
        _ => None,
    }
}

#[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
fn link_name(raw: &str) -> Option<String> {
    use crate::common::text_rules::{check, TextKind};
    let name: String = raw.trim().chars().take(LINK_NAME_CHARS).collect();
    let name = name.trim_end();
    (!name.is_empty() && check(name, TextKind::Name).is_ok()).then(|| name.to_string())
}

#[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
#[derive(Debug, PartialEq)]
enum WidgetLink {
    Pick(i32),
    Add(uuid::Uuid),
}

/// A home screen widget's own links: `counted://widget/<id>` picks its project, `counted://add/<id>`
/// is its + on a group. Its tap on a project is the share link's `counted://projects/<id>`.
#[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
fn widget_link(url: &str) -> Option<WidgetLink> {
    let path = url.split(['?', '#']).next()?.strip_prefix("counted://")?.trim_end_matches('/');
    if let Some(id) = path.strip_prefix("widget/") {
        return id.parse().ok().map(WidgetLink::Pick);
    }
    path.strip_prefix("add/")?.parse().ok().map(WidgetLink::Add)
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

/// Everything before the `#`, minus any verify-email token and any project id (backlog 50.10). **Never log a share link whole**: the
/// fragment is the project's unrotatable E2EE key (docs/e2ee.md), and logcat / os_log is readable
/// by a bug report, anyone holding the device, and on older Android any app with log access. The
/// URL carries the project id, so logging both halves hands over the whole capability. A
/// verify-email token mints a session on its own.
///
/// Not behind the mobile `cfg` its call sites are: gated, only an android/iOS bundle would compile
/// it and the tests below could never run.
#[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
fn loggable(url: &str) -> String {
    const VERIFY: &str = "/verify-email/";
    let url = url.split('#').next().unwrap_or("");
    let url = url.to_ascii_lowercase().find("%23").map_or(url, |at| &url[..at]);
    let url = match url.find(VERIFY) {
        Some(i) => &url[..i + VERIFY.len()],
        None => url,
    };
    url.split('/').map(|segment| if uuid::Uuid::parse_str(segment).is_ok() { "…" } else { segment }).collect::<Vec<_>>().join("/")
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
    let open_project = crate::common::use_open_project();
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
            match widget_link(&url) {
                Some(WidgetLink::Pick(widget)) => {
                    *crate::widgets::WIDGET_PICK.write() = Some(widget);
                    nav.push(Route::ProjectsPage {});
                    continue;
                }
                Some(WidgetLink::Add(project_id)) => {
                    *crate::expenses::OPEN_ADD.write() = Some(project_id);
                    open_project.call(project_id);
                    continue;
                }
                None => {}
            }
            if let Some(quick) = quick_add(&url) {
                *QUICK_ADD.write() = Some(quick);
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
                open_project.call(project_id);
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
    use super::{loggable, quick_add, widget_link, QuickAdd, WidgetLink, LINK_NAME_CHARS};

    fn form(name: Option<&str>, amount: Option<f64>) -> Option<QuickAdd> {
        Some(QuickAdd::Form { name: name.map(str::to_string), amount })
    }

    #[test]
    fn only_counted_add_and_scan_are_quick_adds() {
        assert_eq!(quick_add("counted://add"), form(None, None));
        assert_eq!(quick_add("counted://add/"), form(None, None));
        assert_eq!(quick_add("counted://add?from=shortcut"), form(None, None));
        assert_eq!(quick_add("counted://scan"), Some(QuickAdd::Scan));
        assert_eq!(quick_add("counted://scan/?name=x"), Some(QuickAdd::Scan));
        assert_eq!(quick_add("https://counted.fr/add"), None);
        assert_eq!(quick_add("counted://projects/add"), None);
        assert_eq!(quick_add("counted://address"), None);
        assert_eq!(quick_add("counted://scanner"), None);
    }

    #[test]
    fn a_quick_add_link_prefills_a_name_and_an_amount() {
        assert_eq!(quick_add("counted://add?name=Boulangerie&amount=4.20"), form(Some("Boulangerie"), Some(4.2)));
        assert_eq!(quick_add("counted://add?amount=12%2C50&name=Caf%C3%A9%20du%20coin"), form(Some("Café du coin"), Some(12.5)));
        assert_eq!(quick_add("counted://add/?name=%20%20Pain%20#frag"), form(Some("Pain"), None));
    }

    #[test]
    fn a_quick_add_link_drops_what_the_form_would_refuse() {
        assert_eq!(quick_add("counted://add?amount=-3"), form(None, None));
        assert_eq!(quick_add("counted://add?amount=abc"), form(None, None));
        assert_eq!(quick_add("counted://add?amount=NaN"), form(None, None));
        assert_eq!(quick_add(&format!("counted://add?amount=1{}", "0".repeat(40))), form(None, None));
        assert_eq!(quick_add("counted://add?name=%20%20&amount=%ZZ"), form(None, None));
        assert_eq!(quick_add("counted://add?name=%E2%80%AEevil"), form(None, None));
        assert_eq!(quick_add("counted://add?name=%FF"), form(None, None));
    }

    #[test]
    fn a_quick_add_name_is_capped() {
        let Some(QuickAdd::Form { name: Some(name), .. }) = quick_add(&format!("counted://add?name={}", "é".repeat(500))) else {
            panic!("no name")
        };
        assert_eq!(name.chars().count(), LINK_NAME_CHARS);
    }

    #[test]
    fn a_widget_link_picks_or_adds() {
        let id = uuid::Uuid::from_u128(7);
        assert_eq!(widget_link("counted://widget/42"), Some(WidgetLink::Pick(42)));
        assert_eq!(widget_link(&format!("counted://add/{id}")), Some(WidgetLink::Add(id)));
        assert_eq!(widget_link(&format!("counted://add/{id}/")), Some(WidgetLink::Add(id)));
        assert_eq!(widget_link("counted://add"), None);
        assert_eq!(widget_link("counted://widget/x"), None);
        assert_eq!(widget_link("counted://add/not-a-uuid"), None);
        assert_eq!(widget_link("https://counted.fr/widget/42"), None);
        assert_eq!(quick_add(&format!("counted://add/{id}")), None);
    }

    #[test]
    fn a_share_link_loses_its_key() {
        let key = "u9Xk3vQ2mNp7bRt5wYz8aCd1eFg4hJk6lMn0oPq2rSt";
        assert_eq!(
            loggable(&format!("https://counted.fr/projects/{}#{key}", uuid::Uuid::nil())),
            "https://counted.fr/projects/…"
        );
        assert!(!loggable(&format!("counted://projects/x#{key}")).contains(key));
    }

    #[test]
    fn a_widget_tap_logs_no_project_id() {
        let id = uuid::Uuid::from_u128(0x5eed);
        for url in [format!("counted://projects/{id}"), format!("counted://add/{id}"), format!("https://counted.fr/projects/{id}#k")] {
            let logged = loggable(&url);
            assert!(!logged.contains(&id.to_string()), "{logged}");
            assert!(logged.ends_with("/…"), "{logged}");
        }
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
