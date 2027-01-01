//! The user's own categories across projects (docs/plans/category-stats.md): one row per name, and
//! the names the user chose to count together. A group is personal: it holds category ids in this
//! device's store, changes only the all-projects statistics, and never writes to a project.

use std::collections::{BTreeMap, HashMap, HashSet};

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use shared::ProjectPayload;
use uuid::Uuid;

use super::custom::ProjectCategories;
use super::normalize;
use crate::common::text_rules::is_pictographic;
use crate::common::{key_of, read_from_ls, update_ls, Flash, LocalStorageState};
use crate::crypto::decrypt_json;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct CategoryRef {
    pub project: Uuid,
    pub id: String,
}

/// Each group's first category names it. A category is in one group at most.
pub type CategoryGroups = Vec<Vec<CategoryRef>>;

/// What makes two names one: letters and digits without case or accents, and any symbol or emoji.
/// Spacing and punctuation do not count. "C++" is not "C#", nor "Courses 🐶" "Courses 👶".
pub fn name_key(name: &str) -> String {
    let symbols: String = name.chars().filter(|c| is_pictographic(*c) || "+#%=*@$£¥¢¤".contains(*c) || matches!(*c, '\u{20A0}'..='\u{20CF}')).collect();
    let words = normalize(name).join(" ");
    match (words.is_empty(), symbols.is_empty()) {
        (true, true) => name.trim().to_string(),
        (_, true) => words,
        _ => format!("{words} {symbols}"),
    }
}

/// One name, and every category that carries it.
#[derive(Clone, Debug, PartialEq)]
pub struct OwnName {
    pub key: String,
    pub name: String,
    /// The parent its first category declares.
    pub parent: &'static str,
    /// The emoji its categories agree on.
    pub emoji: Option<String>,
    pub refs: Vec<CategoryRef>,
}

/// The custom categories and the renamed built-ins of `held`, by [`name_key`]. The spelling is that
/// of the lowest project id, so it changes with neither the period nor the map's order.
pub fn own_names(held: &HashMap<Uuid, ProjectCategories>) -> BTreeMap<String, OwnName> {
    let mut projects: Vec<(&Uuid, &ProjectCategories)> = held.iter().collect();
    projects.sort_by_key(|(id, _)| **id);
    let mut names: BTreeMap<String, OwnName> = BTreeMap::new();
    for (project, categories) in projects {
        for entry in categories.entries().iter().filter(|e| !e.deleted && !e.hidden) {
            let Some(name) = &entry.name else { continue };
            let key = name_key(name);
            let reference = CategoryRef { project: *project, id: entry.id.clone() };
            match names.get_mut(&key) {
                Some(own) => {
                    if own.emoji != entry.emoji {
                        own.emoji = None;
                    }
                    own.refs.push(reference);
                }
                None => {
                    names.insert(key.clone(), OwnName { key, name: name.clone(), parent: entry.parent, emoji: entry.emoji.clone(), refs: vec![reference] });
                }
            }
        }
    }
    names
}

impl OwnName {
    pub fn projects(&self) -> Vec<Uuid> {
        let mut projects: Vec<Uuid> = self.refs.iter().map(|r| r.project).collect();
        projects.dedup();
        projects
    }
}

fn keys_by_ref(names: &BTreeMap<String, OwnName>) -> HashMap<&CategoryRef, &String> {
    names.iter().flat_map(|(key, own)| own.refs.iter().map(move |r| (r, key))).collect()
}

