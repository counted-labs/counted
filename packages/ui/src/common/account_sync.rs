//! Reconciling this device's project list with the account's, in both directions.
//!
//! Signing in used to be a one-way pull: `get_account_projects` came down and was upserted locally,
//! but nothing went up. A device holding projects from before it signed in kept them to itself -
//! they reached `account_projects` only when each was individually *opened*, via
//! `ensure_membership`. So a phone that created A, B, C while logged out and then signed in to an
//! account holding C, D, E ended up with all five locally and the account still holding three.
//!
//! The push half is what [`shared::UpsertAccountProject`] batching was always for; see
//! `docs/project-membership.md` §4, which named this gap and the unused endpoint together.
//!
//! Keys ride along. A project key is wrapped under the account key (`crypto::wrap_key`) so
//! the server can store it without reading it, and unwrapped on any other device the account signs
//! in to - the only thing that stops a second device from showing a list of projects it cannot
//! decrypt. See `docs/e2ee.md`, "Key escrow".
//!
//! The push is not a blind union. Leaving a project on one device deletes the account's row, and
//! a second device still holding that project locally would otherwise push it straight back on its
//! next load - the leave undone, silently, and re-pulled onto the device that left. So every entry
//! remembers which account it was last seen synced with ([`LocalStorageProject::synced_account`]),
//! and an entry marked for *this* account that the server no longer lists is forgotten, not pushed
//! ([`left_elsewhere`]). An entry with no mark, or marked for another account, is what the push was
//! always for.

use shared::{Account, AccountProject, UpsertAccountProject};
use std::collections::HashMap;
use uuid::Uuid;

use super::local_storage::{
    cached_project_row, key_of, mark_synced, remove_project, upsert_project, upsert_project_key, LocalStorageState,
};
use crate::crypto::{claim_label, claim_token, key_to_fragment, open_wrap, wrap_key, WrapUse};
use crate::decrypted::decrypt_project;

/// Projects this device holds that `account_id` was synced with and has since left elsewhere: the
/// server no longer lists them for this account. The caller forgets them locally **before**
/// [`to_push`] runs, so they are never sent back up.
///
/// Only a `leave` (or the project's own deletion) removes an `account_projects` row, so an absent
/// row on a project this account was seen holding is never a stale-cache ambiguity.
pub fn left_elsewhere(
    state: &LocalStorageState,
    server: &[AccountProject],
    account_id: Uuid,
) -> Vec<Uuid> {
    state
        .projects
        .iter()
        .filter(|local| local.synced_account == Some(account_id))
        .filter(|local| !server.iter().any(|r| r.project_id == local.project_id))
        .map(|local| local.project_id)
        .collect()
}

/// Forgets what [`left_elsewhere`] found, except a project a rotation removed this account from
/// (`rotated`, or already marked): that one keeps a row opening T10 (D14). Answers the projects
/// forgotten, whose queued ops have no key left to go out under.
pub fn forget_left(state: &mut LocalStorageState, left: &[Uuid], rotated: &[Uuid]) -> Vec<Uuid> {
    let mut forgotten = Vec::new();
    for project_id in left {
        let marked = state.projects.iter().any(|p| p.project_id == *project_id && p.key_rotated);
        if marked || rotated.contains(project_id) {
            crate::rotation_flow::mark_rotated(state, *project_id);
        } else {
            remove_project(state, *project_id);
            forgotten.push(*project_id);
        }
    }
    forgotten
}

