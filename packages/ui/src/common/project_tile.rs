use dioxus::prelude::*;
use uuid::Uuid;

use super::avatar::TINTS;
use crate::categories::{find_category, DEFAULT_CATEGORY};
use crate::tid;

/// A member can write a name up to the payload cap; a title's first words are all it infers from.
const INFERRED_FROM_CHARS: usize = 64;

fn tint(id: Uuid) -> &'static str {
    TINTS[(id.as_u128() % TINTS.len() as u128) as usize]
}

pub fn project_initial(name: &str) -> String {
    name.trim().chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_else(|| "Aa".to_string())
}

fn inferred_emoji(name: &str) -> Option<&'static str> {
    let title: String = name.chars().take(INFERRED_FROM_CHARS).collect();
    let category = find_category(&title);
    (category.id != DEFAULT_CATEGORY.id).then_some(category.emoji)
}

/// The emoji when it passes the read check, else the one the title infers as an expense's does,
/// else the initial. Drawn, never stored: a project left on "none" follows its renames.
pub fn tile_text(name: &str, emoji: Option<&str>) -> (String, bool) {
    match emoji.filter(|e| shared::emoji::is_allowed_emoji(e)).or_else(|| inferred_emoji(name)) {
        Some(e) => (e.to_string(), true),
        None => (project_initial(name), false),
    }
}

pub fn emoji_choice_label(name: &str, picked: Option<&str>) -> String {
    match (picked, inferred_emoji(name)) {
        (Some(e), _) => e.to_string(),
        (None, Some(e)) => tid!("expense-category-auto", emoji: e),
        (None, None) => tid!("emoji-none"),
    }
}

pub fn tile_class(text_is_emoji: bool) -> &'static str {
    if text_is_emoji {
        "size-[2.625rem] shrink-0 rounded-[13px] text-[1.375rem] leading-none flex items-center justify-center"
    } else {
        "size-[2.625rem] shrink-0 rounded-[13px] font-display font-bold text-[1.0625rem] flex items-center justify-center"
    }
}

/// A project's emoji, or its first letter, on a tint fixed by its id, as the home list and the
/// move and counted-groups sheets show it.
#[component]
pub fn ProjectTile(name: String, id: Uuid, #[props(default)] emoji: Option<String>) -> Element {
    let (text, is_emoji) = tile_text(&name, emoji.as_deref());
    rsx! {
        span { class: "{tile_class(is_emoji)} {tint(id)}",
            aria_hidden: "true",
            "{text}"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_initial_is_the_first_letter_upper_cased() {
        assert_eq!(project_initial("corsica 2026"), "C");
        assert_eq!(project_initial("  été"), "É");
        assert_eq!(project_initial("  "), "Aa", "a name not typed yet");
    }

    #[test]
    fn a_project_keeps_its_tint() {
        let id = Uuid::from_u128(7);
        assert_eq!(tint(id), tint(id));
        assert_ne!(tint(Uuid::from_u128(0)), tint(Uuid::from_u128(1)));
    }

    #[test]
    fn the_emoji_takes_the_initial_s_place() {
        assert_eq!(tile_text("corse", Some("🏝️")), ("🏝️".to_string(), true));
        assert_eq!(tile_text("corse", None), ("C".to_string(), false));
    }

    #[test]
    fn with_none_picked_the_title_infers_the_emoji_as_an_expense_s_does() {
        assert_eq!(tile_text("Ski Tignes", None), ("🎿".to_string(), true));
        assert_eq!(tile_text("Coloc", None), ("🏠".to_string(), true));
        assert_eq!(tile_text("Anniversaire Léa", None), ("🎂".to_string(), true));
        assert_eq!(tile_text("Corse 2026", None), ("C".to_string(), false), "no keyword, the initial");
        assert_eq!(tile_text("", None), ("Aa".to_string(), false), "a name not typed yet");
        assert_eq!(tile_text("Ski Tignes", Some("🏝️")), ("🏝️".to_string(), true), "a picked emoji wins");
    }

    #[test]
    fn only_the_title_s_first_words_infer() {
        let far = format!("{} ski", "a".repeat(INFERRED_FROM_CHARS));
        assert_eq!(tile_text(&far, None), ("A".to_string(), false));
        assert_eq!(tile_text(&"ski ".repeat(20_000), None), ("🎿".to_string(), true));
    }

    #[test]
    fn a_refused_emoji_falls_back_to_the_inferred_one_then_the_initial() {
        for hostile in ["A", "", "🍕\u{202E}", "🍕 ", "<b>", &"🍕".repeat(9)] {
            assert_eq!(tile_text("anniversaire", Some(hostile)), ("🎂".to_string(), true), "{hostile}");
            assert_eq!(tile_text("corse", Some(hostile)), ("C".to_string(), false), "{hostile}");
        }
    }
}
