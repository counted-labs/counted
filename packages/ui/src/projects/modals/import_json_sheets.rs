use dioxus::prelude::*;
use shared::ExpenseType;

use crate::common::{amount, format_date_str, signed_amount, tile_class, tile_text, SheetBar, SheetFooter, SHEET_TITLE};
use crate::expenses::project_actions_sheet::{MenuSheet, Row, GROUP_CLASS, ROW_CLASS};
use crate::icons::{CopyIcon, FileTextIcon, HelpIcon, ImportIcon, ICON_HEADER};
use crate::projects::import_flow::{JsonImport, Stage};
use crate::projects::import_json::Dialect;
use crate::projects::import_source::{can_paste, Source};
use crate::projects::import_view::{problem_heading, problem_message, problems_text, summary};
use crate::tid;

const GUIDE_URL: &str = "https://github.com/counted-labs/counted/blob/main/IMPORT.md";
const BALANCES_SHOWN: usize = 12;

#[component]
pub fn JsonImportSheets(import: JsonImport, on_tricount: EventHandler<()>) -> Element {
    let stage = import.stage.read();
    match &*stage {
        Stage::Closed | Stage::Reading => rsx! {},
        Stage::Menu => rsx! { ImportMenu { import, on_tricount } },
        Stage::Check { .. } | Stage::Sending { .. } => rsx! { CheckSheet { import } },
        Stage::Problems { .. } => rsx! { ProblemsSheet { import } },
        Stage::Refused { .. } => rsx! { RefusedSheet { import, on_tricount } },
    }
}

#[component]
fn ImportMenu(import: JsonImport, on_tricount: EventHandler<()>) -> Element {
    rsx! {
        MenuSheet { id: "import-menu-sheet", title: tid!("projects-import"), on_close: move |_| import.close(),
            div { class: GROUP_CLASS,
                Row {
                    id: "import-from-tricount-item",
                    label: tid!("import-from-tricount"),
                    onclick: move |_| {
                        import.close();
                        on_tricount.call(());
                    },
                    ImportIcon { size: ICON_HEADER }
                }
            }
            div { class: "flex flex-col gap-2",
                div { class: GROUP_CLASS,
                    Row {
                        id: "import-from-file-item",
                        label: tid!("import-from-file"),
                        onclick: move |_| import.pick_file(),
                        FileTextIcon { size: ICON_HEADER }
                    }
                    if can_paste() {
                        Row {
                            id: "import-paste-item",
                            label: tid!("import-paste"),
                            onclick: move |_| import.paste(),
                            CopyIcon { size: ICON_HEADER }
                        }
                    }
                }
                p { class: "text-xs text-base-content/70 px-1", {tid!("import-privacy")} }
            }
            div { class: "flex flex-col gap-2",
                p { class: "text-sm font-semibold px-1", {tid!("import-no-file")} }
                div { class: GROUP_CLASS,
                    Row {
                        id: "import-copy-prompt-item",
                        label: tid!("import-copy-prompt"),
                        onclick: move |_| import.copy_prompt(),
                        CopyIcon { size: ICON_HEADER }
                    }
                    a { id: "import-guide-item", href: GUIDE_URL, target: "_blank", rel: "noopener noreferrer", class: ROW_CLASS,
                        HelpIcon { size: ICON_HEADER }
                        {tid!("import-guide")}
                    }
                }
                p { class: "text-xs text-base-content/70 px-1", {tid!("import-assistant-hint")} }
            }
        }
    }
}

fn kind_label(kind: &ExpenseType, count: usize) -> String {
    let count = count as i64;
    match kind {
        ExpenseType::Expense => tid!("import-count-expense", count: count),
        ExpenseType::Transfer => tid!("import-count-transfer", count: count),
        ExpenseType::Gain => tid!("import-count-gain", count: count),
    }
}

