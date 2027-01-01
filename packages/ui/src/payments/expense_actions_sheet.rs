use dioxus::prelude::*;

use crate::expenses::project_actions_sheet::{MenuSheet, Row, GROUP_CLASS};
use crate::icons::{DuplicateIcon, PencilIcon, RightArrowIcon, TrashIcon, WalletIcon, ICON_HEADER};
use crate::tid;

/// The expense page's ⋯ actions. Every entry closes the sheet, then calls out.
#[component]
pub fn ExpenseActionsSheet(
    title: String,
    can_edit: bool,
    can_duplicate: bool,
    movable: bool,
    can_delete: bool,
    /// E1: whether the expense is out of the budget, `None` where the action does not apply.
    #[props(default)]
    off_budget: Option<bool>,
    on_close: EventHandler<()>,
    on_edit: EventHandler<()>,
    on_duplicate: EventHandler<()>,
    on_move: EventHandler<()>,
    on_delete: EventHandler<()>,
    on_off_budget: EventHandler<()>,
) -> Element {
    let pick = move |action: EventHandler<()>| {
        move |_: ()| {
            on_close.call(());
            action.call(());
        }
    };
    rsx! {
        MenuSheet { id: "expense-actions-sheet", title, on_close,
            if can_edit || can_duplicate || movable || off_budget.is_some() {
                div { class: GROUP_CLASS,
                    if can_edit {
                        Row {
                            id: "edit-expense-item",
                            label: tid!("edit"),
                            onclick: pick(on_edit),
                            PencilIcon { size: ICON_HEADER }
                        }
                    }
                    if can_duplicate {
                        Row {
                            id: "duplicate-expense-item",
                            label: tid!("duplicate"),
                            onclick: pick(on_duplicate),
                            DuplicateIcon { size: ICON_HEADER }
                        }
                    }
                    if movable {
                        Row {
                            id: "move-expense-item",
                            label: tid!("move-expense"),
                            onclick: pick(on_move),
                            RightArrowIcon { size: ICON_HEADER }
                        }
                    }
                    if let Some(off) = off_budget {
                        Row {
                            id: "off-budget-item",
                            label: if off { tid!("off-budget-undo") } else { tid!("off-budget") },
                            onclick: pick(on_off_budget),
                            WalletIcon { size: ICON_HEADER }
                        }
                    }
                }
            }
            if can_delete {
                div { class: GROUP_CLASS,
                    Row {
                        id: "delete-expense-item",
                        label: tid!("delete"),
                        danger: true,
                        onclick: pick(on_delete),
                        TrashIcon { size: ICON_HEADER }
                    }
                }
            }
        }
    }
}
