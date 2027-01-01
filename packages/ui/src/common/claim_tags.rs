//! The client of backlog 25.18 S3 (docs/plans/participant-tag.md §2.5, §2.6): which claim-tag secret
//! a device may compute tags under, the claims list joined to the roster, and the repair of the
//! device's own claim.

use shared::claim_tag::{Bytes32, ClaimTagBy};
use shared::{AccountProject, BatchUpsertResult, ConvertLegacyClaims, LegacyClaimTag, ProjectClaim, ProjectDto, ProjectPayload, ProjectSync, UpsertAccountProject, User};
use uuid::Uuid;

use super::local_storage::{claim_secret_pin, key_of, manifested, LocalStorageProject, LocalStorageState};

/// The secret a device computes tags under, and whether it may also repair its own claim with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Secret {
    pub secret: [u8; 32],
    pub repairs: bool,
}

/// §2.5: the payload's secret only if its hash is the stored one; a pinned device keeps its pin and
/// repairs nothing until the payload carries the pin again under the stored hash; a device with no
/// pin trusts the stored hash, or the payload while none is stored. `manifested`: the device keeps a
/// manifest pin or floor for the project ([`manifested`]), whose first manifest retired the secret (SPEC 15.2.1 claims step
/// 5): none then, the tags being under `k_claim`.
pub fn usable_secret(manifested: bool, payload: Option<[u8; 32]>, pin: Option<[u8; 32]>, stored: Option<[u8; 32]>) -> Option<Secret> {
    if manifested {
        return None;
    }
    match pin {
        Some(pin) => {
            let repairs = payload == Some(pin) && stored.is_none_or(|h| h == hash_of(&pin));
            Some(Secret { secret: pin, repairs })
        }
        None => payload
            .filter(|secret| stored.is_none_or(|h| h == hash_of(secret)))
            .map(|secret| Secret { secret, repairs: true }),
    }
}

fn hash_of(secret: &[u8; 32]) -> [u8; 32] {
    shared::claim_tag::claim_secret_hash(secret)
}

/// What the payload keys writer does about the secret: nothing, name the hash of the one the payload
/// already carries, or put one in the payload and name its hash.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SecretWrite {
    Nothing,
    Name([u8; 32]),
    Write([u8; 32]),
}

/// §2.5: a pinned device writes its pin back over any other secret while the stored hash is its
/// pin's or none; a device with no pin names the payload's secret only while none is stored, and
/// draws one only where the payload has none either. Never a secret against the stored hash, and
/// never one or its hash in a manifested project (SPEC 15.2.1).
pub fn secret_write(manifested: bool, payload: Option<[u8; 32]>, pin: Option<[u8; 32]>, stored: Option<[u8; 32]>) -> SecretWrite {
    match (pin, stored) {
        _ if manifested => SecretWrite::Nothing,
        (Some(pin), Some(h)) if h != hash_of(&pin) => SecretWrite::Nothing,
        (Some(pin), _) if payload != Some(pin) => SecretWrite::Write(pin),
        (Some(pin), None) => SecretWrite::Name(pin),
        (Some(_), Some(_)) | (None, Some(_)) => SecretWrite::Nothing,
        (None, None) => match payload {
            Some(secret) => SecretWrite::Name(secret),
            None => SecretWrite::Write(shared::claim_tag::new_secret()),
        },
    }
}

/// The tag of participant row `row` (D1 (a)); none for a row id that is not a positive `SERIAL`.
pub fn tag(secret: &[u8; 32], project_id: Uuid, row: i32) -> Option<Bytes32> {
    let row = u32::try_from(row).ok().filter(|r| *r > 0)?;
    Some(Bytes32(shared::claim_tag::claim_tag(secret, project_id, row)))
}

/// The claims list joined to the roster by tag, then by `user_id`: a participant a served tag maps
/// to is claimed, with that claim's role; any other keeps what the server said from `user_id`. A
/// converted tag is skipped until S6: its row is served by `user_id` already, and a member's wrong
/// one would otherwise claim another participant and lend it the row's role (review of S4, F1).
pub fn join(users: &mut [User], claims: &[ProjectClaim], secret: &[u8; 32], project_id: Uuid) {
    for user in users.iter_mut() {
        let Some(own) = tag(secret, project_id, user.id) else { continue };
        if let Some(claim) = claims.iter().find(|c| c.claim_tag == own && c.claim_tag_by != ClaimTagBy::Converted) {
            user.claimed = true;
            user.admin = claim.admin;
        }
    }
}

/// §2.6: the device writes its tag when its row serves none (a claim still in `user_id` form
/// included), another (a stale secret), or one its account did not write.
pub fn repair_due(served_tag: Option<Bytes32>, served_by: Option<ClaimTagBy>, own: Bytes32) -> bool {
    served_tag != Some(own) || served_by != Some(ClaimTagBy::Own)
}

/// What a device with no local identity does with the tag served on its own row (§2.6, 25.38 (a)).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fresh {
    Take(i32),
    Suggest(i32),
    Pick,
}

pub fn fresh_identity(served: Option<(Bytes32, ClaimTagBy)>, rows: &[i32], secret: &[u8; 32], project_id: Uuid) -> Fresh {
    let Some((served, by)) = served else { return Fresh::Pick };
    match rows.iter().copied().find(|row| tag(secret, project_id, *row) == Some(served)) {
        Some(row) if by == ClaimTagBy::Own => Fresh::Take(row),
        Some(row) => Fresh::Suggest(row),
        None => Fresh::Pick,
    }
}

/// The secret §2.5 lets this device use for the project, from the row it last saw under the key it
/// holds now.
pub fn secret_of(entry: &LocalStorageProject) -> Option<Secret> {
    secret_under(entry, entry.cached_project.as_ref()?)
}

fn secret_under(entry: &LocalStorageProject, project: &ProjectDto) -> Option<Secret> {
    let key = key_of(entry)?;
    let project = Some(project).filter(|p| p.id == entry.project_id)?;
    let payload: ProjectPayload = crate::crypto::decrypt_json(&key, &project.payload).ok()?;
    usable_secret(manifested(entry), payload.claim_tag_secret(), claim_secret_pin(entry, &key), entry.claim_secret_hash.map(|h| h.0))
}

