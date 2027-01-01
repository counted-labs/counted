use super::*;
use crate::common::local_storage::{reads_newer_format, remove_project};
#[cfg(not(target_arch = "wasm32"))]
use crate::common::local_storage::write_to_ls;
use crate::common::test_fixtures::{make_expense, make_project, make_user};
#[cfg(not(target_arch = "wasm32"))]
use crate::common::test_fixtures::with_data_dir;
use crate::crypto::{encrypt, key_to_fragment};
use crate::v2_claims::{k_entry, manifest_secret};
use crate::v2_manifest::{m_u, root, version_hash, Entry, Id};
use crate::v2_pair::{Field, Slot};
use shared::{Expense, ExpenseType, RecurringExpense, User};
#[cfg(not(target_arch = "wasm32"))]
use std::cell::Cell;
#[cfg(not(target_arch = "wasm32"))]
use std::pin::pin;
#[cfg(not(target_arch = "wasm32"))]
use std::task::{Context, Poll, Waker};

const P: Uuid = Uuid::from_u128(0x0430_0000_0000_4000_8000_0000_0000_0001);
const KEY: [u8; 32] = [0x43; 32];
const EPOCH: u32 = 2;
const NOW: i64 = 1_766_400_000;

#[cfg(not(target_arch = "wasm32"))]
fn now<T>(f: impl Future<Output = T>) -> T {
    match pin!(f).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(v) => v,
        Poll::Pending => panic!("the fake answers at once"),
    }
}

#[cfg(not(target_arch = "wasm32"))]
async fn never() -> Result<ProjectSync, ServerFnError> {
    panic!("no second read")
}

const PARTICIPANT: Uuid = Uuid::from_u128(0xb);
const EXPENSE: Uuid = Uuid::from_u128(0xa);
const RULE: Uuid = Uuid::from_u128(0xc);

fn entry_of(k: &[u8; 32], slot: &str, id: Option<Uuid>, rev: u64, payload: &shared::EncryptedPair) -> Entry {
    let plain = decrypt(&KEY, payload).unwrap();
    let ids: Vec<Field> = id.into_iter().map(Field::Id).collect();
    let hash = version_hash(&m_u(P, &Slot { name: slot, ids: &ids, rev: Some(rev) }, plain.as_bytes()));
    Entry::new(k, slot, id.map(Id::from), Some(rev), &hash, 1).unwrap()
}

/// The entries of `v1_sync`'s rows under `k`, each over its row's version hash (SPEC 15.4.1 M_u).
fn listed_with(k: &[u8; 32]) -> Vec<Entry> {
    let sync = v1_sync();
    let project = sync.project.unwrap();
    let mut entries = vec![
        entry_of(k, "project", None, 1, &project.payload),
        entry_of(k, "participant", Some(PARTICIPANT), 1, &sync.users.unwrap()[0].payload),
        entry_of(k, "expense", Some(EXPENSE), 3, &sync.expenses.unwrap()[0].payload),
        entry_of(k, "rule", Some(RULE), 0, &sync.recurring.unwrap()[0].payload),
    ];
    entries.sort_by_key(Entry::key);
    entries
}

fn listed() -> Vec<Entry> {
    listed_with(&k_entry(&manifest_secret(&KEY)))
}

fn manifest(epoch: u32, mepoch: u64, ext: &[u8]) -> Manifest {
    let entries = listed();
    Manifest { project: P, epoch, s: epoch, mepoch, count: entries.len() as u64, root: root(&entries).unwrap(), ext: ext.to_vec() }
}

fn pin_of(manifest: &Manifest) -> Pin {
    Pin { epoch: manifest.epoch, mepoch: manifest.mepoch, mac: manifest.mac(&KEY), ext: manifest.ext.clone() }
}

fn v1_sync() -> ProjectSync {
    let mut project = make_project(&KEY, P, "Voyage", "EUR");
    project.key_epoch = EPOCH as i32;
    project.rev = Some(1);
    let user = User { eid: Some(PARTICIPANT), rev: Some(1), ..make_user(&KEY, 1, "Ana") };
    let expense = Expense { eid: Some(EXPENSE), rev: Some(3), project_id: P, ..make_expense(&KEY, 1, "Train", 40.0, ExpenseType::Expense, "2026-12-20") };
    let rule = RecurringExpense { chain: None, id: RULE, project_id: P, author_id: Some(1), payload: encrypt(&KEY, "{}").unwrap(), version: 0, created_at: Default::default(), listed_participants: false };
    ProjectSync {
        data_version: 7,
        project: Some(project),
        users: Some(vec![user]),
        expenses: Some(vec![expense]),
        payments: Some(vec![]),
        recurring: Some(vec![rule]),
        server_date: None,
        server_time: None,
        rotated: None,
        claims: None,
        claim_secret_hash: None,
        reminder_handle_kid: None,
        manifest: None,
        list: None,
        delta: None,
    }
}

fn served(manifest: &Manifest, mac: [u8; 32], list: Vec<Entry>) -> ProjectSync {
    ProjectSync {
        manifest: Some(ServedManifest {
            e: manifest.epoch.into(),
            s: manifest.s.into(),
            mepoch: manifest.mepoch,
            count: manifest.count,
            root: STANDARD.encode(manifest.root),
            ext: (!manifest.ext.is_empty()).then(|| STANDARD.encode(&manifest.ext)),
            mac: STANDARD.encode(mac),
        }),
        list: Some(list.iter().map(|e| STANDARD.encode(e.bytes())).collect()),
        ..v1_sync()
    }
}

fn accepted(mepoch: u64) -> (ProjectSync, Pin) {
    let m = manifest(EPOCH, mepoch, &[]);
    (served(&m, m.mac(&KEY), listed()), pin_of(&m))
}

fn current() -> Option<(u32, [u8; 32])> {
    Some((EPOCH, KEY))
}

