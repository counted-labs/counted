//! What every dialog needs from the DOM and cannot say in markup: focus moves in on open, the page
//! behind becomes `inert` (Chromium does not prune it for `aria-modal`, so TalkBack swiped straight
//! into it), Escape anywhere clicks the dialog's own `.modal-backdrop` - the same dismissal as
//! Android Back in `navigation_sync.rs`, so a dialog without a backdrop stays open - and focus
//! returns to the opener on close. Live regions without controls are never made inert, so a toast
//! is still read; a banner with buttons is. While a dialog is on top, content the page mounts
//! beside it is made inert too, and content swapped in place under the focus hands it back to the
//! dialog. A dialog closing under another re-inerts the page for the one on top.
//! The iOS keyboard proxy (`data-keyboard-proxy`, `KEYBOARD_PROXY_SCRIPT` in the mobile crate) is
//! neither made inert nor robbed of the focus: it holds the keypad up until the amount field takes
//! over, which the web build never needs.
//!
//! Two twins kept in step by hand, as in `enter_next.rs`: the JS below for the native WebViews,
//! `web_dom::{enter_modal, leave_modal}` for the browser build, which must never eval.

use dioxus::prelude::*;

/// daisyUI fades the modal's `visibility` in over 0.3s and `focus()` on a still-hidden element is
/// silently dropped, so the first attempts fail by design.
const FOCUS_TRIES: usize = 20;
const FOCUS_RETRY_MS: u32 = 50;

#[cfg(any(target_os = "android", target_os = "ios"))]
const MODAL_JS: &str = r#"
if (!window._countedModals) {
  const open = [];
  const isLive = el => el.hasAttribute('aria-live') || ['alert', 'status'].includes(el.getAttribute('role'));
  const staysLive = el => isLive(el) && !el.querySelector('a[href], button, input, select, textarea, [tabindex]');
  const holdsDialog = el => el.matches('[aria-modal="true"]') || !!el.querySelector('[aria-modal="true"]');
  const inertOutside = (dialog, spareDialogs) => {
    const inerted = [];
    for (let el = dialog; el !== document.body && el.parentElement; el = el.parentElement) {
      for (const sibling of el.parentElement.children) {
        if (sibling !== el && !sibling.inert && !staysLive(sibling) && !(spareDialogs && holdsDialog(sibling)) && !sibling.hasAttribute('data-keyboard-proxy')) { sibling.inert = true; inerted.push(sibling); }
      }
    }
    return inerted;
  };
  document.addEventListener('keydown', e => {
    if (e.key !== 'Escape' || e.defaultPrevented) return;
    const dialog = open.length && document.getElementById(open[open.length - 1].id);
    const exit = open.length ? dialog && dialog.querySelector(':scope > .modal-backdrop') : document.querySelector('[data-back-exit]');
    if (exit) { e.preventDefault(); exit.click(); }
  });
  window._countedModals = {
    enter(id) {
      const dialog = document.getElementById(id);
      if (!dialog) return false;
      const proxied = !!document.activeElement && document.activeElement.hasAttribute('data-keyboard-proxy');
      if (!open.some(m => m.id === id)) {
        const inerted = inertOutside(dialog, false);
        const observer = new MutationObserver(() => {
          const top = open[open.length - 1];
          const current = document.getElementById(id);
          if (!top || top.id !== id || !current) return;
          top.inerted.push(...inertOutside(current, true));
          setTimeout(() => {
            const active = document.activeElement;
            const stillTop = open.length && open[open.length - 1].id === id;
            if (stillTop && current.isConnected && (!active || active === document.body)) current.focus({ preventScroll: true });
          }, 0);
        });
        observer.observe(document.body, { childList: true, subtree: true });
        open.push({ id, opener: proxied ? null : document.activeElement, inerted, observer });
      }
      if (proxied) return true;
      if (!dialog.contains(document.activeElement)) dialog.focus({ preventScroll: true });
      return dialog.contains(document.activeElement);
    },
    leave(id) {
      const i = open.map(m => m.id).lastIndexOf(id);
      if (i < 0) return;
      const wasTop = i === open.length - 1;
      const [m] = open.splice(i, 1);
      m.observer.disconnect();
      m.inerted.forEach(el => { el.inert = false; });
      const top = open[open.length - 1];
      const topDialog = top && document.getElementById(top.id);
      if (topDialog) top.inerted.push(...inertOutside(topDialog, false));
      if (wasTop && m.opener && m.opener.isConnected) m.opener.focus({ preventScroll: true });
    },
  };
}
"#;

async fn enter_modal(id: &'static str) -> bool {
    #[cfg(target_arch = "wasm32")]
    return crate::common::web_dom::enter_modal(id);
    #[cfg(any(target_os = "android", target_os = "ios"))]
    return document::eval(&format!(
        "{MODAL_JS} return window._countedModals.enter({});",
        serde_json::to_string(id).unwrap_or_default()
    ))
    .join::<bool>()
    .await
    .unwrap_or(true);
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    {
        let _ = id;
        true
    }
}

fn leave_modal(id: &'static str) {
    #[cfg(target_arch = "wasm32")]
    crate::common::web_dom::leave_modal(id);
    #[cfg(any(target_os = "android", target_os = "ios"))]
    document::eval(&format!(
        "{MODAL_JS} window._countedModals.leave({});",
        serde_json::to_string(id).unwrap_or_default()
    ));
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    let _ = id;
}

/// Escape clicks the page's `data-back-exit` button when no dialog is open.
pub fn use_escape_exit() {
    use_effect(|| {
        #[cfg(target_arch = "wasm32")]
        crate::common::web_dom::listen_for_escape();
        #[cfg(any(target_os = "android", target_os = "ios"))]
        document::eval(MODAL_JS);
    });
}

/// For the element carrying `role="dialog"`, which needs this `id` and `tabindex: "-1"`.
pub fn use_modal_focus(dialog_id: &'static str) {
    use_effect(move || {
        spawn(async move {
            for _ in 0..FOCUS_TRIES {
                if enter_modal(dialog_id).await {
                    return;
                }
                crate::common::sleep(FOCUS_RETRY_MS).await;
            }
        });
    });
    use_drop(move || leave_modal(dialog_id));
}