/// Every name once, in rows: a group's names, the one that names it first, or a name on its own.
/// A category that is gone counts for nothing; two groups that came to share a name are one row.
pub fn rows(names: &BTreeMap<String, OwnName>, groups: &CategoryGroups) -> Vec<Vec<String>> {
    let key_of_ref = keys_by_ref(names);
    let mut out: Vec<Vec<String>> = Vec::new();
    for group in groups {
        let mut keys: Vec<String> = Vec::new();
        for key in group.iter().filter_map(|r| key_of_ref.get(r)) {
            if !keys.contains(key) {
                keys.push((*key).clone());
            }
        }
        let (mut joined, rest): (Vec<_>, Vec<_>) = out.into_iter().partition(|row| row.iter().any(|k| keys.contains(k)));
        out = rest;
        joined.push(keys);
        let mut row: Vec<String> = Vec::new();
        for key in joined.into_iter().flatten() {
            if !row.contains(&key) {
                row.push(key);
            }
        }
        if !row.is_empty() {
            out.push(row);
        }
    }
    let grouped: HashSet<&String> = out.iter().flatten().collect();
    let alone: Vec<Vec<String>> = names.keys().filter(|k| !grouped.contains(k)).map(|k| vec![k.clone()]).collect();
    out.extend(alone);
    out
}

fn refs_of(names: &BTreeMap<String, OwnName>, keys: &[String]) -> Vec<CategoryRef> {
    keys.iter().filter_map(|k| names.get(k)).flat_map(|own| own.refs.iter().cloned()).collect()
}

fn without(groups: &CategoryGroups, refs: &[CategoryRef]) -> CategoryGroups {
    groups.iter().map(|g| g.iter().filter(|r| !refs.contains(r)).cloned().collect()).collect()
}

/// Two names or more. A category this device could not read just now may be one of them.
fn is_group(group: &[CategoryRef], key_of_ref: &HashMap<&CategoryRef, &String>) -> bool {
    let known = group.iter().filter_map(|r| key_of_ref.get(r)).collect::<HashSet<_>>().len();
    known > 1 || group.len() > 1 && group.iter().any(|r| !key_of_ref.contains_key(r))
}

fn kept(names: &BTreeMap<String, OwnName>, groups: CategoryGroups) -> CategoryGroups {
    let key_of_ref = keys_by_ref(names);
    groups.into_iter().filter(|g| is_group(g, &key_of_ref)).collect()
}

/// `child`'s row counted with `target`'s, which keeps its name.
pub fn join(names: &BTreeMap<String, OwnName>, groups: &CategoryGroups, target: &[String], child: &[String]) -> CategoryGroups {
    let key_of_ref = keys_by_ref(names);
    let mut group = refs_of(names, target);
    group.extend(refs_of(names, child).into_iter().filter(|r| !group.contains(r)).collect::<Vec<_>>());
    let unread: Vec<CategoryRef> = groups
        .iter()
        .filter(|g| g.iter().any(|r| group.contains(r)))
        .flatten()
        .filter(|r| !key_of_ref.contains_key(r))
        .cloned()
        .collect();
    group.extend(unread);
    let mut out = kept(names, without(groups, &group));
    out.push(group);
    kept(names, out)
}

/// `keys` back on rows of their own. A group left with one name is no group.
pub fn separate(names: &BTreeMap<String, OwnName>, groups: &CategoryGroups, keys: &[String]) -> CategoryGroups {
    kept(names, without(groups, &refs_of(names, keys)))
}

/// `groups` without the categories that are gone: those of a project this device left, and those
/// `held`'s projects no longer list. A project `held` lacks was not read, so it is not judged. When
/// the category naming a group is gone, the same name in another project still names it, then the
/// name grouped next.
pub fn settled(
    groups: &CategoryGroups,
    held: &HashMap<Uuid, ProjectCategories>,
    joined: &HashSet<Uuid>,
) -> CategoryGroups {
    let names = own_names(held);
    let key_of_ref = keys_by_ref(&names);
    let gone = |r: &CategoryRef| !joined.contains(&r.project) || (held.contains_key(&r.project) && !key_of_ref.contains_key(r));
    groups
        .iter()
        .map(|group| group.iter().filter(|r| !gone(r)).cloned().collect::<Vec<_>>())
        .filter(|g| is_group(g, &key_of_ref))
        .collect()
}

