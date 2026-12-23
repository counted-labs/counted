use super::*;
use crate::common::local_storage::{reads_newer_format, remove_project, write_to_ls};
use crate::common::test_fixtures::{make_project, with_data_dir};
use crate::crypto::key_to_fragment;
use crate::v2_claims::{k_entry, manifest_secret};
use crate::v2_manifest::{root, Entry};
use std::cell::Cell;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

const P: Uuid = Uuid::from_u128(0x0430_0000_0000_4000_8000_0000_0000_0001);
const KEY: [u8; 32] = [0x43; 32];
const EPOCH: u32 = 2;
const NOW: i64 = 1_766_400_000;

fn now<T>(f: impl Future<Output = T>) -> T {
    match pin!(f).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(v) => v,
        Poll::Pending => panic!("the fake answers at once"),
    }
}

async fn never() -> Result<ProjectSync, ServerFnError> {
    panic!("no second read")
}

fn listed() -> Vec<Entry> {
    let k = k_entry(&manifest_secret(&KEY));
    let mut entries = vec![
        Entry::new(&k, "project", None, Some(1), &[1; 32], 2).unwrap(),
        Entry::new(&k, "participant", Some(Uuid::from_u128(0xb).into()), Some(1), &[2; 32], 2).unwrap(),
        Entry::new(&k, "expense", Some(Uuid::from_u128(0xa).into()), Some(3), &[3; 32], 2).unwrap(),
    ];
    entries.sort_by_key(Entry::key);
    entries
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
    ProjectSync {
        data_version: 7,
        project: Some(project),
        users: Some(vec![]),
        expenses: Some(vec![]),
        payments: Some(vec![]),
        recurring: Some(vec![]),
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

fn stored() -> LocalStorageProject {
    read_from_ls().projects.into_iter().find(|p| p.project_id == P).unwrap()
}

#[test]
fn no_pin_and_no_floor_read_the_rows_as_v1() {
    let read = judge(None, None, P, current(), &v1_sync(), false);
    assert_eq!(read, Read { pin: None, accepted: false, outcome: Outcome::AsV1 });
    assert!(read.takes_rows(false));
    let m = manifest(EPOCH, 1, &[]);
    let forged = judge(None, None, P, current(), &served(&m, [0; 32], listed()), false);
    assert_eq!(forged.outcome, Outcome::Refused { on: OnRefusal::AsWithoutManifest, floor: None });
    assert!(forged.takes_rows(false), "a manifest refused with neither pin nor floor leaves the rows as 15.7 says");
    let (sync, pin) = accepted(1);
    assert_eq!(judge(Some(pin), None, P, current(), &v1_sync(), false).outcome, Outcome::Refused { on: OnRefusal::ServerFault, floor: None }, "a pinned device served no manifest");
    assert_eq!(judge(None, None, P, current(), &ProjectSync { manifest: None, ..sync }, false).outcome, Outcome::Refused { on: OnRefusal::AsWithoutManifest, floor: None }, "a list without a manifest is malformed");
}

#[test]
fn an_accepted_manifest_moves_the_pin_and_takes_the_rows() {
    let (sync, pin) = accepted(1);
    let read = judge(None, None, P, current(), &sync, false);
    assert_eq!(read, Read { pin: Some(pin.clone()), accepted: true, outcome: Outcome::Taken });
    assert!(read.takes_rows(true));
    assert_eq!(judge(Some(pin.clone()), None, P, current(), &sync, false), Read { pin: None, accepted: true, outcome: Outcome::Taken }, "the same manifest moves nothing");
    let (older, _) = accepted(1);
    let (_, pin_2) = accepted(2);
    assert_eq!(judge(Some(pin_2), None, P, current(), &older, false).outcome, Outcome::Refused { on: OnRefusal::ServerFault, floor: None }, "a rollback below the pin");
}

#[test]
fn wait_and_window_take_no_listed_row_on_a_pinned_device() {
    let (_, pin) = accepted(1);
    let above = manifest(EPOCH + 1, 1, &[]);
    let read = judge(Some(pin.clone()), None, P, None, &served(&above, [0; 32], listed()), false);
    assert_eq!(read, Read { pin: None, accepted: false, outcome: Outcome::Waiting(Waiting::KeyChange) }, "a key that does not open the row");
    assert!(!read.takes_rows(true));
    assert!(read.takes_rows(false), "with neither pin nor floor the rows read as 15.7 meanwhile");
    assert_eq!(judge(Some(pin.clone()), None, P, current(), &served(&above, [0; 32], listed()), false).outcome, Outcome::Refused { on: OnRefusal::ServerFault, floor: None }, "above the epoch of a row the held key opens: no key change to follow");
    let window = Read::of(Outcome::Waiting(Waiting::Member));
    assert!(!window.takes_rows(true));
    let below = manifest(EPOCH - 1, 1, &[]);
    assert_eq!(judge(Some(pin), None, P, current(), &served(&below, [0; 32], listed()), false).outcome, Outcome::Refused { on: OnRefusal::ServerFault, floor: None }, "F2a opens no window: an older epoch is refused");
}

#[test]
fn a_newer_writer_sets_the_floor_and_an_accepted_manifest_ends_it() {
    let hidden = manifest(EPOCH, 2, &[0, 4, 2, 0, 0, 0, 0]);
    let floor = pin_of(&hidden);
    let sync = served(&hidden, hidden.mac(&KEY), listed());
    let read = judge(None, None, P, current(), &sync, false);
    assert_eq!(read.outcome, Outcome::Refused { on: OnRefusal::UpdateApp, floor: Some(floor.clone()) });
    assert!(read.takes_rows(false), "a floor alone reads as 15.7");
    assert!(!read.takes_rows(true));
    let mut entry = held(None, None).projects.remove(0);
    record(&mut entry, &read, NOW);
    assert_eq!((entry.manifest_pin.clone(), entry.manifest_floor.clone(), entry.fault_since), (None, Some(floor.clone()), None));
    let (_, pin_1) = accepted(1);
    let refused = judge(Some(pin_1), Some(floor.clone()), P, current(), &served(&manifest(EPOCH, 1, &[]), manifest(EPOCH, 1, &[]).mac(&KEY), listed()), false);
    assert_eq!(refused.outcome, Outcome::Refused { on: OnRefusal::UpdateAppAndServerFault, floor: None }, "the older manifest again cannot end the state");
    let (above, pin_3) = accepted(3);
    let ended = judge(None, Some(floor), P, current(), &above, false);
    record(&mut entry, &ended, NOW);
    assert_eq!((entry.manifest_pin, entry.manifest_floor), (Some(pin_3), None));
}

#[test]
fn the_floor_stands_until_a_list_holds() {
    let hidden = manifest(EPOCH, 2, &[0, 4, 2, 0, 0, 0, 0]);
    let floor = pin_of(&hidden);
    let above = manifest(EPOCH, 3, &[]);
    let bad_list = served(&above, above.mac(&KEY), listed()[1..].to_vec());
    let first = judge(None, Some(floor.clone()), P, current(), &bad_list, false);
    assert_eq!(first, Read { pin: Some(pin_of(&above)), accepted: false, outcome: Outcome::AskWhole });
    let mut entry = held(None, Some(floor.clone())).projects.remove(0);
    record(&mut entry, &first, NOW);
    assert_eq!(entry.manifest_floor, Some(floor.clone()));
    let again = judge(entry.manifest_pin.clone(), entry.manifest_floor.clone(), P, current(), &bad_list, true);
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
    assert_eq!(judge(Some(pin.clone()), None, P, current(), &loose, false).outcome, Outcome::Refused { on: OnRefusal::ServerFault, floor: None });
    let delta = ProjectSync { delta: sync.list.clone(), list: None, ..sync };
    assert_eq!(judge(Some(pin), None, P, current(), &delta, false).outcome, Outcome::AskWhole, "a delta to a request that named no listSince");
}

#[test]
fn reads_newer_format_from_a_pin_or_a_floor_naming_a_newer_format() {
    let hidden = manifest(EPOCH, 2, &[0, 4, 2, 0, 0, 0, 0]);
    assert!(!reads_newer_format(&held(None, None), P));
    assert!(reads_newer_format(&held(None, Some(pin_of(&hidden))), P));
    assert!(reads_newer_format(&held(Some(accepted(1).1), None), P));
    assert!(!reads_newer_format(&held(None, Some(pin_of(&hidden))), Uuid::from_u128(9)));
}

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
        let taken = now(take(P, KEY, Ok(bad_list), again, NOW));
        assert_eq!(asked.get(), 1);
        assert_eq!(pin_at_retry.take(), Some(pin_of(&m)), "the pin reached the store before the next read");
        assert!(taken.synced.is_ok() && !taken.unsaved);
        assert_eq!((stored().manifest_pin, stored().fault_since), (Some(pin_of(&m)), None));
    });
}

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
        let taken = now(take(P, KEY, Ok(bad_list.clone()), again, NOW));
        assert_eq!(asked.get(), 1, "asked again once, never more");
        assert!(taken.synced.as_ref().is_err_and(crate::server_fault::is_server_fault), "no row taken");
        assert_eq!((stored().manifest_pin, stored().fault_since), (Some(pin_of(&m)), Some(NOW)));
    });
}

