use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;
use uuid::Uuid;

use super::project_create::now_ms;

/// A total that changes this soon after a write made here ticks; a refetch later does not.
const TICK_WINDOW_MS: i64 = 1000;
/// The sheet's slide-out and the tint's fade, with room: past it a row renders untinted.
const SAVED_FOR_MS: i64 = 1500;

/// The row a save made here names: the add's op id, which the landed row keeps as its `eid`, or
/// the edited row.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SavedRow {
    Added(Uuid),
    Edited(i32),
}

thread_local! {
    static WRITTEN_AT: Cell<i64> = const { Cell::new(i64::MIN) };
    static SAVED: Cell<Option<(SavedRow, i64)>> = const { Cell::new(None) };
}

pub fn note_local_write() {
    WRITTEN_AT.with(|at| at.set(now_ms()));
}

pub fn note_saved(row: SavedRow) {
    SAVED.with(|saved| saved.set(Some((row, now_ms()))));
}

fn written_lately(now: i64) -> bool {
    WRITTEN_AT.with(|at| now.saturating_sub(at.get()) < TICK_WINDOW_MS)
}

/// Whether a change made here is still the reason the screen changes.
pub fn changed_here_lately() -> bool {
    written_lately(now_ms())
}

/// The settled mascot: it pops once when the change that settled everyone was made here, and
/// stands still when the group was already settled or a sync settled it.
#[component]
pub fn SettledMascot() -> Element {
    let pop = use_hook(changed_here_lately);
    rsx! {
        div { class: if pop { "mascot-pop" },
            super::Mascot { pose: super::MascotPose::Settled }
        }
    }
}

/// The row saved moments ago and how long ago, while its tint can still play.
pub fn saved_lately() -> Option<(SavedRow, i64)> {
    let (row, at) = SAVED.with(|saved| saved.get())?;
    let age = now_ms() - at;
    (age < SAVED_FOR_MS).then_some((row, age))
}

/// How many times the value ticked, and whether the last tick went up.
fn tick(seen: &Cell<(f64, u32, bool)>, value: f64, lately: bool) -> (u32, bool) {
    let (before, mut ticks, mut up) = seen.get();
    if value != before {
        if lately {
            ticks += 1;
            up = value > before;
        }
        seen.set((value, ticks, up));
    }
    (ticks, up)
}

/// A total that slides its new digits in, up when it grew, after a change made here only.
#[component]
pub fn Ticked(value: f64, text: String) -> Element {
    let seen = use_hook(|| Rc::new(Cell::new((value, 0u32, true))));
    let (ticks, up) = tick(&seen, value, written_lately(now_ms()));
    let class = match (ticks, up) {
        (0, _) => "",
        (_, true) => "num-tick num-tick-up",
        (_, false) => "num-tick num-tick-down",
    };
    rsx! {
        for n in [ticks] {
            span { key: "{n}", class, "{text}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_change_made_here_ticks_and_it_says_which_way() {
        let seen = Cell::new((10.0, 0, true));
        assert_eq!(tick(&seen, 10.0, true), (0, true), "the same total does not tick");
        assert_eq!(tick(&seen, 25.0, false), (0, true), "a refetch swaps without a tick");
        assert_eq!(tick(&seen, 20.0, true), (1, false));
        assert_eq!(tick(&seen, 20.0, true), (1, false), "a render of the same total replays nothing");
        assert_eq!(tick(&seen, 30.0, true), (2, true));
    }

    #[test]
    fn a_write_counts_for_a_second_and_a_save_for_its_tint() {
        note_local_write();
        assert!(written_lately(now_ms()));
        assert!(!written_lately(now_ms() + TICK_WINDOW_MS));
        note_saved(SavedRow::Edited(4));
        assert!(matches!(saved_lately(), Some((SavedRow::Edited(4), age)) if age < SAVED_FOR_MS));
        SAVED.with(|saved| saved.set(Some((SavedRow::Edited(4), now_ms() - SAVED_FOR_MS))));
        assert_eq!(saved_lately(), None);
    }
}
