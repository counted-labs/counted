//! Whether a name someone chose for themselves may be shown (docs/plans/friend-names.md §5.2, I-3):
//! one that could pass for an address, a link, a phone number, a mark of ours or a message is not.
//! The reader's device applies it to every such name; the author's runs it to say so in time.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing, clippy::panic)]

use crate::common::text_rules::{check, is_always_hidden, twin_key, TextKind};
use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

const MAX_SHOWN: usize = 40;
const MAX_DIGITS: usize = 5;
const MARKS: &[char] = &[
    '\u{2713}', '\u{2714}', '\u{2705}', '\u{2611}', '\u{1F5F8}', '\u{1F5F9}', '\u{237B}', '\u{221A}', '\u{10102}', '\u{1F6E1}',
    '\u{26E8}', '\u{1F530}', '\u{1F512}', '\u{1F50F}', '\u{1F510}', '\u{1F511}', '\u{1F5DD}',
];

pub fn shown_name(raw: &str) -> Option<String> {
    let visible: String = raw.chars().map(|c| if c.is_whitespace() { ' ' } else { c }).filter(|c| !c.is_control() && !is_always_hidden(*c)).collect();
    let name = visible.split_whitespace().collect::<Vec<_>>().join(" ");
    check(&name, TextKind::Name).ok()?;
    (!misleads(&name)).then(|| cut(&name))
}

fn misleads(name: &str) -> bool {
    let plain: String = name.nfkc().collect();
    let look = twin_key(name);
    let holds = |c: char| plain.contains(c) || look.contains(c);
    holds('@')
        || holds('/')
        || plain.chars().any(|c| MARKS.contains(&c))
        || plain.chars().filter(|c| c.is_numeric()).count() > MAX_DIGITS
        || dot_between_words(&plain)
        || spells(&words(&look), &twin_key("counted"))
        || words(&look).iter().any(|w| w.contains("www"))
}

/// The words of `look`, letters written one by one joined into one.
fn words(look: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut spelling = false;
    for word in look.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()) {
        let letter = word.chars().count() == 1;
        match out.last_mut().filter(|_| letter && spelling) {
            Some(last) => last.push_str(word),
            None => out.push(word.to_string()),
        }
        spelling = letter;
    }
    out
}

/// `brand` inside one word, or cut across several.
fn spells(words: &[String], brand: &str) -> bool {
    let across = |from: usize| {
        let mut joined = String::new();
        words.iter().skip(from).any(|w| {
            joined.push_str(w);
            joined == brand
        })
    };
    words.iter().any(|w| w.contains(brand)) || (0..words.len()).any(across)
}

/// "exemple.com" and "exemple .com", never "J.R. Martin" or "Dr. Martin".
fn dot_between_words(plain: &str) -> bool {
    let chars: Vec<char> = plain.chars().collect();
    let dots = chars.iter().enumerate().filter(|(_, c)| matches!(c, '.' | '\u{3002}' | '\u{06D4}'));
    dots.into_iter().any(|(at, _)| {
        let word = |side: &mut dyn Iterator<Item = &char>| {
            let mut side = side.peekable();
            let mut spaced = false;
            while side.next_if(|c| c.is_whitespace()).is_some() {
                spaced = true;
            }
            (side.take_while(|c| c.is_alphanumeric() || is_combining_mark(**c)).count(), spaced)
        };
        let (left, space_before) = word(&mut chars.iter().take(at).rev());
        let (right, space_after) = word(&mut chars.iter().skip(at + 1));
        left > 1 && right > 1 && (space_before || !space_after)
    })
}

fn cut(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    if chars.len() <= MAX_SHOWN {
        return name.to_string();
    }
    let joined = |c: &char| is_combining_mark(*c) || crate::common::text_rules::is_hidden(*c);
    let mut end = MAX_SHOWN - 1;
    while end > 0 && (chars.get(end).is_some_and(joined) || chars.get(end - 1) == Some(&'\u{200D}')) {
        end -= 1;
    }
    format!("{}…", chars.iter().take(end).collect::<String>().trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_names_show_as_written() {
        for name in [
            "Karim Benali", "J.R.R. Tolkien", "Dr. Martin", "J.Martin", "Jean-Pierre Lefèvre-Durand", "O'Connor", "Łukasz Żółć", "佐藤 さくら",
            "Σοφία", "Олена", "Andrew W Williams", "Count Eddy", "Papa 2024", "Zoé 🌸", "Gal·la", "Anne et Marc", "Nguyễn Thị Hương", "Papa",
        ] {
            assert_eq!(shown_name(name).as_deref(), Some(name));
        }
    }

    #[test]
    fn a_name_that_passes_for_something_else_does_not_show() {
        for name in [
            "", "   ", "\u{200B}", "\u{3164}", "karim@exemple.fr", "karim＠exemple", "karim﹫x", "a/b", "a∕b", "a⁄b", "www exemple", "W W W exemple",
            "ｗｗｗ exemple", "exemple.com", "exemple .com", "exemple . com", "exemple．com", "exemple。com", "exemple․com", "06 12 34 56 78", "123456",
            "１２３４５６", "٠١٢٣٤٥", "Counted", "COUNTED support", "Équipe Counted", "Соunted", "C o u n t e d", "C.o.u.n.t.e.d", "Coun ted", "Coun\u{200B}ted",
            "Karim ✓", "Karim ✅", "Karim ☑️", "🛡️ Karim", "Karim 🔒", "Karim ✔︎",
        ] {
            assert_eq!(shown_name(name), None, "{name:?}");
        }
    }

    #[test]
    fn hidden_characters_go_and_spaces_fold() {
        assert_eq!(shown_name("  Karim \u{202E}\n Benali\u{2066} ").as_deref(), Some("Karim Benali"));
    }

    #[test]
    fn a_long_name_is_cut_on_a_whole_character() {
        let long = shown_name(&"é".repeat(60)).unwrap_or_default();
        assert_eq!(long.chars().count(), 40);
        assert!(long.ends_with('…'));
        let marked = shown_name(&"e\u{0301}".repeat(40)).unwrap_or_default();
        assert!(marked.trim_end_matches('…').ends_with('\u{0301}'), "{marked:?}");
        let family = shown_name(&format!("{}👩\u{200D}👧", "a".repeat(37))).unwrap_or_default();
        assert_eq!(family.chars().count(), 40, "exactly forty stay whole");
        let split = shown_name(&format!("{}👩\u{200D}👧bc", "a".repeat(38))).unwrap_or_default();
        assert_eq!(split, format!("{}…", "a".repeat(38)));
    }
}
