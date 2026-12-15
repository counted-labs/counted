//! The empty home's first choice and the group offer once the personal project exists
//! (docs/plans/onboarding-ux.md, changes 2, 3 and 9).

use dioxus::prelude::*;

use crate::common::{haptic, Haptic, Mascot, MascotPose, MascotTrio};
use crate::icons::UsersIcon;
use crate::tid;

const TILE: &str = "relative overflow-hidden flex flex-col items-center justify-end gap-3 min-h-[15.75rem] rounded-[24px] p-[18px] text-center row-press";
const TILE_LABEL: &str = "relative font-display font-bold text-lg leading-tight text-balance";

/// "Par quoi commencer ?" and its two answers: share with friends, or track my spending.
#[component]
pub fn OnboardingChoice(on_share: EventHandler<()>, on_track: EventHandler<()>) -> Element {
    rsx! {
        div { id: "onboarding-choice", class: "flex flex-col gap-5 pt-12",
            h2 { class: "font-display font-bold text-[1.375rem] text-center", {tid!("onboarding-question")} }
            div { class: "grid grid-cols-2 gap-3",
                button {
                    id: "onboarding-share",
                    r#type: "button",
                    class: "{TILE} bg-gradient-brand text-primary-content shadow-soft",
                    onclick: move |_| {
                        haptic(Haptic::Light);
                        on_share.call(());
                    },
                    span { class: "absolute -right-12 -top-16 size-[9.375rem] rounded-full bg-white/12", aria_hidden: "true" }
                    MascotTrio { class: "relative w-[calc(100%+1rem)] -mx-2 h-auto" }
                    span { class: TILE_LABEL, {tid!("onboarding-share")} }
                }
                button {
                    id: "onboarding-track",
                    r#type: "button",
                    class: "{TILE} bg-secondary text-secondary-content",
                    onclick: move |_| {
                        haptic(Haptic::Light);
                        on_track.call(());
                    },
                    span { class: "absolute inset-0 bg-[radial-gradient(circle_at_100%_0,rgba(255,255,255,.75),transparent_55%)]", aria_hidden: "true" }
                    span { class: "relative", Mascot { pose: MascotPose::Saving, size: 104 } }
                    span { class: TILE_LABEL, {tid!("onboarding-track")} }
                }
            }
        }
    }
}

/// The group offer under the personal card while there is no group: one row, the whole row taps.
#[component]
pub fn GroupCreateRow(on_create: EventHandler<()>) -> Element {
    rsx! {
        button {
            id: "group-create-row",
            r#type: "button",
            class: "flex items-center gap-3 rounded-[20px] bg-base-100 shadow-soft px-4 py-3.5 text-start row-press",
            onclick: move |_| {
                haptic(Haptic::Light);
                on_create.call(());
            },
            span { class: "size-10 shrink-0 rounded-xl bg-primary text-primary-content flex items-center justify-center",
                UsersIcon {}
            }
            span { class: "flex-1 min-w-0 font-semibold", {tid!("onboarding-share")} }
            span { class: "btn btn-sm btn-primary rounded-full pointer-events-none", aria_hidden: "true", {tid!("create")} }
        }
    }
}