#[test]
fn a_failed_write_takes_nothing() {
    with_data_dir("manifest_unsaved", |dir| {
        assert!(write_to_ls(&held(None, None)));
        std::fs::create_dir_all(dir.join(format!("{}.json.tmp", crate::common::local_storage::LS_KEY))).unwrap();
        let (sync, _) = accepted(1);
        let taken = now(take(P, KEY, Ok(sync), never, NOW));
        assert!(taken.unsaved, "the user is told");
        assert!(taken.synced.as_ref().is_err_and(crate::server_fault::is_server_fault), "the read is not taken");
        assert_eq!(stored().manifest_pin, None);
    });
}

#[test]
fn a_v1_answer_needs_no_write_to_be_taken() {
    with_data_dir("manifest_v1_unchanged", |dir| {
        let mut state = held(None, None);
        state.projects[0].key_epoch_pin = EPOCH as i32;
        state.projects[0].fault_since = Some(NOW - 10);
        assert!(write_to_ls(&state));
        std::fs::create_dir_all(dir.join(format!("{}.json.tmp", crate::common::local_storage::LS_KEY))).unwrap();
        let taken = now(take(P, KEY, Ok(v1_sync()), never, NOW));
        assert!(taken.synced.is_ok() && !taken.unsaved);
    });
}

#[test]
fn a_pinned_device_waiting_on_a_key_change_keeps_its_fault_and_takes_nothing() {
    with_data_dir("manifest_wait", |_| {
        let (_, pin) = accepted(1);
        let mut state = held(Some(pin.clone()), None);
        state.projects[0].fault_since = Some(NOW - 10);
        assert!(write_to_ls(&state));
        let above = manifest(EPOCH + 1, 1, &[]);
        let taken = now(take(P, [0x45; 32], Ok(served(&above, [0; 32], listed())), never, NOW));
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
    let read = judge_in(&mut state, &sync, false, NOW).unwrap();
    assert!(!read.takes_rows(true));
    let held_back = held_sync(&state, &sync).unwrap();
    assert_eq!((held_back.data_version, held_back.expenses, held_back.manifest), (5, None, None));
    assert_eq!(held_back.project, state.projects[0].cached_project);
}
