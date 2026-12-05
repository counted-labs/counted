use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use serde::{Deserialize, Serialize};

pub const PREFIX: &str = "s2.";
pub const MAX_FRAGMENT: usize = 4096;
pub const MAX_NAME: usize = 40;
pub const MAX_TEXT: usize = 120;
pub const MAX_SHORT: usize = 20;

/// The instruction presets, as stable ids; the page translates them.
pub const RULES: [&str; 5] = ["main", "occasion", "devine", "emballage", "mot"];

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Event {
    #[serde(rename = "n")]
    pub name: String,
    #[serde(rename = "d", default, skip_serializing_if = "String::is_empty")]
    pub date: String,
    #[serde(rename = "b", default, skip_serializing_if = "String::is_empty")]
    pub budget: String,
    #[serde(rename = "c", default, skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<String>,
    #[serde(rename = "x", default, skip_serializing_if = "String::is_empty")]
    pub other: String,
}

/// What one person's link carries. `all` holds every pair when the draw is revealed, else nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reveal {
    pub event: Event,
    pub giver: String,
    pub receivers: Vec<String>,
    pub all: Vec<(String, Vec<String>)>,
}

/// Trimmed, cut, and with no control character: a line break or tab would add a field to a link.
pub fn clip(text: &str, max: usize) -> String {
    let flat: String = text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    cap(flat.trim(), max)
}