/// What `change` makes of the stored groups, and a toast that takes it back while nothing else has changed the groups since.
pub fn regroup(ls: Signal<LocalStorageState>, mut flash: Signal<Option<Flash>>, message: String, change: impl FnOnce(&CategoryGroups) -> CategoryGroups) {
    let before = read_from_ls().category_groups;
    let next = change(&before);
    update_ls(ls, |s| s.category_groups = next.clone());
    if read_from_ls().category_groups != next {
        return;
    }
    flash.set(Some(Flash::undoable(message, move || {
        if read_from_ls().category_groups == next {
            update_ls(ls, |s| s.category_groups = before.clone());
        }
    })));
}

/// The name and the categories of every project this device can read without asking the server.
pub fn held_projects(ls: &LocalStorageState) -> HashMap<Uuid, (String, ProjectCategories)> {
    ls.projects
        .iter()
        .filter_map(|p| {
            let payload = decrypt_json::<ProjectPayload>(&key_of(p)?, &p.cached_project.as_ref()?.payload).ok()?;
            Some((p.project_id, (payload.name.clone(), ProjectCategories::from_payload(&payload))))
        })
        .collect()
}

/// Where one category is counted, seen from its project.
#[derive(Clone, Debug, PartialEq)]
pub struct CountedWith {
    /// The names it is counted with, the one naming the group first, and their projects.
    pub others: Vec<(String, Vec<Uuid>)>,
    /// What "Dissocier" takes out: this name, or the whole group from the category naming it.
    pub keys: Vec<String>,
}

