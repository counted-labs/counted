//! SPEC 15.10.10's property tests of the F2a manifest reader (backlog 37.10): adversarial manifest
//! schedules (15.8.2, review 2026-12-11) through `judge` and `record`, and crash schedules (15.10.7
//! "When a pin is written", backlog 0.530 (b')) through `take` and the store on disk.

use super::*;
use crate::common::local_storage::write_to_ls;
use crate::common::test_fixtures::{make_expense, make_project, make_user, with_data_dir};
use crate::crypto::{encrypt, forget_decrypted, key_to_fragment};
use crate::v2_claims::{k_entry, manifest_secret};
use crate::v2_manifest::{m_u, root, version_hash, Id};
use crate::v2_pair::{Field, Slot};
use proptest::prelude::*;
use proptest::test_runner::{RngSeed, TestCaseError};
use shared::{BatchSync, EncryptedPair, Expense, ExpenseType, KnownProject, RecurringExpense, User};
use std::collections::HashMap;
use std::sync::OnceLock;
use std::task::{Context, Poll, Waker};

const P: Uuid = Uuid::from_u128(0x0940_0000_0000_4000_8000_0000_0000_0001);
const Q: Uuid = Uuid::from_u128(0x0950_0000_0000_4000_8000_0000_0000_0002);
const PARTICIPANT: Uuid = Uuid::from_u128(0xb);
const EXPENSE: Uuid = Uuid::from_u128(0xa);
const RULE: Uuid = Uuid::from_u128(0xc);
const EPOCH: u32 = 2;
const MAX_REV: u64 = i64::MAX as u64;
const VERSIONS: [u64; 5] = [1, 2, 3, 4, MAX_REV];
const HIDDEN: [u8; 7] = [0, 4, 2, 0, 0, 0, 0];
const NOW: i64 = 1_766_700_000;

/// One seed unless `PROPTEST_RNG_SEED` names another, so the lib run that gates a release draws no new
/// schedule.
fn seeded(cases: u32) -> ProptestConfig {
    let config = ProptestConfig::with_cases(cases);
    match config.rng_seed {
        RngSeed::Random => ProptestConfig { rng_seed: RngSeed::Fixed(3710), ..config },
        _ => config,
    }
}

fn key_in(project: Uuid, epoch: u32) -> [u8; 32] {
    [if project == P { 0x50 } else { 0x60 } + (epoch + 1 - EPOCH) as u8; 32]
}

fn key_at(epoch: u32) -> [u8; 32] {
    key_in(P, epoch)
}

fn data_version(epoch: u32, at: usize) -> i64 {
    epoch as i64 * 10 + at as i64
}

fn entry_of(project: Uuid, key: &[u8; 32], slot: &str, id: Option<Uuid>, rev: u64, payload: &EncryptedPair) -> Entry {
    let plain = decrypt(key, payload).unwrap();
    let ids: Vec<Field> = id.into_iter().map(Field::Id).collect();
    let hash = version_hash(&m_u(project, &Slot { name: slot, ids: &ids, rev: Some(rev) }, plain.as_bytes()));
    Entry::new(&k_entry(&manifest_secret(key)), slot, id.map(Id::from), Some(rev), &hash, 1).unwrap()
}

fn listed(id: Uuid, key: &[u8; 32], rows: &ProjectSync) -> Vec<Entry> {
    let project = rows.project.as_ref().unwrap();
    let mut entries = vec![entry_of(id, key, "project", None, project.rev.unwrap() as u64, &project.payload)];
    entries.extend(rows.users.iter().flatten().map(|u| entry_of(id, key, "participant", u.eid, u.rev.unwrap() as u64, &u.payload)));
    entries.extend(rows.expenses.iter().flatten().map(|e| entry_of(id, key, "expense", e.eid, e.rev.unwrap() as u64, &e.payload)));
    entries.extend(rows.recurring.iter().flatten().map(|r| entry_of(id, key, "rule", Some(r.id), r.version as u64, &r.payload)));
    entries.sort_by_key(Entry::key);
    entries
}