#[component]
fn CheckSheet(import: JsonImport) -> Element {
    crate::common::use_modal_focus("import-check-sheet");
    let mut show_all = use_signal(|| false);
    let nav = use_navigator();
    let stage = import.stage.read();
    let (plan, source, error, sending) = match &*stage {
        Stage::Check { plan, source, error } => (plan, Some(*source), error.clone(), None),
        Stage::Sending { plan, sent } => (plan, None, None, Some(*sent)),
        _ => return rsx! {},
    };
    let s = summary(plan);
    let currency = plan.currency.clone();
    let plan_tile = tile_text(&plan.name, None);
    let money = |cents: i64| amount(cents as f64 / 100.0, &currency);
    let total_entries = plan.entries.len();
    let origin = match plan.dialect {
        Dialect::CountedImport => tid!("import-new-project", currency: currency.as_str()),
        Dialect::CountedExport => tid!("import-export-copy", currency: currency.as_str()),
    };
    let period = match (&s.first_date, &s.last_date) {
        (Some(a), Some(b)) if a == b => Some(format_date_str(a)),
        (Some(a), Some(b)) => Some(tid!("import-period", from: format_date_str(a), to: format_date_str(b))),
        _ => None,
    };
    let shown = if show_all() || s.balances.len() <= BALANCES_SHOWN { s.balances.len() } else { BALANCES_SHOWN - 1 };
    let hidden = s.balances.len() - shown;
    let mut notes = Vec::new();
    if !s.converted.is_empty() {
        notes.push(tid!("import-converted", currencies: s.converted.join(", ")));
    }
    if plan.inferred_categories > 0 {
        notes.push(tid!("import-inferred-categories", count: plan.inferred_categories as i64));
    }
    if plan.cents_adjusted > 0 {
        notes.push(tid!("import-cents-adjusted", count: plan.cents_adjusted as i64));
    }
    if plan.legacy_negatives > 0 {
        notes.push(tid!("import-legacy-negatives", count: plan.legacy_negatives as i64));
    }
    let locked = sending.is_some();
    let title = if locked { tid!("import-sending-title") } else { tid!("import-check-title") };
    let confirm = if total_entries == 0 { tid!("import-confirm-empty") } else { tid!("import-confirm") };
    let mut clear_clipboard = import.clear_clipboard;
    let close = use_callback(move |_: ()| import.close());

    rsx! {
        div {
            id: "import-check-sheet",
            class: "modal modal-open modal-bottom sm:modal-middle",
            "data-sheet-locked": if locked { "true" },
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "import-check-title",
            tabindex: "-1",
            div { class: "modal-box max-w-md p-0 flex flex-col",
                if locked {
                    SheetBar {
                        h2 { id: "import-check-title", class: SHEET_TITLE, "{title}" }
                    }
                } else {
                    SheetBar { close_id: "import-check-close", on_close: close, task: true,
                        h2 { id: "import-check-title", class: SHEET_TITLE, "{title}" }
                    }
                }
                div { class: "flex-1 overflow-y-auto flex flex-col gap-4 px-5 pt-1 pb-4",
                    div { class: "flex items-center gap-3",
                        div { class: "{tile_class(plan_tile.1)} bg-primary text-primary-content",
                            "{plan_tile.0}"
                        }
                        div { class: "min-w-0",
                            p { class: "font-semibold break-words", dir: "auto", "{plan.name}" }
                            p { class: "text-sm text-base-content/70", "{origin}" }
                        }
                    }
                    div { class: "{GROUP_CLASS} text-sm",
                        if s.kinds.is_empty() {
                            div { class: "px-4 py-3", {tid!("import-no-entries")} }
                        }
                        for k in s.kinds.iter() {
                            div { class: "flex justify-between gap-3 px-4 py-3",
                                span { "{kind_label(&k.kind, k.count)}" }
                                span { class: "font-semibold tabular-nums", "{money(k.cents)}" }
                            }
                        }
                        if let Some(period) = period {
                            div { class: "px-4 py-3 text-base-content/70", "{period}" }
                        }
                    }
                    if let Some(sent) = sending {
                        div { class: "flex flex-col gap-2",
                            p { role: "status", class: "text-sm font-semibold tabular-nums",
                                {tid!("import-sent-count", sent: sent as i64, total: total_entries as i64)}
                            }
                            progress { class: "progress progress-primary w-full", value: "{sent}", max: "{total_entries.max(1)}" }
                            p { class: "text-sm text-base-content/70", {tid!("import-sending-hint")} }
                        }
                    } else {
                        div { class: "flex flex-col gap-2",
                            p { class: "text-sm font-semibold", {tid!("import-balances", count: s.balances.len() as i64)} }
                            div { id: "import-balances", class: "grid grid-cols-2 gap-x-4 gap-y-1 text-sm",
                                for (name , cents) in s.balances.iter().take(shown) {
                                    div { class: "flex justify-between gap-2 min-w-0",
                                        bdi { class: "truncate", "{name}" }
                                        span { class: "tabular-nums shrink-0", "{signed_amount(*cents as f64 / 100.0, &currency)}" }
                                    }
                                }
                            }
                            if hidden > 0 {
                                button { r#type: "button", class: "btn btn-ghost btn-sm self-start", onclick: move |_| show_all.set(true),
                                    {tid!("import-see-all", count: hidden as i64)}
                                }
                            }
                        }
                        if plan.dialect == Dialect::CountedExport {
                            div { role: "note", class: "alert alert-soft text-sm",
                                span {
                                    {tid!("import-export-lost")}
                                    if plan.removed_unknown {
                                        " "
                                        {tid!("import-removed-unknown")}
                                    }
                                }
                            }
                        }
                        if !notes.is_empty() {
                            div { role: "note", class: "alert alert-info alert-soft text-sm", span { "{notes.join(\" \")}" } }
                        }
                        div { role: "note", class: "alert alert-warning alert-soft text-sm", span { {tid!("import-compare")} } }
                        if source == Some(Source::Clipboard) {
                            label { class: "flex items-start gap-3 cursor-pointer",
                                input {
                                    id: "import-clear-clipboard",
                                    r#type: "checkbox",
                                    class: "checkbox checkbox-primary mt-0.5",
                                    checked: clear_clipboard(),
                                    onchange: move |e| clear_clipboard.set(e.checked()),
                                }
                                span { class: "flex flex-col",
                                    span { class: "text-sm font-medium", {tid!("import-clear-clipboard")} }
                                    span { class: "text-xs text-base-content/70", {tid!("import-clear-clipboard-hint")} }
                                }
                            }
                        }
                        if let Some(error) = error {
                            div { role: "alert", class: "alert alert-error alert-soft text-sm", span { "{error}" } }
                        }
                    }
                }
                SheetFooter { on_cancel: (!locked).then(|| EventHandler::new(move |_| import.close())),
                    button {
                        id: "import-confirm",
                        r#type: "button",
                        class: "btn btn-primary",
                        disabled: locked,
                        onclick: move |_| import.confirm(nav),
                        if locked {
                            span { class: "loading loading-spinner loading-sm" }
                            {tid!("importing")}
                        } else {
                            "{confirm}"
                        }
                    }
                }
            }
            if locked {
                div { class: "modal-backdrop" }
            } else {
                div { class: "modal-backdrop", onclick: move |_| import.close() }
            }
        }
    }
}