fn mapping_allowed(entry: &LocalStorageProject) -> bool {
    entry.fault_since.is_none() && !entry.key_rotated
}

/// The tag this device writes as its own for participant `row`: never in the server-fault state,
/// never without the current key, never under a secret §2.5 does not let it repair with.
pub fn own_claim_tag(entry: &LocalStorageProject, row: i32) -> Option<Bytes32> {
    let secret = secret_of(entry).filter(|s| s.repairs && mapping_allowed(entry))?;
    tag(&secret.secret, entry.project_id, row)
}

/// [`own_claim_tag`] under `landed`, the creation's own answer, when no sync has stored a row yet:
/// the claim the create writes would otherwise go up untagged (backlog 32.39).
pub fn own_claim_tag_under(entry: &LocalStorageProject, row: i32, landed: &ProjectDto) -> Option<Bytes32> {
    let project = entry.cached_project.as_ref().unwrap_or(landed);
    let secret = secret_under(entry, project).filter(|s| s.repairs && mapping_allowed(entry))?;
    tag(&secret.secret, entry.project_id, row)
}

/// [`own_claim_tag_under`] on the device store's entry for the project.
pub fn landed_in_store(project_id: Uuid, row: Option<i32>, landed: &ProjectDto) -> Option<Bytes32> {
    let state = super::local_storage::read_from_ls();
    own_claim_tag_under(state.projects.iter().find(|p| p.project_id == project_id)?, row?, landed)
}

/// The tag to name another claimant by in a request, only where the claims list holds it: the
/// server prefers a tag to a `user_id`, and one it does not hold names nobody.
pub fn held_tag(entry: &LocalStorageProject, row: i32) -> Option<Bytes32> {
    tag_for(entry, row).filter(|t| entry.cached_claims.as_ref().is_some_and(|claims| claims.iter().any(|c| c.claim_tag == *t)))
}

/// The tag of a participant this device preselects for someone else, an invitation's (D4 (a)).
pub fn tag_for(entry: &LocalStorageProject, row: i32) -> Option<Bytes32> {
    tag(&secret_of(entry)?.secret, entry.project_id, row)
}

/// The participant the picker preselects for a device with no local identity: the one a converted
/// or restaged tag on its own row maps to, confirmed by one tap and written then as its own (25.38).
pub fn suggested(entry: &LocalStorageProject, rows: &[i32]) -> Option<i32> {
    let secret = secret_of(entry).filter(|_| mapping_allowed(entry))?;
    match fresh_identity(entry.own_claim, rows, &secret.secret, entry.project_id) {
        Fresh::Take(row) | Fresh::Suggest(row) => Some(row),
        Fresh::Pick => None,
    }
}

/// [`own_claim_tag`], [`held_tag`] and [`tag_for`] on the device store's entry for the project.
pub fn in_store(project_id: Uuid, row: Option<i32>, of: fn(&LocalStorageProject, i32) -> Option<Bytes32>) -> Option<Bytes32> {
    let state = super::local_storage::read_from_ls();
    of(state.projects.iter().find(|p| p.project_id == project_id)?, row?)
}

/// A sync answer taken in: the stored hash and the claims list kept on the project's entry, the
/// roster joined to the claims, and a served own tag mapped for a device with no local identity.
/// An answer whose row does not open under the key held now was sent under an earlier one: its hash
/// and claims are not taken in, nor is the held secret settled by them.
pub fn absorb(state: &mut LocalStorageState, sync: &mut ProjectSync) {
    let Some(project) = sync.project.as_ref() else { return };
    let Some(entry) = state.projects.iter_mut().find(|p| p.project_id == project.id) else { return };
    let current = key_of(entry).filter(|key| crate::crypto::decrypt(key, &project.payload).is_ok());
    if let (Some(claims), Some(key)) = (sync.claims.as_ref(), current) {
        super::local_storage::take_claim_secret_hash(entry, sync.claim_secret_hash);
        entry.cached_claims = Some(claims.clone());
        super::local_storage::settle_held_claim_secret(entry, &key, sync.claim_secret_hash);
    }
    let (Some(key), Some(users)) = (key_of(entry), sync.users.as_mut()) else { return };
    let Ok(payload) = crate::crypto::decrypt_json::<ProjectPayload>(&key, &project.payload) else { return };
    let stored = entry.claim_secret_hash.map(|h| h.0);
    let Some(secret) = usable_secret(manifested(entry), payload.claim_tag_secret(), claim_secret_pin(entry, &key), stored) else { return };
    join(users, sync.claims.as_deref().unwrap_or_default(), &secret.secret, project.id);
    if entry.user_id.is_none() && mapping_allowed(entry) {
        let rows: Vec<i32> = users.iter().map(|u| u.id).collect();
        if let Fresh::Take(row) = fresh_identity(entry.own_claim, &rows, &secret.secret, project.id) {
            entry.user_id = Some(row);
        }
    }
}

/// S4 (D6 (b), §3): the claims a sync answer shows held by `user_id` alone, as tags under a secret
/// this device repairs with, for every participant but its own, which its own write converts.
/// Nothing in the server-fault state, without the current key, from a server with no claims list,
/// or from a device with no participant of its own, which its history entry could not name (25.35).
pub fn conversion(state: &LocalStorageState, sync: &ProjectSync, summary: &dyn Fn(String) -> String) -> Option<ConvertLegacyClaims> {
    let project = sync.project.as_ref()?;
    let entry = state.projects.iter().find(|p| p.project_id == project.id).filter(|e| mapping_allowed(e))?;
    let (key, users, claims) = (key_of(entry)?, sync.users.as_ref()?, sync.claims.as_ref()?);
    let payload: ProjectPayload = crate::crypto::decrypt_json(&key, &project.payload).ok()?;
    let stored = sync.claim_secret_hash.map(|h| h.0);
    let secret = usable_secret(manifested(entry), payload.claim_tag_secret(), claim_secret_pin(entry, &key), stored).filter(|s| s.repairs)?;
    let converter = entry.user_id?;
    let tags: Vec<LegacyClaimTag> = users
        .iter()
        .filter(|u| u.claimed && u.id != converter)
        .filter_map(|u| Some((u, tag(&secret.secret, project.id, u.id)?)))
        .filter(|(_, claim_tag)| !claims.iter().any(|held| held.claim_tag == *claim_tag))
        .map(|(u, claim_tag)| LegacyClaimTag { user_id: u.id, claim_tag, history: conversion_history(&key, converter, summary(crate::decrypted::user_name(&key, u))) })
        .collect();
    (!tags.is_empty()).then(|| ConvertLegacyClaims { project_id: project.id, claim_token: crate::crypto::claim_token(&key).to_vec(), claims: tags })
}

