use serde::{Deserialize, Serialize};
use shared::time::Date;

use super::draw::{self, MAX_PEOPLE, MIN_PEOPLE};
use super::link::{clip, Event, Reveal, MAX_NAME};
use crate::common::persist;

const KEY: &str = "counted_santa";
const LABEL: &str = "secret santa";
const KEEP_DAYS: i64 = 30;

/// The organiser's event, kept in this browser alone under its own key: never `LocalStorageState`,
/// so a failed write can only lose this.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Draft {
    pub event: Event,
    pub organiser_in: bool,
    pub organiser: String,
    pub others: Vec<String>,
    pub avoid: Vec<(String, String)>,
    pub revealed: bool,
    pub per_person: usize,
    #[serde(default)]
    pub result: Option<Vec<Vec<usize>>>,
    #[serde(default)]
    pub drawn_on: String,
    #[serde(default)]
    pub sent: Vec<Sent>,
}

/// What the organiser did with a person's link: a copy is not a send.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
pub enum Sent {
    #[default]
    Not,
    Shared,
    Copied,
}

impl Default for Draft {
    fn default() -> Self {
        Draft {
            event: Event::default(),
            organiser_in: true,
            organiser: String::new(),
            others: Vec::new(),
            avoid: Vec::new(),
            revealed: false,
            per_person: 1,
            result: None,
            drawn_on: String::new(),
            sent: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Problem {
    NoName,
    TooFew,
    TooMany,
    SameName,
    NoDraw,
}

fn same(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

impl Draft {
    /// Everyone in the draw, the organiser first when taking part.
    pub fn people(&self) -> Vec<String> {
        let organiser = self.organiser_in.then(|| clip(&self.organiser, MAX_NAME)).filter(|n| !n.is_empty());
        organiser.into_iter().chain(self.others.iter().map(|n| clip(n, MAX_NAME))).filter(|n| !n.is_empty()).collect()
    }

    pub fn add_person(&mut self, name: &str) -> Result<(), Problem> {
        let name = clip(name, MAX_NAME);
        if name.is_empty() {
            return Err(Problem::NoName);
        }
        let people = self.people();
        if people.iter().any(|p| same(p, &name)) {
            return Err(Problem::SameName);
        }
        if people.len() >= MAX_PEOPLE {
            return Err(Problem::TooMany);
        }
        self.others.push(name);
        Ok(())
    }

    pub fn remove_person(&mut self, name: &str) {
        self.others.retain(|n| n != name);
        self.avoid.retain(|(a, b)| a != name && b != name);
    }

    pub fn add_pair(&mut self, a: &str, b: &str) {
        let known = self.people();
        let known = |n: &str| known.iter().any(|p| p == n);
        if a != b && known(a) && known(b) && !self.avoid.iter().any(|(x, y)| (x == a && y == b) || (x == b && y == a)) {
            self.avoid.push((a.to_string(), b.to_string()));
        }
    }

    /// Records what was done with person `i`'s link; a later copy never hides a share.
    pub fn mark(&mut self, i: usize, done: Sent) {
        if let Some(s) = self.sent.get_mut(i) {
            if *s != Sent::Shared {
                *s = done;
            }
        }
    }

    /// Who can be paired with `other`: never `other`, nor anyone already paired with them.
    pub fn pair_options(&self, other: &str) -> Vec<String> {
        let paired = |p: &str| self.avoid.iter().any(|(a, b)| (a == other && b == p) || (b == other && a == p));
        self.people().into_iter().filter(|p| p != other && !paired(p)).collect()
    }

    /// The people step can move on: a name for the organiser when taking part, 4 to 50 people, no
    /// two alike.
    pub fn people_problem(&self) -> Option<Problem> {
        if self.organiser_in && clip(&self.organiser, MAX_NAME).is_empty() {
            return Some(Problem::NoName);
        }
        let people = self.people();
        if people.len() < MIN_PEOPLE {
            return Some(Problem::TooFew);
        }
        if people.len() > MAX_PEOPLE {
            return Some(Problem::TooMany);
        }
        let duplicated = people.iter().enumerate().any(|(i, a)| people[..i].iter().any(|b| same(a, b)));
        duplicated.then_some(Problem::SameName)
    }

    fn avoid_indexes(&self, people: &[String]) -> Vec<(usize, usize)> {
        let index = |n: &str| people.iter().position(|p| p == n);
        self.avoid.iter().filter_map(|(a, b)| Some((index(a)?, index(b)?))).collect()
    }

    pub fn run_draw(&mut self, today: Date, below: impl FnMut(usize) -> usize) -> Result<(), Problem> {
        if let Some(problem) = self.people_problem() {
            return Err(problem);
        }
        let people = self.people();
        let result = draw::draw(people.len(), &self.avoid_indexes(&people), self.per_person, below).ok_or(Problem::NoDraw)?;
        self.sent = vec![Sent::Not; people.len()];
        self.result = Some(result);
        self.drawn_on = today.ymd();
        Ok(())
    }

    /// What person `i`'s link carries.
    pub fn reveal_for(&self, i: usize) -> Option<Reveal> {
        let people = self.people();
        let result = self.result.as_ref()?;
        let names = |rs: &Vec<usize>| rs.iter().filter_map(|&r| people.get(r).cloned()).collect::<Vec<_>>();
        Some(Reveal {
            event: self.event.trimmed(),
            giver: people.get(i)?.clone(),
            receivers: names(result.get(i)?),
            all: if self.revealed { people.iter().zip(result).map(|(g, rs)| (g.clone(), names(rs))).collect() } else { Vec::new() },
        })
    }

    pub fn expired(&self, today: Date) -> bool {
        self.result.is_some() && Date::parse_ymd(&self.drawn_on).is_none_or(|d| today.days_since(d) > KEEP_DAYS)
    }
}

pub fn load(today: Date) -> Draft {
    let draft: Draft = persist::read_json(KEY);
    if draft.expired(today) { Draft::default() } else { draft }
}

pub fn save(draft: &Draft) -> bool {
    persist::write_json(KEY, LABEL, draft)
}

pub fn forget() {
    persist::remove_store(KEY);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(s: &str) -> Date {
        Date::parse_ymd(s).unwrap()
    }

    fn five() -> Draft {
        let mut d = Draft { organiser: "Léa".into(), event: Event { name: "Noël".into(), ..Default::default() }, ..Default::default() };
        for n in ["Malik", "Chloé", "Hugo", "Inès"] {
            d.add_person(n).unwrap();
        }
        d
    }

    #[test]
    fn the_organiser_comes_first_only_when_taking_part() {
        let mut d = five();
        assert_eq!(d.people(), ["Léa", "Malik", "Chloé", "Hugo", "Inès"]);
        d.organiser_in = false;
        assert_eq!(d.people(), ["Malik", "Chloé", "Hugo", "Inès"]);
        assert_eq!(d.people_problem(), None);
        d.remove_person("Inès");
        assert_eq!(d.people_problem(), Some(Problem::TooFew));
    }

    #[test]
    fn names_are_unique_trimmed_and_required() {
        let mut d = five();
        assert_eq!(d.add_person("  malik "), Err(Problem::SameName));
        assert_eq!(d.add_person("   "), Err(Problem::NoName));
        assert_eq!(d.add_person("léa"), Err(Problem::SameName));
        d.organiser = String::new();
        assert_eq!(d.people_problem(), Some(Problem::NoName));
    }

    #[test]
    fn a_pair_to_avoid_is_kept_once_and_goes_with_its_person() {
        let mut d = five();
        d.add_pair("Léa", "Malik");
        d.add_pair("Malik", "Léa");
        d.add_pair("Léa", "Léa");
        d.add_pair("Léa", "Nobody");
        assert_eq!(d.avoid, [("Léa".to_string(), "Malik".to_string())]);
        d.remove_person("Malik");
        assert!(d.avoid.is_empty());
    }

    #[test]
    fn a_copied_link_says_copied_and_a_shared_one_stays_shared() {
        let mut d = five();
        d.run_draw(day("2026-12-04"), draw::os_below).unwrap();
        d.mark(1, Sent::Copied);
        d.mark(2, Sent::Shared);
        d.mark(2, Sent::Copied);
        assert_eq!(d.sent[..3], [Sent::Not, Sent::Copied, Sent::Shared]);
        d.mark(1, Sent::Shared);
        assert_eq!(d.sent[1], Sent::Shared);
        d.mark(99, Sent::Copied);
    }

    #[test]
    fn a_pair_never_offers_the_same_person_twice_nor_a_pair_already_kept() {
        let mut d = five();
        d.add_pair("Léa", "Malik");
        assert_eq!(d.pair_options("Léa"), ["Chloé", "Hugo", "Inès"]);
        assert_eq!(d.pair_options("Malik"), ["Chloé", "Hugo", "Inès"]);
        assert_eq!(d.pair_options("Hugo"), ["Léa", "Malik", "Chloé", "Inès"]);
        assert_eq!(d.pair_options(""), d.people());
    }

    #[test]
    fn each_link_carries_its_own_result_and_the_pairs_only_when_revealed() {
        let mut d = five();
        d.add_pair("Léa", "Malik");
        d.run_draw(day("2026-12-04"), draw::os_below).unwrap();
        let people = d.people();
        let mut received = Vec::new();
        for (i, person) in people.iter().enumerate() {
            let r = d.reveal_for(i).unwrap();
            assert_eq!(&r.giver, person);
            assert_eq!(r.receivers.len(), 1);
            assert_ne!(r.receivers[0], r.giver);
            assert!(r.all.is_empty());
            received.push(r.receivers[0].clone());
        }
        assert_ne!(received[0], "Malik");
        assert_ne!(received[1], "Léa");
        received.sort();
        let mut sorted = people.clone();
        sorted.sort();
        assert_eq!(received, sorted);
        d.revealed = true;
        assert_eq!(d.reveal_for(0).unwrap().all.len(), 5);
        assert!(crate::santa::link::decode(&crate::santa::link::encode(&d.reveal_for(0).unwrap())).is_some());
    }

    #[test]
    fn fields_keep_their_spaces_while_typed_and_links_carry_them_trimmed() {
        let mut d = five();
        d.event.name = "Noël en ".into();
        d.event.budget = " 30 € ".into();
        d.event.other = " thème rétro ".into();
        d.run_draw(day("2026-12-04"), draw::os_below).unwrap();
        let event = d.reveal_for(0).unwrap().event;
        assert_eq!((event.name.as_str(), event.budget.as_str(), event.other.as_str()), ("Noël en", "30 €", "thème rétro"));
    }

    #[test]
    fn a_draw_is_forgotten_thirty_days_after_it_was_made() {
        let mut d = five();
        assert!(!d.expired(day("2030-01-01")));
        d.run_draw(day("2026-12-04"), draw::os_below).unwrap();
        assert!(!d.expired(day("2027-01-03")));
        assert!(d.expired(day("2027-01-04")));
    }

    #[test]
    fn too_few_people_never_draw() {
        let mut d = Draft { organiser: "Léa".into(), ..Default::default() };
        d.add_person("Malik").unwrap();
        assert_eq!(d.run_draw(day("2026-12-04"), draw::os_below), Err(Problem::TooFew));
        assert_eq!(d.result, None);
    }
}
