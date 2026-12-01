use dioxus::prelude::*;
use crate::tid;

use crate::common::queue_choice::Line;
use crate::common::{ConfirmModal, Entry, SheetBar, SHEET_TITLE, ListRow};

/// The queued changes this build will not send as things stand (SPEC §15.9.5 Q1, Q5), each one
/// its user may discard (Q3) behind a confirmation. From 3.4.1 an entry parked for its user has a
/// line (`lines`, by index) and opens its own sheet. `choices`: the queue is read as 3.4.1, whose
/// hint says a change can also be seen.
#[component]
pub fn UnsentSheet(
    unsent: Vec<(Entry, String)>,
    #[props(default)] lines: Vec<Option<Line>>,
    #[props(default)] on_choose: Option<EventHandler<Entry>>,
    #[props(default)] choices: bool,
    on_discard: EventHandler<Entry>,
    on_close: EventHandler<()>,
) -> Element {
    crate::common::use_modal_focus("unsent-sheet");
    let mut asked: Signal<Option<Entry>> = use_signal(|| None);
    let hint = !choices || !unsent.is_empty();
    let hint_text = if choices { tid!("unsent-body-choice") } else { tid!("unsent-body") };

    rsx! {
        div {
            id: "unsent-sheet",
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "unsent-title",
            aria_describedby: if hint { "unsent-body" },
            tabindex: "-1",
            div { class: "modal-box max-w-md p-0 flex flex-col",
                SheetBar { close_id: "unsent-close", on_close,
                    h2 { id: "unsent-title", class: SHEET_TITLE, {tid!("unsent-title")} }
                }
                div { class: "flex-1 overflow-y-auto flex flex-col gap-3 px-5 pt-1 pb-4",
                    if hint {
                        p { id: "unsent-body", class: "text-sm text-base-content/70", {hint_text} }
                    }
                    ul { class: "list-group",
                        for (i, (entry, name)) in unsent.iter().cloned().enumerate() {
                            {
                                let line = lines.get(i).copied().flatten();
                                rsx! {
                                    ListRow {
                                        key: "{i}",
                                        id: format!("unsent-{i}"),
                                        long_press: format!("unsent-{i}-press"),
                                        title: if name.is_empty() { tid!("unsent-unnamed") } else { name },
                                        subtitle: line.map(|line| match line {
                                            Line::Waiting => tid!("choice-unsent-waiting"),
                                            Line::DiscardOnly => tid!("choice-unsent-discard-only"),
                                        }),
                                        subtitle_class: "text-base-content/70",
                                        onclick: move |_| match (line, on_choose) {
                                            (Some(_), Some(on_choose)) => on_choose.call(entry.clone()),
                                            _ => asked.set(Some(entry.clone())),
                                        },
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "modal-backdrop", onclick: move |_| on_close.call(()) }
        }
        if let Some(entry) = asked() {
            ConfirmModal {
                title: tid!("unsent-discard-title"),
                message: tid!("unsent-discard-message"),
                confirm_label: tid!("discard"),
                action_sheet: true,
                on_cancel: move |_| asked.set(None),
                on_confirm: move |_| {
                    asked.set(None);
                    on_discard.call(entry.clone());
                },
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_dom::texts;
    use dioxus::dioxus_core::VirtualDom;

    const HINT: &str = "Tap a change to see it or discard it.";
    const HINT_340: &str = "Tap a change to discard it.";

    #[component]
    fn Harness(unsent: Vec<(Entry, String)>, lines: Vec<Option<Line>>, choices: bool) -> Element {
        crate::i18n::use_test_i18n();
        rsx! {
            UnsentSheet { unsent, lines, choices, on_discard: |_| {}, on_close: |_| {} }
        }
    }

    fn listed(unsent: Vec<(Entry, String)>, lines: Vec<Option<Line>>, choices: bool) -> Vec<String> {
        texts(&VirtualDom::new_with_props(Harness, HarnessProps { unsent, lines, choices }).rebuild_to_vec())
    }

    #[test]
    fn each_unsent_change_is_listed_by_name_and_an_unnamed_one_says_so() {
        let entry = |n: i64| Entry::read(serde_json::json!({ "op": { "type": "mystery", "n": n } }));
        let unsent = vec![(entry(1), "Hôtel".to_string()), (entry(2), String::new())];
        assert_eq!(listed(unsent.clone(), vec![None, None], false), ["Hôtel", "Unnamed change", HINT_340, "Unsent changes", "Close"], "read as 3.4.0: as 3.4.0 shows it");
        assert_eq!(listed(unsent, vec![None, None], true), ["Hôtel", "Unnamed change", HINT, "Unsent changes", "Close"]);
        assert_eq!(listed(Vec::new(), Vec::new(), false), [HINT_340, "Unsent changes", "Close"], "3.4.0 shows its hint on an empty list too");
    }

    #[component]
    fn Choosing(lines: Vec<Option<Line>>, chosen: std::rc::Rc<std::cell::Cell<usize>>) -> Element {
        crate::i18n::use_test_i18n();
        let entry = Entry::read(serde_json::json!({ "op": { "type": "mystery" } }));
        rsx! {
            UnsentSheet { unsent: vec![(entry, "Dîner".to_string())], lines, on_choose: move |_| chosen.set(chosen.get() + 1), on_discard: |_| {}, on_close: |_| {} }
        }
    }

    /// Every click target of the sheet, each on a fresh sheet: how many opened the change's own
    /// sheet, and how many asked to discard it.
    fn taps(lines: Vec<Option<Line>>) -> (usize, usize) {
        let new = || {
            let chosen = std::rc::Rc::new(std::cell::Cell::new(0));
            let dom = VirtualDom::new_with_props(Choosing, ChoosingProps { lines: lines.clone(), chosen: chosen.clone() });
            (dom, chosen)
        };
        let (mut dom, _) = new();
        let targets = crate::common::test_dom::listener_ids(&dom.rebuild_to_vec(), "click");
        let (mut opened, mut asked) = (0, 0);
        for target in targets {
            let (mut dom, chosen) = new();
            dom.rebuild_to_vec();
            dom.runtime().handle_event("click", crate::common::test_dom::click(), target);
            let shown = texts(&dom.render_immediate_to_vec());
            opened += chosen.get();
            asked += usize::from(shown.iter().any(|t| t == "Discard this change?"));
        }
        (opened, asked)
    }

    #[test]
    fn a_tap_on_a_parked_line_opens_its_sheet_and_on_another_line_asks_to_discard() {
        let (opened, asked) = taps(vec![Some(Line::Waiting)]);
        assert!(opened >= 1 && asked == 0, "opened {opened}, asked {asked}");
        let (opened, asked) = taps(vec![None]);
        assert!(opened == 0 && asked >= 1, "opened {opened}, asked {asked}");
    }

    #[test]
    fn a_parked_change_shows_its_line_and_the_hint_is_shown_whatever_the_lines_are() {
        let entry = |n: i64| Entry::read(serde_json::json!({ "op": { "type": "mystery", "n": n } }));
        let unsent = vec![(entry(1), "Dîner".to_string()), (entry(2), "Taxi".to_string()), (entry(3), "Hôtel".to_string())];
        let shown = listed(unsent.clone(), vec![Some(Line::Waiting), Some(Line::DiscardOnly), None], true);
        assert!(shown.iter().any(|t| t == "Waiting for your choice"), "{shown:?}");
        assert!(shown.iter().any(|t| t == "Can only be discarded"), "{shown:?}");
        for lines in [vec![Some(Line::Waiting), Some(Line::DiscardOnly), None], vec![Some(Line::Waiting); 3], vec![None; 3]] {
            let shown = listed(unsent.clone(), lines.clone(), true);
            assert_eq!(shown.iter().filter(|t| *t == HINT).count(), 1, "{lines:?}: {shown:?}");
            assert!(!shown.iter().any(|t| t == HINT_340), "{shown:?}");
        }
    }
}