/// 25.35: the entry the server stores with a row this claim converts, under the existing
/// updated-project kind so that every build lists it, the converter as its sealed actor.
fn conversion_history(key: &[u8; 32], converter: i32, summary: String) -> Option<shared::HistoryContext> {
    let payload = shared::HistoryPayload {
        summary,
        actor_user_id: Some(converter),
        action: Some(shared::HistoryAction::Updated),
        entity: Some(shared::HistoryEntity::Project),
        entity_id: None,
        extra: Default::default(),
    };
    crate::entity_ids::sealed_history(key, payload).ok()
}

thread_local! {
    static CONVERSIONS_SENT: std::cell::RefCell<std::collections::HashSet<(Uuid, i32, [u8; 32])>> = Default::default();
    static TAGS_SENT: std::cell::RefCell<Vec<SentTag>> = Default::default();
}

type SentTag = (Uuid, i32, Bytes32, (Option<Bytes32>, Option<ClaimTagBy>));

/// A tag sent once per run: one the server could not write (a stale secret's claim, a tag held
/// elsewhere) would otherwise go up at every open.
pub fn unsent(mut convert: ConvertLegacyClaims) -> Option<ConvertLegacyClaims> {
    CONVERSIONS_SENT.with_borrow_mut(|sent| convert.claims.retain(|c| sent.insert((convert.project_id, c.user_id, c.claim_tag.0))));
    (!convert.claims.is_empty()).then_some(convert)
}

/// Backlog 25.54: the own tags a login batch carried that the server took the entry of, with the
/// row it served when they went up. One another account holds as `own` is dropped alone, the entry
/// accepted, so the same row comes back.
pub fn note_tags_sent(push: &[UpsertAccountProject], server: &[AccountProject], answer: &BatchUpsertResult) {
    let refused_otherwise = |id: &Uuid| answer.identity_rejected.contains(id) || answer.proof_rejected.contains(id) || answer.identity_restaged.contains(id);
    TAGS_SENT.with_borrow_mut(|sent| {
        for entry in push.iter().filter(|e| answer.accepted.contains(&e.project_id) && !refused_otherwise(&e.project_id)) {
            let (Some(row), Some(own)) = (entry.user_id, entry.claim_tag) else { continue };
            let served = server.iter().find(|r| r.project_id == entry.project_id).map_or((None, None), |r| (r.claim_tag, r.claim_tag_by));
            sent.push((entry.project_id, row, own, served));
        }
    });
}

/// A fresh read of the account's rows keeps only the tags whose row is served as when they went up:
/// one that landed is forgotten, so the row reset to that state later in the session is repaired.
pub fn settle_tags_sent(server: &[AccountProject]) {
    let served = |id: Uuid| server.iter().find(|r| r.project_id == id).map_or((None, None), |r| (r.claim_tag, r.claim_tag_by));
    TAGS_SENT.with_borrow_mut(|sent| sent.retain(|(id, _, _, before)| served(*id) == *before));
}

/// Whether `own` went up this session for participant `row` over the row the server serves now.
pub fn tag_refused(project_id: Uuid, row: i32, own: Bytes32, served: (Option<Bytes32>, Option<ClaimTagBy>)) -> bool {
    TAGS_SENT.with_borrow(|sent| sent.contains(&(project_id, row, own, served)))
}

/// At sign-out: the next account's batches start from nothing.
pub fn forget_tags_sent() {
    TAGS_SENT.with_borrow_mut(Vec::clear);
}

