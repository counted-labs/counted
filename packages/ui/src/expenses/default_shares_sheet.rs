use std::collections::BTreeMap;

use dioxus::prelude::*;
use shared::{HistoryAction, HistoryEntity, HistoryPayload, ProjectDto, ProjectPayload};
use uuid::Uuid;

use crate::common::offline_queue::BUILD;
use crate::common::{
    enqueue, error_message, haptic, initials, read_from_ls, update_project_fresh, user_color_class, Avatar, Haptic, ProjectKey, Queue, QueuedOp, SheetBar,
    SheetFooter, SizeClass, SHEET_TITLE,
};
use crate::crypto::decrypt_json;
use crate::entity_ids::sealed_history;
use crate::expenses::helpers::default_shares::{at_ceiling, at_floor, changed, count_of, edit_of, queued, stepped};
use crate::expenses::hooks::use_project_store::ProjectStore;
use crate::icons::{MinusIcon, PlusIcon, ICON_HEADER};
use crate::tid;

/// The "Répartition par défaut" sheet (backlog 16.23): a stepper per participant, saved online on
/// the row as stored, or queued offline on `served`, the row the project form stands on.
#[component]
pub fn DefaultSharesSheet(
    project_id: Uuid,
    served: ProjectDto,
    project_name: String,
    people: Vec<(i32, String)>,
    initial: BTreeMap<i32, u32>,
    on_close: EventHandler<()>,
    on_saved: EventHandler<(BTreeMap<i32, u32>, Option<ProjectDto>)>,
) -> Element {
    crate::common::use_modal_focus("default-shares-sheet");
    let key_ctx = use_context::<ProjectKey>().0;
    let is_online = try_use_context::<Signal<bool>>();
    let pending_ops = try_use_context::<Signal<Queue>>();
    let store = try_use_context::<ProjectStore>();
    let opened = initial.clone();
    let mut counts = use_signal(move || initial);
    let mut saving = use_signal(|| false);
    let mut error: Signal<Option<String>> = use_signal(|| None);
    let rows: Vec<i32> = people.iter().map(|(row, _)| *row).collect();

    let save = move |_| {
        let Some(key) = key_ctx() else {
            error.set(Some(tid!("missing-encryption-key")));
            return;
        };
        let changes = changed(&rows, &opened, &counts.peek());
        let mut next = opened.clone();
        for (row, count) in &changes {
            next.insert(*row, *count);
        }
        next.retain(|_, count| *count != 1);
        if changes.is_empty() {
            on_close.call(());
            return;
        }
        if is_online.is_some_and(|online| !online()) {
            let Some(pending_ops) = pending_ops else { return };
            match queued(BUILD, &served, &key, &changes) {
                Ok(op) => {
                    if enqueue(pending_ops, QueuedOp::new(Uuid::new_v4(), &project_name, op)) {
                        haptic(Haptic::Success);
                        on_saved.call((next, None));
                    }
                }
                Err(e) => error.set(Some(e)),
            }
            return;
        }
        let actor_user_id = read_from_ls().projects.iter().find(|p| p.project_id == project_id).and_then(|p| p.user_id);
        let summary = tid!("history-project-edited", name: project_name.clone());
        saving.set(true);
        error.set(None);
        spawn(async move {
            let write = update_project_fresh(project_id, |stored| {
                let history = sealed_history(
                    &key,
                    HistoryPayload {
                        summary: summary.clone(),
                        actor_user_id,
                        action: Some(HistoryAction::Updated),
                        entity: Some(HistoryEntity::Project),
                        entity_id: None,
                        extra: Default::default(),
                    },
                )
                .ok();
                edit_of(&key, project_id, stored, &changes, history)
            })
            .await;
            saving.set(false);
            match write {
                Ok(landed) => {
                    haptic(Haptic::Success);
                    let now = decrypt_json::<ProjectPayload>(&key, &landed.payload).map(|p| p.default_shares_map()).unwrap_or(next);
                    if let Some(store) = store.filter(|s| s.data_for(project_id).is_some()) {
                        let mut sync = store.sync;
                        sync.restart();
                    }
                    on_saved.call((now, Some(landed)));
                }
                Err(e) => error.set(Some(error_message(&e))),
            }
        });
    };

    rsx! {
        div {
            id: "default-shares-sheet",
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "default-shares-title",
            tabindex: "-1",
            div { class: "modal-box max-w-md p-0 flex flex-col",
                SheetBar { close_id: "default-shares-close", task: true, on_close,
                    h2 { id: "default-shares-title", class: SHEET_TITLE, {tid!("default-shares-title")} }
                }
                div { class: "flex-1 overflow-y-auto flex flex-col gap-2 px-5 pt-1 pb-4",
                    ul { class: "flex flex-col divide-y divide-base-200",
                        {people.iter().cloned().map(|(row, name)| {
                                let count = count_of(&counts.read(), row);
                                let (floor, ceiling) = (at_floor(count), at_ceiling(count));
                                let mut step = move |up: bool| {
                                    let next = stepped(count_of(&counts.peek(), row), up);
                                    counts.write().insert(row, next);
                                };
                                rsx! {
                                    li {
                                        key: "{row}",
                                        id: "default-shares-{row}",
                                        role: "group",
                                        aria_label: "{name}",
                                        class: "flex flex-wrap items-center gap-x-3 gap-y-1 min-h-14 py-2",
                                        Avatar { initials: initials(&name), color_class: user_color_class(row).to_string(), size: SizeClass::W8 }
                                        span { class: "flex-1 basis-32 min-w-0 break-words", "{name}" }
                                        span { class: "ml-auto flex items-center rounded-xl bg-base-200",
                                            button {
                                                id: "default-shares-{row}-less",
                                                r#type: "button",
                                                class: "btn btn-ghost h-11 w-11 min-h-11 p-0 text-primary aria-disabled:text-base-content/40 aria-disabled:cursor-default",
                                                aria_label: tid!("default-shares-less", name: name.clone()),
                                                aria_disabled: if floor { "true" },
                                                onclick: move |_| {
                                                    if !floor {
                                                        haptic(Haptic::Selection);
                                                        step(false);
                                                    }
                                                },
                                                MinusIcon { size: ICON_HEADER }
                                            }
                                            output {
                                                id: "default-shares-{row}-count",
                                                class: "min-w-8 text-center font-bold tabular-nums",
                                                aria_live: "polite",
                                                span { aria_hidden: "true", "{count}" }
                                                span { class: "sr-only", {tid!("default-shares-count", count: count as i64)} }
                                            }
                                            button {
                                                id: "default-shares-{row}-more",
                                                r#type: "button",
                                                class: "btn btn-ghost h-11 w-11 min-h-11 p-0 text-primary aria-disabled:text-base-content/40 aria-disabled:cursor-default",
                                                aria_label: tid!("default-shares-more", name: name.clone()),
                                                aria_disabled: if ceiling { "true" },
                                                onclick: move |_| {
                                                    if !ceiling {
                                                        haptic(Haptic::Selection);
                                                        step(true);
                                                    }
                                                },
                                                PlusIcon { size: ICON_HEADER }
                                            }
                                        }
                                    }
                                }
                        })}
                    }
                    p { id: "default-shares-caption", class: "text-[0.8125rem] text-base-content/70", {tid!("default-shares-caption")} }
                    if let Some(message) = error() {
                        div { role: "alert", class: "alert alert-error text-sm", "{message}" }
                    }
                }
                SheetFooter { on_cancel: on_close,
                    button {
                        id: "default-shares-save",
                        r#type: "button",
                        class: "btn btn-primary",
                        disabled: saving(),
                        onclick: save,
                        if saving() {
                            span { class: "loading loading-spinner loading-sm" }
                        }
                        {tid!("save")}
                    }
                }
            }
            div { class: "modal-backdrop", onclick: move |_| on_close.call(()) }
        }
    }
}