/// What this device should send up, given what the server already has.
///
/// An entry is pushed when the server is missing the membership, the participant, or the escrowed
/// key. Nothing is pushed for a project whose key changed without reaching this device (its token
/// is from before the rotation), nor for one the server already knows about in full - reconciliation
/// runs on every projects-page load with an account, and a batch of unchanged rows is a write the
/// database does not need.
///
/// `account_key` is `None` when this device holds a session but not the key (local store cleared,
/// or a session from before the key was persisted): no key can be wrapped. Memberships still go up.
/// A key `state` no longer holds counts as none, so no escrow goes out under it at the epoch of the
/// next; the projects list then asks for the re-read that moves the tab to the key stored
/// (`account_key::note_replaced`, backlog 0.1032).
///
/// `account` is what the claim label is built from - it needs the account key too, to read
/// `display_name` before re-encrypting it under the project key. Absent either, the claim goes up
/// unlabelled and the label is attached on the next project open.
pub fn to_push(
    state: &LocalStorageState,
    server: &[AccountProject],
    account_key: Option<&[u8; 32]>,
    account: Option<&Account>,
) -> Vec<UpsertAccountProject> {
    let account_key = account_key.filter(|ak| crate::auth::account_key::epoch_of(state, ak).is_some());
    let amk_account = account_key.and_then(|ak| crate::auth::account_key::account_of(state, ak));
    let known: HashMap<Uuid, &AccountProject> =
        server.iter().map(|p| (p.project_id, p)).collect();

    state
        .projects
        .iter()
        .filter(|local| !local.key_rotated)
        .filter_map(|local| {
            let remote = known.get(&local.project_id);
            let project_key = key_of(local);

            // Only wrap what the server lacks, or holds untyped (audit 2026-10-19 L1). Re-wrapping
            // a current row on every load would burn a fresh nonce and a write for nothing.
            let use_ = WrapUse::Escrow(local.project_id);
            let key = match (account_key, project_key, remote.and_then(|r| r.key.as_ref())) {
                (Some(ak), Some(pk), None) => wrap_key(ak, use_, &pk),
                (Some(ak), Some(pk), Some(wrapped))
                    if open_wrap(ak, use_, wrapped).is_none_or(|u| !u.typed || u.key != pk) =>
                {
                    wrap_key(ak, use_, &pk)
                }
                _ => None,
            };

            // An identity without the key behind it cannot be proven and would only be refused;
            // it stays local until the key arrives. Reachable only from pre-escrow localStorage.
            let user_id = local.user_id.filter(|_| project_key.is_some());

            let user_id_missing = user_id.is_some() && remote.is_none_or(|r| r.user_id.is_none());
            // §3 own conversion and §2.6: the tag goes up beside the same `user_id`, never over a
            // participant another device of the account re-picked.
            let claim_tag = user_id.and_then(|row| super::claim_tags::own_claim_tag(local, row));
            let tag_due = claim_tag.is_some_and(|own| {
                user_id_missing
                    || remote.is_some_and(|r| {
                        r.user_id == user_id
                            && super::claim_tags::repair_due(r.claim_tag, r.claim_tag_by, own)
                            && !user_id.is_some_and(|row| super::claim_tags::tag_refused(local.project_id, row, own, (r.claim_tag, r.claim_tag_by)))
                    })
            });
            // Seeding the verifier on a project that predates it, from the first key-holding
            // login: the token goes up whenever the server says the project still has none.
            let verifier_missing =
                project_key.is_some() && remote.is_none_or(|r| !r.claim_verifier_seeded);

            if remote.is_none() || user_id_missing || tag_due || key.is_some() || verifier_missing {
                // Only for a project this device is actually claiming an identity in: a label on a
                // row with no `user_id` is served to nobody.
                let label = match (user_id, account, account_key, project_key) {
                    (Some(_), Some(a), Some(ak), Some(pk)) => claim_label(a, ak, &pk),
                    _ => None,
                };
                Some(UpsertAccountProject {
                    claim_tag,
                    project_id: local.project_id,
                    user_id,
                    key,
                    claim_label: label,
                    claim_token: project_key.map(|pk| claim_token(&pk).to_vec()),
                    amk_epoch: Some(crate::auth::account_key::held_epoch(state)),
                    amk_account,
                })
            } else {
                None
            }
        })
        .collect()
}

/// Whether some project this device claims an identity in - key and `user_id` both held - lacks
/// the account's payment-methods copy server-side. That is the copy a settings save could not
/// produce: saved on a device without this project's key, or before this one claimed its identity
/// here. The caller refills through `PUT /auth/payment-methods` from a fresh `me()`, never from
/// the `Account` in context - see `payment_methods::refill_project_copies`.
pub fn copy_missing(state: &LocalStorageState, server: &[AccountProject]) -> bool {
    state.projects.iter().any(|local| {
        local.user_id.is_some()
            && key_of(local).is_some()
            && server
                .iter()
                .any(|r| r.project_id == local.project_id && r.user_id.is_some() && !r.payment_methods_shared)
    })
}

/// Folds the account's projects into the local store: the membership always, the key only when this
/// device does not already hold one.
///
/// A key that fails to unwrap is skipped rather than reported. It means this device cannot read that
/// project - a wrong account key, a blob written under a password since changed - which is exactly
/// the state the locked card on the projects list exists to show.
///
/// The local key wins over the escrowed one when both are present: it is the copy that came from a
/// share link, and overwriting it with a blob the server handed us would let a compromised server
/// swap in a key of its choosing on a device that already had the right one.
///
/// Nothing binds a wrapped key to the slot it is served in (docs/e2ee.md, "No associated data"), so
/// a server can file one account-key blob in another's place. Two of those swaps are refused here:
/// this account's own private key served as a project key, which the Share button would then put
/// in a link, and a key that does not open the project row this device already caches.
///
/// Every pulled entry is marked as synced with `account_id`, which is what makes a later absence
/// from the server mean "left elsewhere" - see [`left_elsewhere`].
///
/// A row wrapped for another use or project does not open. Once one row has opened typed, this
/// device refuses untyped rows for the account (audit 2026-10-19 L1).
pub fn apply_pull(
    state: &mut LocalStorageState,
    server: &[AccountProject],
    account_key: Option<&[u8; 32]>,
    account_id: Uuid,
    own_private_key: Option<[u8; 32]>,
) {
    let raw_ok = state.raw_wraps_ok(account_id);
    let mut saw_typed = false;
    for remote in server {
        upsert_project(state, remote.project_id, remote.user_id);
        mark_synced(state, &[remote.project_id], account_id);
        if let Some(entry) = state.projects.iter_mut().find(|p| p.project_id == remote.project_id) {
            entry.admin = remote.admin;
            entry.own_claim = remote.claim_tag.zip(remote.claim_tag_by);
        }

        let (Some(ak), Some(wrapped)) = (account_key, remote.key.as_ref()) else { continue };
        let Some(opened) = open_wrap(ak, WrapUse::Escrow(remote.project_id), wrapped) else { continue };
        saw_typed |= opened.typed;

        let already_held = state
            .projects
            .iter()
            .any(|p| p.project_id == remote.project_id && p.encryption_key.is_some());
        if already_held || !(opened.typed || raw_ok) || Some(opened.key) == own_private_key {
            continue;
        }
        if cached_project_row(state, remote.project_id).is_none_or(|project| decrypt_project(&opened.key, project).is_ok()) {
            upsert_project_key(state, remote.project_id, key_to_fragment(&opened.key));
        }
    }
    if saw_typed {
        state.saw_typed_wrap(account_id);
    }
}

