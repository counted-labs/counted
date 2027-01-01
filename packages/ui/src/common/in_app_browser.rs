use dioxus::prelude::*;
use uuid::Uuid;

use crate::common::{copy_text, share_link_for, Flash};
use crate::tid;

/// What the browser inside another app adds to its user agent.
#[cfg(any(target_arch = "wasm32", test))]
const APPS: [&str; 13] = [
    "fban/", "fbav/", "fb_iab", "instagram", "messenger", " line/", "micromessenger", "snapchat", "musical_ly", "bytedancewebview", "tiktok", "linkedinapp",
    "pinterest/",
];

#[cfg(any(target_arch = "wasm32", test))]
fn is_in_app(user_agent: &str) -> bool {
    let ua = user_agent.to_lowercase();
    APPS.iter().any(|app| ua.contains(app))
}

fn in_app_browser() -> bool {
    #[cfg(target_arch = "wasm32")]
    return web_sys::window().and_then(|w| w.navigator().user_agent().ok()).is_some_and(|ua| is_in_app(&ua));
    #[cfg(not(target_arch = "wasm32"))]
    return false;
}

/// "Open in browser" from another app's own browser takes the address, and the key has left it on
/// purpose (docs/e2ee.md): the project would open locked. The whole link is offered instead.
#[component]
pub fn InAppBrowserNotice(project_id: Uuid, encryption_key: [u8; 32]) -> Element {
    let mut flash = use_context::<Signal<Option<Flash>>>();
    let mut shown = use_signal(|| false);
    use_effect(move || shown.set(in_app_browser()));
    if !shown() {
        return rsx! {};
    }
    rsx! {
        div { id: "in-app-browser", class: "alert alert-info alert-soft text-sm flex flex-wrap justify-between gap-2",
            span { {tid!("in-app-browser")} }
            button {
                id: "in-app-browser-copy",
                r#type: "button",
                class: "btn btn-sm btn-primary shrink-0",
                onclick: move |_| {
                    let url = share_link_for(project_id, &encryption_key);
                    async move {
                        if copy_text(&url).await {
                            flash.set(Some(Flash::ok(tid!("link-copied"))));
                            shown.set(false);
                        } else {
                            flash.set(Some(Flash::err(tid!("copy-link-failed"))));
                        }
                    }
                },
                {tid!("copy-link")}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn another_apps_browser_is_told_from_a_real_one() {
        for ua in [
            "Mozilla/5.0 (iPhone; CPU iPhone OS 18_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/22B83 Instagram 360.0.0.30.109 (iPhone16,2; iOS 18_1; fr_FR)",
            "Mozilla/5.0 (Linux; Android 14; Pixel 8; wv) AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/140.0.0.0 Mobile Safari/537.36 [FB_IAB/Orca-Android;FBAV/480.0.0.0;]",
            "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148 Safari Line/14.0.0",
        ] {
            assert!(is_in_app(ua), "{ua}");
        }
        for ua in [
            "Mozilla/5.0 (iPhone; CPU iPhone OS 18_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Mobile/15E148 Safari/604.1",
            "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Mobile Safari/537.36",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:145.0) Gecko/20100101 Firefox/145.0",
        ] {
            assert!(!is_in_app(ua), "{ua}");
        }
    }
}