fn held(pin: Option<Pin>, floor: Option<Pin>) -> LocalStorageState {
    LocalStorageState {
        projects: vec![LocalStorageProject {
            project_id: P,
            encryption_key: Some(key_to_fragment(&KEY)),
            key_opened: true,
            manifest_pin: pin,
            manifest_floor: floor,
            ..Default::default()
        }],
        ..Default::default()
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn stored() -> LocalStorageProject {
    read_from_ls().projects.into_iter().find(|p| p.project_id == P).unwrap()
}

#[test]
fn no_pin_and_no_floor_read_the_rows_as_v1() {
    let read = judge(None, None, P, current(), &[], &v1_sync(), false, Held::default());
    assert_eq!(read, Read { pin: None, accepted: false, outcome: Outcome::AsV1, rows: None });
    assert!(read.takes_rows(false));
    let m = manifest(EPOCH, 1, &[]);
    let forged = judge(None, None, P, current(), &[], &served(&m, [0; 32], listed()), false, Held::default());
    assert_eq!(forged.outcome, Outcome::Refused { on: OnRefusal::AsWithoutManifest, floor: None });
    assert!(forged.takes_rows(false), "a manifest refused with neither pin nor floor leaves the rows as 15.7 says");
    let (sync, pin) = accepted(1);
    assert_eq!(judge(Some(pin), None, P, current(), &[], &v1_sync(), false, Held::default()).outcome, Outcome::Refused { on: OnRefusal::ServerFault, floor: None }, "a pinned device served no manifest");
    assert_eq!(judge(None, None, P, current(), &[], &ProjectSync { manifest: None, ..sync }, false, Held::default()).outcome, Outcome::Refused { on: OnRefusal::AsWithoutManifest, floor: None }, "a list without a manifest is malformed");
}

#[test]
fn an_accepted_manifest_moves_the_pin_and_takes_the_rows() {
    let (sync, pin) = accepted(1);
    let read = judge(None, None, P, current(), &[], &sync, false, Held::default());
    assert_eq!((read.pin.clone(), read.accepted, read.outcome.clone()), (Some(pin.clone()), true, Outcome::Taken));
    assert!(read.takes_rows(true));
    let same = judge(Some(pin.clone()), None, P, current(), &[], &sync, false, Held::default());
    assert_eq!((same.pin, same.accepted, same.outcome), (None, true, Outcome::Taken), "the same manifest moves nothing");
    let (older, _) = accepted(1);
    let (_, pin_2) = accepted(2);
    assert_eq!(judge(Some(pin_2), None, P, current(), &[], &older, false, Held::default()).outcome, Outcome::Refused { on: OnRefusal::ServerFault, floor: None }, "a rollback below the pin");
}

#[test]
fn wait_and_window_take_no_listed_row_on_a_pinned_device() {
    let (_, pin) = accepted(1);
    let above = manifest(EPOCH + 1, 1, &[]);
    let read = judge(Some(pin.clone()), None, P, None, &[], &served(&above, [0; 32], listed()), false, Held::default());
    assert_eq!(read, Read { pin: None, accepted: false, outcome: Outcome::Waiting(Waiting::KeyChange), rows: None }, "a key that does not open the row");
    assert!(!read.takes_rows(true));
    assert!(read.takes_rows(false), "with neither pin nor floor the rows read as 15.7 meanwhile");
    assert_eq!(judge(Some(pin.clone()), None, P, current(), &[], &served(&above, [0; 32], listed()), false, Held::default()).outcome, Outcome::Refused { on: OnRefusal::ServerFault, floor: None }, "above the epoch of a row the held key opens: no key change to follow");
    let window = Read::of(Outcome::Waiting(Waiting::Member));
    assert!(!window.takes_rows(true));
    let below = manifest(EPOCH - 1, 1, &[]);
    assert_eq!(judge(Some(pin), None, P, current(), &[], &served(&below, [0; 32], listed()), false, Held::default()).outcome, Outcome::Refused { on: OnRefusal::ServerFault, floor: None }, "F2a opens no window: an older epoch is refused");
}

#[test]
fn a_newer_writer_sets_the_floor_and_an_accepted_manifest_ends_it() {
    let hidden = manifest(EPOCH, 2, &[0, 4, 2, 0, 0, 0, 0]);
    let floor = pin_of(&hidden);
    let sync = served(&hidden, hidden.mac(&KEY), listed());
    let read = judge(None, None, P, current(), &[], &sync, false, Held::default());
    assert_eq!(read.outcome, Outcome::Refused { on: OnRefusal::UpdateApp, floor: Some(floor.clone()) });
    assert!(read.takes_rows(false), "a floor alone reads as 15.7");
    assert!(!read.takes_rows(true));
    let mut entry = held(None, None).projects.remove(0);
    record(&mut entry, &read, NOW);
    assert_eq!((entry.manifest_pin.clone(), entry.manifest_floor.clone(), entry.fault_since), (None, Some(floor.clone()), None));
    let (_, pin_1) = accepted(1);
    let refused = judge(Some(pin_1), Some(floor.clone()), P, current(), &[], &served(&manifest(EPOCH, 1, &[]), manifest(EPOCH, 1, &[]).mac(&KEY), listed()), false, Held::default());
    assert_eq!(refused.outcome, Outcome::Refused { on: OnRefusal::UpdateAppAndServerFault, floor: None }, "the older manifest again cannot end the state");
    let (above, pin_3) = accepted(3);
    let ended = judge(None, Some(floor), P, current(), &[], &above, false, Held::default());
    record(&mut entry, &ended, NOW);
    assert_eq!((entry.manifest_pin, entry.manifest_floor), (Some(pin_3), None));
}

#[test]
fn the_floor_stands_until_a_list_holds() {
    let hidden = manifest(EPOCH, 2, &[0, 4, 2, 0, 0, 0, 0]);
    let floor = pin_of(&hidden);
    let above = manifest(EPOCH, 3, &[]);
    let bad_list = served(&above, above.mac(&KEY), listed()[1..].to_vec());
    let first = judge(None, Some(floor.clone()), P, current(), &[], &bad_list, false, Held::default());
    assert_eq!(first, Read { pin: Some(pin_of(&above)), accepted: false, outcome: Outcome::AskWhole, rows: None });
    let mut entry = held(None, Some(floor.clone())).projects.remove(0);
    record(&mut entry, &first, NOW);
    assert_eq!(entry.manifest_floor, Some(floor.clone()));
    let again = judge(entry.manifest_pin.clone(), entry.manifest_floor.clone(), P, current(), &[], &bad_list, true, Held::default());
    assert_eq!(again.outcome, Outcome::Refused { on: OnRefusal::UpdateAppAndServerFault, floor: None });
    record(&mut entry, &again, NOW);
    assert_eq!((entry.manifest_floor, entry.fault_since), (Some(floor), Some(NOW)));
}

#[test]
fn a_malformed_wire_manifest_is_refused() {
    let (sync, pin) = accepted(1);
    let mut empty_ext = sync.clone();
    empty_ext.manifest.as_mut().unwrap().ext = Some(String::new());
    assert_eq!(decode(P, empty_ext.manifest.as_ref().unwrap()), Err(Refused::Malformed));
    let mut loose = sync.clone();
    loose.manifest.as_mut().unwrap().mac = STANDARD.encode([7u8; 32]).trim_end_matches('=').to_string();
    assert_eq!(judge(Some(pin.clone()), None, P, current(), &[], &loose, false, Held::default()).outcome, Outcome::Refused { on: OnRefusal::ServerFault, floor: None });
    let delta = ProjectSync { delta: sync.list.clone(), list: None, ..sync };
    assert_eq!(judge(Some(pin), None, P, current(), &[], &delta, false, Held::default()).outcome, Outcome::AskWhole, "a delta to a request that named no listSince");
}

#[test]
fn reads_newer_format_from_a_pin_or_a_floor_naming_a_newer_format() {
    let hidden = manifest(EPOCH, 2, &[0, 4, 2, 0, 0, 0, 0]);
    assert!(!reads_newer_format(&held(None, None), P));
    assert!(reads_newer_format(&held(None, Some(pin_of(&hidden))), P));
    assert!(reads_newer_format(&held(Some(accepted(1).1), None), P));
    assert!(!reads_newer_format(&held(None, Some(pin_of(&hidden))), Uuid::from_u128(9)));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_pin_is_persisted_before_the_read_asked_again() {
    with_data_dir("manifest_pin_first", |_| {
        assert!(write_to_ls(&held(None, None)));
        let m = manifest(EPOCH, 1, &[]);
        let bad_list = served(&m, m.mac(&KEY), listed()[1..].to_vec());
        let asked = Cell::new(0);
        let pin_at_retry = Cell::new(None);
        let again = || {
            asked.set(asked.get() + 1);
            pin_at_retry.set(stored().manifest_pin);
            let (good, _) = accepted(1);
            async move { Ok(good) }
        };
        let taken = now(take(P, KEY, false, asked_under(&read_from_ls(), P), Ok(bad_list), again, || None, NOW));
        assert_eq!(asked.get(), 1);
        assert_eq!(pin_at_retry.take(), Some(pin_of(&m)), "the pin reached the store before the next read");
        assert!(taken.synced.is_ok() && !taken.unsaved);
        assert_eq!((stored().manifest_pin, stored().fault_since), (Some(pin_of(&m)), None));
    });
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_list_refused_twice_is_the_server_fault_with_the_pin_kept() {
    with_data_dir("manifest_refused_twice", |_| {
        assert!(write_to_ls(&held(None, None)));
        let m = manifest(EPOCH, 1, &[]);
        let bad_list = served(&m, m.mac(&KEY), listed()[1..].to_vec());
        let asked = Cell::new(0);
        let again = || {
            asked.set(asked.get() + 1);
            let bad = bad_list.clone();
            async move { Ok(bad) }
        };
        let taken = now(take(P, KEY, false, asked_under(&read_from_ls(), P), Ok(bad_list.clone()), again, || None, NOW));
        assert_eq!(asked.get(), 1, "asked again once, never more");
        assert!(taken.synced.as_ref().is_err_and(crate::server_fault::is_server_fault), "no row taken");
        assert_eq!((stored().manifest_pin, stored().fault_since), (Some(pin_of(&m)), Some(NOW)));
    });
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_failed_write_takes_nothing() {
    with_data_dir("manifest_unsaved", |dir| {
        assert!(write_to_ls(&held(None, None)));
        std::fs::create_dir_all(dir.join(format!("{}.json.tmp", crate::common::local_storage::LS_KEY))).unwrap();
        let (sync, _) = accepted(1);
        let taken = now(take(P, KEY, false, asked_under(&read_from_ls(), P), Ok(sync), never, || None, NOW));
        assert!(taken.unsaved, "the user is told");
        assert!(taken.synced.as_ref().is_err_and(crate::server_fault::is_server_fault), "the read is not taken");
        assert_eq!(stored().manifest_pin, None);
    });
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_v1_answer_needs_no_write_to_be_taken() {
    with_data_dir("manifest_v1_unchanged", |dir| {
        let mut state = held(None, None);
        state.projects[0].key_epoch_pin = EPOCH as i32;
        state.projects[0].fault_since = Some(NOW - 10);
        assert!(write_to_ls(&state));
        std::fs::create_dir_all(dir.join(format!("{}.json.tmp", crate::common::local_storage::LS_KEY))).unwrap();
        let taken = now(take(P, KEY, false, asked_under(&read_from_ls(), P), Ok(v1_sync()), never, || None, NOW));
        assert!(taken.synced.is_ok() && !taken.unsaved);
    });
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_pinned_device_waiting_on_a_key_change_keeps_its_fault_and_takes_nothing() {
    with_data_dir("manifest_wait", |_| {
        let (_, pin) = accepted(1);
        let mut state = held(Some(pin.clone()), None);
        state.projects[0].fault_since = Some(NOW - 10);
        assert!(write_to_ls(&state));
        let above = manifest(EPOCH + 1, 1, &[]);
        let taken = now(take(P, [0x45; 32], false, asked_under(&read_from_ls(), P), Ok(served(&above, [0; 32], listed())), never, || None, NOW));
        assert!(taken.synced.as_ref().is_err_and(crate::server_fault::is_server_fault));
        let entry = stored();
        assert_eq!((entry.manifest_pin, entry.manifest_waiting, entry.fault_since), (Some(pin), Some(Waiting::KeyChange), Some(NOW - 10)));
    });
}

#[test]
fn removing_the_project_drops_its_pins_and_a_new_link_drops_the_floor() {
    let hidden = manifest(EPOCH, 2, &[0, 4, 2, 0, 0, 0, 0]);
    let mut state = held(Some(accepted(1).1), Some(pin_of(&hidden)));
    state.projects[0].fault_since = Some(NOW);
    let mut removed = state.clone();
    remove_project(&mut removed, P);
    assert!(!reads_newer_format(&removed, P));
    let link = [0x44; 32];
    let row = make_project(&link, P, "Voyage", "EUR");
    assert!(crate::server_fault::replace_forked(&mut state, P, &link, &row));
    assert_eq!((state.projects[0].manifest_pin.clone(), state.projects[0].manifest_floor.clone()), (None, None));
}

#[test]
fn a_reader_that_judges_nothing_uses_no_manifested_rows() {
    let (sync, pin) = accepted(1);
    assert!(unjudged_rows_usable(&held(None, None), P, &v1_sync()));
    assert!(!unjudged_rows_usable(&held(None, None), P, &sync));
    assert!(!unjudged_rows_usable(&held(Some(pin.clone()), None), P, &v1_sync()));
    assert!(!unjudged_rows_usable(&held(None, Some(pin)), P, &v1_sync()));
}

#[test]
fn the_batch_holds_back_a_pinned_project_it_cannot_take() {
    let (_, pin) = accepted(1);
    let mut state = held(Some(pin), None);
    state.projects[0].cached_project = Some(make_project(&KEY, P, "Cached", "EUR"));
    state.projects[0].cached_data_version = Some(5);
    let above = manifest(EPOCH + 1, 1, &[]);
    let sync = served(&above, [0; 32], listed());
    let read = judge_in(&mut state, &LocalStorageState::default(), &pins(&LocalStorageState::default()), &sync, false, NOW).unwrap();
    assert!(!read.takes_rows(true));
    let held_back = held_sync(&state, &sync).unwrap();
    assert_eq!((held_back.data_version, held_back.expenses, held_back.manifest), (5, None, None));
    assert_eq!(held_back.project, state.projects[0].cached_project);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_first_open_with_no_entry_stores_it_with_the_pin_before_taking_the_rows() {
    with_data_dir("manifest_first_open", |_| {
        let (sync, pin) = accepted(1);
        let taken = now(take(P, KEY, true, asked_under(&read_from_ls(), P), Ok(sync), never, || None, NOW));
        assert!(taken.synced.is_ok() && !taken.unsaved);
        let entry = read_from_ls().projects.into_iter().find(|p| p.project_id == P).map(|e| (e.manifest_pin, e.encryption_key));
        assert_eq!(entry, Some((Some(pin), Some(key_to_fragment(&KEY)))));
    });
    with_data_dir("manifest_first_open_floor", |_| {
        let hidden = manifest(EPOCH, 2, &[0, 4, 2, 0, 0, 0, 0]);
        let taken = now(take(P, KEY, true, asked_under(&read_from_ls(), P), Ok(served(&hidden, hidden.mac(&KEY), listed())), never, || None, NOW));
        assert!(taken.synced.is_ok(), "a floor alone reads as 15.7");
        assert_eq!(read_from_ls().projects.into_iter().find(|p| p.project_id == P).and_then(|e| e.manifest_floor), Some(pin_of(&hidden)));
    });
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_first_open_whose_entry_cannot_be_stored_takes_nothing() {
    with_data_dir("manifest_first_open_unsaved", |dir| {
        std::fs::create_dir_all(dir.join(format!("{}.json.tmp", crate::common::local_storage::LS_KEY))).unwrap();
        let (sync, _) = accepted(1);
        let taken = now(take(P, KEY, true, asked_under(&read_from_ls(), P), Ok(sync), never, || None, NOW));
        assert!(taken.unsaved, "the user is told");
        assert!(taken.synced.as_ref().is_err_and(crate::server_fault::is_server_fault), "the read is not taken");
        let v1 = now(take(P, KEY, true, asked_under(&read_from_ls(), P), Ok(v1_sync()), never, || None, NOW));
        assert!(v1.synced.is_ok() && !v1.unsaved, "a first open served no manifest stores nothing here");
        assert!(read_from_ls().projects.iter().all(|p| p.project_id != P));
    });
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_project_left_while_its_sync_was_out_is_not_brought_back() {
    with_data_dir("manifest_left_meanwhile", |_| {
        let (sync, _) = accepted(1);
        let taken = now(take(P, KEY, false, asked_under(&read_from_ls(), P), Ok(sync), never, || None, NOW));
        assert!(taken.synced.as_ref().is_err_and(crate::server_fault::is_server_fault) && !taken.unsaved, "its manifested rows are not taken");
        assert!(read_from_ls().projects.iter().all(|p| p.project_id != P), "nor its key stored again");
    });
}

#[test]
fn a_batch_read_from_before_the_await_is_judged_again_once_its_pin_moved() {
    let (sync_1, pin_1) = accepted(1);
    let (_, pin_2) = accepted(2);
    let before = held(Some(pin_1.clone()), None);
    let mut state = before.clone();
    let mut reads = vec![judge_in(&mut state, &before, &pins(&before), &sync_1, false, NOW)];
    let judged = pins(&state);
    assert_eq!(reads[0].as_ref().map(|r| r.outcome.clone()), Some(Outcome::Taken));
    let mut moved = held(Some(pin_2.clone()), None);
    judge_moved(&mut moved, &before, &pins(&before), &judged, std::slice::from_ref(&sync_1), &mut reads, &[], NOW);
    let read = reads[0].clone().unwrap();
    assert!(!read.faults() && !read.takes_rows(true), "an answer at the pin its request was made under, below the one another read raised meanwhile, is no rollback (backlog 0.951): {:?}", read.outcome);
    assert_eq!((moved.projects[0].manifest_pin.clone(), moved.projects[0].fault_since), (Some(pin_2.clone()), None));
    let (sync_0, _) = accepted(1);
    let (_, pin_3) = accepted(3);
    let before = held(Some(pin_2.clone()), None);
    let mut reads = vec![judge_in(&mut before.clone(), &before, &pins(&before), &sync_0, false, NOW)];
    let mut moved = held(Some(pin_3.clone()), None);
    judge_moved(&mut moved, &before, &pins(&before), &pins(&before), std::slice::from_ref(&sync_0), &mut reads, &[], NOW);
    assert_eq!(reads[0].as_ref().map(|r| r.outcome.clone()), Some(fault()), "below the pin its request was made under, judged again");
    assert_eq!((moved.projects[0].manifest_pin.clone(), moved.projects[0].fault_since), (Some(pin_3), Some(NOW)));

    let unmoved = Some(Read::of(Outcome::Waiting(Waiting::Member)));
    let mut reads = vec![unmoved.clone()];
    judge_moved(&mut held(Some(pin_1.clone()), None), &LocalStorageState::default(), &[], &judged, std::slice::from_ref(&sync_1), &mut reads, &[], NOW);
    assert_eq!(reads[0], unmoved, "a project whose pins did not move keeps its read");
    let mut state = held(Some(pin_1.clone()), None);
    let mut reads = vec![Some(Read::of(fault()))];
    judge_moved(&mut state, &LocalStorageState::default(), &[], &judged, std::slice::from_ref(&sync_1), &mut reads, &[(P, None, None)], NOW);
    assert_eq!((state.projects[0].fault_since, reads[0].clone()), (Some(NOW), Some(Read::of(fault()))), "its record made again once the first round's write was lost (backlog 0.991)");

    let mut reads = vec![Some(Read::of(Outcome::Taken))];
    judge_moved(&mut LocalStorageState::default(), &LocalStorageState::default(), &[], &judged, std::slice::from_ref(&sync_1), &mut reads, &[], NOW);
    assert!(reads[0].as_ref().is_some_and(|r| !r.takes_rows(false)), "a project left during the await is not taken");
}

fn fault() -> Outcome {
    Outcome::Refused { on: OnRefusal::ServerFault, floor: None }
}

fn with(change: impl FnOnce(&mut ProjectSync)) -> ProjectSync {
    let (mut sync, _) = accepted(1);
    change(&mut sync);
    sync
}

#[test]
fn rows_that_match_their_entries_are_taken() {
    let (sync, pin) = accepted(1);
    assert_eq!(judge(None, None, P, current(), &[], &sync, false, Held::default()).outcome, Outcome::Taken);
    assert_eq!(judge(Some(pin), None, P, current(), &[], &sync, false, Held::default()).outcome, Outcome::Taken);
}

#[test]
fn a_row_against_its_entry_at_another_rev_or_fmt_or_with_none_is_the_server_fault() {
    let cases: Vec<(&str, ProjectSync)> = vec![
        ("an expense above its entry's rev", with(|s| s.expenses.as_mut().unwrap()[0].rev = Some(4))),
        ("an expense below its entry's rev", with(|s| s.expenses.as_mut().unwrap()[0].rev = Some(2))),
        ("the project row at another rev", with(|s| s.project.as_mut().unwrap().rev = Some(2))),
        ("a rule at another version", with(|s| s.recurring.as_mut().unwrap()[0].version = 1)),
        ("a participant at another fmt", with(|s| s.users.as_mut().unwrap()[0].payload.ct.insert_str(0, "v2:"))),
        ("a row with no entry", with(|s| {
            let other = Expense { eid: Some(Uuid::from_u128(0xd)), ..s.expenses.as_ref().unwrap()[0].clone() };
            s.expenses.as_mut().unwrap().push(other)
        })),
        ("an entry with no row", with(|s| s.expenses = Some(vec![]))),
        ("a participant with no row", with(|s| s.users = Some(vec![]))),
        ("a row twice", with(|s| {
            let again = s.recurring.as_ref().unwrap()[0].clone();
            s.recurring.as_mut().unwrap().push(again)
        })),
        ("a participant with no entity id", with(|s| s.users.as_mut().unwrap()[0].eid = None)),
        ("an expense with no rev", with(|s| s.expenses.as_mut().unwrap()[0].rev = None)),
    ];
    for (why, sync) in cases {
        let read = judge(None, None, P, current(), &[], &sync, false, Held::default());
        assert_eq!(read.outcome, fault(), "{why}");
        assert!(!read.takes_rows(true), "{why}: no row taken");
        assert_eq!(judge(None, None, P, current(), &[], &sync, true, Held::default()).outcome, fault(), "{why}, asked again");
    }
}

#[test]
fn an_unchanged_answer_takes_no_held_row_until_its_rows_were_checked_at_this_manifest() {
    crate::manifest_rows::forget();
    let unchanged = with(|s| (s.expenses, s.payments) = (None, None));
    let read = judge(None, None, P, current(), &[], &unchanged, false, Held::default());
    assert_eq!(read.outcome, Outcome::AskWhole, "the held rows were never compared with this list");
    assert_eq!(judge(read.pin.clone(), None, P, current(), &[], &unchanged, true, Held::default()).outcome, fault(), "asked again for every row, served none");
}

#[test]
fn a_row_whose_entry_fails_with_no_chain_is_unreadable_alone_and_shown_so() {
    let (sync, pin) = accepted(1);
    let mut replayed = sync.clone();
    replayed.expenses.as_mut().unwrap()[0].payload = make_expense(&KEY, 1, "Other", 41.0, ExpenseType::Expense, "2026-12-20").payload;
    let read = judge(Some(pin), None, P, current(), &[], &replayed, false, Held::default());
    assert_eq!(read.outcome, Outcome::Taken, "unreadable, not a server fault (backlog 0.589 (a))");
    let expense_key = crate::v2_manifest::key("expense", Some(EXPENSE.into()));
    assert_eq!(read.rows.as_ref().map(|r| r.unreadable.clone()), Some(vec![expense_key]));
    let mut taken = replayed.clone();
    read.take(&mut taken);
    assert!(decrypt(&KEY, &taken.expenses.as_ref().unwrap()[0].payload).is_err(), "shown as a row that does not open");
    assert_eq!((taken.project.clone(), taken.users.clone(), taken.recurring.clone()), (replayed.project, replayed.users, replayed.recurring), "that row alone");
    let mut chainless = sync.clone();
    chainless.expenses.as_mut().unwrap()[0].chain = Some(vec![]);
    chainless.expenses.as_mut().unwrap()[0].payload = taken.expenses.unwrap()[0].payload.clone();
    assert_eq!(judge(None, None, P, current(), &[], &chainless, false, Held::default()).outcome, Outcome::Taken, "a row that does not open is unreadable whatever chain is served");
}

#[test]
fn an_unchanged_answer_is_taken_once_this_manifest_checked_the_rows_held() {
    crate::manifest_rows::forget();
    let (sync, pin) = accepted(1);
    let unchanged = ProjectSync { expenses: None, payments: None, ..sync.clone() };
    let shown = crate::manifest_rows::digest(sync.expenses.as_ref().unwrap(), sync.payments.as_ref().unwrap()).unwrap();
    let live = |version| Held { cache: None, live: Some((version, shown)) };
    assert_eq!(judge(Some(pin.clone()), None, P, current(), &[], &unchanged, false, Held::default()).outcome, Outcome::AskWhole);
    let whole = judge(Some(pin.clone()), None, P, current(), &[], &sync, true, Held::default());
    whole.take(&mut sync.clone());
    assert_eq!(crate::manifest_rows::kept(P).map(|(m, entries)| (m.mepoch, entries)), Some((1, listed())), "the list kept in memory");
    assert_eq!(judge(Some(pin.clone()), None, P, current(), &[], &unchanged, false, live(7)).outcome, Outcome::Taken, "the page's own rows at that version");
    assert_eq!(judge(Some(pin.clone()), None, P, current(), &[], &unchanged, false, Held::default()).outcome, Outcome::AskWhole, "the page holds no rows at that version");
    let (next, _) = accepted(2);
    assert_eq!(judge(Some(pin.clone()), None, P, current(), &[], &ProjectSync { expenses: None, ..next }, false, live(7)).outcome, Outcome::AskWhole, "rows held at another manifest");
    assert_eq!(judge(Some(pin.clone()), None, P, current(), &[], &ProjectSync { data_version: 6, ..unchanged.clone() }, false, live(6)).outcome, Outcome::AskWhole, "rows held at another data_version");
    assert_eq!(judge(Some(pin.clone()), None, P, current(), &[], &ProjectSync { data_version: 6, payments: None, ..sync.clone() }, false, live(6)).outcome, Outcome::AskWhole, "expense rows without their payments read as unchanged, so they are not the rows held");
    let moved_rows = with(|s| (s.expenses, s.project.as_mut().unwrap().rev) = (None, Some(2)));
    assert_eq!(judge(Some(pin), None, P, current(), &[], &moved_rows, false, live(7)).outcome, fault(), "the rows served are compared whatever is held");
    crate::crypto::forget_decrypted();
    assert_eq!(crate::manifest_rows::kept(P), None, "gone with what the device decrypted");
}

#[test]
fn an_unmanifested_project_reads_its_rows_as_before() {
    let mut sync = with(|s| (s.manifest, s.list) = (None, None));
    sync.expenses.as_mut().unwrap()[0].rev = Some(99);
    let read = judge(None, None, P, current(), &[], &sync, false, Held::default());
    assert_eq!(read, Read { pin: None, accepted: false, outcome: Outcome::AsV1, rows: None });
    let mut taken = sync.clone();
    read.take(&mut taken);
    assert_eq!(taken, sync, "nothing compared, nothing blanked");
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_single_read_blanks_an_unreadable_row_and_asks_every_row_again_for_unchecked_held_ones() {
    with_data_dir("manifest_rows_single", |_| {
        crate::manifest_rows::forget();
        assert!(write_to_ls(&held(None, None)));
        let (sync, pin) = accepted(1);
        let unchanged = ProjectSync { expenses: None, payments: None, ..sync.clone() };
        let asked = Cell::new(0);
        let mut replayed = sync.clone();
        replayed.users.as_mut().unwrap()[0].payload = make_user(&KEY, 1, "Eve").payload;
        replayed.users.as_mut().unwrap()[0].claim_label = Some(encrypt(&KEY, "Eve").unwrap());
        let again = || {
            asked.set(asked.get() + 1);
            let whole = replayed.clone();
            async move { Ok(whole) }
        };
        let taken = now(take(P, KEY, false, asked_under(&read_from_ls(), P), Ok(unchanged), again, || None, NOW)).synced.unwrap();
        assert_eq!(asked.get(), 1);
        assert!(decrypt(&KEY, &taken.users.as_ref().unwrap()[0].payload).is_err(), "the participant shows as unreadable");
    assert_eq!(taken.users.as_ref().unwrap()[0].claim_label, None, "with nothing riding on it");
        assert_eq!(taken.expenses, sync.expenses);
        assert_eq!((stored().manifest_pin, stored().fault_since), (Some(pin), None), "no server fault");
    });
}

fn listed_at(s: u32, key: &[u8; 32]) -> ProjectSync {
    let entries = listed_with(&k_entry(&manifest_secret(key)));
    let m = Manifest { s, root: root(&entries).unwrap(), ..manifest(EPOCH, 1, &[]) };
    served(&m, m.mac(&KEY), entries)
}

#[test]
fn a_manifest_at_an_older_s_reads_through_the_previous_key_kept() {
    const OLD: [u8; 32] = [0x41; 32];
    let sync = listed_at(EPOCH - 1, &OLD);
    let read = judge(None, None, P, current(), &[(EPOCH - 1, OLD)], &sync, false, Held::default());
    assert_eq!((read.outcome.clone(), read.rows.map(|r| r.unreadable.len())), (Outcome::Taken, Some(0)));
    let lacking = judge(None, None, P, current(), &[], &sync, false, Held::default());
    assert_eq!((lacking.outcome, lacking.rows.map(|r| r.unreadable.len())), (Outcome::Taken, Some(4)), "without S every row is unreadable, none a fault");
    let other = judge(None, None, P, current(), &[(EPOCH - 1, [0x40; 32])], &sync, false, Held::default());
    assert_eq!(other.rows.map(|r| r.unreadable.len()), Some(4), "another key at that epoch");
    let mut entry = held(None, None).projects.remove(0);
    entry.previous_keys = vec![((EPOCH - 1) as i32, key_to_fragment(&OLD)), (-1, key_to_fragment(&[1; 32]))];
    assert_eq!(previous(Some(&entry)), vec![(EPOCH - 1, OLD)]);
}

#[cfg(not(target_arch = "wasm32"))]
fn unchanged_at(sync: &ProjectSync) -> ProjectSync {
    ProjectSync { expenses: None, payments: None, ..sync.clone() }
}

/// The page's cache effect run on `rows` as the page shows them.
#[cfg(not(target_arch = "wasm32"))]
fn cache_effect(rows: &ProjectSync) -> bool {
    let mut state = read_from_ls();
    let live = crate::expenses::helpers::project_data::LiveData { project_id: P, project: rows.project.clone(), users: rows.users.clone().unwrap(), expenses: rows.expenses.clone().unwrap(), payments: rows.payments.clone().unwrap(), version: Some(rows.data_version) };
    crate::expenses::helpers::expenses_page_helpers::cache_live(&mut state, live);
    write_to_ls(&state)
}

/// A whole answer taken and cached as the page does, then the memory gone as at a restart.
#[cfg(not(target_arch = "wasm32"))]
fn checked_then_restarted(sync: &ProjectSync, pin: &Pin) {
    crate::manifest_rows::forget();
    assert!(write_to_ls(&held(Some(pin.clone()), None)));
    let taken = now(take(P, KEY, false, asked_under(&read_from_ls(), P), Ok(sync.clone()), never, || None, NOW)).synced.unwrap();
    assert!(cache_effect(&taken));
    crate::crypto::forget_decrypted();
    crate::manifest_rows::forget();
}

#[cfg(not(target_arch = "wasm32"))]
fn asked_again(unchanged: ProjectSync, whole: &ProjectSync, live: Option<(i64, [u8; 32])>) -> usize {
    let asked = Cell::new(0);
    let again = || {
        asked.set(asked.get() + 1);
        let whole = whole.clone();
        async move { Ok(whole) }
    };
    assert!(now(take(P, KEY, false, asked_under(&read_from_ls(), P), Ok(unchanged), again, move || live, NOW)).synced.is_ok());
    asked.get()
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_restart_takes_an_unchanged_answer_against_the_record_kept_beside_the_pin() {
    with_data_dir("manifest_rows_restart", |_| {
        let (sync, pin) = accepted(1);
        checked_then_restarted(&sync, &pin);
        let record = stored().rows_checked.expect("stamped in the write that cached the rows");
        assert_eq!((record.at, record.data_version), (pin, 7));
        assert_eq!(crate::manifest_rows::kept(P), None, "a restart keeps nothing in memory");
        let taken = now(take(P, KEY, false, asked_under(&read_from_ls(), P), Ok(unchanged_at(&sync)), never, || None, NOW));
        assert_eq!(taken.synced.unwrap().expenses, None, "taken as unchanged, with no second request");
    });
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_cache_dropped_or_replaced_leaves_the_record_standing_for_nothing() {
    with_data_dir("manifest_rows_replaced", |_| {
        let (sync, pin) = accepted(1);
        let other = make_expense(&KEY, 1, "Other", 41.0, ExpenseType::Expense, "2026-12-20");
        type Change<'a> = Box<dyn Fn() + 'a>;
        let changes: Vec<(&str, Change)> = vec![
            ("the caches dropped to free the quota", Box::new(crate::common::local_storage::free_caches)),
            ("a cache of other rows at the same data_version", Box::new(|| {
                let mut state = read_from_ls();
                let expenses = vec![Expense { eid: Some(EXPENSE), rev: Some(3), project_id: P, ..other.clone() }];
                crate::common::set_project_cache(&mut state, P, sync.project.clone().unwrap(), vec![], expenses, vec![], Some(7));
                assert!(write_to_ls(&state));
            })),
            ("the key changed with no way to the new one", Box::new(|| {
                let mut state = read_from_ls();
                crate::rotation_flow::mark_rotated(&mut state, P);
                assert!(write_to_ls(&state));
            })),
        ];
        checked_then_restarted(&sync, &pin);
        assert_eq!(asked_again(unchanged_at(&sync), &sync, None), 0, "untouched, the record stands for the cache");
        for (why, change) in changes {
            checked_then_restarted(&sync, &pin);
            change();
            assert!(stored().rows_checked.is_some(), "{why}: the record is kept like the pins");
            assert_eq!(asked_again(unchanged_at(&sync), &sync, None), 1, "{why}: every row asked again");
        }
        checked_then_restarted(&sync, &pin);
        let (next, _) = accepted(2);
        assert_eq!(asked_again(unchanged_at(&next), &next, None), 1, "an unchanged answer at another manifest");
    });
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_failed_cache_write_leaves_the_older_cache_at_that_version_standing_for_nothing() {
    with_data_dir("manifest_rows_failed_write", |dir| {
        crate::manifest_rows::forget();
        let (sync, pin) = accepted(1);
        let mut older = held(Some(pin.clone()), None);
        let unchecked = Expense { eid: Some(EXPENSE), rev: Some(3), project_id: P, ..make_expense(&KEY, 1, "Older", 39.0, ExpenseType::Expense, "2026-12-20") };
        crate::common::set_project_cache(&mut older, P, sync.project.clone().unwrap(), vec![], vec![unchecked], vec![], Some(7));
        assert!(write_to_ls(&older));
        let taken = now(take(P, KEY, false, asked_under(&read_from_ls(), P), Ok(sync.clone()), never, || None, NOW)).synced.unwrap();
        let blocked = dir.join(format!("{}.json.tmp", crate::common::local_storage::LS_KEY));
        std::fs::create_dir_all(&blocked).unwrap();
        assert!(!cache_effect(&taken), "the cache write fails");
        std::fs::remove_dir_all(&blocked).unwrap();
        assert_eq!(stored().rows_checked, None, "no record without the rows it stands for");
        assert_eq!(asked_again(unchanged_at(&sync), &sync, None), 1, "after a project switch the older cache is not taken for them");
        let shown = crate::manifest_rows::digest(taken.expenses.as_ref().unwrap(), taken.payments.as_ref().unwrap()).unwrap();
        assert_eq!(asked_again(unchanged_at(&sync), &sync, Some((7, shown))), 0, "the page still shows the rows it compared");
        let older_rows = crate::manifest_rows::digest(older.projects[0].cached_expenses.as_ref().unwrap(), &[]).unwrap();
        assert_eq!(asked_again(unchanged_at(&sync), &sync, Some((7, older_rows))), 1, "a page drawn from the older cache is not taken for them");
    });
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_batch_takes_an_unchanged_answer_on_the_cache_its_claims_were_made_from() {
    with_data_dir("manifest_rows_batch", |_| {
        let (sync, pin) = accepted(1);
        checked_then_restarted(&sync, &pin);
        let before = read_from_ls();
        let mut state = before.clone();
        let read = judge_in(&mut state, &before, &pins(&before), &unchanged_at(&sync), false, NOW).unwrap();
        assert_eq!(read.outcome, Outcome::Taken);
        let mut emptied = before.clone();
        emptied.projects[0].cached_expenses = Some(vec![]);
        let read = judge_in(&mut state, &emptied, &pins(&emptied), &unchanged_at(&sync), false, NOW).unwrap();
        assert_eq!(read.outcome, Outcome::AskWhole, "the rows the batch would show are not the ones compared");
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn rows_digest(sync: &ProjectSync) -> [u8; 32] {
    crate::manifest_rows::digest(sync.expenses.as_ref().unwrap(), sync.payments.as_ref().unwrap()).unwrap()
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_page_draws_an_unchanged_answer_only_on_rows_still_checked_when_it_draws_them() {
    use crate::expenses::helpers::expenses_page_helpers::{decide, Outcome as Drawn};
    with_data_dir("manifest_rows_drawn", |_| {
        let (sync, pin) = accepted(1);
        checked_then_restarted(&sync, &pin);
        let answer = (P, now(take(P, KEY, false, asked_under(&read_from_ls(), P), Ok(unchanged_at(&sync)), never, || None, NOW)).synced);
        assert!(answer.1.as_ref().is_ok_and(|s| s.expenses.is_none()), "judged on the cache");
        let drawn = |held: Option<(&[Expense], &[shared::Payment], i64)>| decide(Some(&answer), Some(&stored()), held, P);
        assert!(matches!(drawn(None), Drawn::Load { .. }), "the cache judged");
        let (expenses, payments) = (sync.expenses.clone().unwrap(), sync.payments.clone().unwrap());
        assert!(matches!(drawn(Some((&expenses, &payments, 7))), Drawn::Load { .. }), "the page's own rows, compared");
        let other = vec![Expense { eid: Some(EXPENSE), rev: Some(3), project_id: P, ..make_expense(&KEY, 1, "Other", 41.0, ExpenseType::Expense, "2026-12-20") }];
        assert_eq!(drawn(Some((&other, &[], 7))), Drawn::Refetch, "the page's rows at that version, never compared");
        let mut state = read_from_ls();
        crate::common::set_project_cache(&mut state, P, sync.project.clone().unwrap(), vec![], other, vec![], Some(7));
        assert!(write_to_ls(&state));
        assert_eq!(drawn(None), Drawn::Refetch, "a cache replaced at that version after the judge");
        let unpinned = LocalStorageProject { manifest_pin: None, ..stored() };
        assert!(matches!(decide(Some(&answer), Some(&unpinned), None, P), Drawn::Load { .. }), "an answer an unpinned device took as v1 is drawn as before");
    });
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_sign_out_keeps_the_record_of_rows_no_cache_claims_and_an_erase_takes_it() {
    with_data_dir("manifest_rows_sign_out", |_| {
        crate::manifest_rows::forget();
        let (sync, pin) = accepted(1);
        assert!(write_to_ls(&held(Some(pin.clone()), None)));
        let taken = now(take(P, KEY, false, asked_under(&read_from_ls(), P), Ok(sync.clone()), never, || None, NOW)).synced.unwrap();
        let live = Some((7, rows_digest(&taken)));
        assert_eq!(stored().rows_checked, None, "no cache claims the version");
        crate::crypto::forget_decrypted();
        assert_eq!(crate::manifest_rows::kept(P), None, "the list goes with what the device decrypted");
        assert_eq!(asked_again(unchanged_at(&sync), &sync, live), 0, "the page's rows still stand after a plain sign-out");
        assert_eq!(asked_again(unchanged_at(&sync), &sync, live), 0, "and after the unchanged answer taken on them");
        crate::auth::erase_device::erase_device_stores();
        assert!(write_to_ls(&held(Some(pin), None)));
        assert_eq!(asked_again(unchanged_at(&sync), &sync, live), 1, "an erase takes the record");
    });
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_batch_stamps_the_rows_it_caches_and_keeps_their_record() {
    with_data_dir("manifest_rows_batch_stamp", |_| {
        crate::manifest_rows::forget();
        let (sync, pin) = accepted(1);
        assert!(write_to_ls(&held(Some(pin.clone()), None)));
        let before = read_from_ls();
        let request = shared::BatchSync { projects: vec![shared::KnownProject { id: P, known_version: shared::NO_CACHED_VERSION, token: None, list_since: None }] };
        let again = |_| async { Ok(vec![]) };
        let taken = now(crate::expenses::helpers::my_spending::take_batch(&before, &pins(&before), &request, vec![sync.clone()], again, NOW));
        assert_eq!(taken.synced.unwrap().len(), 1);
        let record = stored().rows_checked.expect("stamped in the batch's write");
        assert_eq!((record.at, record.data_version, record.rows), (pin, 7, rows_digest(&sync)));
        let mut past_ceiling = read_from_ls();
        (past_ceiling.projects[0].cached_data_version, past_ceiling.projects[0].rows_checked) = (None, None);
        assert!(write_to_ls(&past_ceiling));
        assert_eq!(asked_again(unchanged_at(&sync), &sync, Some((7, rows_digest(&sync)))), 0, "the record kept in memory stands for the page's rows");
    });
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_batch_kept_between_the_page_take_and_its_draw_leaves_the_page_record_standing() {
    use crate::expenses::helpers::expenses_page_helpers::{decide, Outcome as Drawn};
    with_data_dir("manifest_rows_beside", |_| {
        crate::manifest_rows::forget();
        let (sync, pin) = accepted(1);
        assert!(write_to_ls(&held(Some(pin.clone()), None)));
        let taken = now(take(P, KEY, false, asked_under(&read_from_ls(), P), Ok(sync.clone()), never, || None, NOW)).synced.unwrap();
        assert!(cache_effect(&taken));
        let (expenses, payments) = (taken.expenses.clone().unwrap(), taken.payments.clone().unwrap());
        let live = Some((7, rows_digest(&taken)));
        let answer = (P, now(take(P, KEY, false, asked_under(&read_from_ls(), P), Ok(unchanged_at(&sync)), never, move || live, NOW)).synced);
        assert!(answer.1.as_ref().is_ok_and(|s| s.expenses.is_none()), "taken on the page's rows");
        let (newer, newer_pin) = accepted(2);
        let before = read_from_ls();
        let request = shared::BatchSync { projects: vec![shared::KnownProject { id: P, known_version: 7, token: None, list_since: None }] };
        let batch = now(crate::expenses::helpers::my_spending::take_batch(&before, &pins(&before), &request, vec![newer], |_| async { Ok(vec![]) }, NOW));
        assert_eq!(batch.synced.unwrap().len(), 1);
        assert_eq!(stored().rows_checked.map(|r| r.at), Some(newer_pin), "the batch's record stamped beside the pin");
        let drawn = || decide(Some(&answer), Some(&stored()), Some((&expenses, &payments, 7)), P);
        assert!(matches!(drawn(), Drawn::Load { .. }), "the page's rows drawn on the record its take judged them by");
        crate::crypto::forget_decrypted();
        assert!(matches!(drawn(), Drawn::Load { .. }), "a sign-out keeps the page's record");
        crate::manifest_rows::forget();
        assert_eq!(drawn(), Drawn::Refetch, "a restart takes them");
    });
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_batch_restamping_the_pin_between_the_page_take_and_its_draw_leaves_the_record_it_was_taken_on() {
    use crate::expenses::helpers::expenses_page_helpers::{decide, Outcome as Drawn};
    with_data_dir("manifest_rows_beside_stored", |_| {
        let (sync, pin) = accepted(1);
        checked_then_restarted(&sync, &pin);
        let (expenses, payments) = (sync.expenses.clone().unwrap(), sync.payments.clone().unwrap());
        let live = Some((7, rows_digest(&sync)));
        let answer = (P, now(take(P, KEY, false, asked_under(&read_from_ls(), P), Ok(unchanged_at(&sync)), never, move || live, NOW)).synced);
        assert!(answer.1.as_ref().is_ok_and(|s| s.expenses.is_none()), "taken on the record stored beside the pin");
        let (newer, newer_pin) = accepted(2);
        batch_sync(newer, 7);
        assert_eq!(stored().rows_checked.map(|r| r.at), Some(newer_pin), "the stored record replaced");
        assert!(matches!(decide(Some(&answer), Some(&stored()), Some((&expenses, &payments, 7)), P), Drawn::Load { .. }));
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn digests(f: impl FnOnce()) -> usize {
    crate::manifest_rows::DIGESTS.with(|d| d.set(0));
    f();
    crate::manifest_rows::DIGESTS.with(std::cell::Cell::get)
}

/// One page sync as `use_project_store` makes it, from the page's rows `live` at `version` to the
/// draw and the cache effect.
#[cfg(not(target_arch = "wasm32"))]
fn page_sync(answer: ProjectSync, live: &ProjectSync, version: i64) {
    use crate::expenses::helpers::expenses_page_helpers::{decide, Outcome as Drawn};
    let (expenses, payments) = (live.expenses.clone().unwrap(), live.payments.clone().unwrap());
    let shown = || crate::manifest_rows::digest(&expenses, &payments).map(|rows| (version, rows));
    let answer = (P, now(take(P, KEY, false, asked_under(&read_from_ls(), P), Ok(answer), never, shown, NOW)).synced);
    let whole = answer.1.as_ref().is_ok_and(|s| s.expenses.is_some());
    let drawn = decide(Some(&answer), Some(&stored()), Some((&expenses, &payments, version)), P);
    assert!(matches!(drawn, Drawn::Load { .. }));
    if whole {
        assert!(cache_effect(answer.1.as_ref().unwrap()));
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn batch_sync(answer: ProjectSync, known_version: i64) {
    let before = read_from_ls();
    let request = shared::BatchSync { projects: vec![shared::KnownProject { id: P, known_version, token: None, list_since: None }] };
    let taken = now(crate::expenses::helpers::my_spending::take_batch(&before, &pins(&before), &request, vec![answer], |_| async { Ok(vec![]) }, NOW));
    assert_eq!(taken.synced.unwrap().len(), 1);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_rows_of_one_answer_are_hashed_once_where_they_are_hashed_again_in_one_flow() {
    with_data_dir("manifest_rows_digests", |_| {
        let (sync, pin) = accepted(1);
        checked_then_restarted(&sync, &pin);
        let at = |data_version| ProjectSync { data_version, ..sync.clone() };
        let counts = [
            ("page, unchanged", digests(|| page_sync(unchanged_at(&sync), &sync, 7))),
            ("batch, unchanged", digests(|| batch_sync(unchanged_at(&sync), 7))),
            ("page, whole at a new version", digests(|| page_sync(at(8), &sync, 7))),
            ("batch, whole at a new version", digests(|| batch_sync(at(9), 8))),
        ];
        assert_eq!(counts.map(|(_, n)| n), [2, 1, 2, 1], "{counts:?}");
        assert_eq!(stored().rows_checked.map(|r| (r.at, r.data_version, r.rows)), Some((pin, 9, rows_digest(&sync))), "each whole answer's record stamped");
    });
}