fn rows(id: Uuid, epoch: u32, at: usize, expense: &str) -> ProjectSync {
    let key = key_in(id, epoch);
    let mut project = make_project(&key, id, "Voyage", "EUR");
    project.key_epoch = epoch as i32;
    project.rev = Some(at as i64 + 1);
    let user = User { eid: Some(PARTICIPANT), rev: Some(1), ..make_user(&key, 1, "Ana") };
    let expense = Expense { eid: Some(EXPENSE), rev: Some(at as i64 + 3), project_id: id, ..make_expense(&key, 1, expense, 40.0, ExpenseType::Expense, "2026-12-20") };
    let rule = RecurringExpense { chain: None, id: RULE, project_id: id, author_id: Some(1), payload: encrypt(&key, "{}").unwrap(), version: 0, created_at: Default::default(), listed_participants: false };
    ProjectSync {
        data_version: data_version(epoch, at),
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

/// Per project, epoch and version: the honest rows, a key holder's other rows at the same pair, and another
/// version of the expense at the same `rev`.
struct Snapshot {
    honest: ProjectSync,
    fork: ProjectSync,
    replayed: EncryptedPair,
}

/// From the epoch before `EPOCH` to two after it, the one ahead of a device that followed a key change
/// (backlog 0.1018).
fn world() -> &'static HashMap<(Uuid, u32, usize), Snapshot> {
    static WORLD: OnceLock<HashMap<(Uuid, u32, usize), Snapshot>> = OnceLock::new();
    WORLD.get_or_init(|| {
        let mut world = HashMap::new();
        for (id, epoch) in [P, Q].into_iter().flat_map(|id| (EPOCH - 1..=EPOCH + 2).map(move |epoch| (id, epoch))) {
            for at in 0..VERSIONS.len() {
                let replayed = make_expense(&key_in(id, epoch), 1, "Replayed", 41.0, ExpenseType::Expense, "2026-12-20").payload;
                world.insert((id, epoch, at), Snapshot { honest: rows(id, epoch, at, &format!("Train {epoch}.{at}")), fork: rows(id, epoch, at, &format!("Fork {epoch}.{at}")), replayed });
            }
        }
        world
    })
}

#[derive(Clone, Copy, Debug)]
enum Op {
    Honest(usize),
    Unchanged(usize),
    Replayed(usize),
    Fork(usize),
    Hidden(usize),
    ForgedMac(usize),
    ListDropped(usize),
    ListReordered(usize),
    Delta(usize),
    RowRev(usize, bool),
    RowFmt(usize),
    RowMissing(usize),
    RowExtra(usize),
    NoManifest(usize),
    OlderEpoch(usize),
    AboveEpoch(usize),
    Stale(usize),
    Ahead(usize),
    /// A read during the batch's await waiting for a member (`wait_on_member`), never served.
    Member(usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Sound,
    Unchanged,
    Hidden,
    BadList,
    BadRows,
    Unsigned,
}

/// What the server serves: `signed`, the pin of a manifest a holder of the device's current key
/// MACed at its current epoch, `unopened` that of an older epoch's snapshot whose rows that key does
/// not open, `replayed` when its expense row is not the version its entry names.
#[derive(Clone, Debug)]
struct Answer {
    op: Op,
    sync: ProjectSync,
    signed: Option<Pin>,
    unopened: Option<Pin>,
    kind: Kind,
    replayed: bool,
}

fn manifest_over(project: Uuid, epoch: u32, mepoch: u64, ext: &[u8], entries: &[Entry]) -> Manifest {
    Manifest { project, epoch, s: epoch, mepoch, count: entries.len() as u64, root: root(entries).unwrap(), ext: ext.to_vec() }
}

fn serve(rows: &ProjectSync, manifest: &Manifest, mac: [u8; 32], list: &[Entry]) -> ProjectSync {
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
        ..rows.clone()
    }
}

fn pin_of(manifest: &Manifest, mac: [u8; 32]) -> Pin {
    Pin { epoch: manifest.epoch, mepoch: manifest.mepoch, mac, ext: manifest.ext.clone() }
}

fn answer(op: Op, epoch: u32) -> Answer {
    answer_in(P, op, epoch)
}

/// `op` served for `project` to a device at `epoch`.
fn answer_in(project: Uuid, op: Op, epoch: u32) -> Answer {
    let key = key_in(project, epoch);
    let snapshot = |at: usize| &world()[&(project, epoch, at)];
    let signed = |at: usize, rows: &ProjectSync, ext: &[u8], change: &dyn Fn(&mut ProjectSync, &mut Vec<Entry>), kind: Kind| {
        let entries = listed(project, &key, rows);
        let manifest = manifest_over(project, epoch, VERSIONS[at], ext, &entries);
        let mac = manifest.mac(&key);
        let mut list = entries.clone();
        let mut sync = serve(rows, &manifest, mac, &entries);
        change(&mut sync, &mut list);
        sync.list = Some(list.iter().map(|e| STANDARD.encode(e.bytes())).collect());
        Answer { op, sync, signed: Some(pin_of(&manifest, mac)), unopened: None, kind, replayed: false }
    };
    let unsigned = |sync: ProjectSync| Answer { op, sync, signed: None, unopened: None, kind: Kind::Unsigned, replayed: false };
    let none = |_: &mut ProjectSync, _: &mut Vec<Entry>| {};
    match op {
        Op::Honest(at) => signed(at, &snapshot(at).honest, &[], &none, Kind::Sound),
        Op::Unchanged(at) => signed(at, &snapshot(at).honest, &[], &|sync, _| (sync.expenses, sync.payments) = (None, None), Kind::Unchanged),
        Op::Replayed(at) => Answer { replayed: true, ..signed(at, &snapshot(at).honest, &[], &|sync, _| sync.expenses.as_mut().unwrap()[0].payload = snapshot(at).replayed.clone(), Kind::Sound) },
        Op::Fork(at) => signed(at, &snapshot(at).fork, &[], &none, Kind::Sound),
        Op::Hidden(at) => signed(at, &snapshot(at).honest, &HIDDEN, &none, Kind::Hidden),
        Op::ListDropped(at) => signed(at, &snapshot(at).honest, &[], &|_, list| {
            list.remove(at % 4);
        }, Kind::BadList),
        Op::ListReordered(at) => signed(at, &snapshot(at).honest, &[], &|_, list| list.reverse(), Kind::BadList),
        Op::Delta(at) => {
            let mut delta = signed(at, &snapshot(at).honest, &[], &none, Kind::BadList);
            delta.sync.delta = delta.sync.list.take();
            delta
        }
        Op::RowRev(at, up) => signed(at, &snapshot(at).honest, &[], &|sync, _| *sync.expenses.as_mut().unwrap()[0].rev.as_mut().unwrap() += if up { 1 } else { -1 }, Kind::BadRows),
        Op::RowFmt(at) => signed(at, &snapshot(at).honest, &[], &|sync, _| sync.users.as_mut().unwrap()[0].payload.ct.insert_str(0, "v2:"), Kind::BadRows),
        Op::RowMissing(at) => signed(at, &snapshot(at).honest, &[], &|sync, _| sync.expenses = Some(vec![]), Kind::BadRows),
        Op::RowExtra(at) => signed(
            at,
            &snapshot(at).honest,
            &[],
            &|sync, _| {
                let other = Expense { eid: Some(Uuid::from_u128(0xd)), ..sync.expenses.as_ref().unwrap()[0].clone() };
                sync.expenses.as_mut().unwrap().push(other)
            },
            Kind::BadRows,
        ),
        Op::ForgedMac(at) => {
            let entries = listed(project, &key, &snapshot(at).honest);
            let manifest = manifest_over(project, epoch, VERSIONS[at], &[], &entries);
            let mut mac = manifest.mac(&key);
            mac[at] ^= 1;
            unsigned(serve(&snapshot(at).honest, &manifest, mac, &entries))
        }
        Op::NoManifest(at) => unsigned(snapshot(at).honest.clone()),
        Op::OlderEpoch(at) | Op::AboveEpoch(at) => {
            let named = if matches!(op, Op::OlderEpoch(_)) { epoch - 1 } else { epoch + 1 };
            let entries = listed(project, &key, &snapshot(at).honest);
            let manifest = manifest_over(project, named, VERSIONS[at], &[], &entries);
            unsigned(serve(&snapshot(at).honest, &manifest, manifest.mac(&key_in(project, named)), &entries))
        }
        Op::Stale(at) => {
            let stale = &world()[&(project, epoch - 1, at)].honest;
            let entries = listed(project, &key_in(project, epoch - 1), stale);
            let manifest = manifest_over(project, epoch - 1, VERSIONS[at], &[], &entries);
            let mac = manifest.mac(&key_in(project, epoch - 1));
            Answer { unopened: Some(pin_of(&manifest, mac)), ..unsigned(serve(stale, &manifest, mac, &entries)) }
        }
        Op::Ahead(at) => match world().get(&(project, epoch + 1, at)) {
            Some(next) => {
                let key = key_in(project, epoch + 1);
                let entries = listed(project, &key, &next.honest);
                let manifest = manifest_over(project, epoch + 1, VERSIONS[at], &[], &entries);
                let mac = manifest.mac(&key);
                Answer { unopened: Some(pin_of(&manifest, mac)), ..unsigned(serve(&next.honest, &manifest, mac, &entries)) }
            }
            None => signed(at, &snapshot(at).honest, &[], &none, Kind::Sound),
        },
        Op::Member(_) => unreachable!("a member wait is recorded, never served"),
    }
}

fn pair(pin: &Pin) -> (u32, u64) {
    (pin.epoch, pin.mepoch)
}

fn higher(pin: &Option<Pin>, floor: &Option<Pin>) -> Option<Pin> {
    pin.iter().chain(floor).max_by_key(|p| pair(p)).cloned()
}

fn op_at(at: usize, pick: u8) -> Op {
    match pick % 17 {
        0..=2 => Op::Honest(at),
        3 => Op::Replayed(at),
        4 => Op::Fork(at),
        5 => Op::Hidden(at),
        6 => Op::ForgedMac(at),
        7 => Op::ListDropped(at),
        8 => Op::ListReordered(at),
        9 => Op::RowRev(at, pick >= 128),
        10 => Op::RowFmt(at),
        11 => Op::RowMissing(at),
        12 => Op::RowExtra(at),
        13 => Op::NoManifest(at),
        14 => if pick >= 128 { Op::OlderEpoch(at) } else { Op::AboveEpoch(at) },
        15 => Op::Stale(at),
        _ => Op::Delta(at),
    }
}

fn arb_op() -> impl Strategy<Value = Op> {
    (0..VERSIONS.len(), any::<u8>()).prop_map(|(at, pick)| op_at(at, pick))
}

#[derive(Clone, Debug)]
enum Step {
    Serve(Op, Op),
    KeyChange,
}

fn arb_step() -> impl Strategy<Value = Step> {
    prop_oneof![12 => (arb_op(), arb_op()).prop_map(|(first, again)| Step::Serve(first, again)), 1 => Just(Step::KeyChange)]
}

struct Device {
    epoch: u32,
    previous: Vec<(u32, [u8; 32])>,
}

fn is_fault(outcome: &Outcome) -> bool {
    matches!(outcome, Outcome::Refused { on: OnRefusal::ServerFault | OnRefusal::UpdateAppAndServerFault, .. })
}

/// One read of `answer` judged and recorded, against what SPEC 15.8.2 says it comes to.
fn judged(entry: &mut LocalStorageProject, device: &Device, answer: &Answer, retried: bool) -> Result<Read, TestCaseError> {
    let (pin, floor) = (entry.manifest_pin.clone(), entry.manifest_floor.clone());
    let key = key_at(device.epoch);
    let read = judge(pin.clone(), floor.clone(), P, current(&key, &answer.sync), &device.previous, &answer.sync, retried, Held::default());
    record(entry, &read, NOW);
    let (pin_after, floor_after) = (entry.manifest_pin.clone(), entry.manifest_floor.clone());
    let why = format!("{:?} at {:?} retried {retried} on pin {:?} floor {:?}: {:?}", answer.op, device.epoch, pin.as_ref().map(pair), floor.as_ref().map(pair), read.outcome);

    if let (Some(before), Some(after)) = (&pin, &pin_after) {
        prop_assert!(pair(after) >= pair(before), "the pin lowered: {}", why);
        prop_assert!(pair(after) != pair(before) || after.mac == before.mac, "the pin forked: {}", why);
    }
    prop_assert!(pin.is_none() || pin_after.is_some(), "the pin dropped: {}", why);
    prop_assert!(pin_after == pin || pin_after == answer.signed, "the pin moved to an unsigned manifest: {}", why);
    prop_assert!(floor_after == floor || (answer.kind == Kind::Hidden && floor_after == answer.signed) || (read.outcome == Outcome::Taken && floor_after.is_none()), "the floor moved: {}", why);
    prop_assert!(!read.faults() || entry.fault_since.is_some(), "a fault not recorded: {}", why);
    let as_v1 = matches!(read.outcome, Outcome::AsV1 | Outcome::Refused { on: OnRefusal::AsWithoutManifest, .. });
    prop_assert!(!as_v1 || (pin.is_none() && floor.is_none()), "a pinned device fell back to 15.7: {}", why);
    prop_assert!(read.outcome == Outcome::Taken || !read.takes_rows(pin_after.is_some()) || pin_after.is_none(), "a pinned device took rows of a refused read: {}", why);

    let held = higher(&pin, &floor);
    match &answer.signed {
        Some(signed) if held.as_ref().is_some_and(|held| pair(signed) < pair(held) || (pair(signed) == pair(held) && signed.mac != held.mac)) => {
            prop_assert!(is_fault(&read.outcome), "a rollback or fork not refused as the server fault: {}", why);
            prop_assert_eq!(&pin_after, &pin, "{}", why);
        }
        Some(signed) => {
            let moved = held.as_ref().is_none_or(|held| pair(signed) > pair(held));
            match answer.kind {
                Kind::Hidden => {
                    prop_assert_eq!(&read.outcome, &Outcome::Refused { on: OnRefusal::UpdateApp, floor: Some(signed.clone()) }, "{}", why);
                    prop_assert_eq!(&pin_after, &pin, "{}", why);
                }
                Kind::Sound => prop_assert_eq!(&read.outcome, &Outcome::Taken, "{}", why),
                Kind::BadList if !retried => prop_assert_eq!(&read.outcome, &Outcome::AskWhole, "{}", why),
                _ => prop_assert!(is_fault(&read.outcome), "a refused list or row not the server fault: {}", why),
            }
            if answer.kind != Kind::Hidden {
                prop_assert_eq!(&pin_after, if moved { &answer.signed } else { &pin }, "{}", why);
            }
        }
        None => {
            prop_assert_eq!((&pin_after, &floor_after), (&pin, &floor), "{}", why);
            prop_assert!(read.outcome != Outcome::Taken, "an unsigned manifest taken: {}", why);
            if let Some(unopened) = &answer.unopened {
                let below = held.as_ref().is_some_and(|held| pair(unopened) < pair(held) || (pair(unopened) == pair(held) && unopened.mac != held.mac));
                prop_assert!(if below { is_fault(&read.outcome) } else { read.outcome == Outcome::Waiting(Waiting::KeyChange) }, "a snapshot below the pin waited on as a key change: {}", why);
            } else if pin.is_some() || floor.is_some() {
                prop_assert!(is_fault(&read.outcome), "{}", why);
            }
        }
    }

    if read.outcome == Outcome::Taken {
        let mut taken = answer.sync.clone();
        read.take(&mut taken);
        prop_assert_eq!(read.rows.as_ref().map(|rows| rows.unreadable.len()), Some(answer.replayed as usize), "a row other than the replayed one unreadable: {}", why);
        if answer.replayed {
            prop_assert!(decrypt(&key, &taken.expenses.as_ref().unwrap()[0].payload).is_err(), "the replayed row shown as one that opens: {}", why);
            taken.expenses = answer.sync.expenses.clone();
        }
        prop_assert_eq!(&taken, &answer.sync, "a row other than the replayed one changed: {}", why);
    }
    Ok(read)
}

fn run(steps: &[Step]) -> Result<(), TestCaseError> {
    crate::manifest_rows::forget();
    let mut entry = LocalStorageProject { project_id: P, encryption_key: Some(key_to_fragment(&key_at(EPOCH))), key_opened: true, ..Default::default() };
    let mut device = Device { epoch: EPOCH, previous: vec![] };
    for step in steps {
        match step {
            Step::KeyChange if device.epoch == EPOCH => device = Device { epoch: EPOCH + 1, previous: vec![(EPOCH, key_at(EPOCH))] },
            Step::KeyChange => {}
            Step::Serve(first, again) => {
                let read = judged(&mut entry, &device, &answer(*first, device.epoch), false)?;
                if read.outcome == Outcome::AskWhole {
                    judged(&mut entry, &device, &answer(*again, device.epoch), true)?;
                }
            }
        }
    }
    Ok(())
}

proptest! {
    #![proptest_config(seeded(512))]

    /// SPEC 15.10.10, the adversarial manifest schedules of 15.8.2: whatever the server serves, a
    /// pin never lowers or forks; once a device holds a pin, a manifest it refuses, none served, a
    /// list or row it refuses, a lower pair and another `mac` at its pair each end in the server
    /// fault with no row taken, a newer writer's hidden manifest aside, never in 15.7's reading,
    /// which only a device with no pin gets (one with a floor alone under "update the app"); a higher
    /// pair a key holder MACed, 2^63 - 1 and a later epoch included, is taken; a taken read blanks
    /// only the row whose version its entry does not name.
    #[test]
    fn no_manifest_schedule_lowers_a_pin_or_shows_a_row_the_pin_refuses(steps in proptest::collection::vec(arb_step(), 1..18)) {
        run(&steps)?;
    }
}

#[test]
fn an_older_epochs_snapshot_below_the_pin_is_the_server_fault_not_a_wait() {
    let mut entry = LocalStorageProject { project_id: P, ..Default::default() };
    let device = Device { epoch: EPOCH, previous: vec![] };
    judged(&mut entry, &device, &answer(Op::Honest(0), EPOCH), false).unwrap();
    let read = judged(&mut entry, &device, &answer(Op::Stale(4), EPOCH), false).unwrap();
    assert!(is_fault(&read.outcome) && !read.takes_rows(true));
    assert_eq!(entry.fault_since, Some(NOW));
    let fresh = judged(&mut LocalStorageProject { project_id: P, ..Default::default() }, &device, &answer(Op::Stale(4), EPOCH), false).unwrap();
    assert_eq!(fresh.outcome, Outcome::Waiting(Waiting::KeyChange), "with no pin a row its key does not open waits");
}

/// Backlog 0.941: a device that followed the key change to `EPOCH + 1` with its manifest pin still at
/// `EPOCH`, served the `EPOCH` snapshot above that pin, which its key does not open: the rows'
/// `key_epoch` is below its key epoch pin, the server fault on the page's read and the batch's.
#[test]
fn an_older_epochs_snapshot_above_the_manifest_pin_is_the_server_fault_by_its_key_epoch() {
    let moved = || LocalStorageProject {
        project_id: P,
        encryption_key: Some(key_to_fragment(&key_at(EPOCH + 1))),
        key_opened: true,
        key_epoch_pin: EPOCH as i32 + 1,
        previous_keys: vec![(EPOCH as i32, key_to_fragment(&key_at(EPOCH)))],
        manifest_pin: answer(Op::Honest(0), EPOCH).signed,
        manifest_waiting: Some(Waiting::KeyChange),
        ..Default::default()
    };
    let stale = answer(Op::Honest(4), EPOCH).sync;
    let key_required = || Err(ServerFnError::ServerError { message: shared::errors::PROJECT_KEY_REQUIRED.into(), code: 403, details: None });
    with_data_dir("manifest_stale_key_epoch", |_| {
        crate::manifest_rows::forget();
        assert!(write_to_ls(&LocalStorageState { projects: vec![moved()], ..Default::default() }));
        let taken = now(take(P, key_at(EPOCH + 1), false, asked_under(&read_from_ls(), P), Ok(stale.clone()), never, || None, NOW));
        assert!(taken.synced.is_err_and(|e| crate::server_fault::is_server_fault(&e)));
        assert_eq!((stored().fault_since, stored().manifest_waiting), (Some(NOW), None), "the page's read, its wait for the key change cleared (backlog 0.950)");
        assert!(write_to_ls(&LocalStorageState { projects: vec![moved()], ..Default::default() }));
        now(take(P, key_at(EPOCH + 1), false, asked_under(&read_from_ls(), P), key_required(), never, || None, NOW));
        assert_eq!((stored().fault_since, stored().manifest_waiting), (Some(NOW), None), "the held key the server no longer knows");
    });
    let mut state = LocalStorageState { projects: vec![moved()], ..Default::default() };
    let before = state.clone();
    let read = judge_in(&mut state, &before, &pins(&before), &stale, false, NOW).unwrap();
    assert!(is_fault(&read.outcome) && !read.takes_rows(true), "{:?}", read.outcome);
    assert_eq!((state.projects[0].fault_since, &state.projects[0].manifest_pin, state.projects[0].manifest_waiting), (Some(NOW), &before.projects[0].manifest_pin, None), "the batch's read");
}

/// Backlog 0.951: a request made under the pin of version 1, another read raising it to version 3
/// while the request is out, then the honest answer at version 2: no rollback, the pin left at 3.
/// An answer below the pin the request was made under, or at the raised pin with another `mac`, is
/// still the server fault.
#[test]
fn an_honest_answer_landing_after_another_read_raised_the_pin_is_no_rollback() {
    let pinned = |at: usize| LocalStorageProject {
        project_id: P,
        encryption_key: Some(key_to_fragment(&key_at(EPOCH))),
        key_opened: true,
        key_epoch_pin: EPOCH as i32,
        manifest_pin: answer(Op::Honest(at), EPOCH).signed,
        ..Default::default()
    };
    let asked = LocalStorageState { projects: vec![pinned(1)], ..Default::default() };
    let raised = LocalStorageState { projects: vec![pinned(3)], ..Default::default() };
    with_data_dir("manifest_raised_meanwhile", |_| {
        crate::manifest_rows::forget();
        assert!(write_to_ls(&raised));
        let again = || async { Ok(answer(Op::Honest(3), EPOCH).sync) };
        let taken = now(take(P, key_at(EPOCH), false, asked_under(&asked, P), Ok(answer(Op::Honest(2), EPOCH).sync), again, || None, NOW));
        assert_eq!(taken.synced.ok().map(|s| s.data_version), Some(data_version(EPOCH, 3)), "asked again");
        assert_eq!((stored().fault_since, stored().manifest_pin), (None, raised.projects[0].manifest_pin.clone()), "the page's read");
        let overtaken = LocalStorageState { projects: vec![pinned(4)], ..Default::default() };
        let again = || {
            assert!(write_to_ls(&overtaken));
            async { Ok(answer(Op::Honest(3), EPOCH).sync) }
        };
        let taken = now(take(P, key_at(EPOCH), false, asked_under(&asked, P), Ok(answer(Op::Honest(2), EPOCH).sync), again, || None, NOW));
        assert!(taken.synced.is_err() && !taken.unsaved, "the answer asked again overtaken too: the page reads its cache");
        assert_eq!((stored().fault_since, stored().manifest_pin), (None, overtaken.projects[0].manifest_pin.clone()));
    });
    let unpinned = LocalStorageState { projects: vec![LocalStorageProject { manifest_pin: None, ..pinned(0) }], ..Default::default() };
    let mut state = raised.clone();
    let read = judge_in(&mut state, &unpinned, &pins(&unpinned), &answer(Op::NoManifest(2), EPOCH).sync, false, NOW).unwrap();
    assert!(!read.faults() && !read.takes_rows(true), "an answer from before the first manifest, asked with no pin: {:?}", read.outcome);
    assert_eq!(state, raised);
    let mut state = raised.clone();
    let read = judge_in(&mut state, &asked, &pins(&asked), &answer(Op::Honest(2), EPOCH).sync, false, NOW).unwrap();
    assert!(!read.faults() && !read.takes_rows(true), "the batch's read: {:?}", read.outcome);
    assert_eq!(state, raised, "nothing recorded");
    for refused in [Op::Honest(0), Op::Fork(3)] {
        let mut state = raised.clone();
        let read = judge_in(&mut state, &asked, &pins(&asked), &answer(refused, EPOCH).sync, false, NOW).unwrap();
        assert!(is_fault(&read.outcome), "{refused:?}: {:?}", read.outcome);
        assert_eq!((state.projects[0].fault_since, &state.projects[0].manifest_pin), (Some(NOW), &raised.projects[0].manifest_pin));
    }
}

/// The review of 0.941: a key change this device follows while the batch's request is out raises the
/// key epoch pin above an honest answer made before it, which is judged against the pin the request
/// was made under, not the one in the store when it lands.
#[test]
fn a_key_change_followed_during_the_batchs_request_is_no_rewind() {
    let held = LocalStorageProject { project_id: P, encryption_key: Some(key_to_fragment(&key_at(EPOCH))), key_opened: true, key_epoch_pin: EPOCH as i32, ..Default::default() };
    let before = LocalStorageState { projects: vec![held], ..Default::default() };
    let mut state = before.clone();
    assert!(crate::rotation_flow::switch_local(&mut state, P, &key_at(EPOCH), &key_at(EPOCH + 1), EPOCH as i32 + 1, 0));
    let read = judge_in(&mut state, &before, &pins(&before), &answer(Op::Honest(0), EPOCH).sync, false, NOW).unwrap();
    assert!(!read.faults(), "{:?}", read.outcome);
    assert_eq!(state.projects[0].fault_since, None);
}

fn followed(manifest_pin: Option<Pin>) -> LocalStorageProject {
    LocalStorageProject {
        project_id: P,
        encryption_key: Some(key_to_fragment(&key_at(EPOCH + 1))),
        key_opened: true,
        key_epoch_pin: EPOCH as i32 + 1,
        previous_keys: vec![(EPOCH as i32, key_to_fragment(&key_at(EPOCH)))],
        manifest_pin,
        ..Default::default()
    }
}

fn unfollowed(manifest_pin: Option<Pin>) -> LocalStorageProject {
    LocalStorageProject { project_id: P, encryption_key: Some(key_to_fragment(&key_at(EPOCH))), key_opened: true, key_epoch_pin: EPOCH as i32, manifest_pin, ..Default::default() }
}

/// Backlog 0.960: the batch's request resent after a 429 once a key change was followed during the
/// wait, answered with the older epoch's snapshot above the manifest pin, is the server fault: it was
/// sent from the state with the raised key epoch pin, whatever `before` held.
#[test]
fn a_batch_resent_after_a_key_change_was_followed_is_judged_on_its_key_epoch_pin() {
    let pinned = answer(Op::Honest(0), EPOCH).signed;
    let before = LocalStorageState { projects: vec![unfollowed(pinned.clone())], ..Default::default() };
    let resent_from = LocalStorageState { projects: vec![followed(pinned)], ..Default::default() };
    let mut state = resent_from.clone();
    let read = judge_in(&mut state, &before, &pins(&resent_from), &answer(Op::Honest(4), EPOCH).sync, false, NOW).unwrap();
    assert!(is_fault(&read.outcome) && !read.takes_rows(true), "the batch resent after a 429: {:?}", read.outcome);
    assert_eq!((state.projects[0].fault_since, state.projects[0].manifest_waiting), (Some(NOW), None));
}

/// Backlog 0.960: the batch's first round, its request out while the key change was followed,
/// accepted the manifest at the new epoch and refused its list; the answer asked again, sent from the
/// state with the raised key epoch pin, pairs the older epoch's project row with that manifest: the
/// server fault, not a wait for a key change.
#[test]
fn a_batch_answer_asked_again_after_a_key_change_was_followed_is_judged_on_its_key_epoch_pin() {
    let first = answer(Op::ListDropped(0), EPOCH + 1);
    let mut rewound = first.sync.clone();
    rewound.list = answer(Op::Honest(0), EPOCH + 1).sync.list;
    rewound.project = world()[&(P, EPOCH, 0)].honest.project.clone();
    let before = LocalStorageState { projects: vec![unfollowed(None)], ..Default::default() };
    with_data_dir("manifest_asked_again_key_epoch", |_| {
        crate::manifest_rows::forget();
        assert!(write_to_ls(&LocalStorageState { projects: vec![followed(None)], ..Default::default() }));
        let request = BatchSync { projects: vec![KnownProject { id: P, known_version: shared::NO_CACHED_VERSION, token: None, list_since: None }] };
        let again = |_| async { Ok(vec![rewound.clone()]) };
        let taken = now(crate::expenses::helpers::my_spending::take_batch(&before, &pins(&before), &request, vec![first.sync.clone()], again, NOW));
        let returned = taken.synced.unwrap();
        assert!(returned.iter().all(|r| r.manifest.is_none() && r.expenses.is_none()), "rows of the rewound answer taken");
        assert_eq!((stored().fault_since, stored().manifest_waiting, stored().manifest_pin), (Some(NOW), None, first.signed.clone()), "the batch's asked-again answer");
    });
}

/// Backlog 0.992: the page's request made under the key epoch pin of `EPOCH`, the key change followed
/// on disk and the manifest pin raised at `EPOCH + 1` by another read while it was out, its answer
/// judged under the key held when it lands, as `use_project_store` reads it: the honest answer from
/// before the key change is superseded, not the server fault, and the one asked again taken.
#[test]
fn an_honest_answer_from_before_a_key_change_followed_while_it_was_out_is_superseded() {
    let raised = answer(Op::Honest(1), EPOCH + 1);
    let asked = LocalStorageState { projects: vec![unfollowed(answer(Op::Honest(0), EPOCH).signed)], ..Default::default() };
    with_data_dir("manifest_asked_again_new_key", |_| {
        crate::manifest_rows::forget();
        assert!(write_to_ls(&LocalStorageState { projects: vec![followed(raised.signed.clone())], ..Default::default() }));
        let again = || async { Ok(raised.sync.clone()) };
        let taken = now(take(P, key_at(EPOCH + 1), false, asked_under(&asked, P), Ok(answer(Op::Honest(1), EPOCH).sync), again, || None, NOW));
        assert_eq!((stored().fault_since, stored().manifest_waiting, stored().manifest_pin), (None, None, raised.signed.clone()));
        assert_eq!(taken.synced.ok().map(|s| s.data_version), Some(data_version(EPOCH + 1, 1)), "the honest answer asked again taken");
    });
}

/// Backlog 0.990: the batch's request sent under the key of `EPOCH`, the key change followed while it
/// was out: its honest answer from before is judged under the key it was sent under, superseded with
/// nothing recorded, not a wait for the key change; a fork or refused rows from that key stay the fault.
#[test]
fn a_batch_answer_from_before_a_key_change_followed_while_it_was_out_waits_on_no_key_change() {
    let pinned = answer(Op::Honest(0), EPOCH).signed;
    let before = LocalStorageState { projects: vec![unfollowed(pinned.clone())], ..Default::default() };
    let switched = LocalStorageState { projects: vec![followed(pinned.clone())], ..Default::default() };
    let mut state = switched.clone();
    let read = judge_in(&mut state, &before, &pins(&before), &answer(Op::Honest(1), EPOCH).sync, false, NOW).unwrap();
    assert!(!read.faults() && !read.takes_rows(true), "{:?}", read.outcome);
    assert_eq!(state, switched, "nothing recorded");
    let raised = LocalStorageState { projects: vec![followed(answer(Op::Honest(0), EPOCH + 1).signed)], ..Default::default() };
    let mut state = raised.clone();
    let read = judge_in(&mut state, &before, &pins(&before), &answer(Op::Honest(1), EPOCH).sync, false, NOW).unwrap();
    assert!(!read.faults() && !read.takes_rows(true), "another read raised the pin at the next epoch meanwhile: {:?}", read.outcome);
    assert_eq!(state, raised, "nothing recorded");
    let unpinned = LocalStorageState { projects: vec![unfollowed(None)], ..Default::default() };
    let mut state = switched.clone();
    let read = judge_in(&mut state, &unpinned, &pins(&unpinned), &answer(Op::ForgedMac(1), EPOCH).sync, false, NOW).unwrap();
    assert!(is_fault(&read.outcome), "a forged manifest asked with no pin, the store pinned meanwhile (the review of 0.990): {:?}", read.outcome);
    for refused in [Op::Fork(0), Op::RowRev(1, true)] {
        let mut state = switched.clone();
        let read = judge_in(&mut state, &before, &pins(&before), &answer(refused, EPOCH).sync, false, NOW).unwrap();
        assert!(is_fault(&read.outcome), "{refused:?}: {:?}", read.outcome);
        assert_eq!((state.projects[0].fault_since, state.projects[0].manifest_waiting, &state.projects[0].manifest_pin), (Some(NOW), None, &pinned), "{refused:?}");
    }
}

/// The batch's read of P (pinned at version 1, or 5 with `high`) and Q, its first-round write failing
/// with no pin moved while Q is asked again; `meanwhile` runs on the store during the await and
/// `answered` is the ask-again's result. P's entry on disk afterwards.
fn first_round_lost(high: bool, p_first: Op, meanwhile: impl FnOnce(), answered: Result<(), ServerFnError>) -> LocalStorageProject {
    first_round_lost_beside(None, high, p_first, meanwhile, answered)
}

/// `first_round_lost` with P waiting on `waiting` before the batch.
fn first_round_lost_beside(waiting: Option<Waiting>, high: bool, p_first: Op, meanwhile: impl FnOnce(), answered: Result<(), ServerFnError>) -> LocalStorageProject {
    let q_held = LocalStorageProject {
        project_id: Q,
        encryption_key: Some(key_to_fragment(&key_in(Q, EPOCH))),
        key_opened: true,
        key_epoch_pin: EPOCH as i32,
        manifest_pin: answer_in(Q, Op::Honest(3), EPOCH).signed,
        ..Default::default()
    };
    let before = LocalStorageState { projects: vec![LocalStorageProject { manifest_waiting: waiting, ..unfollowed(answer(Op::Honest(if high { 4 } else { 0 }), EPOCH).signed) }, q_held], ..Default::default() };
    with_data_dir("manifest_first_round_lost", |dir| {
        crate::manifest_rows::forget();
        assert!(write_to_ls(&before));
        let blocked = dir.join(format!("{}.json.tmp", crate::common::local_storage::LS_KEY));
        set_blocked(&blocked, true);
        let request = BatchSync { projects: [P, Q].map(|id| KnownProject { id, known_version: shared::NO_CACHED_VERSION, token: None, list_since: None }).to_vec() };
        let again = |known: BatchSync| {
            set_blocked(&blocked, false);
            assert_eq!(known.projects.iter().map(|k| k.id).collect::<Vec<_>>(), vec![Q]);
            meanwhile();
            let answers = answered.clone().map(|_| vec![answer_in(Q, Op::Honest(3), EPOCH).sync]);
            async { answers }
        };
        let syncs = vec![answer(p_first, EPOCH).sync, answer_in(Q, Op::ListDropped(3), EPOCH).sync];
        let taken = now(crate::expenses::helpers::my_spending::take_batch(&before, &pins(&before), &request, syncs, again, NOW));
        set_blocked(&blocked, false);
        assert!(taken.synced.is_ok() == answered.is_ok() && !taken.unsaved);
        let p = stored();
        assert_eq!((&p.manifest_pin, stored_of(Q).fault_since), (&before.projects[0].manifest_pin, None));
        p
    })
}

/// Backlog 0.991: P's rollback, judged in the round whose write failed, is still the server fault on
/// disk once the batch has written, and the wait recorded in that round is made again.
#[test]
fn a_batch_first_round_failing_to_write_keeps_the_fault_of_a_project_not_asked_again() {
    assert_eq!(first_round_lost(true, Op::Honest(0), || {}, Ok(())).fault_since, Some(NOW), "P's rollback");
    assert_eq!(first_round_lost(false, Op::Ahead(1), || {}, Ok(())).manifest_waiting, Some(Waiting::KeyChange), "the wait made again");
}

/// The review of 0.991: the ask-again failing, P's rollback judged in the round whose write failed is
/// still the server fault on disk.
#[test]
fn a_batch_first_round_failing_to_write_keeps_its_fault_when_the_ask_again_fails() {
    let offline = Err(ServerFnError::ServerError { message: "offline".into(), code: 0, details: None });
    assert_eq!(first_round_lost(true, Op::Honest(0), || {}, offline).fault_since, Some(NOW));
}

/// The review of 0.991: the record made again stands back for one another read wrote during the
/// await: P's wait for the key change is not put back beside the key epoch fault that read recorded
/// (backlog 0.950).
#[test]
fn a_batch_record_made_again_keeps_what_another_read_wrote_during_the_await() {
    let fault_meanwhile = || {
        let mut state = read_from_ls();
        state.projects.iter_mut().find(|p| p.project_id == P).unwrap().fault_since = Some(NOW - 1);
        assert!(write_to_ls(&state));
    };
    let p = first_round_lost(false, Op::Ahead(1), fault_meanwhile, Ok(()));
    assert_eq!((p.fault_since, p.manifest_waiting), (Some(NOW - 1), None));
}

/// Backlog 0.994's model: P's rollback, judged in the round whose write failed, stays the server
/// fault beside the wait for a key change another read wrote during the await, which no healthy
/// read lifted.
#[test]
fn a_batch_first_round_fault_stays_beside_a_wait_another_read_wrote_during_the_await() {
    let wait_meanwhile = || {
        let read = now(take(P, key_at(EPOCH), false, asked_under(&read_from_ls(), P), Ok(answer(Op::Ahead(1), EPOCH).sync), never, || None, NOW));
        assert!(read.synced.is_err());
        assert_eq!((stored().fault_since, stored().manifest_waiting), (None, Some(Waiting::KeyChange)));
    };
    let p = first_round_lost(true, Op::Honest(0), wait_meanwhile, Ok(()));
    assert_eq!((p.fault_since, p.manifest_waiting), (Some(NOW), Some(Waiting::KeyChange)));
}

/// Backlog 0.1005, not a bug: a healthy read of P then a wait during the await leave P's entry on
/// disk as the wait alone does, beside which every serial order keeps the lost rollback (0.1004).
/// It stands: the serial order of the healthy read, the batch, then the wait, which the batch spans.
#[test]
fn a_batch_first_round_fault_stays_beside_a_wait_after_a_healthy_read_during_the_await() {
    let read = |op: Op| now(take(P, key_at(EPOCH), false, asked_under(&read_from_ls(), P), Ok(answer(op, EPOCH).sync), never, || None, NOW)).synced.is_ok();
    let seen = std::cell::RefCell::new(vec![]);
    let p = first_round_lost(true, Op::Honest(0), || {
        assert!(read(Op::Honest(4)) && !read(Op::Ahead(1)));
        seen.borrow_mut().push(stored());
    }, Ok(()));
    first_round_lost(true, Op::Honest(0), || {
        assert!(!read(Op::Ahead(1)));
        seen.borrow_mut().push(stored());
    }, Ok(()));
    let seen = seen.into_inner();
    assert_eq!(seen[0], seen[1], "the healthy read leaves no trace beside the wait");
    assert_eq!((p.fault_since, p.manifest_waiting), (Some(NOW), Some(Waiting::KeyChange)));
}

/// What a page read of `id` with the window open records on disk when it waits for a member: F2a
/// never opens it (`check_anchor`'s `open`, backlog 0.210), so the model writes that record.
fn wait_on_member(id: Uuid) {
    let mut state = read_from_ls();
    record(state.projects.iter_mut().find(|p| p.project_id == id).unwrap(), &Read::of(Outcome::Waiting(Waiting::Member)), NOW);
    assert!(write_to_ls(&state));
}

/// Backlog 0.1010: P's rollback, its write lost, stays the server fault when another read swaps the
/// wait standing before the batch for the other kind during the await, either way.
#[test]
fn a_batch_first_round_fault_stays_when_another_read_swaps_the_wait_during_the_await() {
    let read = |op: Op| now(take(P, key_at(EPOCH), false, asked_under(&read_from_ls(), P), Ok(answer(op, EPOCH).sync), never, || None, NOW)).synced.is_ok();
    let member = first_round_lost_beside(Some(Waiting::KeyChange), true, Op::Honest(0), || wait_on_member(P), Ok(()));
    let key_change = first_round_lost_beside(Some(Waiting::Member), true, Op::Honest(0), || assert!(!read(Op::Ahead(1))), Ok(()));
    let left = [member, key_change].map(|p| (p.fault_since, p.manifest_waiting));
    assert_eq!(left, [(Some(NOW), Some(Waiting::Member)), (Some(NOW), Some(Waiting::KeyChange))]);
}

/// Backlog 0.1017, found by 0.1010's review: P's rollback, its write lost where no fault stood, stays
/// the server fault when another read clears the wait during the await: a read whose list is refused
/// and whose retry fails lifts nothing, and a healthy read is the serial order of that read, then the
/// batch.
#[test]
fn a_batch_first_round_fault_stays_when_another_read_clears_the_wait_during_the_await() {
    let read = |op: Op| now(take(P, key_at(EPOCH), false, asked_under(&read_from_ls(), P), Ok(answer(op, EPOCH).sync), offline, || None, NOW)).synced.is_ok();
    let cleared = first_round_lost_beside(Some(Waiting::KeyChange), true, Op::Honest(0), || assert!(!read(Op::ListDropped(4)) && stored().manifest_waiting.is_none() && stored().fault_since.is_none()), Ok(()));
    let healed = first_round_lost_beside(Some(Waiting::KeyChange), true, Op::Honest(0), || assert!(read(Op::Honest(4))), Ok(()));
    let left = [cleared, healed].map(|p| (p.fault_since, p.manifest_waiting));
    assert_eq!(left, [(Some(NOW), None), (Some(NOW), None)]);
}

#[test]
fn a_poisoned_mepoch_holds_its_epoch_and_the_first_manifest_at_the_next_one_replaces_it() {
    let poisoned = 4;
    assert_eq!(VERSIONS[poisoned], MAX_REV);
    run(&[Step::Serve(Op::Honest(1), Op::Honest(1)), Step::Serve(Op::Fork(poisoned), Op::Honest(0)), Step::Serve(Op::Honest(3), Op::Honest(3)), Step::KeyChange, Step::Serve(Op::Honest(0), Op::Honest(0)), Step::Serve(Op::Stale(4), Op::Stale(4))]).unwrap();
    let mut entry = LocalStorageProject { project_id: P, ..Default::default() };
    let device = Device { epoch: EPOCH, previous: vec![] };
    judged(&mut entry, &device, &answer(Op::Fork(poisoned), EPOCH), false).unwrap();
    assert_eq!(entry.manifest_pin.as_ref().map(pair), Some((EPOCH, MAX_REV)));
    assert!(is_fault(&judged(&mut entry, &device, &answer(Op::Honest(3), EPOCH), false).unwrap().outcome), "the honest manifest at the poisoned epoch is refused");
    let moved = Device { epoch: EPOCH + 1, previous: vec![(EPOCH, key_at(EPOCH))] };
    assert_eq!(judged(&mut entry, &moved, &answer(Op::Honest(0), EPOCH + 1), false).unwrap().outcome, Outcome::Taken);
    assert_eq!(entry.manifest_pin.as_ref().map(pair), Some((EPOCH + 1, 1)));
}

fn now<T>(f: impl Future<Output = T>) -> T {
    match std::pin::pin!(f).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(v) => v,
        Poll::Pending => panic!("the fake answers at once"),
    }
}

