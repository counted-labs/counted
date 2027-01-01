//! Which of this device's projects a friend, or someone asking to be one, takes part in, and under
//! which name (docs/plans/friend-names.md §4.2). Derived from the server's answer and the cached
//! projects each time, never stored.

use shared::claim_tag::ClaimTagBy;
use shared::time::DateTime;
use shared::{BatchProject, ProjectPeople, ProjectPerson};
use std::collections::BTreeMap;
use uuid::Uuid;

use super::shown_name::shown_name;
use crate::common::claim_tags::tag_for;
use crate::common::{key_of, LocalStorageProject, LocalStorageState};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Person {
    Friend(Uuid),
    Asking(Uuid),
}

#[derive(Debug, Clone, PartialEq)]
pub struct SharedProject {
    pub id: Uuid,
    pub project: String,
    /// The participant they are there.
    pub participant: String,
    pub created_at: DateTime,
}

/// The clue of a row without a name: the oldest shared project, which nobody can move to the front.
pub fn leading(shared: &[SharedProject]) -> Option<&SharedProject> {
    shared.iter().min_by_key(|s| (s.created_at, s.id))
}

/// Every project this device holds with the account, and only those: naming one it holds without
/// the account would link the two.
pub fn asked_projects(state: &LocalStorageState, account: Uuid) -> BatchProject {
    let held = state.projects.iter().filter(|p| p.synced_account == Some(account)).filter_map(|p| Some((p.project_id, key_of(p)?)));
    let (ids, tokens) = held.take(shared::MAX_ACCOUNT_PROJECTS as usize).map(|(id, key)| (id, Some(crate::crypto::claim_token(&key).to_vec()))).unzip();
    BatchProject { ids, tokens }
}

fn person_of(entry: &ProjectPerson) -> Option<Person> {
    match (entry.account_id, entry.request_id) {
        (Some(account), None) => Some(Person::Friend(account)),
        (None, Some(request)) => Some(Person::Asking(request)),
        _ => None,
    }
}

/// The participant an entry names, by claim tag and by `user_id`: none when they disagree.
fn participant_of(entry: &LocalStorageProject, person: &ProjectPerson) -> Option<i32> {
    let users = entry.cached_users.as_deref()?;
    let claimed = |tag| entry.cached_claims.iter().flatten().any(|c| c.claim_tag == tag && c.claim_tag_by != ClaimTagBy::Converted);
    let by_tag = person.claim_tag.filter(|t| claimed(*t)).and_then(|t| users.iter().find(|u| tag_for(entry, u.id) == Some(t))).map(|u| u.id);
    match (by_tag, person.user_id) {
        (Some(a), Some(b)) if a != b => None,
        (by_tag, by_id) => by_tag.or(by_id),
    }
}

/// Projects by person, the newest first.
pub fn shared_projects(state: &LocalStorageState, account: Uuid, answer: &[ProjectPeople]) -> BTreeMap<Person, Vec<SharedProject>> {
    let mut entries: Vec<_> = answer
        .iter()
        .filter_map(|a| {
            let entry = state.projects.iter().find(|p| p.project_id == a.project_id && p.synced_account == Some(account))?;
            (!entry.key_rotated && entry.fault_since.is_none()).then_some((entry, entry.cached_project.as_ref()?, a))
        })
        .collect();
    entries.sort_by_key(|(_, project, _)| (std::cmp::Reverse(project.created_at), project.id));

    let mut out: BTreeMap<Person, Vec<SharedProject>> = BTreeMap::new();
    for (entry, project, answer) in entries {
        let Some(key) = key_of(entry) else { continue };
        let name = crate::decrypted::project_name(&key, project);
        if name.trim().is_empty() {
            continue;
        }
        let found: Vec<(Option<Person>, Option<i32>)> = answer.people.iter().map(|p| (person_of(p), participant_of(entry, p))).collect();
        for (person, participant) in &found {
            let (Some(person), Some(participant)) = (person, participant) else { continue };
            let twice = found.iter().filter(|(p, _)| p.as_ref() == Some(person)).count() > 1;
            let taken = found.iter().filter(|(_, p)| p.as_ref() == Some(participant)).count() > 1;
            let user = entry.cached_users.iter().flatten().find(|u| u.id == *participant);
            let Some(user) = user.filter(|_| !twice && !taken) else { continue };
            let present = !crate::decrypted::pickable_users(Some(&key), std::slice::from_ref(user), &[]).is_empty();
            let Some(participant) = shown_name(&crate::decrypted::user_name(&key, user)).filter(|_| present) else { continue };
            out.entry(*person).or_default().push(SharedProject { id: project.id, project: name.clone(), participant, created_at: project.created_at });
        }
    }
    out
}
