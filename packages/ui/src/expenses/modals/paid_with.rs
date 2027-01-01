use dioxus::prelude::*;

use crate::common::{haptic, Haptic};
use crate::expenses::helpers::wallets::Wallet;
use crate::expenses::project_actions_sheet::MenuSheet;
use crate::icons::{CheckIcon, RightArrowIcon, ICON_INLINE};
use crate::tid;

#[derive(Clone, PartialEq)]
pub struct WalletSlot {
    pub value: Signal<Option<String>>,
    /// The live wallets; the row shows from two on.
    pub wallets: Vec<Wallet>,
}

/// F3: "Payé avec", a row like the repeat row, and its picker.
#[component]
pub fn PaidWithRow(slot: WalletSlot) -> Element {
    let mut value = slot.value;
    let mut open = use_signal(|| false);
    let current = value().and_then(|id| slot.wallets.iter().find(|w| w.id == id).cloned());
    let label = current.as_ref().map(|w| w.name.clone()).unwrap_or_else(|| tid!("wallets-unspecified"));
    let mut choices: Vec<(Option<String>, &'static str, String)> = slot.wallets.iter().map(|w| (Some(w.id.clone()), w.emoji(), w.name.clone())).collect();
    choices.push((None, "·", tid!("wallets-unspecified")));
    rsx! {
        button {
            id: "paid-with-row",
            r#type: "button",
            class: "flex items-center gap-3 px-5 py-2 border-b border-base-200 text-left w-full hover:bg-base-200/50 row-press",
            aria_haspopup: "dialog",
            onclick: move |_| {
                haptic(Haptic::Light);
                open.set(true);
            },
            span { class: "shrink-0 w-8 h-8 rounded-full bg-base-200 flex items-center justify-center text-lg", aria_hidden: "true",
                {current.as_ref().map(|w| w.emoji()).unwrap_or("·")}
            }
            span { class: "sr-only", {tid!("wallet-paid-with")} }
            span { class: if current.is_some() { "flex-1 min-w-0 text-sm font-semibold truncate" } else { "flex-1 min-w-0 text-sm text-base-content/70 truncate" }, dir: "auto", "{label}" }
            RightArrowIcon { size: ICON_INLINE }
        }
        if open() {
            MenuSheet { id: "paid-with-sheet", title: tid!("wallet-paid-with"), on_close: move |_| open.set(false),
                div { class: "bg-base-200 rounded-box overflow-hidden divide-y divide-base-300",
                    for (id, emoji, name) in choices {
                        button {
                            key: "{name}{id:?}",
                            r#type: "button",
                            class: "paid-with-choice flex items-center gap-3 w-full min-h-11 px-4 py-2.5 text-left row-press",
                            aria_pressed: if value() == id { "true" } else { "false" },
                            onclick: {
                                let id = id.clone();
                                move |_| {
                                    haptic(Haptic::Selection);
                                    value.set(id.clone());
                                    open.set(false);
                                }
                            },
                            span { class: "w-7 text-center text-xl shrink-0", aria_hidden: "true", "{emoji}" }
                            span { class: "flex-1 min-w-0 truncate", dir: "auto", "{name}" }
                            if value() == id {
                                span { class: "text-primary", CheckIcon { size: ICON_INLINE } }
                            }
                        }
                    }
                }
            }
        }
    }
}
