use dioxus::prelude::*;

use crate::tid;

const SCREEN: &str = "position: fixed; inset: 0; z-index: 1000; overflow-y: auto; background: var(--color-base-200, #F4F8F6)";
const CONTENT: &str =
    "min-height: 100%; box-sizing: border-box; padding: 1.5rem; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 1rem; text-align: center";

/// Served hidden with every page, in its language. `boot.js` alone shows it: when the program does
/// not load or stops, nothing in Rust can. Styled inline, for a browser that reads no `@layer`.
#[component]
pub fn BootFault() -> Element {
    rsx! {
        div { id: "boot-fault", role: "alert", hidden: true, style: SCREEN,
            div { style: CONTENT,
                p { id: "boot-fault-stopped", class: "text-xl font-bold font-display", {tid!("app-fault-title")} }
                p { id: "boot-fault-old", class: "text-xl font-bold font-display", hidden: true, {tid!("boot-old-title")} }
                button { id: "boot-fault-reload", r#type: "button", class: "btn btn-primary", {tid!("app-fault-reload")} }
                button { id: "boot-fault-continue", r#type: "button", class: "btn btn-ghost", hidden: true, {tid!("boot-old-continue")} }
            }
        }
    }
}

/// Android draws the app with a component of its own, updated from the store: one that reads no
/// `@layer` shows raw HTML. Styled inline for that reason.
#[cfg(not(target_arch = "wasm32"))]
#[component]
pub fn OldEngine() -> Element {
    let mut old = use_signal(|| false);
    use_effect(move || {
        spawn(async move {
            let missing = document::eval("return !window.CSSLayerBlockRule;").await;
            old.set(missing.is_ok_and(|m| m.as_bool() == Some(true)));
        });
    });
    if !old() {
        return rsx! {};
    }
    rsx! {
        div { id: "engine-old", role: "alert", style: SCREEN,
            div { style: CONTENT,
                p { style: "font-size: 1.25rem; font-weight: 700", {tid!("engine-old-title")} }
                button {
                    id: "engine-old-continue",
                    r#type: "button",
                    style: "min-height: 3rem; padding: 0 1.25rem; font-size: 1rem",
                    onclick: move |_| old.set(false),
                    {tid!("boot-old-continue")}
                }
            }
        }
    }
}

/// A render that panicked on a phone: Dioxus catches it and would show its English text, alone.
#[component]
pub fn AppFault(children: Element) -> Element {
    rsx! {
        ErrorBoundary {
            handle_error: |errors: ErrorContext| rsx! {
                div { id: "app-fault", role: "alert", style: SCREEN,
                    div { style: CONTENT,
                        p { class: "text-xl font-bold font-display", {tid!("app-fault-title")} }
                        button {
                            id: "app-fault-retry",
                            r#type: "button",
                            class: "btn btn-primary",
                            onclick: move |_| errors.clear_errors(),
                            {tid!("store-retry")}
                        }
                    }
                }
            },
            {children}
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::common::test_dom::{click, listener_ids, texts};

    const PAGE: &str = "the page";

    thread_local! {
        static BROKEN: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    }

    #[component]
    fn Page() -> Element {
        if BROKEN.get() {
            panic!("a render bug");
        }
        rsx! { "{PAGE}" }
    }

    #[component]
    fn Harness() -> Element {
        crate::i18n::use_test_i18n();
        rsx! { AppFault { Page {} } }
    }

    #[test]
    fn a_render_that_panics_offers_to_try_again() {
        let mut dom = VirtualDom::new(Harness);
        dom.rebuild_to_vec();
        let shown = dom.render_immediate_to_vec();
        assert!(texts(&shown).iter().any(|t| t == "Counted stopped responding"), "{:?}", texts(&shown));
        let [retry] = listener_ids(&shown, "click")[..] else { panic!("one button") };
        BROKEN.set(false);
        dom.runtime().handle_event("click", click(), retry);
        let back = dom.render_immediate_to_vec();
        assert!(texts(&back).iter().any(|t| t == PAGE), "{:?}", back.edits);
    }
}
