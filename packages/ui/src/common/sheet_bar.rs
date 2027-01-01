use dioxus::prelude::*;

use crate::icons::{BackArrowIcon, CloseIcon, ICON_HEADER};
use crate::tid;

pub const SHEET_TITLE: &str = "flex-1 min-w-0 break-words font-bold text-lg font-display sheet-bar-title";

/// The top bar of every sheet (docs/plans/sheet-consistency.md): close leading, the title or a
/// control after it. A sheet's confirm lives in its `SheetFooter`, never here. One markup for every
/// platform; `native-feel.css` draws the close per platform: an xmark on iOS 26, Android and the
/// web, its name as text on iOS 16-18 ("Cancel" on a task sheet, `task`, else "Close"). With no
/// `on_close` the sheet cannot be dismissed and the bar holds the title alone. Under large text the
/// title takes a line of its own below the close; the spacer, which centres it, has no height then.
///
/// A sheet on a later step passes `on_back`: the leading control becomes a back arrow, and Android
/// back takes that step back (`data-sheet-back`, read by `navigation_sync`).
#[component]
pub fn SheetBar(
    #[props(default)] close_id: String,
    #[props(default)] on_close: Option<EventHandler<()>>,
    #[props(default)] on_back: Option<EventHandler<()>>,
    #[props(default)] task: bool,
    children: Element,
) -> Element {
    let leading = on_close.is_some() || on_back.is_some();
    rsx! {
        div { class: if leading { "sheet-bar flex flex-wrap items-center gap-x-2 px-4 pt-3 pb-2 flex-shrink-0" } else { "sheet-bar flex items-center gap-2 px-5 pt-3 pb-2 flex-shrink-0" },
            if let Some(on_back) = on_back {
                button {
                    id: if !close_id.is_empty() { format!("{close_id}-back") },
                    r#type: "button",
                    "data-sheet-back": "true",
                    class: "sheet-bar-close btn btn-circle size-11 min-h-11 border-0 bg-base-200 text-base-content/80 shrink-0",
                    aria_label: tid!("back"),
                    onclick: move |_| on_back.call(()),
                    span { class: "sheet-bar-icon", aria_hidden: "true", BackArrowIcon { size: ICON_HEADER } }
                    span { class: "sheet-bar-text", {tid!("back")} }
                }
            } else if let Some(on_close) = on_close {
                button {
                    id: if !close_id.is_empty() { close_id.clone() },
                    r#type: "button",
                    class: "sheet-bar-close btn btn-circle size-11 min-h-11 border-0 bg-base-200 text-base-content/80 shrink-0",
                    onclick: move |_| on_close.call(()),
                    span { class: "sheet-bar-icon", aria_hidden: "true", CloseIcon { size: ICON_HEADER } }
                    span { class: "sheet-bar-text", if task { {tid!("cancel")} } else { {tid!("close")} } }
                }
            }
            div { class: "flex-1 basis-28 min-w-0 flex items-center gap-2", {children} }
            if leading {
                span { class: "sheet-bar-spacer w-11 h-0 shrink-0", aria_hidden: "true" }
            }
        }
    }
}