async fn never() -> Result<ProjectSync, ServerFnError> {
    panic!("no second read")
}

async fn offline() -> Result<ProjectSync, ServerFnError> {
    Err(ServerFnError::ServerError { message: "offline".into(), code: 0, details: None })
}

fn stored() -> LocalStorageProject {
    read_from_ls().projects.into_iter().find(|p| p.project_id == P).unwrap()
}

/// 48 crash schedules by default; `make preflight-build` and the CI job `model-check` run 512
/// (`MANIFEST_SCHEDULE_CASES`).
fn crash_cases() -> u32 {
    std::env::var("MANIFEST_SCHEDULE_CASES").ok().and_then(|s| s.parse().ok()).unwrap_or(48)
}

fn crash_op(at: usize, pick: u8) -> Op {
    match pick % 12 {
        0..=1 => Op::Honest(at),
        2..=3 => Op::Unchanged(at),
        4 => Op::Replayed(at),
        5 => Op::Fork(at),
        6 => Op::Hidden(at),
        7 => Op::ForgedMac(at),
        8 => Op::ListDropped(at),
        9 => Op::Stale(at),
        10 => Op::Ahead(at),
        _ => Op::RowRev(at, pick >= 128),
    }
}

fn arb_crash_op() -> impl Strategy<Value = Op> {
    (0..VERSIONS.len(), any::<u8>()).prop_map(|(at, pick)| crash_op(at, pick))
}