/// A conversion the server did not take (no membership yet on a first open, a network error) goes
/// up again at the next sync.
pub fn unsend(convert: &ConvertLegacyClaims) {
    CONVERSIONS_SENT.with_borrow_mut(|sent| convert.claims.iter().for_each(|c| _ = sent.remove(&(convert.project_id, c.user_id, c.claim_tag.0))));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_fixtures::{make_project, make_user, test_key};
    use crate::crypto::{encrypt_padded_json, key_to_fragment};
    use shared::claim_tag::claim_secret_hash;

    const P: [u8; 32] = [0x1a; 32];
    const X: [u8; 32] = [0x2b; 32];
    const PROJECT: Uuid = Uuid::from_u128(0x7a6);

    fn h(secret: [u8; 32]) -> Option<[u8; 32]> {
        Some(claim_secret_hash(&secret))
    }

    fn t(secret: &[u8; 32], row: i32) -> Bytes32 {
        Bytes32(shared::claim_tag::claim_tag(secret, PROJECT, row as u32))
    }

    fn row_with(secret: Option<[u8; 32]>) -> shared::ProjectDto {
        let mut payload = ProjectPayload { name: "Corse".into(), currency: "EUR".into(), description: None, status: None, extra: Default::default() };
        if let Some(secret) = secret {
            payload.take_claim_tag_secret(Some(secret));
        }
        shared::ProjectDto { payload: encrypt_padded_json(&test_key(), &payload).unwrap(), ..make_project(&test_key(), PROJECT, "Corse", "EUR") }
    }

    /// A device holding the key, the row under `payload_secret`, `pin` pinned and `stored` served.
    fn entry(payload_secret: Option<[u8; 32]>, pin: Option<[u8; 32]>, stored: Option<[u8; 32]>) -> LocalStorageProject {
        let mut state = LocalStorageState::default();
        crate::common::local_storage::upsert_project_key(&mut state, PROJECT, key_to_fragment(&test_key()));
        if let Some(pin) = pin {
            crate::common::local_storage::pin_claim_secret(&mut state, PROJECT, &test_key(), &pin, true);
        }
        let mut entry = state.projects.remove(0);
        entry.cached_project = Some(row_with(payload_secret));
        entry.claim_secret_hash = stored.map(Bytes32);
        entry.user_id = Some(4);
        entry
    }

    fn named(name: String) -> String {
        format!("converted {name}")
    }

    fn claim(tag: Bytes32, by: ClaimTagBy, admin: bool) -> ProjectClaim {
        ProjectClaim { claim_tag: tag, claim_tag_by: by, admin }
    }

    fn roster(claimed: &[i32]) -> Vec<User> {
        (1..=4).map(|id| User { claimed: claimed.contains(&id), ..make_user(&test_key(), id, "N") }).collect()
    }

    fn shown(users: &[User]) -> Vec<(i32, bool, bool)> {
        users.iter().map(|u| (u.id, u.claimed, u.admin)).collect()
    }

    /// §2.5, 25.30: a device with no pin maps and repairs under the payload's secret only if its hash
    /// is the stored one; served a payload that fails it, it maps and repairs nothing.
    #[test]
    fn a_device_with_no_pin_trusts_only_the_stored_hash() {
        assert_eq!(usable_secret(false, Some(P), None, h(P)), Some(Secret { secret: P, repairs: true }));
        assert_eq!(usable_secret(false, Some(X), None, h(P)), None, "a payload that fails the stored hash");
        assert_eq!(usable_secret(false, None, None, h(P)), None);
        assert_eq!(usable_secret(false, Some(P), None, None), Some(Secret { secret: P, repairs: true }), "no hash stored yet: first use");
        assert_eq!(usable_secret(false, None, None, None), None);

        let unpinned = entry(Some(X), None, h(P));
        assert_eq!(secret_of(&unpinned), None);
        assert_eq!(own_claim_tag(&unpinned, 4), None, "repairs nothing");
        let users = roster(&[]);
        let mut state = LocalStorageState { projects: vec![LocalStorageProject { user_id: None, own_claim: Some((t(&X, 2), ClaimTagBy::Own)), ..unpinned }], ..Default::default() };
        let mut sync = served(row_with(Some(X)), users.clone(), vec![claim(t(&X, 2), ClaimTagBy::Own, true)], h(P));
        absorb(&mut state, &mut sync);
        assert_eq!(shown(sync.users.as_ref().unwrap()), shown(&users), "maps nothing");
        assert_eq!(state.projects[0].user_id, None);
    }

    /// 25.30: a key holder's replaced secret is not adopted: the claimant's tag under the pin stays
    /// mapped, nothing is re-tagged, and the pinned device writes its secret back.
    #[test]
    fn a_replaced_secret_is_not_adopted_and_the_pin_is_written_back() {
        assert_eq!(usable_secret(false, Some(X), Some(P), h(P)), Some(Secret { secret: P, repairs: false }));
        assert_eq!(usable_secret(false, Some(X), Some(P), None), Some(Secret { secret: P, repairs: false }));
        assert_eq!(secret_write(false, Some(X), Some(P), h(P)), SecretWrite::Write(P));
        assert_eq!(secret_write(false, Some(X), Some(P), None), SecretWrite::Write(P));
        assert_eq!(secret_write(false, None, Some(P), None), SecretWrite::Write(P));

        let replaced = entry(Some(X), Some(P), h(P));
        assert_eq!(own_claim_tag(&replaced, 4), None, "re-tags nothing");
        let mut sync = served(row_with(Some(X)), roster(&[]), vec![claim(t(&P, 2), ClaimTagBy::Own, false)], h(P));
        let mut state = LocalStorageState { projects: vec![replaced], ..Default::default() };
        absorb(&mut state, &mut sync);
        assert_eq!(shown(sync.users.as_ref().unwrap()), vec![(1, false, false), (2, true, false), (3, false, false), (4, false, false)], "the claimant's tag stays");

        let restored = entry(Some(P), Some(P), h(P));
        assert_eq!(own_claim_tag(&restored, 4), Some(t(&P, 4)), "once written back, it repairs");
    }

    /// The writer names a hash only for the secret it may use, and never one against the stored hash.
    #[test]
    fn the_writer_names_the_hash_of_the_usable_secret_only() {
        assert_eq!(secret_write(false, Some(P), Some(P), None), SecretWrite::Name(P));
        assert_eq!(secret_write(false, Some(P), Some(P), h(P)), SecretWrite::Nothing);
        assert_eq!(secret_write(false, Some(P), None, None), SecretWrite::Name(P), "first use");
        assert_eq!(secret_write(false, Some(P), None, h(P)), SecretWrite::Nothing);
        assert_eq!(secret_write(false, Some(X), None, h(P)), SecretWrite::Nothing, "a device with no pin never writes against the hash");
        assert_eq!(secret_write(false, None, None, h(P)), SecretWrite::Nothing);
        assert_eq!(secret_write(false, Some(P), Some(P), h(X)), SecretWrite::Nothing, "a pin the stored hash refuses is never sent");
        assert_eq!(usable_secret(false, Some(P), Some(P), h(X)), Some(Secret { secret: P, repairs: false }));
        let SecretWrite::Write(fresh) = secret_write(false, None, None, None) else { panic!("a project with no secret gets one") };
        assert_ne!(fresh, P);
    }

    /// SPEC 15.2.1 claims step 5, participant-tag.md §2.5 (backlog 0.184 (d), 0.359): the version the
    /// first manifest writes, with no `claimTagSecret` and no stored hash, is the one move of the
    /// secret outside a key change a pin accepts: no tag under the retired secret, nothing written
    /// back, no secret drawn, and in a manifested project never a secret or its hash again. The same
    /// version in a project with no manifest is refused: the pin keeps its secret and writes it back.
    #[test]
    fn the_first_manifests_version_retires_the_pin_and_nothing_is_written_back() {
        for pin in [Some(P), None] {
            assert_eq!(usable_secret(true, None, pin, None), None, "{pin:?}: the tags are under k_claim");
            assert_eq!(secret_write(true, None, pin, None), SecretWrite::Nothing, "{pin:?}: nothing written back, nothing drawn");
            for (payload, stored) in [(Some(P), None), (None, h(P)), (Some(P), h(P)), (Some(X), h(X))] {
                assert_eq!(usable_secret(true, payload, pin, stored), None, "{pin:?} {payload:?} {stored:?}");
                assert_eq!(secret_write(true, payload, pin, stored), SecretWrite::Nothing, "{pin:?} {payload:?} {stored:?}");
            }
        }
        assert_eq!(usable_secret(false, None, Some(P), None), Some(Secret { secret: P, repairs: false }), "refused in any other version");
        assert_eq!(secret_write(false, None, Some(P), None), SecretWrite::Write(P));
    }

    fn held_manifest() -> crate::v2_manifest::Pin {
        crate::v2_manifest::Pin { epoch: 1, mepoch: 1, mac: [7; 32], ext: Vec::new() }
    }

    fn with_converter(state: &LocalStorageState) -> LocalStorageState {
        let mut state = state.clone();
        state.projects[0].user_id = Some(4);
        state
    }

    fn claimed_on_two(held: LocalStorageProject, manifest: Option<shared::ServedManifest>) -> (LocalStorageState, ProjectSync) {
        let state = LocalStorageState { projects: vec![LocalStorageProject { user_id: None, own_claim: Some((t(&P, 2), ClaimTagBy::Own)), ..held }], ..Default::default() };
        let sync = ProjectSync { manifest, ..served(row_with(Some(P)), roster(&[1, 2]), vec![claim(t(&P, 2), ClaimTagBy::Own, true)], h(P)) };
        (state, sync)
    }

    /// SPEC 15.2.1 claims step 5 (backlog 0.395): a device that keeps a manifest pin or floor for
    /// the project, both from a manifest whose MAC held, takes no secret from the payload or its pin,
    /// so it computes, joins, maps and converts no tag under the retired secret.
    #[test]
    fn a_held_manifest_pin_or_floor_retires_the_secret_for_every_reader() {
        let pinned = LocalStorageProject { manifest_pin: Some(held_manifest()), ..entry(Some(P), Some(P), h(P)) };
        let floored = LocalStorageProject { manifest_floor: Some(held_manifest()), ..entry(Some(P), Some(P), h(P)) };
        for held in [pinned, floored] {
            assert_eq!(secret_of(&held), None);
            assert_eq!(own_claim_tag(&held, 4), None);
            assert_eq!(own_claim_tag_under(&held, 4, &row_with(Some(P))), None);
            assert_eq!(tag_for(&held, 3), None);
            let (mut state, mut sync) = claimed_on_two(held, None);
            assert!(conversion(&with_converter(&state), &sync, &named).is_none());
            absorb(&mut state, &mut sync);
            assert_eq!(state.projects[0].user_id, None, "no own tag mapped");
            assert_eq!(shown(sync.users.as_deref().unwrap()), shown(&roster(&[1, 2])), "no claim joined");
        }
    }

    /// Backlog 0.395: a served manifest the device keeps no pin or floor from moves nothing; with
    /// neither, the secret reads as v1.
    #[test]
    fn a_served_manifest_alone_leaves_the_secret_as_v1() {
        let served_manifest = shared::ServedManifest { e: 1, s: 1, mepoch: 1, count: 0, root: "r".into(), ext: None, mac: "m".into() };
        for manifest in [Some(served_manifest), None] {
            let neither = entry(Some(P), Some(P), h(P));
            assert_eq!(secret_of(&neither), Some(Secret { secret: P, repairs: true }));
            assert_eq!(own_claim_tag(&neither, 4), Some(t(&P, 4)));
            let (mut state, mut sync) = claimed_on_two(neither, manifest);
            assert!(conversion(&with_converter(&state), &sync, &named).is_some());
            absorb(&mut state, &mut sync);
            assert_eq!(state.projects[0].user_id, Some(2));
            assert_eq!(shown(sync.users.as_deref().unwrap()), vec![(1, true, false), (2, true, true), (3, false, false), (4, false, false)]);
        }
    }

    fn served(project: shared::ProjectDto, users: Vec<User>, claims: Vec<ProjectClaim>, stored: Option<[u8; 32]>) -> ProjectSync {
        ProjectSync {
            data_version: 3,
            project: Some(project),
            users: Some(users),
            expenses: None,
            payments: None,
            recurring: None,
            server_date: None,
            server_time: None,
            rotated: None,
            claims: Some(claims),
            claim_secret_hash: stored.map(Bytes32),
            reminder_handle_kid: None,
            manifest: None,
            list: None,
            delta: None,
        }
    }

    /// Re-review of 25.65 (d), High: a sync answer sent under K1 that lands after the switch to K2 is
    /// not taken in as K2's: its hash would be recorded under K2 and the secret held under K2 dropped.
    #[test]
    fn a_sync_answer_from_before_the_switch_keeps_the_held_secret() {
        let (k1, k2, project_id) = (crate::crypto::generate_key(), crate::crypto::generate_key(), Uuid::from_u128(9));
        let (s1, s2) = ([0x50u8; 32], [0x6eu8; 32]);
        let mut payload = ProjectPayload { name: "T".into(), currency: "EUR".into(), description: None, status: None, extra: Default::default() };
        payload.take_claim_tag_secret(Some(s1));
        let row = shared::ProjectDto { payload: encrypt_padded_json(&k1, &payload).unwrap(), ..make_project(&k1, project_id, "T", "EUR") };
        let mut state = LocalStorageState::default();
        crate::common::local_storage::upsert_project_key(&mut state, project_id, key_to_fragment(&k1));
        crate::common::local_storage::pin_claim_secret(&mut state, project_id, &k1, &s1, true);
        crate::common::local_storage::take_claim_secret_hash(&mut state.projects[0], Some(Bytes32(claim_secret_hash(&s1))));
        assert!(crate::rotation_flow::switch_local(&mut state, project_id, &k1, &k2, 2, 2));
        crate::common::local_storage::hold_claim_secret(&mut state, project_id, &k2, &s2);

        let mut late = served(row, vec![], vec![], Some(claim_secret_hash(&s1)));
        late.users = None;
        absorb(&mut state, &mut late);

        assert_eq!(crate::common::local_storage::held_claim_secret(&state.projects[0], &k2), Some(s2), "still held");
        assert_eq!(crate::rotation_flow::cached_claims(&state, project_id, &k2), crate::rotation_flow::ClaimsAtKeyChange::Restage(s2));
    }

    /// S4: a converted tag sits on a row the server still holds by `user_id`, so until S6 it may only
    /// confirm a participant served claimed; one naming an unclaimed participant (a hostile member's
    /// conversion) claims nothing, and a converted tag never carries the row's admin role over.
    #[test]
    fn a_converted_tag_neither_adds_a_claim_nor_lends_a_role() {
        let mut users = roster(&[2]);
        let claims = vec![claim(t(&P, 3), ClaimTagBy::Converted, true), claim(t(&P, 2), ClaimTagBy::Converted, true)];
        join(&mut users, &claims, &P, PROJECT);
        assert_eq!(shown(&users), vec![(1, false, false), (2, true, false), (3, false, false), (4, false, false)]);

        let mut own = roster(&[]);
        join(&mut own, &[claim(t(&P, 3), ClaimTagBy::Own, true)], &P, PROJECT);
        assert_eq!(shown(&own)[2], (3, true, true), "an own tag still claims and carries its role");
    }

    /// §1, S3: the claims list joined to the roster by tag, then by `user_id`; a tag that maps to no
    /// participant claims nothing.
    #[test]
    fn the_claims_list_joins_the_roster_by_tag_then_by_user_id() {
        let mut users = roster(&[2, 3]);
        let claims = vec![claim(t(&P, 1), ClaimTagBy::Own, true), claim(t(&P, 2), ClaimTagBy::Converted, false), claim(t(&P, 99), ClaimTagBy::Own, true)];
        join(&mut users, &claims, &P, PROJECT);
        assert_eq!(shown(&users), vec![(1, true, true), (2, true, false), (3, true, false), (4, false, false)]);

        let mut other_secret = roster(&[]);
        join(&mut other_secret, &claims, &X, PROJECT);
        assert_eq!(shown(&other_secret), shown(&roster(&[])));
    }

    /// R2.F5: an old build re-picks with `user_id` alone, the server clears the old tag, and a new
    /// build then shows the new participant claimed and the old one free.
    #[test]
    fn after_an_old_builds_repick_a_new_build_shows_the_new_participant() {
        let before = vec![claim(t(&P, 1), ClaimTagBy::Own, false)];
        let mut users = roster(&[1]);
        join(&mut users, &before, &P, PROJECT);
        assert_eq!(shown(&users)[..2], [(1, true, false), (2, false, false)]);

        let mut repicked = roster(&[2]);
        join(&mut repicked, &[], &P, PROJECT);
        assert_eq!(shown(&repicked)[..2], [(1, false, false), (2, true, false)]);
    }

    /// §2.6: the repair is due on none (a legacy `user_id`-only claim reads the same), a stale tag, and
    /// a tag its account did not write; not on its own tag.
    #[test]
    fn the_repair_is_due_on_none_stale_legacy_and_another_writer() {
        let own = t(&P, 4);
        assert!(repair_due(None, None, own), "none, or legacy user_id only");
        assert!(repair_due(Some(t(&X, 4)), Some(ClaimTagBy::Own), own), "stale secret");
        assert!(repair_due(Some(own), Some(ClaimTagBy::Converted), own));
        assert!(repair_due(Some(own), Some(ClaimTagBy::Restaged), own));
        assert!(!repair_due(Some(own), Some(ClaimTagBy::Own), own));
        assert_eq!(own_claim_tag(&entry(Some(P), Some(P), h(P)), 4), Some(own));
    }

    /// S5 (D2 (b), §2.5, §2.6): after a removal's commit a claimant's device that pinned the old
    /// secret under the old key computes under the new one with the key it adopts, and its row's
    /// restaged tag is due its own write, which displaces it; a row the commit cleared is due too.
    /// Until a sync serves the moved hash it repairs nothing.
    #[test]
    fn a_claimant_whose_tag_a_removal_swapped_rewrites_it_as_its_own_under_the_new_key() {
        let k2 = [0x22u8; 32];
        let mut state = LocalStorageState::default();
        crate::common::local_storage::upsert_project_key(&mut state, PROJECT, key_to_fragment(&test_key()));
        crate::common::local_storage::pin_claim_secret(&mut state, PROJECT, &test_key(), &P, true);
        crate::common::local_storage::upsert_project_key(&mut state, PROJECT, key_to_fragment(&k2));
        let mut payload = ProjectPayload { name: "Corse".into(), currency: "EUR".into(), description: None, status: None, extra: Default::default() };
        payload.take_claim_tag_secret(Some(X));
        let row = shared::ProjectDto { payload: encrypt_padded_json(&k2, &payload).unwrap(), ..make_project(&k2, PROJECT, "Corse", "EUR") };
        let adopted = LocalStorageProject { cached_project: Some(row), claim_secret_hash: h(X).map(Bytes32), user_id: Some(4), ..state.projects.remove(0) };

        let own = own_claim_tag(&adopted, 4);
        assert_eq!(own, Some(t(&X, 4)), "the new secret, not the old pin");
        assert!(repair_due(Some(t(&X, 4)), Some(ClaimTagBy::Restaged), own.unwrap()));
        assert!(repair_due(None, None, own.unwrap()), "a row the commit cleared");
        let unsynced = LocalStorageProject { claim_secret_hash: h(P).map(Bytes32), ..adopted };
        assert_eq!(own_claim_tag(&unsynced, 4), None, "the old hash still served");
    }

    /// 32.39: the creator's entry holds no synced row yet; the row the creation landed with stands in
    /// for it, under the same §2.5 rules, and a synced row still wins.
    #[test]
    fn a_creation_tags_its_claim_from_the_landed_row_before_any_sync() {
        let unsynced = LocalStorageProject { cached_project: None, ..entry(Some(P), Some(P), h(P)) };
        assert_eq!(own_claim_tag(&unsynced, 4), None);
        assert_eq!(own_claim_tag_under(&unsynced, 4, &row_with(Some(P))), Some(t(&P, 4)));
        assert_eq!(own_claim_tag_under(&unsynced, 4, &row_with(Some(X))), None, "not the pinned secret");
        assert_eq!(own_claim_tag_under(&LocalStorageProject { fault_since: Some(1), ..unsynced.clone() }, 4, &row_with(Some(P))), None);
        assert_eq!(own_claim_tag_under(&LocalStorageProject { key_rotated: true, ..unsynced }, 4, &row_with(Some(P))), None);
        let synced = entry(Some(X), Some(P), h(P));
        assert_eq!(own_claim_tag_under(&synced, 4, &row_with(Some(P))), None, "the synced row is read first");
    }

    /// §2.4, §2.6: never in the server-fault state, never without the current key.
    #[test]
    fn no_repair_in_the_server_fault_state_or_without_the_current_key() {
        let fine = entry(Some(P), Some(P), h(P));
        assert!(own_claim_tag(&fine, 4).is_some());
        assert_eq!(own_claim_tag(&LocalStorageProject { fault_since: Some(1), ..fine.clone() }, 4), None);
        assert_eq!(own_claim_tag(&LocalStorageProject { key_rotated: true, ..fine.clone() }, 4), None);
        assert_eq!(own_claim_tag(&LocalStorageProject { encryption_key: Some(key_to_fragment(&[9; 32])), ..fine.clone() }, 4), None);
        assert_eq!(own_claim_tag(&LocalStorageProject { cached_project: None, ..fine.clone() }, 4), None);

        let mut state = LocalStorageState { projects: vec![LocalStorageProject { user_id: None, fault_since: Some(1), own_claim: Some((t(&P, 2), ClaimTagBy::Own)), ..fine }], ..Default::default() };
        absorb(&mut state, &mut served(row_with(Some(P)), roster(&[]), vec![claim(t(&P, 2), ClaimTagBy::Own, false)], h(P)));
        assert_eq!(state.projects[0].user_id, None, "maps nothing in the server-fault state");
    }

    /// 25.18 S5: a key change's new secret, held under the new key, is pinned at the first sync serving
    /// its hash; a sync serving another hash drops it, and it is never pinned after.
    #[test]
    fn a_held_claim_secret_is_pinned_only_by_a_sync_serving_its_hash() {
        let mut state = LocalStorageState { projects: vec![entry(Some(P), None, h(X))], ..Default::default() };
        crate::common::local_storage::hold_claim_secret(&mut state, PROJECT, &test_key(), &P);
        let mut mismatched = state.clone();

        absorb(&mut state, &mut served(row_with(Some(P)), roster(&[]), vec![], h(P)));
        assert_eq!(claim_secret_pin(&state.projects[0], &test_key()), Some(P));
        assert!(state.projects[0].held_claim_secrets.is_empty());

        absorb(&mut mismatched, &mut served(row_with(Some(P)), roster(&[]), vec![], h(X)));
        assert!(mismatched.projects[0].held_claim_secrets.is_empty(), "another hash drops it");
        absorb(&mut mismatched, &mut served(row_with(Some(P)), roster(&[]), vec![], h(P)));
        assert_eq!(claim_secret_pin(&mismatched.projects[0], &test_key()), None, "never pinned after a mismatch");
    }

    /// 25.38 (a): a fresh device maps a served own tag; a converted or restaged one it only
    /// preselects, writing nothing before the tap.
    #[test]
    fn a_fresh_device_takes_an_own_tag_and_only_preselects_another_writers() {
        let rows = [1, 2, 3];
        assert_eq!(fresh_identity(Some((t(&P, 2), ClaimTagBy::Own)), &rows, &P, PROJECT), Fresh::Take(2));
        assert_eq!(fresh_identity(Some((t(&P, 2), ClaimTagBy::Converted)), &rows, &P, PROJECT), Fresh::Suggest(2));
        assert_eq!(fresh_identity(Some((t(&P, 2), ClaimTagBy::Restaged)), &rows, &P, PROJECT), Fresh::Suggest(2));
        assert_eq!(fresh_identity(Some((t(&P, 9), ClaimTagBy::Own)), &rows, &P, PROJECT), Fresh::Pick, "maps to no participant");
        assert_eq!(fresh_identity(None, &rows, &P, PROJECT), Fresh::Pick);

        let fresh = |by| LocalStorageProject { user_id: None, own_claim: Some((t(&P, 2), by)), ..entry(Some(P), Some(P), h(P)) };
        for (by, mapped, preselected) in [(ClaimTagBy::Own, Some(2), Some(2)), (ClaimTagBy::Converted, None, Some(2)), (ClaimTagBy::Restaged, None, Some(2))] {
            let mut state = LocalStorageState { projects: vec![fresh(by)], ..Default::default() };
            let mut sync = served(row_with(Some(P)), roster(&[]), vec![claim(t(&P, 2), by, false)], h(P));
            absorb(&mut state, &mut sync);
            assert_eq!(state.projects[0].user_id, mapped, "{by:?}");
            assert_eq!(suggested(&state.projects[0], &rows), preselected, "{by:?}");
        }
        assert_eq!(own_claim_tag(&entry(Some(P), Some(P), h(P)), 2), Some(t(&P, 2)), "the tap writes it as its own");
    }

    /// A request names another claimant by tag only where the claims list holds it.
    #[test]
    fn a_request_names_a_tag_only_where_the_claims_list_holds_it() {
        let mut held = entry(Some(P), Some(P), h(P));
        held.cached_claims = Some(vec![claim(t(&P, 2), ClaimTagBy::Own, false)]);
        assert_eq!(held_tag(&held, 2), Some(t(&P, 2)));
        assert_eq!(held_tag(&held, 3), None, "a legacy claim is named by user_id");
        assert_eq!(tag_for(&held, 3), Some(t(&P, 3)), "an invitation names the participant it preselects");
        assert_eq!(held_tag(&entry(Some(X), None, h(P)), 2), None);
    }

    /// S4: every participant the server shows claimed whose tag the claims list lacks goes up as a
    /// tag, never the device's own, and only under a secret it repairs with.
    #[test]
    fn the_claims_still_held_by_user_id_go_up_as_tags_but_the_own_one() {
        let state = LocalStorageState { projects: vec![entry(Some(P), Some(P), h(P))], ..Default::default() };
        let sync = served(row_with(Some(P)), roster(&[1, 2, 4]), vec![claim(t(&P, 2), ClaimTagBy::Own, false)], h(P));
        let sent = conversion(&state, &sync, &named).expect("participant 1 is held by user_id alone");
        let pairs: Vec<(i32, Bytes32)> = sent.claims.iter().map(|c| (c.user_id, c.claim_tag)).collect();
        assert_eq!((sent.project_id, pairs), (PROJECT, vec![(1, t(&P, 1))]));
        assert_eq!(sent.claim_token, crate::crypto::claim_token(&test_key()).to_vec());

        let converted = served(row_with(Some(P)), roster(&[1, 2, 4]), vec![claim(t(&P, 1), ClaimTagBy::Converted, false), claim(t(&P, 2), ClaimTagBy::Own, false)], h(P));
        assert!(conversion(&state, &converted, &named).is_none(), "nothing left in user_id form");

        let replaced = LocalStorageState { projects: vec![entry(Some(X), Some(P), h(P))], ..Default::default() };
        assert!(conversion(&replaced, &served(row_with(Some(X)), roster(&[1, 4]), vec![], h(P)), &named).is_none(), "a replaced secret converts nothing");
        let unpinned = LocalStorageState { projects: vec![entry(Some(X), None, h(P))], ..Default::default() };
        assert!(conversion(&unpinned, &served(row_with(Some(X)), roster(&[1, 4]), vec![], h(P)), &named).is_none(), "a payload that fails the stored hash");
        let faulted = LocalStorageState { projects: vec![LocalStorageProject { fault_since: Some(1), ..entry(Some(P), Some(P), h(P)) }], ..Default::default() };
        assert!(conversion(&faulted, &served(row_with(Some(P)), roster(&[1, 4]), vec![], h(P)), &named).is_none(), "never in the server-fault state");
        let mut older = served(row_with(Some(P)), roster(&[1, 4]), vec![], h(P));
        older.claims = None;
        assert!(conversion(&state, &older, &named).is_none(), "a server with no claims list");
    }

    /// 25.35: each converted claim carries a history entry under the key, naming the participant and,
    /// as its actor, the converter's own participant, the existing updated-project kind every build reads.
    #[test]
    fn a_conversion_of_another_members_claim_seals_a_history_entry_naming_the_converter() {
        let state = LocalStorageState { projects: vec![entry(Some(P), Some(P), h(P))], ..Default::default() };
        let mut users = roster(&[1, 3]);
        users[0] = User { claimed: true, ..make_user(&test_key(), 1, "Bob") };
        let sent = conversion(&state, &served(row_with(Some(P)), users, vec![], h(P)), &named).expect("participants 1 and 3");
        let entries: Vec<shared::HistoryEntry> = sent
            .claims
            .iter()
            .map(|c| {
                let history = c.history.clone().expect("a history entry per converted claim");
                assert_eq!(history.actor_user_id, None, "the actor is sealed, never in clear");
                shared::HistoryEntry { chain: None, id: c.user_id.into(), project_id: PROJECT, actor_user_id: None, actor_account_id: None, action: shared::HistoryAction::Deleted, entity: shared::HistoryEntity::Expense, entity_id: None, payload: history.payload, created_at: Default::default(), eid: history.eid }
            })
            .collect();
        let shown = crate::project_history::project_history_page::shown_by(&test_key(), &entries, &[(4, "Ana".into())]);
        assert_eq!(shown.len(), 2);
        assert!(shown.iter().all(|(action, actor, _)| *action == shared::HistoryAction::Updated && actor == "Ana"), "{shown:?}");
        assert!(shown[0].2.contains("Bob"), "{shown:?}");

        let unpicked = LocalStorageState { projects: vec![LocalStorageProject { user_id: None, ..entry(Some(P), Some(P), h(P)) }], ..Default::default() };
        assert!(conversion(&unpicked, &served(row_with(Some(P)), roster(&[1, 3]), vec![], h(P)), &named).is_none(), "no participant to name as the converter");
    }

    /// S4: a tag goes up once per run, so a claim the server cannot convert is not sent at every open.
    #[test]
    fn a_conversion_goes_up_once() {
        let convert = |rows: &[i32]| ConvertLegacyClaims {
            project_id: PROJECT,
            claim_token: vec![5; 32],
            claims: rows.iter().map(|&r| LegacyClaimTag { user_id: r, claim_tag: t(&P, r), history: None }).collect(),
        };
        assert_eq!(unsent(convert(&[1, 3])).map(|c| c.claims.len()), Some(2));
        assert!(unsent(convert(&[1, 3])).is_none());
        assert_eq!(unsent(convert(&[1, 2])).map(|c| c.claims), Some(vec![LegacyClaimTag { user_id: 2, claim_tag: t(&P, 2), history: None }]));
        unsend(&convert(&[1]));
        assert_eq!(unsent(convert(&[1, 2])).map(|c| c.claims), Some(vec![LegacyClaimTag { user_id: 1, claim_tag: t(&P, 1), history: None }]), "a refused one goes up again");
    }

    /// The sync answer's hash and claims are kept on the entry for the writer and the requests.
    #[test]
    fn a_sync_answer_keeps_its_hash_and_claims_on_the_entry() {
        let claims = vec![claim(t(&P, 2), ClaimTagBy::Own, false)];
        let mut state = LocalStorageState { projects: vec![entry(Some(P), Some(P), None)], ..Default::default() };
        absorb(&mut state, &mut served(row_with(Some(P)), roster(&[]), claims.clone(), h(P)));
        assert_eq!((state.projects[0].claim_secret_hash, state.projects[0].cached_claims.clone()), (h(P).map(Bytes32), Some(claims)));
    }
}
