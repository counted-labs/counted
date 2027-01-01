use std::cell::Cell;
use std::collections::VecDeque;
use std::rc::Rc;

use dioxus::prelude::*;

use crate::common::{ended_sessions, haptic, sleep, Flash, FlashKind, Haptic};
use crate::icons::CheckIcon;
use crate::tid;

/// How long a toast stays on screen. Errors linger longer than successes - a failure needs more
/// reading time.
const SUCCESS_MS: u32 = 4000;
const ERROR_MS: u32 = 7000;
/// The exit transition on `.app-toast[data-leaving]` (native-feel.css), plus a frame.
const EXIT_MS: u32 = 220;
/// A toast a finger holds stays until it lets go.
const HELD_POLL_MS: u32 = 100;

#[derive(Clone, PartialEq, Debug)]
struct Shown {
    id: u64,
    flash: Flash,
    leaving: bool,
}

/// How a toast reads: its `data-kind`, and whether the polite live region speaks it (a failure is an
/// `alert` instead).
fn kind_of(flash: &Flash) -> (&'static str, bool) {
    match flash.kind {
        FlashKind::Neutral => ("neutral", true),
        FlashKind::Success => ("success", true),
        FlashKind::Warning => ("warning", true),
        FlashKind::Error => ("error", false),
    }
}

/// A success or a failure is felt; a neutral toast tells and asks nothing, so it is silent.
fn toast_haptic(flash: &Flash) -> Option<Haptic> {
    match flash.kind {
        FlashKind::Neutral => None,
        FlashKind::Success => Some(Haptic::Success),
        FlashKind::Warning => Some(Haptic::Warning),
        FlashKind::Error => Some(Haptic::Error),
    }
}

/// One toast at a time, the next once the current one has played its exit, as a UIKit banner or
/// an M3 snackbar does.
#[derive(Default, Clone, PartialEq, Debug)]
struct Toasts {
    shown: Option<Shown>,
    waiting: VecDeque<Flash>,
    next_id: u64,
}

impl Toasts {
    /// A message already on screen or last in line is not queued twice: a burst of the same
    /// failure reads once.
    fn push(&mut self, flash: Flash) {
        let on_screen = self.shown.as_ref().is_some_and(|s| !s.leaving && s.flash == flash);
        if !on_screen && self.waiting.back() != Some(&flash) {
            let interrupts = flash.undo.is_none() && matches!(flash.kind, FlashKind::Error | FlashKind::Warning);
            let shown = self.shown.as_ref().filter(|s| !s.leaving && s.flash.undo.is_some()).map(|s| (s.id, s.flash.clone()));
            let queued = self.waiting.pop_back_if(|f| f.undo.is_some());
            let undoable = queued.or(shown.as_ref().map(|(_, f)| f.clone())).filter(|_| interrupts);
            if self.waiting.back() != Some(&flash) {
                self.waiting.push_back(flash);
            }
            self.waiting.extend(undoable);
            if let Some((id, _)) = shown {
                self.leave(id);
            }
        }
        self.advance();
    }

    fn drop_undos(&mut self) {
        self.waiting.retain(|f| f.undo.is_none());
        if let Some(id) = self.shown.as_ref().filter(|s| s.flash.undo.is_some()).map(|s| s.id) {
            self.leave(id);
        }
    }

    /// Starts the exit of toast `id`. False when it is not the one shown or already leaving.
    fn leave(&mut self, id: u64) -> bool {
        match &mut self.shown {
            Some(s) if s.id == id && !s.leaving => {
                s.leaving = true;
                true
            }
            _ => false,
        }
    }

    /// Toast `id` has finished its exit: the next one comes in.
    fn gone(&mut self, id: u64) {
        if self.shown.as_ref().is_some_and(|s| s.id == id) {
            self.shown = None;
            self.advance();
        }
    }

    fn advance(&mut self) {
        if self.shown.is_none() {
            if let Some(flash) = self.waiting.pop_front() {
                self.next_id += 1;
                self.shown = Some(Shown { id: self.next_id, flash, leaving: false });
            }
        }
    }
}