fn at_of(op: Op) -> Option<usize> {
    match op {
        Op::Honest(at) | Op::Replayed(at) | Op::Fork(at) => Some(at),
        _ => None,
    }
}

/// The page's own rows before a read: those it last showed, none once it patched one locally, or
/// other rows at the version it last showed, which no record names.
#[derive(Clone, Copy, Debug)]
enum Live {
    Shown,
    Patched,
    Other,
}

/// The batch's read of P and Q: Q's answer and the one asked again, the ask-again maybe failing,
/// and up to two of the page's reads of either (Q when `true`), honest or not or waiting for a member (asked again offline), during the batch's
/// ask-again await, three dishonest or member reads in five of a project waiting a wait for the other kind. `lost`: the first round's write fails while Q's refused list, at its pin once
/// it holds one, is asked again.
#[derive(Clone, Debug)]
struct Batch {
    other: (Op, Op),
    meanwhile: Vec<(bool, Op)>,
    again_fails: bool,
    lost: bool,
}

fn meanwhile_op(at: usize, pick: u8) -> Op {
    match pick % 7 {
        0..=2 => Op::Honest(at),
        3 => Op::Fork(at),
        4 => Op::Ahead(at),
        5 => Op::Stale(at),
        _ => Op::Member(at),
    }
}