/// Whether the reconciliation of the projects list would do nothing with `server`, an answer read
/// before: nothing to forget, push, pull, refill or claim. Any change since on this device, a
/// project joined, left, created or claimed, makes it false, and the list reads the account again
/// (backlog 0.850).
pub fn nothing_to_reconcile(state: &LocalStorageState, server: &[AccountProject], account: &Account, account_key: Option<&[u8; 32]>) -> bool {
    let own_private_key = account_key.and_then(|ak| crate::friends::friends_service::my_private_key(account, ak, state.raw_wraps_ok(account.id)));
    let mut pulled = state.clone();
    apply_pull(&mut pulled, server, account_key, account.id, own_private_key);
    pulled == *state
        && !crate::auth::recovery_flow::memberships_reset(state, account)
        && left_elsewhere(state, server, account.id).is_empty()
        && to_push(state, server, account_key, Some(account)).is_empty()
        && !(account_key.is_some() && account.payment_methods.is_some() && copy_missing(state, server))
        && state.projects.iter().all(|p| p.creator_secret.is_none())
}

#[cfg(test)]
mod tests {
    use shared::time::DateTime;
    use super::*;
    use crate::common::local_storage::LocalStorageProject;
    use crate::crypto::{generate_key, key_to_fragment, wrap_key_untyped};

    fn local(id: Uuid, user_id: Option<i32>, key: Option<String>) -> LocalStorageProject {
        LocalStorageProject { project_id: id, user_id, encryption_key: key, ..Default::default() }
    }

    fn state(projects: Vec<LocalStorageProject>) -> LocalStorageState {
        LocalStorageState { projects, ..Default::default() }
    }

    /// I12, SPEC §15.9.5 Q5: a pull leaves a held project's previous keys as they are.
    #[test]
    fn a_pull_keeps_the_previous_keys_of_a_held_project() {
        let id = Uuid::new_v4();
        let account_key = generate_key();
        let held = LocalStorageProject { previous_keys: vec![(0, "k0".into())], ..local(id, Some(1), Some(key_to_fragment(&generate_key()))) };
        let mut s = state(vec![held]);
        let wrapped = crate::crypto::wrap_key(&account_key, crate::crypto::WrapUse::Escrow(id), &generate_key());
        apply_pull(&mut s, &[remote(id, Some(2), wrapped)], Some(&account_key), Uuid::new_v4(), None);
        assert_eq!(s.projects[0].previous_keys, vec![(0, "k0".to_string())]);
    }

    /// A server row for a project whose verifier is already seeded and whose payment-methods copy
    /// is in place - the steady state.
    fn remote(project_id: Uuid, user_id: Option<i32>, key: Option<shared::EncryptedPair>) -> AccountProject {
        AccountProject { claim_tag: None, claim_tag_by: None, project_id, user_id, key, claim_verifier_seeded: true, payment_methods_shared: true, history_has_actors: None, admin: false }
    }

    /// A membership write never carries a payment-methods copy, whatever the server lacks: the
    /// copy has one writer, and this is not it.
    #[test]
    fn a_missing_project_copy_is_never_pushed_with_the_membership() {
        let id = Uuid::new_v4();
        let (project_key, account_key) = (generate_key(), generate_key());
        let s = state(vec![local(id, Some(7), Some(key_to_fragment(&project_key)))]);
        let mut server = remote(id, Some(7), wrap_key(&account_key, WrapUse::Escrow(id), &project_key));
        server.payment_methods_shared = false;

        assert!(to_push(&s, std::slice::from_ref(&server), Some(&account_key), None).is_empty());
        assert!(copy_missing(&s, &[server]), "but the gap is reported for the refill");
    }

    #[test]
    fn a_copy_the_server_already_holds_is_not_missing() {
        let id = Uuid::new_v4();
        let s = state(vec![local(id, Some(7), Some(key_to_fragment(&generate_key())))]);
        let server = vec![remote(id, Some(7), Some(shared::EncryptedPair { ct: "x".into(), iv: "y".into() }))];

        assert!(!copy_missing(&s, &server));
    }

    /// A row with no identity is served to nobody, and a device without the key could not
    /// encrypt a copy anyway: neither counts as missing.
    #[test]
    fn no_copy_is_missing_for_a_row_without_an_identity_or_a_key() {
        let id = Uuid::new_v4();
        let mut server = remote(id, None, Some(shared::EncryptedPair { ct: "x".into(), iv: "y".into() }));
        server.payment_methods_shared = false;

        let no_identity = state(vec![local(id, None, Some(key_to_fragment(&generate_key())))]);
        assert!(!copy_missing(&no_identity, std::slice::from_ref(&server)));

        server.user_id = Some(7);
        let no_key = state(vec![local(id, Some(7), None)]);
        assert!(!copy_missing(&no_key, &[server]));
    }

    #[test]
    fn pushes_local_only_projects() {
        let (a, b, c) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let s = state(vec![local(a, None, None), local(b, None, None), local(c, None, None)]);
        let server = vec![remote(c, None, None)];

        let push = to_push(&s, &server, None, None);

        let ids: Vec<Uuid> = push.iter().map(|p| p.project_id).collect();
        assert_eq!(ids, vec![a, b], "only what the account is missing");
    }