#[component]
fn FailedSheet(id: &'static str, import: JsonImport, footer: Element, children: Element) -> Element {
    crate::common::use_modal_focus(id);
    rsx! {
        div {
            id,
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "{id}-title",
            tabindex: "-1",
            div { class: "modal-box max-w-md p-0 flex flex-col",
                SheetBar { close_id: "{id}-close", on_close: move |_| import.close(),
                    h2 { id: "{id}-title", class: SHEET_TITLE, {tid!("import-failed-title")} }
                }
                div { class: "flex-1 overflow-y-auto flex flex-col gap-3 px-5 pt-1 pb-4", {children} }
                SheetFooter { {footer} }
            }
            div { class: "modal-backdrop", onclick: move |_| import.close() }
        }
    }
}

fn again_label(source: Source) -> String {
    match source {
        Source::File => tid!("import-pick-again"),
        Source::Clipboard => tid!("import-paste-again"),
    }
}

#[component]
fn ProblemsSheet(import: JsonImport) -> Element {
    let stage = import.stage.read();
    let Stage::Problems { shown, total, source } = &*stage else { return rsx! {} };
    let (source, total) = (*source, *total);
    let copied = problems_text(shown, total);
    let more = total.saturating_sub(shown.len());
    rsx! {
        FailedSheet { id: "import-problems-sheet", import,
            footer: rsx! {
                button { id: "import-again", r#type: "button", class: "btn btn-primary", onclick: move |_| import.again(source), "{again_label(source)}" }
            },
            p { role: "alert", class: "text-sm", {tid!("import-failed-count", count: total as i64)} }
            ul { id: "import-problems", class: "{GROUP_CLASS} text-sm",
                for problem in shown.iter() {
                    li { class: "flex flex-col gap-0.5 px-4 py-3",
                        if let Some(heading) = problem_heading(problem) {
                            span { class: "font-semibold break-words", "{heading}" }
                        }
                        span { class: "break-words", "{problem_message(problem)}" }
                        span { class: "text-xs text-base-content/60 font-mono break-all", "{problem.path}" }
                    }
                }
                if more > 0 {
                    li { class: "px-4 py-3 text-base-content/70", {tid!("import-more-problems", count: more as i64)} }
                }
            }
            button {
                id: "import-copy-problems",
                r#type: "button",
                class: "btn btn-outline",
                onclick: move |_| import.copy_problems(copied.clone()),
                CopyIcon { size: 18 }
                {tid!("import-copy-problems")}
            }
            p { class: "text-xs text-base-content/70", {tid!("import-copy-problems-hint")} }
        }
    }
}

#[component]
fn RefusedSheet(import: JsonImport, on_tricount: EventHandler<()>) -> Element {
    let stage = import.stage.read();
    let Stage::Refused { message, source, tricount } = &*stage else { return rsx! {} };
    let (source, tricount, message) = (*source, *tricount, message.clone());
    rsx! {
        FailedSheet { id: "import-refused-sheet", import,
            footer: rsx! {
                if tricount {
                    button {
                        id: "import-to-tricount",
                        r#type: "button",
                        class: "btn btn-primary",
                        onclick: move |_| {
                            import.close();
                            on_tricount.call(());
                        },
                        {tid!("import-from-tricount")}
                    }
                } else {
                    if source == Source::Clipboard {
                        button { id: "import-pick-file", r#type: "button", class: "btn btn-ghost", onclick: move |_| import.pick_file(), {tid!("import-pick-file")} }
                    }
                    button { id: "import-again", r#type: "button", class: "btn btn-primary", onclick: move |_| import.again(source), "{again_label(source)}" }
                }
            },
            p { role: "alert", id: "import-refusal", class: "text-sm", "{message}" }
        }
    }
}

/// W2 on the device that started the import (`resumable`), W3 on any other; after 7 days any member
/// can end it.
#[component]
pub fn ImportUnfinishedBanner(
    project_id: uuid::Uuid,
    project_key: [u8; 32],
    since: shared::time::DateTime,
    resumable: bool,
    on_resume: EventHandler<()>,
    on_leave: EventHandler<()>,
    on_finished: EventHandler<()>,
) -> Element {
    let ls_ctx = use_context::<Signal<crate::common::LocalStorageState>>();
    let mut confirming = use_signal(|| false);
    let mut busy = use_signal(|| false);
    let mut flash = use_context::<Signal<Option<crate::common::Flash>>>();
    let can_finish = crate::projects::import_write::can_finish_anyway(since, shared::time::DateTime::now_utc());
    let finish = move |_| {
        busy.set(true);
        spawn(async move {
            match crate::projects::import_write::clear_importing(project_id, project_key).await {
                Ok(()) => crate::projects::import_write::set_resume(ls_ctx, project_id, None),
                Err(e) => flash.set(Some(crate::common::Flash::err(crate::common::error_message(&e)))),
            }
            busy.set(false);
            confirming.set(false);
            on_finished.call(());
        });
    };
    rsx! {
        div { id: "import-unfinished-banner", role: "status", class: "alert alert-warning alert-soft text-sm flex flex-col items-start gap-2",
            if resumable {
                span { {tid!("import-unfinished")} }
            } else {
                span { {tid!("import-elsewhere")} }
            }
            if confirming() {
                span { id: "import-finish-anyway-warning", {tid!("import-finish-anyway-warning")} }
            }
            if resumable && !confirming() {
                div { class: "flex flex-wrap gap-2",
                    button { id: "import-resume", r#type: "button", class: "btn btn-sm btn-primary", onclick: move |_| on_resume.call(()), {tid!("import-resume")} }
                    button { id: "import-leave", r#type: "button", class: "btn btn-sm btn-ghost", onclick: move |_| on_leave.call(()), {tid!("project-sheet-leave")} }
                }
            }
            if can_finish {
                div { class: "flex flex-wrap gap-2",
                    if confirming() {
                        button { r#type: "button", class: "btn btn-sm btn-ghost", onclick: move |_| confirming.set(false), {tid!("cancel")} }
                        button { id: "import-finish-anyway-confirm", r#type: "button", class: "btn btn-sm btn-warning", disabled: busy(), onclick: finish,
                            {tid!("import-finish-anyway")}
                        }
                    } else {
                        button { id: "import-finish-anyway", r#type: "button", class: "btn btn-sm", onclick: move |_| confirming.set(true),
                            {tid!("import-finish-anyway")}
                        }
                    }
                }
            }
        }
    }
}