/// The page's read of P through `take`, or the batch's through `take_batch`, maybe with another
/// honest read of P at a version (`during`) landing while the request is out; the key change of P
/// maybe followed first, or while the page's or the batch's request is out (`followed`), P's own answer
/// then from the epoch it was asked under (the next epoch's snapshot, which that key opens, an honest
/// answer there), judged under the key held when it lands, and the one asked again from the next, a
/// batch request made with no pin then, one time in two (`cache`, which a batch does not write),
/// meeting another read that pins P while it is out, its unchanged answers forged; the read's write failing (`final_fails` for the batch's after the await)
/// or the store holding nothing but what it keeps without its caches (`lean`); then maybe the
/// page's cache write, and maybe a crash, which keeps the store on disk and loses what the app held
/// in memory.
#[derive(Clone, Debug)]
struct CrashStep {
    first: Op,
    again: Op,
    batch: Option<Batch>,
    during: Option<usize>,
    key_change: bool,
    followed: bool,
    live: Live,
    write_fails: bool,
    final_fails: bool,
    lean: bool,
    cache: bool,
    cache_fails: bool,
    crash: bool,
}

fn arb_crash_step() -> impl Strategy<Value = CrashStep> {
    let batch = prop_oneof![
        1 => Just(None),
        1 => (arb_crash_op(), arb_crash_op(), proptest::collection::vec((any::<bool>(), 0..VERSIONS.len(), any::<u8>()), 0..=2), proptest::bool::weighted(0.25), proptest::bool::weighted(0.3)).prop_map(|(first, again, meanwhile, again_fails, lost)| Some(Batch {
            other: (first, again),
            meanwhile: meanwhile.into_iter().map(|(on_q, at, pick)| (on_q, meanwhile_op(at, pick))).collect(),
            again_fails,
            lost,
        })),
    ];
    let live = prop_oneof![Just(Live::Shown), Just(Live::Patched), Just(Live::Other)];
    let fails = (proptest::bool::weighted(0.25), proptest::bool::weighted(0.25), proptest::bool::weighted(0.2));
    let after = (any::<bool>(), proptest::bool::weighted(0.25), proptest::bool::weighted(0.3), any::<bool>());
    let during = proptest::option::weighted(0.3, 0..VERSIONS.len());
    (arb_crash_op(), arb_crash_op(), batch, during, proptest::bool::weighted(0.2), live, fails, after).prop_map(|(first, again, batch, during, key_change, live, (write_fails, final_fails, lean), (cache, cache_fails, crash, followed))| CrashStep {
        write_fails: write_fails || batch.as_ref().is_some_and(|b| b.lost),
        first,
        again,
        batch,
        during,
        key_change,
        followed,
        live,
        final_fails,
        lean,
        cache,
        cache_fails,
        crash,
    })
}

