use std::sync::{Arc, OnceLock};

/// What a haptic means, not what it feels like - the entry point maps these onto each platform's
/// own vocabulary (UIKit's selection/impact/notification generators, Android's
/// `HapticFeedbackConstants`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Haptic {
    /// A value picked in a custom control: a segmented tab, an emoji, a currency. Never on a native
    /// `<select>` or date picker, which tick on their own, and never on the dock (UITabBar and
    /// Material's navigation bar are silent).
    Selection,
    /// A switch turned on (`true`) or off.
    Toggle(bool),
    /// A tap on a trigger: a menu or sheet opening, the FAB. Silent on Android, where Material
    /// controls do not buzz on a plain tap.
    Light,
    /// A gesture committed: a long press firing.
    Medium,
    /// A swipe crossed its commit point (`true`) or backed off it (`false`).
    Threshold(bool),
    /// An outcome. Never after an action the user confirmed themselves, a delete included: that
    /// is neither a success nor a warning (D5 in docs/plans/motion.md).
    Success,
    Warning,
    Error,
}

pub type HapticsPlayer = Arc<dyn Fn(Haptic) + Send + Sync + 'static>;

static PLAYER: OnceLock<HapticsPlayer> = OnceLock::new();

/// Installs the platform player. The mobile entry point calls this once before launch; every other
/// target leaves it unset, which makes [`haptic`] a no-op. Later calls are ignored.
pub fn set_haptics_player(player: HapticsPlayer) {
    let _ = PLAYER.set(player);
}

/// Plays `kind`, or does nothing when no player is installed.
///
/// A process-global rather than a Dioxus context like `NativeClipboardReader`, because every call
/// site is an event handler well down the tree - a swipe passing its threshold, a toast mounting, a
/// long press opening a menu - and a context would need a `use_context` hook in each of their
/// components just to reach it. Nothing request- or session-specific is stored: the only value is a
/// function the entry point owns for the life of the process, so this is not the kind of state
/// DOCUMENTATION.md §3.6 forbids (which is about the server binary in any case).
pub fn haptic(kind: Haptic) {
    if let Some(play) = PLAYER.get() {
        play(kind);
    }
}

/// Plays Error each time a form shows a refused submit inline. A toast plays its own, so this is
/// only for an error that stays in the sheet.
pub fn use_error_haptic(error: dioxus::prelude::Signal<Option<String>>) {
    use dioxus::prelude::ReadableExt;
    dioxus::prelude::use_effect(move || {
        if error.read().is_some() {
            haptic(Haptic::Error);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The whole point of the `OnceLock`: a UI crate compiled for web, desktop and the SSR server
    /// binary installs nothing, and every call site must still be safe to run.
    #[test]
    fn haptic_without_a_player_is_a_noop() {
        haptic(Haptic::Light);
        haptic(Haptic::Error);
    }

    use dioxus::prelude::*;
    use std::cell::{Cell, RefCell};

    thread_local! {
        static PLAYED: RefCell<Vec<Haptic>> = const { RefCell::new(Vec::new()) };
        static FORM_ERROR: Cell<Option<Signal<Option<String>>>> = const { Cell::new(None) };
    }

    #[component]
    fn Form() -> Element {
        let error = use_signal(|| None);
        use_error_haptic(error);
        FORM_ERROR.with(|e| e.set(Some(error)));
        rsx! { "{error:?}" }
    }

    #[test]
    fn a_form_plays_error_once_per_refused_submit_and_nothing_when_it_clears() {
        set_haptics_player(Arc::new(|kind| PLAYED.with(|p| p.borrow_mut().push(kind))));
        let mut dom = VirtualDom::new(Form);
        dom.rebuild_in_place();
        for step in [Some("a"), None, Some("b"), Some("b")] {
            dom.in_runtime(|| FORM_ERROR.with(|e| e.get().unwrap()).set(step.map(String::from)));
            dom.render_immediate_to_vec();
            let mut work = std::pin::pin!(dom.wait_for_work());
            let _ = std::future::Future::poll(work.as_mut(), &mut std::task::Context::from_waker(std::task::Waker::noop()));
        }
        let errors = PLAYED.with(|p| p.borrow().iter().filter(|k| **k == Haptic::Error).count());
        assert_eq!(errors, 3);
    }
}