/// While typing: a length cap only, so a space typed at the end stays.
pub fn cap(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

impl Event {
    pub fn trimmed(&self) -> Event {
        Event { name: clip(&self.name, MAX_NAME), budget: clip(&self.budget, MAX_SHORT), other: clip(&self.other, MAX_TEXT), ..self.clone() }
    }
}

fn pair_line(giver: &str, receivers: &[String]) -> String {
    std::iter::once(giver).chain(receivers.iter().map(String::as_str)).collect::<Vec<_>>().join("\t")
}

fn parse_pair(line: &str) -> (String, Vec<String>) {
    let mut names = line.split('\t').map(String::from);
    (names.next().unwrap_or_default(), names.collect())
}

/// One field per line: name, date, budget, instructions as digits, free line, then the giver and
/// receivers, then every pair when revealed, names tab-separated. Half the length of JSON.
pub fn encode(reveal: &Reveal) -> String {
    let e = &reveal.event;
    let rules: String = e.rules.iter().filter_map(|id| RULES.iter().position(|r| r == id)).map(|i| char::from(b'0' + i as u8)).collect();
    let mut lines = vec![e.name.clone(), e.date.clone(), e.budget.clone(), rules, e.other.clone(), pair_line(&reveal.giver, &reveal.receivers)];
    lines.extend(reveal.all.iter().map(|(g, rs)| pair_line(g, rs)));
    format!("{PREFIX}{}", URL_SAFE_NO_PAD.encode(lines.join("\n")))
}

/// `None` for anything but a well-formed link within every cap: the fragment is input anyone can
/// craft and send.
pub fn decode(fragment: &str) -> Option<Reveal> {
    let fragment = fragment.strip_prefix('#').unwrap_or(fragment);
    if fragment.len() > MAX_FRAGMENT {
        return None;
    }
    let bytes = URL_SAFE_NO_PAD.decode(fragment.strip_prefix(PREFIX)?).ok()?;
    let text = String::from_utf8(bytes).ok()?;
    let mut lines = text.split('\n');
    let mut field = || lines.next().map(String::from);
    let (name, date, budget, digits, other, mine) = (field()?, field()?, field()?, field()?, field()?, field()?);
    let rules = digits.chars().map(|c| c.to_digit(10).and_then(|i| RULES.get(i as usize)).map(|id| id.to_string())).collect::<Option<Vec<_>>>()?;
    let (giver, receivers) = parse_pair(&mine);
    let reveal = Reveal { event: Event { name, date, budget, rules, other }, giver, receivers, all: lines.map(parse_pair).collect() };
    within_caps(&reveal).then_some(reveal)
}

fn text_ok(text: &str, max: usize) -> bool {
    text.chars().count() <= max && !text.chars().any(char::is_control)
}

fn name_ok(name: &str) -> bool {
    !name.trim().is_empty() && text_ok(name, MAX_NAME)
}

fn receivers_ok(giver: &str, receivers: &[String]) -> bool {
    (1..=2).contains(&receivers.len())
        && receivers.iter().all(|r| name_ok(r) && r != giver)
        && (receivers.len() < 2 || receivers[0] != receivers[1])
}

fn within_caps(r: &Reveal) -> bool {
    let e = &r.event;
    name_ok(&e.name)
        && text_ok(&e.date, MAX_SHORT)
        && (e.date.is_empty() || shared::time::Date::parse_ymd(&e.date).is_some())
        && text_ok(&e.budget, MAX_SHORT)
        && text_ok(&e.other, MAX_TEXT)
        && e.rules.len() <= RULES.len()
        && e.rules.iter().all(|id| RULES.contains(&id.as_str()))
        && e.rules.iter().enumerate().all(|(i, id)| !e.rules[..i].contains(id))
        && name_ok(&r.giver)
        && receivers_ok(&r.giver, &r.receivers)
        && r.all.len() <= super::draw::MAX_PEOPLE
        && r.all.iter().all(|(g, rs)| name_ok(g) && receivers_ok(g, rs))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Reveal {
        Reveal {
            event: Event {
                name: "Noël en famille".into(),
                date: "2026-12-24".into(),
                budget: "30 €".into(),
                rules: vec!["main".into(), "devine".into()],
                other: "Thème : rétro".into(),
            },
            giver: "Malik".into(),
            receivers: vec!["Inès".into()],
            all: vec![],
        }
    }

    #[test]
    fn boot_js_hides_the_organiser_for_this_link_prefix() {
        assert!(crate::common::BOOT_JS_SOURCE.contains(&format!("location.hash.slice(0, {}) === '#{PREFIX}'", PREFIX.len() + 1)));
    }

    #[test]
    fn a_link_is_short() {
        assert!(encode(&sample()).len() <= 90, "{}", encode(&sample()).len());
    }

    #[test]
    fn a_line_break_or_tab_can_never_add_a_field() {
        assert_eq!(clip("Léa\tMalik\nHugo", MAX_NAME), "Léa Malik Hugo");
        let crafted = format!("{PREFIX}{}", URL_SAFE_NO_PAD.encode("Noël\n\n\n\n\nMalik\tInès\u{1}"));
        assert_eq!(decode(&crafted), None);
        let extra_field = format!("{PREFIX}{}", URL_SAFE_NO_PAD.encode("Noël\n\n\n9\n\nMalik\tInès"));
        assert_eq!(decode(&extra_field), None);
        let repeated_rule = format!("{PREFIX}{}", URL_SAFE_NO_PAD.encode("Noël\n\n\n00\n\nMalik\tInès"));
        assert_eq!(decode(&repeated_rule), None);
    }

    #[test]
    fn a_link_round_trips_and_is_never_a_project_key() {
        let link = encode(&sample());
        assert!(link.starts_with("s2."));
        assert!(crate::crypto::key_from_fragment(&link).is_err());
        assert_eq!(decode(&link), Some(sample()));
        assert_eq!(decode(&format!("#{link}")), Some(sample()));
        let mut revealed = sample();
        revealed.receivers = vec!["Inès".into(), "Hugo".into()];
        revealed.all = vec![("Malik".into(), vec!["Inès".into(), "Hugo".into()]), ("Inès".into(), vec!["Malik".into(), "Léa".into()])];
        assert_eq!(decode(&encode(&revealed)), Some(revealed));
    }

    #[test]
    fn a_malformed_or_oversized_fragment_is_refused() {
        let encoded = |r: &Reveal| encode(r);
        assert_eq!(decode(""), None);
        assert_eq!(decode("s2."), None);
        assert_eq!(decode("s2.!!!"), None);
        assert_eq!(decode(&format!("s1.{}", &encoded(&sample())[3..])), None);
        assert_eq!(decode(&format!("s2.{}", URL_SAFE_NO_PAD.encode("{\"e\":1}"))), None);
        assert_eq!(decode(&format!("s2.{}", "A".repeat(MAX_FRAGMENT))), None);

        let refused = |change: fn(&mut Reveal)| {
            let mut r = sample();
            change(&mut r);
            decode(&encoded(&r))
        };
        assert_eq!(refused(|r| r.giver = String::new()), None);
        assert_eq!(refused(|r| r.giver = "x".repeat(MAX_NAME + 1)), None);
        assert_eq!(refused(|r| r.receivers = vec![]), None);
        assert_eq!(refused(|r| r.receivers = vec!["a".into(), "b".into(), "c".into()]), None);
        assert_eq!(refused(|r| r.receivers = vec!["Inès".into(), "Inès".into()]), None);
        assert_eq!(refused(|r| r.receivers = vec!["Malik".into()]), None);
        assert_eq!(refused(|r| r.event.name = "   ".into()), None);
        assert_eq!(refused(|r| r.event.date = "24/12".into()), None);
        assert_eq!(refused(|r| r.event.other = "x".repeat(MAX_TEXT + 1)), None);
        assert_eq!(refused(|r| r.event.rules = vec!["<script>".into()]).map(|r| r.event.rules), Some(vec![]));
        assert_eq!(refused(|r| r.all = vec![("a".into(), vec!["a".into()])]), None);
    }

    #[test]
    fn clip_trims_and_cuts_on_characters() {
        assert_eq!(clip("  Léa  ", 40), "Léa");
        assert_eq!(clip("ééééé", 3), "ééé");
    }
}