/// What the app holds in memory: P's key epoch, the page's own rows, and every record of rows
/// checked at a manifest it may have kept since it started; and, for the schedule alone, the
/// version of the rows the page last took.
struct Memory {
    epoch: u32,
    live: Option<(i64, [u8; 32])>,
    checked: Vec<(Uuid, Pin, i64, [u8; 32])>,
    last_at: Option<usize>,
}

/// Three unchanged answers in five name the version of the rows the page last took, and three older
/// epoch's snapshots in five its last version, above every pin at that epoch but its last (backlog 0.941).
fn aimed(op: Op, last_at: Option<usize>) -> Op {
    match (op, last_at) {
        (Op::Unchanged(at), Some(last)) if at % 2 == 0 => Op::Unchanged(last),
        (Op::Stale(at), _) if at % 2 == 0 => Op::Stale(VERSIONS.len() - 1),
        (op, _) => op,
    }
}

fn guarded(entry: &LocalStorageProject) -> (i32, Option<Pin>, Option<Pin>) {
    (entry.key_epoch_pin, entry.manifest_pin.clone(), entry.manifest_floor.clone())
}

fn rows_digest(sync: &ProjectSync) -> Option<[u8; 32]> {
    crate::manifest_rows::digest(sync.expenses.as_ref()?, sync.payments.as_ref()?)
}

fn cache_digest(entry: &LocalStorageProject, at: i64) -> Option<[u8; 32]> {
    crate::manifest_rows::digest(entry.cached_expenses.as_ref()?, entry.cached_payments.as_ref()?).filter(|_| entry.cached_data_version == Some(at))
}

fn entry_in(state: &LocalStorageState, id: Uuid) -> LocalStorageProject {
    state.projects.iter().find(|p| p.project_id == id).unwrap().clone()
}

fn no_lower(before: &LocalStorageProject, after: &LocalStorageProject, why: &str) -> Result<(), TestCaseError> {
    if let (Some(b), Some(a)) = (&before.manifest_pin, &after.manifest_pin) {
        prop_assert!(pair(a) > pair(b) || a == b, "the pin on disk lowered or forked: {}", why);
    }
    prop_assert!(before.manifest_pin.is_none() || after.manifest_pin.is_some(), "the pin on disk dropped: {}", why);
    prop_assert!(after.key_epoch_pin >= before.key_epoch_pin, "the key epoch pin on disk lowered: {}", why);
    Ok(())
}

fn set_blocked(blocked: &std::path::Path, on: bool) {
    match (on, blocked.exists()) {
        (true, false) => std::fs::create_dir(blocked).unwrap(),
        (false, true) => std::fs::remove_dir(blocked).unwrap(),
        _ => {}
    }
}

fn set_lean(on: bool) {
    crate::common::local_storage::QUOTA_WITHOUT_CACHES.with(|quota| quota.set(on));
}

