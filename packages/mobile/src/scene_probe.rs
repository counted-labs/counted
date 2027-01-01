//! Debug iOS builds only: what `mirror/.github/ios-scenes.mjs` reads off the page to check the scene
//! life cycle (docs/plans/ios-uiscene.md §3.3). Counted in `main.rs`'s event handler, which runs
//! from the first event, so a cold-start link that arrives before this mounts is still seen.

use dioxus::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

static OPENED: AtomicUsize = AtomicUsize::new(0);
static RESUMED: AtomicUsize = AtomicUsize::new(0);

pub fn count<T>(event: &dioxus::mobile::tao::event::Event<'_, T>) {
    use dioxus::mobile::tao::event::Event;
    match event {
        Event::Opened { urls } => _ = OPENED.fetch_add(urls.len(), Ordering::Relaxed),
        Event::Resumed => _ = RESUMED.fetch_add(1, Ordering::Relaxed),
        _ => {}
    }
}

#[component]
pub fn SceneProbe() -> Element {
    // A timer rather than the events themselves, so a missed re-render cannot pass for a missed event.
    let mut tick = use_signal(|| 0u32);
    use_future(move || async move {
        loop {
            ui::common::sleep(500).await;
            tick += 1;
        }
    });
    tick();
    let [ui_open_url, ui_active, ui_app_open_url] = dioxus::mobile::tao::platform::ios::scene_callback_counts();

    let mtm = objc2::MainThreadMarker::new();
    let key_window = mtm.and_then(crate::key_window).is_some();
    let scenes = mtm.map_or(0, |mtm| objc2_ui_kit::UIApplication::sharedApplication(mtm).connectedScenes().count());
    let insets = mtm.and_then(crate::key_window).map_or_else(String::new, |window| top_insets(&window));
    let opened = OPENED.load(Ordering::Relaxed);
    let resumed = RESUMED.load(Ordering::Relaxed);

    rsx! {
        div {
            id: "scene-probe",
            hidden: true,
            "data-opened": "{opened}",
            "data-resumed": "{resumed}",
            "data-key-window": "{key_window}",
            "data-scenes": "{scenes}",
            "data-ui-open-url-contexts": "{ui_open_url}",
            "data-ui-did-become-active": "{ui_active}",
            "data-ui-app-open-url": "{ui_app_open_url}",
            "data-top-insets": "{insets}",
        }
    }
}

/// `window/status bar/WKWebView` top insets in points (env(safe-area-inset-top) is the WKWebView's),
/// then which view the window hands a touch 58 pt down, 40 pt from the right edge (the welcome's Skip).
fn top_insets(window: &objc2_ui_kit::UIWindow) -> String {
    use objc2_ui_kit::UIView;

    fn find_web_view(view: &UIView) -> Option<objc2::rc::Retained<UIView>> {
        view.subviews().iter().find_map(|sub| {
            if matches!(&*sub.class().name().to_string_lossy(), "WKWebView" | "WryWebView") {
                Some(sub)
            } else {
                find_web_view(&sub)
            }
        })
    }

    let bar = window
        .windowScene()
        .and_then(|scene| scene.statusBarManager())
        .map_or(-1.0, |bar| bar.statusBarFrame().size.height);
    let web = find_web_view(window).map_or(-1.0, |web| web.safeAreaInsets().top);
    let mut point = window.bounds().origin;
    point.x = window.bounds().size.width - 40.0;
    point.y = 58.0;
    let hit = window
        .hitTest_withEvent(point, None)
        .map_or_else(|| "nothing".to_owned(), |view| view.class().name().to_string_lossy().into_owned());
    let windows = window.windowScene().map_or(0, |scene| scene.windows().count());
    format!("{:.0}/{bar:.0}/{web:.0}; top hit {hit} of {windows} windows", window.safeAreaInsets().top)
}