pub fn counted_with(names: &BTreeMap<String, OwnName>, groups: &CategoryGroups, project: Uuid, id: &str) -> Option<CountedWith> {
    let own = names.values().find(|own| own.refs.iter().any(|r| r.project == project && r.id == id))?;
    let row = rows(names, groups).into_iter().find(|row| row.contains(&own.key)).filter(|row| row.len() > 1)?;
    let others = row.iter().filter(|k| **k != own.key).filter_map(|k| names.get(k)).map(|o| (o.name.clone(), o.projects())).collect();
    let keys = if row[0] == own.key { row } else { vec![own.key.clone()] };
    Some(CountedWith { others, keys })
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use serde_json::json;

    fn p(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    fn id(n: u32) -> String {
        format!("c-{n:08x}")
    }

    fn at(project: u128, n: u32) -> CategoryRef {
        CategoryRef { project: p(project), id: id(n) }
    }

    fn cats(list: &[(u32, &str)]) -> ProjectCategories {
        let items: Vec<_> = list.iter().map(|(n, name)| json!({ "id": id(*n), "name": name, "parent": "Nourriture" })).collect();
        ProjectCategories::from_value(Some(&json!(items)))
    }

    fn held(list: &[(u128, &[(u32, &str)])]) -> HashMap<Uuid, ProjectCategories> {
        list.iter().map(|(project, c)| (p(*project), cats(c))).collect()
    }

    fn sample() -> HashMap<Uuid, ProjectCategories> {
        held(&[(1, &[(1, "Courses"), (2, "Restaurant")]), (2, &[(1, "course")]), (3, &[(1, "Les courses"), (2, "COURSES")])])
    }

    fn keys(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_name_is_one_whatever_its_case_accents_spacing_and_punctuation() {
        assert_eq!(name_key("Épicerie"), name_key(" epicerie "));
        assert_eq!(name_key("Vet, chat"), name_key("vet  chat"));
        assert_eq!(name_key("❤️ Dons"), name_key("Dons ❤"));
        for (a, b) in [("C++", "C#"), ("Courses 🐶", "Courses 👶"), ("Courses", "Course"), ("🐈", "🐕"), ("Courses", "Courses 🐶")] {
            assert_ne!(name_key(a), name_key(b), "{a} is not {b}");
        }
        assert_eq!(name_key("🐈"), " 🐈");
        assert_eq!(name_key("--"), "--");
    }

    #[test]
    fn the_same_name_in_two_projects_is_one_spelled_as_in_the_lowest() {
        let names = own_names(&sample());
        assert_eq!(names["courses"].name, "Courses");
        assert_eq!(names["courses"].refs, vec![at(1, 1), at(3, 2)]);
        assert_eq!(names.len(), 4);
    }

    #[test]
    fn a_renamed_builtin_is_yours_and_a_hidden_or_deleted_one_is_not() {
        let list = json!([
            { "id": "Services", "name": "Enfants" },
            { "id": "Transport", "emoji": "🚲" },
            { "id": "Loisirs", "name": "Sorties", "hidden": true },
            { "id": "c-00000001", "name": "Vieux", "parent": "Autres", "deleted": true },
            { "id": "c-00000002", "parent": "Autres" },
        ]);
        let names = own_names(&HashMap::from([(p(1), ProjectCategories::from_value(Some(&list)))]));
        assert_eq!(names.keys().collect::<Vec<_>>(), ["enfants"]);
    }

    #[test]
    fn joining_groups_nests_nothing_and_the_target_keeps_its_name() {
        let names = own_names(&sample());
        let one = join(&names, &vec![], &keys(&["courses"]), &keys(&["course"]));
        assert_eq!(rows(&names, &one)[0], keys(&["courses", "course"]));
        let two = join(&names, &one, &keys(&["les courses"]), &keys(&["courses", "course"]));
        assert_eq!(two.len(), 1);
        assert_eq!(rows(&names, &two)[0], keys(&["les courses", "courses", "course"]));
    }

    #[test]
    fn separating_the_last_name_ends_the_group() {
        let names = own_names(&sample());
        let three = join(&names, &join(&names, &vec![], &keys(&["courses"]), &keys(&["course"])), &keys(&["courses", "course"]), &keys(&["les courses"]));
        let two = separate(&names, &three, &keys(&["course"]));
        assert_eq!(rows(&names, &two)[0], keys(&["courses", "les courses"]));
        assert!(separate(&names, &two, &keys(&["les courses"])).is_empty());
        assert!(separate(&names, &three, &keys(&["courses", "course", "les courses"])).is_empty());
    }

    #[test]
    fn a_rename_inside_a_project_keeps_the_link() {
        let groups = join(&own_names(&sample()), &vec![], &keys(&["courses"]), &keys(&["course"]));
        let mut later = sample();
        later.insert(p(2), cats(&[(1, "Supermarché")]));
        assert_eq!(rows(&own_names(&later), &groups)[0], keys(&["courses", "supermarche"]));
    }

    #[test]
    fn when_the_naming_category_is_deleted_the_next_name_takes_over() {
        let first = held(&[(1, &[(1, "Courses")]), (2, &[(1, "course")]), (3, &[(1, "Les courses")])]);
        let names = own_names(&first);
        let groups = join(&names, &join(&names, &vec![], &keys(&["courses"]), &keys(&["course"])), &keys(&["courses", "course"]), &keys(&["les courses"]));
        let mut later = first.clone();
        later.insert(p(1), cats(&[]));
        let joined = HashSet::from([p(1), p(2), p(3)]);
        assert_eq!(settled(&groups, &later, &joined), vec![vec![at(2, 1), at(3, 1)]]);
        assert_eq!(settled(&groups, &first, &joined), groups, "a living name is never replaced");
    }

    #[test]
    fn a_naming_name_alive_in_another_project_still_names_the_group() {
        let first = held(&[(1, &[(1, "Courses")]), (2, &[(1, "Supermarché")]), (3, &[(1, "Courses")])]);
        let names = own_names(&first);
        let groups = join(&names, &vec![], &keys(&["courses"]), &keys(&["supermarche"]));
        let left = settled(&groups, &first, &HashSet::from([p(2), p(3)]));
        assert_eq!(left, vec![vec![at(3, 1), at(2, 1)]]);
    }

    #[test]
    fn a_currency_sign_is_part_of_the_name() {
        let names: HashSet<String> = ["Cash", "Cash €", "Cash ¥", "Cash ₹", "Cash $"].iter().map(|n| name_key(n)).collect();
        assert_eq!(names.len(), 5);
    }

    #[test]
    fn a_left_project_drops_out_and_one_not_read_does_not() {
        let names = own_names(&sample());
        let groups = join(&names, &vec![], &keys(&["courses"]), &keys(&["course"]));
        let mut read = sample();
        read.remove(&p(2));
        let everywhere = HashSet::from([p(1), p(2), p(3)]);
        assert_eq!(settled(&groups, &read, &everywhere), groups, "a failed sync takes nothing out");
        assert!(settled(&groups, &read, &HashSet::from([p(1), p(3)])).is_empty());
    }

    #[test]
    fn grouping_while_a_project_is_not_read_keeps_its_links() {
        let groups = join(&own_names(&sample()), &vec![], &keys(&["courses"]), &keys(&["course"]));
        let mut read = sample();
        read.remove(&p(2));
        let names = own_names(&read);
        let more = join(&names, &groups, &keys(&["courses"]), &keys(&["les courses"]));
        assert_eq!(rows(&own_names(&sample()), &more).into_iter().find(|r| r.len() > 1).unwrap().len(), 3);
        let other = join(&names, &groups, &keys(&["restaurant"]), &keys(&["les courses"]));
        assert_eq!(rows(&own_names(&sample()), &other).into_iter().filter(|r| r.len() > 1).count(), 2);
    }

    #[test]
    fn a_project_says_what_its_category_is_counted_with() {
        let names = own_names(&sample());
        let groups = join(&names, &vec![], &keys(&["courses"]), &keys(&["course"]));
        assert_eq!(counted_with(&names, &groups, p(2), &id(1)), Some(CountedWith { others: vec![("Courses".into(), vec![p(1), p(3)])], keys: keys(&["course"]) }));
        assert_eq!(counted_with(&names, &groups, p(1), &id(1)), Some(CountedWith { others: vec![("course".into(), vec![p(2)])], keys: keys(&["courses", "course"]) }));
        assert_eq!(counted_with(&names, &groups, p(1), &id(2)), None);
    }

    proptest! {
        #[test]
        fn any_joins_and_separations_keep_every_name_in_one_row(
            list in prop::collection::vec((1u128..5, 0u32..6, "[a-cA-C]{1,2}"), 1..16),
            steps in prop::collection::vec((any::<bool>(), 0usize..20, 0usize..20), 0..12),
        ) {
            let mut by_project: BTreeMap<u128, BTreeMap<u32, String>> = BTreeMap::new();
            for (project, n, name) in list {
                by_project.entry(project).or_default().insert(n, name);
            }
            let held: HashMap<Uuid, ProjectCategories> = by_project
                .iter()
                .map(|(project, c)| (p(*project), cats(&c.iter().map(|(n, s)| (*n, s.as_str())).collect::<Vec<_>>())))
                .collect();
            let names = own_names(&held);
            let mut groups = CategoryGroups::new();
            for (joining, a, b) in steps {
                let now = rows(&names, &groups);
                let (a, b) = (&now[a % now.len()], &now[b % now.len()]);
                if joining && a != b {
                    let next = join(&names, &groups, a, b);
                    let row = rows(&names, &next).into_iter().find(|r| r[0] == a[0]).unwrap();
                    prop_assert_eq!(row.len(), a.len() + b.len());
                    groups = next;
                } else if !joining {
                    let gone = a[a.len() - 1].clone();
                    groups = separate(&names, &groups, std::slice::from_ref(&gone));
                    prop_assert!(rows(&names, &groups).contains(&vec![gone]));
                }
                let mut seen: Vec<String> = rows(&names, &groups).into_iter().flatten().collect();
                seen.sort();
                prop_assert_eq!(&seen, &names.keys().cloned().collect::<Vec<_>>());
                let refs: Vec<_> = groups.iter().flatten().collect();
                prop_assert_eq!(refs.len(), refs.iter().collect::<HashSet<_>>().len());
                prop_assert_eq!(&settled(&groups, &held, &held.keys().copied().collect()), &groups);
            }
        }
    }
}