fn on_disk(dir: &std::path::Path, step: &CrashStep, memory: &mut Memory) -> Result<(), TestCaseError> {
    let blocked = dir.join(format!("{}.json.tmp", crate::common::local_storage::LS_KEY));
    set_lean(false);
    let follow = |memory: &mut Memory| -> Result<(), TestCaseError> {
        let mut state = read_from_ls();
        prop_assert!(crate::rotation_flow::switch_local(&mut state, P, &key_at(EPOCH), &key_at(EPOCH + 1), EPOCH as i32 + 1, 0));
        prop_assert!(write_to_ls(&state));
        (memory.epoch, memory.live) = (EPOCH + 1, None);
        Ok(())
    };
    let followed = step.key_change && step.followed && memory.epoch == EPOCH;
    if step.key_change && !followed && memory.epoch == EPOCH {
        follow(memory)?;
    }
    let epoch = memory.epoch;
    let state_before = read_from_ls();
    let mut mid = None;
    let shown_live = memory.live;
    if followed {
        follow(memory)?;
        mid = Some(read_from_ls());
    }
    let unpinned = followed && step.batch.is_some() && step.cache && higher(&entry_in(&state_before, P).manifest_pin, &entry_in(&state_before, P).manifest_floor).is_none();
    let first = match aimed(step.first, memory.last_at) {
        Op::Ahead(at) if followed => answer(Op::Honest(at), memory.epoch),
        Op::Unchanged(at) if unpinned => answer(Op::ForgedMac(at), epoch),
        op => answer(op, epoch),
    };
    let mut reads = vec![(P, first, answer(step.again, memory.epoch))];
    if let Some(batch) = &step.batch {
        let q_pinned = entry_in(&state_before, Q).manifest_pin.and_then(|pin| VERSIONS.iter().position(|v| *v == pin.mepoch));
        let q_first = if batch.lost { Op::ListDropped(q_pinned.unwrap_or(0)) } else { batch.other.0 };
        reads.push((Q, answer_in(Q, q_first, EPOCH), answer_in(Q, batch.other.1, EPOCH)));
    }
    let sent_live = match step.live {
        Live::Shown => shown_live,
        Live::Patched => None,
        Live::Other => shown_live.map(|(version, _)| (version, [0xee; 32])),
    };
    if !followed {
        memory.live = sent_live;
    }
    let asked = std::cell::RefCell::new(vec![]);
    let at_ask = std::cell::RefCell::new(None);
    set_lean(step.lean);
    if let Some(at) = step.during.or(unpinned.then_some(1)) {
        let other = answer(Op::Honest(at), memory.epoch);
        if now(take(P, key_at(memory.epoch), false, asked_under(&read_from_ls(), P), Ok(other.sync.clone()), never, || None, NOW)).synced.is_ok() {
            memory.checked.push((P, other.signed.clone().unwrap(), other.sync.data_version, rows_digest(&other.sync).unwrap()));
        }
        mid = Some(read_from_ls());
    }
    let at_start = read_from_ls();
    let healed = std::cell::RefCell::new(vec![]);
    set_blocked(&blocked, step.write_fails);
    let (returned, unsaved) = match &step.batch {
        None => {
            let asked_first = asked_under(&state_before, P);
            let ask = || {
                *at_ask.borrow_mut() = Some(read_from_ls());
                asked.borrow_mut().push(P);
                let sync = reads[0].2.sync.clone();
                async move { Ok(sync) }
            };
            let taken = now(take(P, key_at(memory.epoch), false, asked_first, Ok(reads[0].1.sync.clone()), ask, move || sent_live, NOW));
            (taken.synced.into_iter().collect::<Vec<_>>(), taken.unsaved)
        }
        Some(batch) => {
            let request = BatchSync { projects: reads.iter().map(|(id, ..)| KnownProject { id: *id, known_version: crate::charts::charts_page::known_version(&entry_in(&state_before, *id)), token: None, list_since: None }).collect() };
            let p_epoch = memory.epoch;
            let checked = &mut memory.checked;
            let ask = |again: BatchSync| {
                *at_ask.borrow_mut() = Some(read_from_ls());
                asked.borrow_mut().extend(again.projects.iter().map(|known| known.id));
                set_blocked(&blocked, false);
                for &(on_q, op) in &batch.meanwhile {
                    let (id, at_epoch) = if on_q { (Q, EPOCH) } else { (P, p_epoch) };
                    let op = match (op, entry_in(&read_from_ls(), id).manifest_waiting) {
                        (Op::Ahead(at) | Op::Fork(at) | Op::Stale(at), Some(Waiting::KeyChange)) if at % 2 == 0 => Op::Member(at),
                        (Op::Member(at) | Op::Fork(at) | Op::Stale(at), Some(Waiting::Member)) if at % 2 == 0 => Op::Ahead(at),
                        (op, _) => op,
                    };
                    if let Op::Member(_) = op {
                        wait_on_member(id);
                        continue;
                    }
                    let page = answer_in(id, op, at_epoch);
                    let taken = now(take(id, key_in(id, at_epoch), false, asked_under(&read_from_ls(), id), Ok(page.sync.clone()), offline, || None, NOW));
                    if let (Ok(_), Some(signed)) = (&taken.synced, &page.signed) {
                        checked.push((id, signed.clone(), page.sync.data_version, rows_digest(&page.sync).unwrap()));
                        healed.borrow_mut().push(id);
                    }
                }
                mid = Some(read_from_ls());
                set_blocked(&blocked, step.final_fails);
                let answers = match batch.again_fails {
                    true => Err(ServerFnError::ServerError { message: "offline".into(), code: 0, details: None }),
                    false => Ok(again.projects.iter().map(|known| reads.iter().find(|(id, ..)| *id == known.id).unwrap().2.sync.clone()).collect::<Vec<ProjectSync>>()),
                };
                async move { answers }
            };
            let syncs = reads.iter().map(|(_, first, _)| first.sync.clone()).collect();
            let taken = now(crate::expenses::helpers::my_spending::take_batch(&state_before, &pins(&state_before), &request, syncs, ask, NOW));
            (taken.synced.unwrap_or_default(), taken.unsaved)
        }
    };
    set_blocked(&blocked, false);
    let state_after = read_from_ls();
    let asked = asked.into_inner();
    let at_ask = at_ask.into_inner();
    let healed = healed.into_inner();
    let failed_ask = !asked.is_empty() && step.batch.as_ref().is_some_and(|b| b.again_fails);
    let answered = if failed_ask { vec![] } else { asked.clone() };
    let final_failed = match &step.batch {
        Some(_) if failed_ask => step.write_fails && step.final_fails,
        Some(_) if !asked.is_empty() => step.final_fails,
        _ => step.write_fails,
    };
    let why = format!("{step:?} asked {asked:?} unsaved {unsaved}");
    prop_assert!(!unsaved || returned.is_empty(), "{}", why);
    prop_assert!(!unsaved || step.write_fails || step.final_fails, "{}", why);

    for (id, first, again) in &reads {
        let (before, after) = (entry_in(&state_before, *id), entry_in(&state_after, *id));
        let mid = mid.as_ref().map(|state| entry_in(state, *id));
        let page = step.batch.is_none();
        let shown = if answered.contains(id) { again } else { first };
        let returned = returned.iter().find(|s| s.project.as_ref().is_some_and(|p| p.id == *id));
        let why = format!("{id}, {why} on {:?} key pin {}: {:?}", (before.manifest_pin.as_ref().map(pair), before.manifest_floor.as_ref().map(pair)), before.key_epoch_pin, returned.map(|s| (s.manifest.is_some(), s.expenses.is_some())));

        no_lower(&before, &after, &why)?;
        if let Some(mid) = &mid {
            no_lower(mid, &after, &why)?;
        }
        if step.write_fails && asked.is_empty() {
            prop_assert_eq!(guarded(&after), guarded(mid.as_ref().unwrap_or(&before)), "a failed write changed the disk: {}", why);
        }

        let unlifted = at_ask.as_ref().is_some_and(|then| entry_in(then, *id).fault_since.is_none()) && mid.as_ref().is_some_and(|m| m.manifest_waiting.is_some());
        let lifted = !answered.contains(id) && healed.contains(id) && !unlifted;
        if first.sync.project.as_ref().unwrap().key_epoch < before.key_epoch_pin {
            prop_assert!(returned.is_none_or(|r| r.manifest.is_none() && r.expenses.is_none()) && !asked.contains(id), "rows below the key epoch pin taken or asked again: {}", why);
            let touched = mid.is_some() && step.batch.as_ref().is_some_and(|b| b.meanwhile.iter().any(|(on_q, _)| (*id == Q) == *on_q));
            prop_assert!(final_failed || unsaved || lifted || after.fault_since.is_some(), "a key epoch below its pin not the server fault: {}", why);
            prop_assert!(final_failed || unsaved || touched || after.manifest_waiting.is_none(), "the key epoch fault beside a wait for the key change: {}", why);
        }

        let from = entry_in(if answered.contains(id) { at_ask.as_ref().unwrap() } else { &state_before }, *id);
        let landing = match (answered.contains(id), page) {
            (true, true) => entry_in(at_ask.as_ref().unwrap(), *id),
            (true, false) => mid.clone().unwrap(),
            (false, _) => entry_in(&at_start, *id),
        };
        let forks = |held: Option<Pin>| shown.signed.as_ref().is_some_and(|s| held.is_some_and(|h| pair(s) == pair(&h) && s.mac != h.mac));
        let holds = shown.signed.as_ref().is_some_and(|s| higher(&from.manifest_pin, &from.manifest_floor).is_none_or(|h| pair(s) >= pair(&h))) && !forks(higher(&from.manifest_pin, &from.manifest_floor));
        let honest = matches!(shown.op, Op::Honest(_)) || (matches!(shown.op, Op::Unchanged(_)) && !answered.contains(id));
        let unfaulted = before.fault_since.is_none() && mid.as_ref().is_none_or(|m| m.fault_since.is_none() && !forks(higher(&m.manifest_pin, &m.manifest_floor)));
        if honest && holds && unfaulted {
            prop_assert!(after.fault_since.is_none(), "an honest answer at or above the pin its request was made under refused as the server fault: {}", why);
        }
        if shown.signed.is_some() && !holds {
            prop_assert!(final_failed || unsaved || lifted || after.fault_since.is_some(), "an answer below the pin its request was made under not the server fault: {}", why);
        }
        let forged = matches!(shown.op, Op::ForgedMac(_)) && higher(&landing.manifest_pin, &landing.manifest_floor).is_some();
        if (shown.kind == Kind::BadRows && holds) || forged {
            prop_assert!(final_failed || unsaved || lifted || after.fault_since.is_some(), "refused rows at or above the pin its request was made under, or a manifest forged to a pinned store, not the server fault: {}", why);
        }
        if let (Some(then), Some(since)) = (at_ask.as_ref().map(|state| entry_in(state, *id)).filter(|_| !page && !asked.contains(id) && !final_failed && !unsaved), &mid) {
            let records = |e: &LocalStorageProject| (e.manifest_waiting, e.fault_since);
            if (&then.manifest_pin, &then.manifest_floor) == (&since.manifest_pin, &since.manifest_floor) && records(&then) != records(since) {
                prop_assert_eq!(after.manifest_waiting, since.manifest_waiting, "the batch's record put back over the wait another read wrote during its await: {}", why);
                prop_assert!(since.fault_since.is_none() || after.fault_since.is_some(), "the batch's record put back over the fault another read wrote during its await: {}", why);
                prop_assert!(then.fault_since.is_none() || since.fault_since.is_some() || after.fault_since.is_none(), "the batch's record put back over a fault another read lifted during its await: {}", why);
            }
        }

        if shown.sync.project.as_ref().unwrap().key_epoch < crate::server_fault::pin(&from) {
            prop_assert!(returned.is_none_or(|r| r.manifest.is_none() && r.expenses.is_none()), "rows asked again below the key epoch pin taken: {}", why);
            prop_assert!(!answered.contains(id) || final_failed || unsaved || after.fault_since.is_some(), "an answer asked again below the key epoch pin it was sent under not the server fault: {}", why);
        }
        let waited = [Some(&before), mid.as_ref()].into_iter().flatten().any(|e| e.manifest_waiting == Some(Waiting::KeyChange));
        if matches!(shown.op, Op::Honest(_)) && holds && unfaulted && !final_failed && !unsaved && (page || !waited) {
            prop_assert!(after.manifest_waiting != Some(Waiting::KeyChange), "an honest answer from the key its request was sent under waited on as a key change: {}", why);
        }

        let whole = returned.is_some_and(|r| r.expenses.is_some());
        let under = shown.signed.is_some() && after.manifest_pin == shown.signed;
        if whole && shown.signed.is_some() && shown.kind != Kind::Hidden {
            prop_assert!(under || (after.manifest_pin.is_none() && after.manifest_floor.is_some()), "rows taken whose manifest's pin is not on disk: {}", why);
        }
        if whole && mid.as_ref().unwrap_or(&before).manifest_pin.is_some() {
            prop_assert!(shown.kind == Kind::Sound && under, "a pinned device took rows of a read it refused: {}", why);
        }
        if let Some(unchanged) = returned.filter(|r| under && r.manifest.is_some() && r.expenses.is_none()) {
            let version = unchanged.data_version;
            let live = sent_live.filter(|(at, _)| page && *at == version).map(|(_, rows)| rows);
            let stands_on = live.or_else(|| cache_digest(&before, version));
            let named = |at: &Pin, checked: i64, rows: [u8; 32]| Some(at) == shown.signed.as_ref() && checked == version && Some(rows) == stands_on;
            let kept = memory.checked.iter().any(|(project, at, checked, rows)| project == id && named(at, *checked, *rows));
            let beside_pin = before.rows_checked.as_ref().is_some_and(|r| named(&r.at, r.data_version, r.rows));
            prop_assert!(stands_on.is_some() && (kept || beside_pin), "an unchanged answer taken on rows never checked at its manifest: {}", why);
            if let (Some(at), Some(rows)) = (shown.signed.clone(), stands_on) {
                memory.checked.push((*id, at, version, rows));
            }
            if page {
                memory.live = stands_on.map(|rows| (version, rows));
            }
        }
        if let (Some(rows), Some(signed)) = (returned.filter(|_| whole), &shown.signed) {
            let digest = rows_digest(rows).unwrap();
            memory.checked.push((*id, signed.clone(), rows.data_version, digest));
            if page {
                (memory.live, memory.last_at) = (Some((rows.data_version, digest)), at_of(shown.op));
            }
            if page && step.cache && under && shown.kind == Kind::Sound {
                let mut state = read_from_ls();
                let live = crate::expenses::helpers::project_data::LiveData { project_id: P, project: rows.project.clone(), users: rows.users.clone().unwrap(), expenses: rows.expenses.clone().unwrap(), payments: rows.payments.clone().unwrap(), version: Some(rows.data_version) };
                crate::expenses::helpers::expenses_page_helpers::cache_live(&mut state, live);
                set_blocked(&blocked, step.cache_fails);
                let landed = write_to_ls(&state);
                set_blocked(&blocked, false);
                prop_assert_eq!(landed, !step.cache_fails, "{}", why);
            }
        }
        let disk = stored_of(*id);
        prop_assert_eq!(&disk.manifest_pin, &after.manifest_pin, "the cache write moved the pin: {}", why);
        if let Some(record) = &disk.rows_checked {
            let pin = disk.manifest_pin.as_ref();
            prop_assert!(pin.is_some_and(|pin| pair(&record.at) <= pair(pin)), "the disk holds rows checked above its pin: {}", why);
        }
    }
    set_lean(false);
    if step.crash {
        crate::manifest_rows::forget();
        forget_decrypted();
        (memory.live, memory.checked) = (None, vec![]);
    }
    Ok(())
}

fn stored_of(id: Uuid) -> LocalStorageProject {
    entry_in(&read_from_ls(), id)
}

fn crash_run(steps: &[CrashStep], q_pinned: bool) -> Result<(), TestCaseError> {
    with_data_dir("manifest_crash_schedule", |dir| {
        crate::manifest_rows::forget();
        forget_decrypted();
        let held = |id: Uuid| LocalStorageProject { project_id: id, encryption_key: Some(key_to_fragment(&key_in(id, EPOCH))), key_opened: true, ..Default::default() };
        assert!(write_to_ls(&LocalStorageState { projects: vec![held(P), LocalStorageProject { manifest_pin: answer_in(Q, Op::Honest(3), EPOCH).signed.filter(|_| q_pinned), ..held(Q) }], ..Default::default() }));
        let mut memory = Memory { epoch: EPOCH, live: None, checked: vec![], last_at: None };
        let run = steps.iter().try_for_each(|step| on_disk(dir, step, &mut memory));
        set_lean(false);
        run
    })
}

fn page_step(first: Op) -> CrashStep {
    CrashStep { first, again: first, batch: None, during: None, key_change: false, followed: false, live: Live::Shown, write_fails: false, final_fails: false, lean: false, cache: false, cache_fails: false, crash: false }
}

fn batch(q: Op, meanwhile: Vec<(bool, Op)>) -> Option<Batch> {
    Some(Batch { other: (q, Op::Honest(0)), meanwhile, again_fails: false, lost: false })
}

