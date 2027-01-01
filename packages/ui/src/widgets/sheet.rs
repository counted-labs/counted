use dioxus::prelude::*;
use uuid::Uuid;

use crate::common::{haptic, Haptic, ProjectTile, SheetBar, SheetFooter, SHEET_TITLE};
use crate::icons::WalletIcon;
use crate::tid;

#[derive(Clone, Debug, PartialEq)]
pub struct PickRow {
    pub project_id: Uuid,
    pub name: String,
    pub emoji: Option<String>,
    pub personal: bool,
    /// "On vous doit · 48,20 €", "Décembre · 860,40 €".
    pub detail: String,
}

/// Which project a placed widget shows (canvas "Android · choisir le projet"), opened by
/// `counted://widget/<id>` from the widget itself.
#[component]
pub fn WidgetSheet(rows: Vec<PickRow>, selected: Option<Uuid>, hide: bool, on_save: EventHandler<(Uuid, bool)>, on_close: EventHandler<()>) -> Element {
    crate::common::use_modal_focus("widget-sheet");
    let mut picked = use_signal(|| selected.or_else(|| rows.first().map(|r| r.project_id)));
    let mut hidden = use_signal(|| hide);
    rsx! {
        div {
            id: "widget-sheet",
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "widget-sheet-title",
            tabindex: "-1",
            div { class: "modal-box max-w-md p-0 flex flex-col",
                SheetBar { close_id: "widget-sheet-close", task: true, on_close,
                    h2 { id: "widget-sheet-title", class: SHEET_TITLE, {tid!("widget-sheet-title")} }
                }
                div { class: "flex-1 overflow-y-auto flex flex-col gap-4 px-5 pt-1 pb-4",
                    if rows.is_empty() {
                        p { id: "widget-sheet-empty", class: "text-sm text-base-content/70", {tid!("widget-list-empty")} }
                    }
                    fieldset { class: "list-group min-w-0", aria_label: tid!("widget-sheet-title"),
                        for row in rows.clone() {
                            label {
                                key: "{row.project_id}",
                                class: "list-row flex items-center gap-3 min-h-14 px-3 cursor-pointer has-[:focus-visible]:ring-2 has-[:focus-visible]:ring-primary",
                                input {
                                    id: "widget-pick-{row.project_id}",
                                    r#type: "radio",
                                    class: "sr-only",
                                    name: "widget-project",
                                    checked: picked() == Some(row.project_id),
                                    onchange: move |_| {
                                        haptic(Haptic::Light);
                                        picked.set(Some(row.project_id));
                                    },
                                }
                                if row.personal {
                                    span { class: "size-10 shrink-0 rounded-xl bg-primary/10 text-primary flex items-center justify-center", WalletIcon {} }
                                } else {
                                    ProjectTile { name: row.name.clone(), id: row.project_id, emoji: row.emoji.clone() }
                                }
                                span { class: "flex-1 min-w-0 flex flex-col",
                                    span { class: "flex items-center gap-2 min-w-0",
                                        span { class: "font-semibold truncate", "{row.name}" }
                                        if row.personal {
                                            span { class: "badge badge-sm badge-soft badge-success shrink-0 font-semibold", {tid!("personal-badge")} }
                                        }
                                    }
                                    span { class: "text-xs text-base-content/70 break-words", "{row.detail}" }
                                }
                                span {
                                    class: if picked() == Some(row.project_id) { "size-5 shrink-0 rounded-full border-[6px] border-primary bg-base-100" } else { "size-5 shrink-0 rounded-full border-[1.5px] border-base-content/60 bg-base-100" },
                                    aria_hidden: "true",
                                }
                            }
                        }
                    }
                    label { class: "flex items-center gap-3 min-h-11 cursor-pointer", r#for: "widget-hide",
                        span { class: "flex-1 min-w-0", {tid!("widget-hide-amounts")} }
                        input {
                            id: "widget-hide",
                            r#type: "checkbox",
                            role: "switch",
                            class: "toggle toggle-primary",
                            checked: hidden(),
                            onchange: move |e| {
                                haptic(Haptic::Toggle(e.checked()));
                                hidden.set(e.checked());
                            },
                        }
                    }
                }
                SheetFooter { on_cancel: on_close,
                    button {
                        id: "widget-sheet-save",
                        r#type: "button",
                        class: "btn btn-primary",
                        disabled: picked().is_none(),
                        onclick: move |_| {
                            if let Some(id) = picked() {
                                on_save.call((id, hidden()));
                            }
                        },
                        {tid!("save")}
                    }
                }
            }
            div { class: "modal-backdrop", onclick: move |_| on_close.call(()) }
        }
    }
}
