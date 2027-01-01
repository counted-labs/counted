use super::*;
use crate::common::local_storage::LocalStorageProject;
use crate::common::test_fixtures::make_project;
use crate::crypto::{claim_token, generate_key, key_to_fragment};
use crate::friends::friends_service::OwnKeys;

fn own() -> OwnKeys {
    let seed = crate::hybrid::generate_kem_seed();
    let (x25519_public, x25519) = crate::crypto::generate_keypair();
    OwnKeys { x25519, kem_seed: seed, x25519_public, kem_public: crate::hybrid::kem_public_key(&seed) }
}

fn synced(key: &[u8; 32], epoch: i32) -> (LocalStorageProject, ProjectSync) {
    let id = Uuid::new_v4();
    let project = ProjectDto { key_epoch: epoch, ..make_project(key, id, "Trip", "EUR") };
    let entry = LocalStorageProject { project_id: id, encryption_key: Some(key_to_fragment(key)), ..Default::default() };
    let mut sync: ProjectSync = serde_json::from_str(r#"{"dataVersion":1}"#).unwrap();
    sync.project = Some(project);
    (entry, sync)
}

/// SPEC 15.10.4: "Every device of the F2a build writes its own directory entry at every sync". The
/// batch sync owes one for each project it answered under the held key that the account is a
/// member of, whose entry this device has not written at that epoch and keypair, opened or not.
#[test]
fn a_sync_owes_the_entry_of_every_membership_not_written_at_its_epoch() {
    let (account, own) = (Uuid::new_v4(), own());
    let (key, current_key, older_key) = (generate_key(), generate_key(), generate_key());
    let (mut never, never_sync) = synced(&key, 2);
    let (mut current, current_sync) = synced(&current_key, 2);
    let (mut older, older_sync) = synced(&older_key, 3);
    let (anonymous, anonymous_sync) = synced(&generate_key(), 0);
    let (mut keyless, keyless_sync) = synced(&generate_key(), 0);
    for entry in [&mut never, &mut current, &mut older, &mut keyless] {
        entry.synced_account = Some(account);
    }
    (current.member_key_at, current.member_key_for) = (Some(2), Some(member_key_stamp(&own, &claim_token(&current_key))));
    (older.member_key_at, older.member_key_for) = (Some(2), Some(member_key_stamp(&own, &claim_token(&older_key))));
    keyless.encryption_key = None;
    let rotated = ProjectSync { rotated: Some(never.project_id), project: None, ..never_sync.clone() };
    let state = LocalStorageState { projects: vec![never.clone(), current, older.clone(), anonymous, keyless], ..Default::default() };

    let owed = owed_member_keys(&state, &answered_epochs(&[never_sync, current_sync, older_sync, anonymous_sync, keyless_sync, rotated]), account, &own);
    let ids: Vec<Uuid> = owed.iter().map(|w| w.project_id).collect();
    assert_eq!(ids, vec![never.project_id, older.project_id]);
    assert_eq!(owed[0].token, Some(claim_token(&key).to_vec()), "each with its own project's token");
    let opened: serde_json::Value = crate::crypto::decrypt_json(&key, &owed[0].member_key).unwrap();
    assert_eq!((opened["account"].as_str(), opened["use"].as_str()), (Some(account.to_string().as_str()), Some("member-key")));

    let other_keys = owed_member_keys(&state, &[], account, &own);
    assert!(other_keys.is_empty());
}

#[test]
fn a_written_entry_is_stamped_at_the_epoch_the_sync_answered() {
    let (account, own) = (Uuid::new_v4(), own());
    let (mut entry, sync) = synced(&generate_key(), 4);
    entry.synced_account = Some(account);
    let mut state = LocalStorageState { projects: vec![entry.clone()], ..Default::default() };
    let answered = answered_epochs(&[sync]);
    let sent = owed_member_keys(&state, &answered, account, &own);
    stamp_written(&mut state, &answered, &sent, &[], &own);
    assert_eq!(owed_member_keys(&state, &answered, account, &own).len(), 1, "an entry the server did not write");
    stamp_written(&mut state, &answered, &sent, &[entry.project_id], &own);
    assert!(owed_member_keys(&state, &answered, account, &own).is_empty());
    assert_eq!(state.projects[0].member_key_at, Some(4));
}

/// Backlog 0.812: a server that reports the next epoch early has the entry written under the key
/// held then stamped at that epoch; the next key, at the same epoch, still owes its own entry.
#[test]
fn an_entry_stamped_at_an_early_epoch_is_owed_again_under_the_next_key() {
    let (account, own) = (Uuid::new_v4(), own());
    let next = generate_key();
    let (mut entry, early) = synced(&generate_key(), 3);
    entry.synced_account = Some(account);
    let mut state = LocalStorageState { projects: vec![entry.clone()], ..Default::default() };
    let answered = answered_epochs(&[early]);
    let sent = owed_member_keys(&state, &answered, account, &own);
    stamp_written(&mut state, &answered, &sent, &[entry.project_id], &own);
    crate::common::local_storage::upsert_project_key(&mut state, entry.project_id, key_to_fragment(&next));

    let owed = owed_member_keys(&state, &answered, account, &own);
    assert_eq!(owed.iter().map(|w| w.token.clone()).collect::<Vec<_>>(), vec![Some(claim_token(&next).to_vec())]);

    stamp_written(&mut state, &answered, &sent, &[entry.project_id], &own);
    assert_eq!(owed_member_keys(&state, &answered, account, &own).len(), 1, "an answer for the key held before stamps nothing for the next");
}

/// Backlog 0.812: a store from before the token was in the stamp still reads, its entries owed
/// once and stamped after.
#[test]
fn a_stamp_without_the_token_reads_and_is_written_once_more() {
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
    use sha2::{Digest, Sha256};
    let (account, own) = (Uuid::new_v4(), own());
    let (entry, sync) = synced(&generate_key(), 2);
    let before = URL_SAFE_NO_PAD.encode(Sha256::new().chain_update(&own.x25519_public).chain_update(&own.kem_public).finalize());
    let stored = serde_json::json!({ "project_id": entry.project_id, "encryption_key": entry.encryption_key, "synced_account": account, "member_key_at": 2, "member_key_for": before });
    let read: LocalStorageProject = serde_json::from_value(stored).unwrap();
    assert_eq!((read.member_key_at, read.member_key_for.as_deref()), (Some(2), Some(before.as_str())));

    let mut state = LocalStorageState { projects: vec![read], ..Default::default() };
    let answered = answered_epochs(&[sync]);
    let sent = owed_member_keys(&state, &answered, account, &own);
    assert_eq!(sent.len(), 1);
    stamp_written(&mut state, &answered, &sent, &[entry.project_id], &own);
    assert!(owed_member_keys(&state, &answered, account, &own).is_empty());
}