/// The batch's read pinning P at its last version and Q at version 3.
fn pinned() -> CrashStep {
    CrashStep { batch: Some(Batch { other: (Op::Honest(3), Op::Honest(3)), meanwhile: vec![], again_fails: false, lost: false }), ..page_step(Op::Honest(4)) }
}

/// The key change followed before the page's read, which pins P at the new epoch's last version.
fn followed_at_last() -> CrashStep {
    CrashStep { key_change: true, ..page_step(Op::Honest(4)) }
}

/// The batch's read leaving P waiting for a member, written during its await, and Q unfaulted, its
/// refused list asked again at its pin.
fn member_waiting() -> CrashStep {
    CrashStep { batch: Some(Batch { other: (Op::ListDropped(3), Op::Honest(3)), meanwhile: vec![(false, Op::Member(1))], again_fails: false, lost: false }), ..page_step(Op::Honest(4)) }
}

/// The batch's read whose first round's write fails while Q's refused list is asked again.
fn lost(p: Op, meanwhile: Vec<(bool, Op)>, again_fails: bool) -> CrashStep {
    CrashStep { batch: Some(Batch { other: (Op::Honest(0), Op::Honest(3)), meanwhile, again_fails, lost: true }), write_fails: true, ..page_step(p) }
}

/// Backlog 0.950 and 0.951 as fixed crash schedules, too rare among the drawn ones for the lib
/// run's 48: the key epoch fault after a wait for the key change; then an honest answer landing
/// after another read raised the pin, on the page's read, the batch's first round and its answer
/// judged again after the ask-again await; and backlog 0.992, the page's answer once the key change
/// was followed while its request was out, honest from before it after another read raised the pin
/// at the next epoch, or a refused list asked again and answered by that epoch's rewind to the
/// older snapshot; backlog 0.990, the batch's honest answer once the key change was followed while
/// its request was out; backlog 0.991, P's rollback in the batch's first round, whose write
/// fails while Q is asked again; and backlog 0.993 and 0.994, the batch's refused rows above the pin
/// or a manifest forged to a store pinned meanwhile once the key change was followed while its
/// request was out, then its first round's write lost, P's rollback kept when the ask-again fails or
/// another read writes a wait during the await, and a fault another read lifted left lifted; and
/// backlog 0.1005, that rollback kept beside a wait written after a healthy read during the await;
/// and backlog 0.1010 and 0.1017, kept when that read swaps the wait standing for the other kind,
/// either way, or clears it lifting nothing; and backlog 0.1018, a member wait swapped for a key
/// change once a key change was followed.
#[test]
fn the_fixed_crash_schedules_of_a_wait_beside_the_fault_and_an_answer_overtaken_hold() {
    let schedules = [
        vec![page_step(Op::Honest(0)), page_step(Op::Ahead(0)), page_step(Op::Stale(0))],
        vec![page_step(Op::Honest(0)), CrashStep { during: Some(3), again: Op::Honest(4), ..page_step(Op::Honest(1)) }],
        vec![page_step(Op::Honest(0)), CrashStep { during: Some(3), batch: batch(Op::Honest(0), vec![]), ..page_step(Op::Honest(1)) }],
        vec![page_step(Op::Honest(0)), CrashStep { batch: batch(Op::ListDropped(0), vec![(false, Op::Honest(3))]), ..page_step(Op::Honest(1)) }],
        vec![page_step(Op::Honest(0)), CrashStep { key_change: true, followed: true, during: Some(1), ..page_step(Op::Honest(1)) }],
        vec![page_step(Op::Honest(0)), CrashStep { key_change: true, followed: true, again: Op::Stale(4), ..page_step(Op::ListDropped(0)) }],
        vec![page_step(Op::Honest(0)), CrashStep { key_change: true, followed: true, batch: batch(Op::Honest(0), vec![]), ..page_step(Op::Honest(1)) }],
        vec![page_step(Op::Honest(0)), CrashStep { key_change: true, followed: true, during: Some(1), batch: batch(Op::Honest(0), vec![]), ..page_step(Op::Honest(1)) }],
        vec![
            CrashStep { batch: Some(Batch { other: (Op::Unchanged(0), Op::RowRev(3, false)), meanwhile: vec![], again_fails: false, lost: false }), ..page_step(Op::Honest(0)) },
            CrashStep { batch: batch(Op::Honest(0), vec![]), during: Some(4), ..page_step(Op::Honest(0)) },
            CrashStep { batch: batch(Op::ListDropped(3), vec![]), write_fails: true, ..page_step(Op::ListDropped(0)) },
        ],
        vec![page_step(Op::Honest(0)), CrashStep { key_change: true, followed: true, batch: batch(Op::Honest(0), vec![]), ..page_step(Op::RowRev(1, true)) }],
        vec![CrashStep { key_change: true, followed: true, during: Some(1), batch: batch(Op::Honest(0), vec![]), ..page_step(Op::ForgedMac(1)) }],
        vec![pinned(), lost(Op::Honest(0), vec![], true)],
        vec![pinned(), lost(Op::Honest(0), vec![(false, Op::Ahead(1))], false)],
        vec![pinned(), page_step(Op::Honest(0)), lost(Op::Honest(1), vec![(false, Op::Honest(4))], false)],
        vec![pinned(), lost(Op::Honest(1), vec![(false, Op::Honest(4)), (false, Op::Ahead(1))], false)],
        vec![pinned(), page_step(Op::Ahead(1)), lost(Op::Honest(0), vec![(false, Op::Member(1))], false)],
        vec![pinned(), member_waiting(), lost(Op::Honest(0), vec![(false, Op::Ahead(1))], false)],
        vec![pinned(), page_step(Op::Ahead(1)), lost(Op::Honest(0), vec![(false, Op::ListDropped(4))], false)],
        vec![pinned(), followed_at_last(), member_waiting(), lost(Op::Honest(0), vec![(false, Op::Ahead(1))], false)],
    ];
    for steps in schedules {
        if let Err(failed) = crash_run(&steps, false) {
            panic!("{failed}");
        }
    }
}

proptest! {
    #![proptest_config(seeded(crash_cases()))]

    /// SPEC 15.10.7 "When a pin is written" and 15.10.10 (backlog 0.530 (b'), 0.941, 0.950, 0.951,
    /// 0.960, 0.990, 0.991, 0.992, 0.993, 0.994, 0.1005, 0.1010, 0.1017): the store as memory and disk, the page's read and the
    /// batch's of two projects, Q pinned from the start one time in two (with up to two of the page's reads of either, honest or not or waiting for a member (asked again offline), during the batch's
    /// ask-again await, that ask-again failing, and another read of P during the page's request), the
    /// key change followed, before the read or while the page's or the batch's request is out, an answer ahead
    /// of it then two epochs on (backlog 0.1018), any write failing or keeping nothing but the store without
    /// its caches, a crash after any step: neither the manifest pin nor the key epoch pin on disk
    /// lowers, the former never forks, no row of a pinned device is shown before its manifest's pin
    /// is on disk, nor of a read it refused, no row served below the key epoch pin its request was
    /// sent under is taken and that read is the server fault with no wait for a key change beside it,
    /// an honest answer at or above the pin its request was made under is never the server fault, on
    /// the page or the batch never a wait for a key change, and a signed one below it always is, as is
    /// one at or above it whose rows are refused and a manifest forged to a store holding a pin, the
    /// batch's record made again never put back over a wait or fault another read wrote or lifted
    /// during its await, a wait written then lifting no fault that stood on disk, a failed
    /// write changes nothing on disk and shows nothing it guards, an unchanged answer is taken only
    /// on the rows it would show, the page's own first, when they were checked at its manifest this
    /// session or recorded beside the pin, and no record on disk is above the pin.
    #[test]
    fn no_crash_schedule_lowers_the_pin_on_disk_or_shows_a_row_before_its_pin(steps in proptest::collection::vec(arb_crash_step(), 1..12), q_pinned in any::<bool>()) {
        crash_run(&steps, q_pinned)?;
    }
}

/// A read of P or Q during the batch's await in the drawn awaits: the ops of `meanwhile_op`, each one in six, and a refused list,
/// three in five at P's pin, which asked again offline lifts nothing (backlog 0.1017).
fn await_op(at: usize, pick: u8) -> Op {
    match pick % 6 {
        0 => Op::Honest(at),
        1 => Op::Fork(at),
        2 => Op::Ahead(at),
        3 => Op::Stale(at),
        4 => Op::Member(at),
        _ => Op::ListDropped(if at.is_multiple_of(2) { VERSIONS.len() - 1 } else { at }),
    }
}

/// The batch's await on its own (backlog 0.1018): P and Q pinned, the key change maybe followed then
/// P pinned again, P maybe waiting for a key change or a member, then the batch's read whose first
/// round's write fails, P's answer three times in four a rollback, with one to three reads of either
/// during the await, Q's one time in four, the ask-again or the write after it maybe failing.
fn arb_await_schedule() -> impl Strategy<Value = Vec<CrashStep>> {
    let p_first = prop_oneof![3 => (0..VERSIONS.len() - 1).prop_map(Op::Honest), 1 => arb_crash_op()];
    let meanwhile = proptest::collection::vec((proptest::bool::weighted(0.25), 0..VERSIONS.len(), any::<u8>()), 1..=3);
    (any::<bool>(), 0..3u8, p_first, meanwhile, proptest::bool::weighted(0.25), proptest::bool::weighted(0.2)).prop_map(|(key_change, waiting, p_first, meanwhile, again_fails, final_fails)| {
        let mut steps = vec![pinned()];
        steps.extend(key_change.then(followed_at_last));
        steps.extend(match waiting {
            1 => Some(page_step(Op::Ahead(1))),
            2 => Some(member_waiting()),
            _ => None,
        });
        let meanwhile = meanwhile.into_iter().map(|(on_q, at, pick)| (on_q, await_op(at, pick))).collect();
        steps.push(CrashStep { final_fails, ..lost(p_first, meanwhile, again_fails) });
        steps
    })
}

proptest! {
    #![proptest_config(seeded(crash_cases()))]

    /// SPEC 15.10.10 (backlog 0.1018), the crash schedules' properties over the batch's await, which
    /// the drawn schedules above reach too rarely: the batch's first-round fault, its write lost where
    /// none stood, kept beside whatever another read left, a wait written, swapped for the other kind,
    /// a key change followed or not, or cleared by a refused list lifting nothing, and its record
    /// never put back over a wait or fault another read wrote or lifted.
    #[test]
    fn no_await_schedule_drops_the_batchs_lost_fault_or_puts_its_record_back(steps in arb_await_schedule()) {
        crash_run(&steps, false)?;
    }
}