/// Every `Flash` raised anywhere, shown one at a time. One markup on every platform, styled per
/// `html[data-plat]` in native-feel.css: an iOS banner under the status bar (swiped up to dismiss,
/// boot.js), an Android snackbar above the dock that lifts the FAB, a neutral bottom toast on the
/// web. A tap dismisses it on all three.
#[component]
pub fn ToastHost() -> Element {
    let mut flash = use_context::<Signal<Option<Flash>>>();
    let mut toasts = use_signal(Toasts::default);
    let mut held = use_signal(|| false);

    // The context is a mailbox: drained here, so the same message raised twice is two writes.
    use_effect(move || {
        if let Some(f) = flash() {
            flash.set(None);
            toasts.write().push(f);
        }
    });

    use_effect(move || {
        if ended_sessions() > 0 {
            toasts.write().drop_undos();
        }
    });

    let started = use_hook(|| Rc::new(Cell::new(0u64)));
    use_effect(move || {
        let Some(shown) = toasts.read().shown.clone() else { return };
        let id = shown.id;
        if shown.leaving {
            spawn(async move {
                sleep(EXIT_MS).await;
                toasts.write().gone(id);
            });
            return;
        }
        if started.replace(id) == id {
            return;
        }
        let stays = shown.flash.undo.is_some() && toasts.peek().waiting.is_empty();
        let success = shown.flash.kind == FlashKind::Success;
        if let Some(kind) = toast_haptic(&shown.flash) {
            haptic(kind);
        }
        if stays {
            return;
        }
        spawn(async move {
            sleep(if success { SUCCESS_MS } else { ERROR_MS }).await;
            while *held.peek() {
                sleep(HELD_POLL_MS).await;
            }
            toasts.write().leave(id);
        });
    });

    let shown = toasts.read().shown.clone();
    rsx! {
        if let Some(s) = shown.clone() {
            div {
                key: "{s.id}",
                class: "app-toast",
                "data-kind": kind_of(&s.flash).0,
                "data-undo": if s.flash.undo.is_some() { "true" },
                "data-leaving": if s.leaving { "true" },
                // A success is spoken by the permanent live region below: a region inserted
                // together with its text is often not announced. `alert` is, on insertion.
                role: if !kind_of(&s.flash).1 { "alert" },
                aria_hidden: if kind_of(&s.flash).1 && s.flash.undo.is_none() { "true" },
                onpointerdown: move |_| held.set(true),
                onpointerup: move |_| held.set(false),
                onpointercancel: move |_| held.set(false),
                onpointerleave: move |_| held.set(false),
                onclick: move |event| {
                    event.stop_propagation();
                    held.set(false);
                    toasts.write().leave(s.id);
                },
                if s.flash.kind != FlashKind::Neutral {
                    span { class: "app-toast-icon", aria_hidden: "true",
                        if s.flash.kind == FlashKind::Success {
                            CheckIcon { size: 18 }
                        } else {
                            "!"
                        }
                    }
                }
                span { class: "min-w-0 flex-1", "{s.flash.msg}" }
                if let Some(undo) = s.flash.undo.clone() {
                    button {
                        id: "toast-undo",
                        r#type: "button",
                        class: "app-toast-action",
                        onclick: move |event| {
                            event.stop_propagation();
                            if toasts.write().leave(s.id) {
                                undo.run();
                            }
                        },
                        {tid!("undo")}
                    }
                }
            }
        }
        div { class: "sr-only", role: "status", aria_live: "polite", aria_atomic: "true",
            if let Some(s) = shown.filter(|s| kind_of(&s.flash).1) {
                "{s.flash.msg}"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(t: &Toasts) -> Option<(u64, &str, bool)> {
        t.shown.as_ref().map(|s| (s.id, s.flash.msg.as_str(), s.leaving))
    }

    #[test]
    fn a_neutral_toast_plays_no_haptic_and_the_others_keep_theirs() {
        assert_eq!(toast_haptic(&Flash::neutral("a")), None);
        assert_eq!(toast_haptic(&Flash::ok("a")), Some(Haptic::Success));
        assert_eq!(toast_haptic(&Flash::err("a")), Some(Haptic::Error));
        assert_eq!(toast_haptic(&Flash::warn("a")), Some(Haptic::Warning));
    }

    #[test]
    fn a_neutral_toast_is_neither_a_success_nor_an_alert() {
        assert_eq!(kind_of(&Flash::neutral("a")), ("neutral", true));
        assert_eq!(kind_of(&Flash::ok("a")), ("success", true));
        assert_eq!(kind_of(&Flash::err("a")), ("error", false));
        assert_eq!(kind_of(&Flash::warn("a")), ("warning", true), "a budget warning is no alert");
    }

    #[test]
    fn one_toast_at_a_time_the_next_after_the_exit() {
        let mut t = Toasts::default();
        t.push(Flash::ok("a"));
        t.push(Flash::err("b"));
        assert_eq!(shown(&t), Some((1, "a", false)));

        assert!(t.leave(1));
        t.push(Flash::ok("c"));
        assert_eq!(shown(&t), Some((1, "a", true)), "the next waits for the exit");

        t.gone(1);
        assert_eq!(shown(&t), Some((2, "b", false)));
        t.leave(2);
        t.gone(2);
        assert_eq!(shown(&t), Some((3, "c", false)));
        t.leave(3);
        t.gone(3);
        assert_eq!(shown(&t), None);
    }

    #[test]
    fn an_undoable_toast_gives_way_to_the_next_one() {
        let mut t = Toasts::default();
        t.push(Flash::undoable("12 moved", || ()));
        assert_eq!(shown(&t), Some((1, "12 moved", false)));
        t.push(Flash::undoable("12 moved", || ()));
        assert_eq!(shown(&t), Some((1, "12 moved", true)), "the same words undo something else");
        t.gone(1);
        assert_eq!(shown(&t), Some((2, "12 moved", false)));
    }

    #[test]
    fn an_undoable_toast_comes_back_after_a_failure_nobody_asked_for() {
        let mut t = Toasts::default();
        t.push(Flash::undoable("12 moved", || ()));
        t.push(Flash::err("offline"));
        t.push(Flash::err("offline"));
        t.push(Flash::warn("budget"));
        t.gone(1);
        assert_eq!(shown(&t), Some((2, "offline", false)));
        t.leave(2);
        t.gone(2);
        t.leave(3);
        t.gone(3);
        assert_eq!(shown(&t), Some((4, "12 moved", false)));
        assert!(t.waiting.is_empty());
    }

    #[test]
    fn an_undo_already_run_does_not_come_back() {
        let mut t = Toasts::default();
        t.push(Flash::undoable("12 moved", || ()));
        t.leave(1);
        t.push(Flash::err("offline"));
        t.gone(1);
        t.leave(2);
        t.gone(2);
        assert_eq!(shown(&t), None);
    }

    #[test]
    fn a_new_success_replaces_an_undo_that_was_waiting() {
        let mut t = Toasts::default();
        t.push(Flash::undoable("12 moved", || ()));
        t.push(Flash::err("offline"));
        t.push(Flash::undoable("3 moved", || ()));
        t.gone(1);
        t.leave(2);
        t.gone(2);
        assert_eq!(shown(&t), Some((3, "3 moved", false)));
        assert!(t.waiting.is_empty());
    }

    #[test]
    fn no_undo_outlives_its_session() {
        let mut t = Toasts::default();
        t.push(Flash::undoable("12 moved", || ()));
        t.push(Flash::err("offline"));
        t.drop_undos();
        t.gone(1);
        assert_eq!((shown(&t), t.waiting.len()), (Some((2, "offline", false)), 0));
        let mut t = Toasts::default();
        t.push(Flash::undoable("12 moved", || ()));
        t.drop_undos();
        assert_eq!(shown(&t), Some((1, "12 moved", true)));
    }

    #[test]
    fn a_tap_and_the_timer_end_the_same_toast_once() {
        let mut t = Toasts::default();
        t.push(Flash::ok("a"));
        assert!(t.leave(1));
        assert!(!t.leave(1), "already leaving");
        t.gone(1);
        t.gone(1);
        assert_eq!(shown(&t), None);
    }

    #[test]
    fn a_late_timer_does_not_touch_the_toast_after_it() {
        let mut t = Toasts::default();
        t.push(Flash::ok("a"));
        t.push(Flash::ok("b"));
        t.leave(1);
        t.gone(1);
        assert!(!t.leave(1), "the first toast's timer fires after it is gone");
        t.gone(1);
        assert_eq!(shown(&t), Some((2, "b", false)));
    }

    #[test]
    fn the_same_message_is_not_queued_twice() {
        let mut t = Toasts::default();
        t.push(Flash::err("offline"));
        t.push(Flash::err("offline"));
        t.push(Flash::ok("saved"));
        t.push(Flash::ok("saved"));
        assert_eq!(t.waiting.len(), 1, "{:?}", t.waiting);
    }

    #[test]
    fn a_message_raised_again_while_its_toast_leaves_comes_back() {
        let mut t = Toasts::default();
        t.push(Flash::ok("copied"));
        t.leave(1);
        t.push(Flash::ok("copied"));
        t.gone(1);
        assert_eq!(shown(&t), Some((2, "copied", false)));
    }
}
