//! The project page when it has no data to show: no key, no cache, or nothing loaded yet.

use dioxus::prelude::*;
use crate::tid;

use crate::common::{Mascot, MascotPose};

/// The share link was opened without its `#fragment` and this device never stored the key.
///
/// `on_unlock` is optional so the screen stays usable where there is nothing to open - the caller
/// owns the modal, this component only says when it should appear.
#[derive(PartialEq, Props, Clone)]
pub struct MissingKeyScreenProps {
    #[props(default)]
    pub on_unlock: Option<EventHandler<()>>,
}

#[component]
pub fn MissingKeyScreen(props: MissingKeyScreenProps) -> Element {
    rsx! {
        div { class: "flex flex-col items-center gap-3 py-8 text-center",
            Mascot { pose: MascotPose::Locked }
            p { class: "font-semibold", {tid!("missing-encryption-key-title")} }
            p { class: "text-sm text-base-content/70",
                {tid!("missing-encryption-key-hint")}
            }
            if let Some(on_unlock) = props.on_unlock {
                button {
                    id: "unlock-project-btn",
                    r#type: "button",
                    class: "btn btn-primary btn-sm",
                    onclick: move |_| on_unlock.call(()),
                    {tid!("project-unlock")}
                }
            }
        }
    }
}

/// Offline on a project this device has never loaded - nothing cached to fall back to.
#[component]
pub fn NoLocalDataScreen() -> Element {
    rsx! {
        div { class: "flex flex-col items-center gap-4 py-12 text-base-content/70",
            Mascot { pose: MascotPose::Offline }
            p { class: "font-semibold", {tid!("projects-no-local-data")} }
            p { class: "text-sm text-center",
                {tid!("project-no-local-data-hint")}
            }
        }
    }
}

#[derive(PartialEq, Props, Clone)]
pub struct SpinnerProps {
    #[props(default = "py-4".to_string())]
    pub padding_class: String,
}

#[component]
pub fn Spinner(props: SpinnerProps) -> Element {
    rsx! {
        div { class: "flex justify-center {props.padding_class}",
            span { class: "loading loading-spinner loading-md", role: "status", aria_label: tid!("loading") }
        }
    }
}

#[component]
pub fn ExpensesSkeleton() -> Element {
    rsx! {
        div { class: "flex flex-col gap-2",
            div { class: "flex justify-end", aria_hidden: "true",
                div { class: "skeleton h-8 w-8 rounded-full" }
            }
            ExpenseRowsSkeleton {}
        }
    }
}

/// A group's first open: its members, totals, tabs and chips drawn from the same boxes the page
/// uses, so the rows stay where they will be once the data lands.
#[component]
pub fn ProjectSkeleton() -> Element {
    rsx! {
        div { class: "flex items-center", aria_hidden: "true",
            div { class: "flex-1" }
            div { class: "skeleton h-10 w-28 rounded-full" }
            div { class: "flex-1 flex justify-end pl-3",
                div { class: "skeleton size-11 rounded-full" }
            }
        }
        div { class: "stats bg-base-100 shadow-soft w-full flex-shrink-0", style: "grid-template-columns: 1fr 1fr;", aria_hidden: "true",
            for _ in 0..2u8 {
                div { class: "stat",
                    div { class: "stat-title text-xs", span { class: "skeleton block h-4 w-16" } }
                    div { class: "stat-value text-xl font-display", span { class: "skeleton block h-7 w-20" } }
                    div { class: "stat-desc", span { class: "skeleton block h-4 w-8" } }
                }
            }
        }
        div { class: "tabs tabs-box bg-base-300 shadow-none grid", aria_hidden: "true",
            span { class: "tab invisible" }
        }
        div { class: "flex flex-col gap-4", aria_hidden: "true",
            div { class: "flex items-start gap-2 pb-1",
                div { class: "skeleton size-8 shrink-0" }
                for width in ["w-16", "w-28", "w-24"] {
                    div { class: "skeleton h-8 {width} rounded-full shrink-0" }
                }
            }
            div { class: "flex flex-col",
                h2 { class: "list-header", span { class: "skeleton block h-4 w-24" } }
                ExpenseRowsSkeleton {}
            }
        }
    }
}

#[component]
pub fn ExpenseRowsSkeleton() -> Element {
    rsx! {
        div { id: "expense-rows-skeleton", class: "list-group", style: "--separator-inset: 4rem", aria_hidden: "true",
            for _ in 0..5u8 {
                div { class: "flex items-center gap-3 p-3",
                    div { class: "skeleton h-10 w-10 rounded-full shrink-0" }
                    div { class: "flex-1 flex flex-col gap-2",
                        div { class: "skeleton h-4 w-3/4" }
                        div { class: "skeleton h-3 w-1/2" }
                    }
                    div { class: "skeleton h-4 w-16 shrink-0" }
                }
            }
        }
    }
}