    /// The scenario the feature exists for: local A,B,C + account C,D,E must converge on all five.
    #[test]
    fn reconciles_to_the_union() {
        let (a, b, c, d, e) =
            (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let mut s = state(vec![local(a, None, None), local(b, None, None), local(c, None, None)]);
        let server: Vec<AccountProject> = [c, d, e]
            .iter()
            .map(|id| remote(*id, None, None))
            .collect();

        let pushed: Vec<Uuid> = to_push(&s, &server, None, None).iter().map(|p| p.project_id).collect();
        apply_pull(&mut s, &server, None, Uuid::new_v4(), None);

        let mut local_ids: Vec<Uuid> = s.projects.iter().map(|p| p.project_id).collect();
        let mut union: Vec<Uuid> = pushed.iter().chain([c, d, e].iter()).copied().collect();
        local_ids.sort();
        union.sort();
        union.dedup();
        assert_eq!(local_ids.len(), 5, "device holds A B C D E");
        assert_eq!(union.len(), 5, "account ends up holding A B C D E");
    }

    #[test]
    fn wraps_and_unwraps_a_key_round_trip() {
        let id = Uuid::new_v4();
        let account_key = generate_key();
        let project_key = generate_key();
        let mut s = state(vec![local(id, None, Some(key_to_fragment(&project_key)))]);
        s.remember_account_key(Uuid::nil(), 0, key_to_fragment(&account_key));

        let push = to_push(&s, &[], Some(&account_key), None);
        let wrapped = push[0].key.clone().expect("key is escrowed");

        // A second device: same account, empty store.
        let mut fresh = state(vec![]);
        apply_pull(
            &mut fresh,
            &[remote(id, None, Some(wrapped))],
            Some(&account_key),
            Uuid::new_v4(),
            None,
        );

        assert_eq!(key_of(&fresh.projects[0]), Some(project_key));
    }

    /// Backlog 0.1032: a push made with a master key the store has since replaced, at a new epoch,
    /// escrows nothing under it; the membership still goes up, its escrow at the next push.
    #[test]
    fn a_push_under_a_replaced_master_key_escrows_nothing() {
        let id = Uuid::new_v4();
        let (replaced, current, project_key) = (generate_key(), generate_key(), generate_key());
        let mut s = state(vec![local(id, None, Some(key_to_fragment(&project_key)))]);
        s.remember_account_key(Uuid::nil(), 1, key_to_fragment(&replaced));
        s.remember_account_key(Uuid::nil(), 2, key_to_fragment(&current));

        let push = to_push(&s, &[], Some(&replaced), None);
        assert_eq!(push.iter().map(|p| (p.project_id, p.key.is_some())).collect::<Vec<_>>(), vec![(id, false)]);

        let push = to_push(&s, &[], Some(&current), None);
        let escrowed = push[0].key.clone().expect("escrowed under the key held");
        assert_eq!(push[0].amk_epoch, Some(2));
        assert_eq!(open_wrap(&current, WrapUse::Escrow(id), &escrowed).map(|u| u.key), Some(project_key));
    }

    #[test]
    fn a_key_the_server_already_holds_is_not_rewrapped() {
        let id = Uuid::new_v4();
        let (account_key, project_key) = (generate_key(), generate_key());
        let s = state(vec![local(id, Some(7), Some(key_to_fragment(&project_key)))]);
        let server = vec![remote(id, Some(7), wrap_key(&account_key, WrapUse::Escrow(id), &project_key))];

        assert!(to_push(&s, &server, Some(&account_key), None).is_empty());
    }

    /// A project that predates the verifier: the first key-holding login seeds it, and nothing
    /// else about the row needs pushing for that to happen.
    #[test]
    fn a_key_holder_pushes_its_token_while_the_verifier_is_unseeded() {
        let id = Uuid::new_v4();
        let project_key = generate_key();
        let s = state(vec![local(id, Some(7), Some(key_to_fragment(&project_key)))]);
        let mut server = remote(id, Some(7), Some(shared::EncryptedPair { ct: "x".into(), iv: "y".into() }));
        server.claim_verifier_seeded = false;

        let push = to_push(&s, &[server], None, None);

        assert_eq!(push.len(), 1);
        assert_eq!(push[0].claim_token, Some(claim_token(&project_key).to_vec()));
        assert!(push[0].key.is_none(), "nothing else was missing");
    }

    /// An identity with no key behind it cannot be proven; it stays local rather than being sent
    /// to be refused.
    #[test]
    fn a_user_id_without_the_key_is_not_pushed() {
        let id = Uuid::new_v4();
        let s = state(vec![local(id, Some(42), None)]);

        let push = to_push(&s, &[], None, None);

        assert_eq!(push.len(), 1, "the membership still goes up");
        assert_eq!(push[0].user_id, None);
        assert_eq!(push[0].claim_token, None);
    }

    #[test]
    fn no_account_key_still_pushes_the_membership() {
        let id = Uuid::new_v4();
        let s = state(vec![local(id, None, Some(key_to_fragment(&generate_key())))]);

        let push = to_push(&s, &[], None, None);

        assert_eq!(push.len(), 1);
        assert!(push[0].key.is_none(), "nothing to wrap with");
    }

    #[test]
    fn a_wrong_account_key_leaves_the_project_locked() {
        let id = Uuid::new_v4();
        let wrapped = wrap_key_untyped(&generate_key(), WrapUse::Escrow(id), &generate_key()).unwrap();
        let mut s = state(vec![]);

        apply_pull(
            &mut s,
            &[remote(id, None, Some(wrapped))],
            Some(&generate_key()),
            Uuid::new_v4(),
            None,
        );

        assert_eq!(s.projects.len(), 1, "the membership still lands");
        assert!(s.projects[0].encryption_key.is_none(), "but no key - the card renders locked");
    }

    /// Wrapped keys are interchangeable under the account key, so a server can serve the private key
    /// in a project's slot. Stored, it would be what Share puts in that project's link.
    #[test]
    fn the_private_key_served_as_a_project_key_is_refused() {
        let id = Uuid::new_v4();
        let account_key = generate_key();
        let (_, private) = crate::crypto::generate_keypair();
        let mut s = state(vec![]);

        apply_pull(&mut s, &[remote(id, None, wrap_key_untyped(&account_key, WrapUse::Escrow(id), &private))], Some(&account_key), Uuid::new_v4(), Some(private));

        assert!(s.projects[0].encryption_key.is_none());
    }

    /// Another project's key filed under this one: refused when the row is cached to prove it on.
    #[test]
    fn a_key_that_does_not_open_the_cached_project_is_refused() {
        let id = Uuid::new_v4();
        let account_key = generate_key();
        let right = generate_key();
        let cached = crate::common::test_fixtures::make_project(&right, id, "Trip", "EUR");
        let row = |key: &[u8; 32]| remote(id, None, wrap_key_untyped(&account_key, WrapUse::Escrow(id), key));

        let mut s = state(vec![LocalStorageProject { cached_project: Some(cached.clone()), ..local(id, None, None) }]);
        apply_pull(&mut s, &[row(&generate_key())], Some(&account_key), Uuid::new_v4(), None);
        assert!(s.projects[0].encryption_key.is_none(), "a key the row refuses");

        apply_pull(&mut s, &[row(&right)], Some(&account_key), Uuid::new_v4(), None);
        assert_eq!(key_of(&s.projects[0]), Some(right), "and the one it opens");
    }

    #[test]
    fn the_local_key_wins_over_the_escrowed_one() {
        let id = Uuid::new_v4();
        let account_key = generate_key();
        let held = generate_key();
        let other = generate_key();
        let mut s = state(vec![local(id, None, Some(key_to_fragment(&held)))]);

        apply_pull(
            &mut s,
            &[remote(id, None, Some(wrap_key_untyped(&account_key, WrapUse::Escrow(id), &other).unwrap()))],
            Some(&account_key),
            Uuid::new_v4(),
            None,
        );

        assert_eq!(key_of(&s.projects[0]), Some(held));
    }

    /// The reported edge case. Devices 1 and 2 both hold A, B, C synced with the account. Device 1
    /// leaves C. Device 2 must forget C, not push it back - otherwise the leave is undone and C
    /// comes back onto device 1 at its next pull.
    #[test]
    fn a_project_left_on_another_device_is_forgotten_not_pushed_back() {
        let (a, b, c) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let account = Uuid::new_v4();
        let mut device_2 = state(vec![local(a, None, None), local(b, None, None), local(c, None, None)]);
        let before_leave: Vec<AccountProject> = [a, b, c].iter().map(|id| remote(*id, None, None)).collect();
        apply_pull(&mut device_2, &before_leave, None, account, None);

        let after_leave = &before_leave[..2];
        let left = left_elsewhere(&device_2, after_leave, account);
        assert_eq!(left, vec![c]);

        for id in &left {
            crate::common::local_storage::remove_project(&mut device_2, *id);
        }
        assert!(to_push(&device_2, after_leave, None, None).is_empty(), "C is not pushed back");
        let ids: Vec<Uuid> = device_2.projects.iter().map(|p| p.project_id).collect();
        assert_eq!(ids, vec![a, b]);
    }

    /// Without the drop, the same state pushes C straight back: this is the bug, kept as the
    /// negative of the test above so the two cannot silently diverge.
    #[test]
    fn to_push_alone_would_resurrect_the_left_project() {
        let c = Uuid::new_v4();
        let account = Uuid::new_v4();
        let mut device_2 = state(vec![local(c, None, None)]);
        apply_pull(&mut device_2, &[remote(c, None, None)], None, account, None);

        let push = to_push(&device_2, &[], None, None);

        assert_eq!(push.len(), 1, "to_push knows nothing about leaves; left_elsewhere must run first");
    }

    /// A project this device holds but the account has never held is exactly what the push exists
    /// for - it is not "left elsewhere", whatever the server's silence.
    #[test]
    fn a_never_synced_project_is_not_treated_as_left() {
        let id = Uuid::new_v4();
        let s = state(vec![local(id, None, None)]);

        assert!(left_elsewhere(&s, &[], Uuid::new_v4()).is_empty());
        assert_eq!(to_push(&s, &[], None, None).len(), 1);
    }

    /// Logging in as a different account on the same device hands it the local list (documented as
    /// deliberate in project-membership.md §4). The mark is per account, so account X's leaves
    /// never make account Y forget anything.
    #[test]
    fn a_project_synced_with_another_account_is_still_pushed() {
        let id = Uuid::new_v4();
        let (x, y) = (Uuid::new_v4(), Uuid::new_v4());
        let mut s = state(vec![local(id, None, None)]);
        apply_pull(&mut s, &[remote(id, None, None)], None, x, None);

        assert!(left_elsewhere(&s, &[], y).is_empty());
        assert_eq!(to_push(&s, &[], None, None).len(), 1);
    }

    /// The device that pushed a project must also know it is now synced - otherwise a leave on
    /// another device before this one's next pull would be undone all the same.
    #[test]
    fn an_accepted_push_marks_the_entry_synced() {
        let id = Uuid::new_v4();
        let account = Uuid::new_v4();
        let mut s = state(vec![local(id, None, None)]);

        mark_synced(&mut s, &[id], account);

        assert_eq!(left_elsewhere(&s, &[], account), vec![id]);
    }

    /// A project still on the server is untouched, and the pull re-stamps the mark.
    #[test]
    fn a_project_the_server_still_lists_is_kept() {
        let id = Uuid::new_v4();
        let account = Uuid::new_v4();
        let mut s = state(vec![local(id, None, None)]);
        apply_pull(&mut s, &[remote(id, None, None)], None, account, None);

        assert!(left_elsewhere(&s, &[remote(id, None, None)], account).is_empty());
        assert_eq!(s.projects[0].synced_account, Some(account));
    }

    #[test]
    fn a_user_id_the_server_lacks_is_pushed() {
        let id = Uuid::new_v4();
        let project_key = generate_key();
        let s = state(vec![local(id, Some(42), Some(key_to_fragment(&project_key)))]);
        let server = vec![remote(id, None, None)];

        let push = to_push(&s, &server, None, None);

        assert_eq!(push.len(), 1);
        assert_eq!(push[0].user_id, Some(42));
        assert_eq!(push[0].claim_token, Some(claim_token(&project_key).to_vec()), "with its proof");
    }

    /// D14/D17: a rotation that removes this account deletes its row, which reads as a leave.
    /// Whichever runs first, the batch sync's `rotated` answer or the reconciliation, the device
    /// keeps a row opening T10 and pushes nothing back.
    #[test]
    fn a_removal_by_rotation_keeps_the_row_that_opens_t10() {
        let (removed, left) = (Uuid::new_v4(), Uuid::new_v4());
        let account = Uuid::new_v4();
        let k1 = generate_key();
        let cached = crate::common::test_fixtures::make_project(&k1, removed, "Trip", "EUR");
        let held = LocalStorageProject { cached_project: Some(cached), ..local(removed, Some(3), Some(key_to_fragment(&k1))) };
        let mut device = state(vec![held, local(left, None, None)]);
        apply_pull(&mut device, &[remote(removed, Some(3), None), remote(left, None, None)], None, account, None);

        let mut adopted_first = device.clone();
        crate::rotation_flow::mark_rotated(&mut adopted_first, removed);

        let gone = left_elsewhere(&device, &[], account);
        assert_eq!(gone, vec![removed, left]);
        assert_eq!(forget_left(&mut device, &gone, &[removed]), vec![left], "only the project left is forgotten");
        assert_eq!(forget_left(&mut adopted_first, &gone, &[]), vec![left]);

        for device in [device, adopted_first] {
            assert_eq!(device.projects.len(), 1, "the project left elsewhere is forgotten");
            assert_eq!(crate::rotation_flow::lost_projects(&device, &[]), vec![removed]);
            assert_eq!(key_of(&device.projects[0]), Some(k1), "the held key stays for §8.4");
            assert!(device.projects[0].cached_project.is_none(), "nothing of the project is kept");
            assert!(to_push(&device, &[], None, None).is_empty(), "a token from before the rotation is not pushed");
        }
    }

    /// A device holding the key, its claim on participant 4 and the row it opened under `secret`,
    /// pinned, with the server's hash of it.
    fn claiming(id: Uuid, secret: [u8; 32]) -> LocalStorageProject {
        let key = generate_key();
        let mut s = state(vec![local(id, Some(4), Some(key_to_fragment(&key)))]);
        crate::common::local_storage::pin_claim_secret(&mut s, id, &key, &secret, true);
        let mut payload = shared::ProjectPayload { name: "T".into(), currency: "EUR".into(), description: None, status: None, extra: Default::default() };
        payload.take_claim_tag_secret(Some(secret));
        let row = shared::ProjectDto { payload: crate::crypto::encrypt_padded_json(&key, &payload).unwrap(), ..crate::common::test_fixtures::make_project(&key, id, "T", "EUR") };
        let mut entry = s.projects.remove(0);
        entry.cached_project = Some(row);
        entry.claim_secret_hash = Some(shared::claim_tag::Bytes32(shared::claim_tag::claim_secret_hash(&secret)));
        entry
    }

    /// §3 own conversion and §2.6 at login: a claim the server holds by `user_id` alone, under a
    /// stale tag, or under a tag another account wrote, goes up with this device's tag beside the
    /// `user_id`; an own tag that matches, a claim the server holds as another participant (a
    /// re-pick elsewhere), and a project in the server-fault state push nothing.
    #[test]
    fn a_claim_whose_tag_is_missing_stale_or_not_own_goes_up_with_its_tag() {
        use shared::claim_tag::{Bytes32, ClaimTagBy};
        let id = Uuid::new_v4();
        let secret = [0x3c; 32];
        let entry = claiming(id, secret);
        let own = crate::common::claim_tags::tag(&secret, id, 4).unwrap();
        let served = |user_id, tag: Option<Bytes32>, by| {
            let mut r = remote(id, user_id, None);
            (r.claim_tag, r.claim_tag_by) = (tag, by);
            r.claim_verifier_seeded = true;
            r
        };
        let pushed = |entry: &LocalStorageProject, server: AccountProject| {
            to_push(&state(vec![entry.clone()]), &[server], None, None).into_iter().map(|p| (p.user_id, p.claim_tag)).collect::<Vec<_>>()
        };

        for (name, server) in [
            ("legacy", served(Some(4), None, None)),
            ("stale", served(Some(4), Some(Bytes32([1; 32])), Some(ClaimTagBy::Own))),
            ("converted", served(Some(4), Some(own), Some(ClaimTagBy::Converted))),
            ("restaged", served(Some(4), Some(own), Some(ClaimTagBy::Restaged))),
        ] {
            assert_eq!(pushed(&entry, server), vec![(Some(4), Some(own))], "{name}");
        }
        assert!(pushed(&entry, served(Some(4), Some(own), Some(ClaimTagBy::Own))).is_empty());
        assert!(pushed(&entry, served(Some(2), None, None)).is_empty(), "another device re-picked");
        assert!(pushed(&LocalStorageProject { fault_since: Some(1), ..entry.clone() }, served(Some(4), None, None)).is_empty());
        assert_eq!(pushed(&entry, served(None, None, None)), vec![(Some(4), Some(own))], "a user_id the server lacks carries its tag");
    }

    /// Backlog 25.54: a tag another account holds as `own` is dropped alone and its entry accepted,
    /// so the next load serves the same row; the tag is not sent again this session. A changed tag,
    /// another project, a restaged answer (25.39) and a row served differently since still go up.
    #[test]
    fn a_tag_the_server_dropped_is_not_sent_again_this_session() {
        use crate::common::claim_tags::{note_tags_sent, tag};
        use shared::claim_tag::ClaimTagBy;
        use shared::BatchUpsertResult;
        let (id, other) = (Uuid::new_v4(), Uuid::new_v4());
        let (secret, renewed) = ([0x3c; 32], [0x4d; 32]);
        let server = vec![remote(id, Some(4), None), remote(other, Some(4), None)];
        let tags = |entries: Vec<LocalStorageProject>| to_push(&state(entries), &server, None, None).into_iter().map(|p| (p.project_id, p.claim_tag)).collect::<Vec<_>>();
        let device = vec![claiming(id, secret)];
        let first = to_push(&state(device.clone()), &server, None, None);
        assert_eq!(first.iter().map(|p| p.claim_tag).collect::<Vec<_>>(), vec![tag(&secret, id, 4)]);

        note_tags_sent(&first, &server, &BatchUpsertResult { accepted: vec![id], ..Default::default() });
        assert!(tags(device.clone()).is_empty(), "the dropped tag is not sent at every load");
        assert_eq!(tags(vec![claiming(id, renewed)]), vec![(id, tag(&renewed, id, 4))], "a changed tag goes up");
        assert_eq!(tags(vec![claiming(other, secret)]), vec![(other, tag(&secret, other, 4))], "another project goes up");
        let mut restaged = server.clone();
        (restaged[0].claim_tag, restaged[0].claim_tag_by) = (tag(&secret, id, 4), Some(ClaimTagBy::Restaged));
        assert_eq!(to_push(&state(device.clone()), &restaged, None, None).len(), 1, "a row served differently since goes up");

        let retried = to_push(&state(vec![claiming(other, secret)]), &server, None, None);
        note_tags_sent(&retried, &server, &BatchUpsertResult { accepted: vec![other], identity_restaged: vec![other], ..Default::default() });
        assert_eq!(tags(vec![claiming(other, secret)]).len(), 1, "a restaged claim tries again at the next sync");

        crate::common::claim_tags::forget_tags_sent();
        assert_eq!(tags(device.clone()).len(), 1, "the next session sends it again");

        note_tags_sent(&first, &server, &BatchUpsertResult { accepted: vec![id], ..Default::default() });
        let mut landed = server.clone();
        (landed[0].claim_tag, landed[0].claim_tag_by) = (tag(&secret, id, 4), Some(ClaimTagBy::Own));
        crate::common::claim_tags::settle_tags_sent(&landed);
        assert_eq!(tags(device).len(), 1, "a tag that landed is forgotten, so its row cleared since is repaired");
    }

    /// The tag on this account's row and who wrote it are kept for a device with no local identity.
    #[test]
    fn a_pull_keeps_the_claim_tag_on_the_accounts_row() {
        use shared::claim_tag::{Bytes32, ClaimTagBy};
        let id = Uuid::new_v4();
        let mut s = state(vec![]);
        let mut server = remote(id, None, None);
        (server.claim_tag, server.claim_tag_by) = (Some(Bytes32([2; 32])), Some(ClaimTagBy::Restaged));
        apply_pull(&mut s, &[server], None, Uuid::new_v4(), None);
        assert_eq!(s.projects[0].own_claim, Some((Bytes32([2; 32]), ClaimTagBy::Restaged)));
    }

    #[test]
    fn nothing_to_do_pushes_nothing() {
        let id = Uuid::new_v4();
        let s = state(vec![local(id, Some(1), None)]);
        let server = vec![remote(id, Some(1), None)];

        assert!(to_push(&s, &server, None, None).is_empty());
    }

    mod typed_wraps {
        use super::*;

        fn account() -> Account {
            Account {
                id: Uuid::new_v4(),
                email: "a@b.c".into(),
                display_name: shared::EncryptedPair::default(),
                created_at: DateTime::default(),
                email_verified: true,
                kdf_salt: vec![0; 16],
                kdf_version: 1,
                preferences: None,
                payment_methods: None,
                public_key: None,
                private_key: None,
                ..Default::default()
            }
        }

        /// Backlog 0.850: the list takes the account's projects it read under 30 s ago only while
        /// reconciling with them would change nothing.
        #[test]
        fn a_kept_answer_stands_until_this_device_joins_leaves_or_claims() {
            let (id, joined) = (Uuid::new_v4(), Uuid::new_v4());
            let (account, account_key, key) = (account(), generate_key(), generate_key());
            let mut s = state(vec![LocalStorageProject { synced_account: Some(account.id), ..local(id, Some(1), Some(key_to_fragment(&key))) }]);
            s.remember_account_key(account.id, 1, key_to_fragment(&account_key));
            let server = vec![remote(id, Some(1), wrap_key(&account_key, WrapUse::Escrow(id), &key))];
            apply_pull(&mut s, &server, Some(&account_key), account.id, None);
            assert!(nothing_to_reconcile(&s, &server, &account, Some(&account_key)));

            let mut created = s.clone();
            created.projects.push(local(joined, None, Some(key_to_fragment(&generate_key()))));
            assert!(!nothing_to_reconcile(&created, &server, &account, Some(&account_key)), "a project created or joined here goes up");

            let mut left = s.clone();
            left.projects.clear();
            assert!(!nothing_to_reconcile(&left, &server, &account, Some(&account_key)), "a project left here would come back");

            assert!(!nothing_to_reconcile(&s, &[], &account, Some(&account_key)), "a project the answer no longer holds is forgotten");

            let mut picked = s.clone();
            picked.projects[0].user_id = Some(2);
            assert!(!nothing_to_reconcile(&picked, &server, &account, Some(&account_key)), "another participant picked here");

            let mut created_here = s.clone();
            created_here.projects[0].creator_secret = Some("secret".into());
            assert!(!nothing_to_reconcile(&created_here, &server, &account, Some(&account_key)), "a creator proof to send");

            let reset = Account { membership_epoch: 1, ..account.clone() };
            assert!(!nothing_to_reconcile(&s, &server, &reset, Some(&account_key)), "memberships reset by a recovery");

            let another = generate_key();
            let mut caught_up = s.clone();
            caught_up.remember_account_key(account.id, 2, key_to_fragment(&another));
            assert!(!nothing_to_reconcile(&caught_up, &server, &account, Some(&another)), "another master key wraps again");
            assert!(nothing_to_reconcile(&caught_up, &server, &account, Some(&account_key)), "the key it replaced wraps nothing");
        }

        /// Audit 2026-10-19 L1: the server serves project A's escrow row as project B's.
        #[test]
        fn a_row_escrowed_for_another_project_does_not_open() {
            let (a, b) = (Uuid::new_v4(), Uuid::new_v4());
            let account_key = generate_key();
            let row = wrap_key(&account_key, WrapUse::Escrow(a), &generate_key()).unwrap();
            let mut s = state(vec![]);

            apply_pull(&mut s, &[remote(b, None, Some(row))], Some(&account_key), Uuid::new_v4(), None);

            assert!(s.projects[0].encryption_key.is_none());
        }

        #[test]
        fn once_a_typed_row_opened_untyped_rows_are_refused() {
            let (a, b, c) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
            let account_key = generate_key();
            let account_id = Uuid::new_v4();
            let (ka, kb, kc) = (generate_key(), generate_key(), generate_key());
            let mut s = state(vec![]);

            apply_pull(
                &mut s,
                &[
                    remote(a, None, Some(wrap_key(&account_key, WrapUse::Escrow(a), &ka).unwrap())),
                    remote(b, None, Some(wrap_key_untyped(&account_key, WrapUse::Escrow(b), &kb).unwrap())),
                ],
                Some(&account_key),
                account_id,
                None,
            );
            assert_eq!(key_of(&s.projects[0]), Some(ka));
            assert_eq!(key_of(&s.projects[1]), Some(kb), "this pull still accepted it");
            assert!(!s.raw_wraps_ok(account_id));

            apply_pull(
                &mut s,
                &[remote(c, None, Some(wrap_key_untyped(&account_key, WrapUse::Escrow(c), &kc).unwrap()))],
                Some(&account_key),
                account_id,
                None,
            );
            assert_eq!(key_of(&s.projects[2]), None);
        }

        #[test]
        fn an_untyped_row_is_rewrapped_once() {
            let id = Uuid::new_v4();
            let account_key = generate_key();
            let pk = generate_key();
            let mut s = state(vec![local(id, None, Some(key_to_fragment(&pk)))]);
            s.remember_account_key(Uuid::nil(), 0, key_to_fragment(&account_key));
            let untyped = vec![remote(id, None, Some(wrap_key_untyped(&account_key, WrapUse::Escrow(id), &pk).unwrap()))];

            let push = to_push(&s, &untyped, Some(&account_key), Some(&account()));
            let rewrapped = push[0].key.clone().unwrap();
            assert_eq!(open_wrap(&account_key, WrapUse::Escrow(id), &rewrapped), Some(crate::crypto::Unwrapped { key: pk, typed: true }));

            let typed = vec![remote(id, None, Some(rewrapped))];
            assert!(to_push(&s, &typed, Some(&account_key), Some(&account())).is_empty());
        }
    }
}
