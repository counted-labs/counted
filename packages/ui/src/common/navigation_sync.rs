use dioxus::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(any(target_os = "android", target_os = "ios"))]
use crate::route::Route;

static ROUTE_ARMED: AtomicBool = AtomicBool::new(false);
static SHEET_OPEN: AtomicBool = AtomicBool::new(false);

/// Whether a back has anything to do: a route to go back to, or (on iOS, where `_syncBack` reports
/// it) a sheet to close. The iOS VoiceOver escape answers UIKit with it synchronously, before the
/// back it asks the page for has run (packages/mobile/src/main.rs).
pub fn back_armed() -> bool {
    ROUTE_ARMED.load(Ordering::Relaxed) || SHEET_OPEN.load(Ordering::Relaxed)
}

/// Brings the Android hardware back button and the iOS edge swipe (the JS strip in
/// `page_transition.rs`) to the Dioxus router, which runs on `MemoryHistory` and never touches
/// `window.history` on its own.
///
/// A back has something to do while the router can go back, the page is not the home page, or a
/// sheet is open: `_syncBack` settles that as `window._dioxusBackArmed`. `can_go_back()` is the
/// router's own answer, so it cannot drift. At depth 0 off the home page the press navigates home
/// instead of exiting, which is what a dock tab reached by `replace` (or a cold-started deep link)
/// should do.
///
/// An open sheet (any `.modal.modal-open`) arms it too, and the press closes the topmost sheet
/// instead of navigating: it clicks that sheet's own `.modal-backdrop`, so the sheet closes exactly
/// as a tap outside it does, unsaved-changes prompt included. A sheet on a later step marks its
/// back arrow `data-sheet-back` (`SheetBar`'s `on_back`), and the press takes that step back
/// instead. With no sheet open, a mode that takes over the page (a selection of expenses) is left
/// the same way, by its button marked `data-back-exit`. The shared observer
/// (`window._countedObserve`) re-evaluates whenever the DOM changes, because sheets open and close
/// without any route change.
///
/// **Android** has no history entry. The armed state is reported to `MainActivity`
/// (`CountedBack.setArmed`), whose `OnBackPressedCallback` is enabled only while armed, so at the
/// root the system plays its back-to-home preview and finishes the Activity. A press calls
/// `window._countedBack()`, which closes the sheet or sends `back` to the router. It used to travel
/// through a spare `window.history` entry and `WebView.goBack()`: WebView skips an entry pushed
/// without a user gesture, and the entry pushed again after a press is one, so a second press with
/// no touch in between found nothing to go back to and was dropped (`back-button.spec.ts`,
/// 2026-12-03). A press that lands while the previous one is still on its way to the router is one
/// more `back` behind it; on the home page it does nothing. A press during a page transition
/// (`html[data-nav-busy]`) is held and sent when the transition ends (`_countedBackFlush`, called by
/// `page_transition.rs`): dropped, it left the page in place, and a second press 100 ms behind the
/// first always landed in the first one's transition (2026-12-09, backlog 16.28).
///
/// **iOS** keeps **one** spare `window.history` entry while armed, and none otherwise: the strip's
/// committed swipe and the VoiceOver escape call `history.back()` from the page, which nothing
/// skips, and its `popstate` lands in the listener below. Mirroring the router's depth
/// entry-for-entry is not possible: `replace` - what the dock's tabs use - and a `push` of the route
/// already showing both leave `MemoryHistory` untouched, so a `pushState` per route change drifted
/// deeper than the router. WebKit's own swipe (`allowsBackForwardNavigationGestures`) stays off.
///
/// The `history.back()` that disarms is a traversal, and it lands after any script that runs
/// before it. A sheet closing as a route opens (creating a project) disarmed and re-armed at once,
/// the push landed first, and the traversal then stepped back past it: armed on paper, nothing to
/// go back to. So nothing re-arms while that back is in flight; its own `popstate` runs `_syncBack`
/// again. Every `_syncBack` tells the strip (`_countedEdgeSync`) whether a back is armed and no
/// sheet is open, the only time it shows, and sends `sheet-open` / `sheet-closed` when the top
/// sheet comes or goes, for [`back_armed`].
#[cfg(any(target_os = "android", target_os = "ios"))]
#[component]
pub fn NavigationSync() -> Element {
    let nav = navigator();
    // Subscribes the component to the router, so the body re-runs on every navigation.
    let route = use_route::<Route>();

    let armed = nav.can_go_back() || !matches!(route, Route::ProjectsPage {});
    ROUTE_ARMED.store(armed, Ordering::Relaxed);

    // Idempotent: `_syncBack` only acts when the wanted state differs from the current one.
    // Before the listener below is installed it does not exist yet, and the install calls it once.
    document::eval(if armed {
        "window._routeArmed = true; if (window._syncBack) { window._syncBack(); }"
    } else {
        "window._routeArmed = false; if (window._syncBack) { window._syncBack(); }"
    });

    // Installed during the first render, not from an effect: effects wait for the first edits to
    // land, a second or more into a cold start, and until the script has reported once
    // `MainActivity` leaves back to the system, which closes the app.
    use_hook(move || {
        let mut js = document::eval(
                "if (!window.dioxusPopstateRegistered) { \
                    window.dioxusPopstateRegistered = true; \
                    const topSheet = function() { \
                        const open = document.querySelectorAll('.modal.modal-open'); \
                        return open.length ? open[open.length - 1] : null; \
                    }; \
                    const exit = function() { return document.querySelector('[data-back-exit]'); }; \
                    const setArmed = function(armed) { window._dioxusBackArmed = armed; }; \
                    const report = function() { \
                        const armed = !!window._dioxusBackArmed; \
                        if (window._nativeBackArmed === armed) { return; } \
                        window._nativeBackArmed = armed; \
                        if (window.CountedBack) { window.CountedBack.setArmed(armed); } \
                    }; \
                    const ios = document.documentElement.dataset.plat === 'ios'; \
                    const sync = function() { \
                        const sheetOpen = !!topSheet(); \
                        if (window._countedEdgeSync) { window._countedEdgeSync(); } \
                        if (ios && sheetOpen !== !!window._countedSheetOpen) { \
                            window._countedSheetOpen = sheetOpen; \
                            dioxus.send(sheetOpen ? 'sheet-open' : 'sheet-closed'); \
                        } \
                        const want = !!window._routeArmed || sheetOpen || !!exit(); \
                        if (!ios) { setArmed(want); return; } \
                        if (window._dioxusSyntheticBack) { return; } \
                        if (want && !window._dioxusBackArmed) { \
                            window.history.pushState({}, '', window.location.href); \
                            setArmed(true); \
                        } else if (!want && window._dioxusBackArmed) { \
                            setArmed(false); \
                            window._dioxusSyntheticBack = true; \
                            window.history.back(); \
                        } \
                    }; \
                    const back = function() { \
                        const sheet = topSheet(); \
                        const step = sheet && Array.from(sheet.querySelectorAll('[data-sheet-back]')) \
                            .find(function(b) { return b.closest('.modal') === sheet; }); \
                        if (step) { step.click(); window._syncBack(); return; } \
                        const backdrop = sheet && Array.from(sheet.querySelectorAll('.modal-backdrop')) \
                            .find(function(b) { return b.closest('.modal') === sheet; }); \
                        if (backdrop) { backdrop.click(); window._syncBack(); return; } \
                        if (!sheet && exit()) { exit().click(); window._syncBack(); return; } \
                        if (document.documentElement.hasAttribute('data-nav-busy')) { \
                            window._countedBackHeld = (window._countedBackHeld || 0) + 1; \
                            return; \
                        } \
                        dioxus.send('back'); \
                    }; \
                    window._countedBackFlush = function() { \
                        if (!window._countedBackHeld) { return; } \
                        window._countedBackHeld--; \
                        back(); \
                    }; \
                    window._syncBack = function() { sync(); report(); }; \
                    window._countedBack = function() { \
                        try { back(); } catch (e) { console.error(e); } \
                        return true; \
                    }; \
                    window._countedObserve(function() { window._syncBack(); }); \
                    window.addEventListener('popstate', function() { \
                        if (window._dioxusSyntheticBack) { \
                            window._dioxusSyntheticBack = false; \
                            window._syncBack(); \
                            return; \
                        } \
                        setArmed(false); \
                        back(); \
                    }); \
                    window._syncBack(); \
                }",
        );
        spawn(async move {
            loop {
                match js.recv::<String>().await.as_deref() {
                    Ok("sheet-open") => SHEET_OPEN.store(true, Ordering::Relaxed),
                    Ok("sheet-closed") => SHEET_OPEN.store(false, Ordering::Relaxed),
                    Ok(_) => {
                        if nav.can_go_back() {
                            nav.go_back();
                        } else if !matches!(router().current::<Route>(), Route::ProjectsPage {}) {
                            let _ = nav.replace(Route::ProjectsPage {});
                        }
                    }
                    Err(_) => break,
                }
            }
        });
    });

    rsx! {}
}

/// No-op stub for web and desktop - browser manages history natively.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[component]
pub fn NavigationSync() -> Element {
    rsx! {}
}
