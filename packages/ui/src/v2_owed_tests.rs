use super::*;
use crate::v2_pair::{open_slot, Keys, Opened, Pick};
use crate::v2_roster::tests::{
    by_link, carol_member, chain, device, device_signer, joiner, next, pik, prev, second_device, signed, switch, vouch_for, walked, ACCOUNT_C, ACCOUNT_E, ACCOUNT_F,
    HEAD_2, PROJECT_1,
};
use crate::v2_roster::{box_key, confirmation_tag, roster_hash, Body, Member, Rotation, Signed, MEMBER};
use crate::v2_sig::tests::{addr_of, addressed, f_key, f_removed, padded, FORMED, K_3};
use crate::v2_sig::{close, membership_writer, open};
use shared::composite_sig::SigningKey;

const K_4: [u8; 32] = [0x24; 32];
const PROJECT_2: Uuid = Uuid::from_u128(0x2);
const EPOCH: crate::v2_pair::Refused = crate::v2_pair::Refused::Epoch;

fn closer_at(closing_prev: [u8; 32], key: &SigningKey) -> Closer<'_> {
    Closer { project: PROJECT_1, author: account_ref(ACCOUNT_C), seq: 1, closing_prev, key, epoch: 3, k_m: &K_3 }
}

fn closer<'a>(entries: &[Signed], key: &'a SigningKey) -> Closer<'a> {
    closer_at(prev(&entries[..7]), key)
}

fn f_row(slot: &str, stored_rev: u64) -> ListedRow<'_> {
    ListedRow { slot, addr: addr_of(ACCOUNT_F), account: ACCOUNT_F, stored_rev }
}

fn owed_by(closer: &Closer, slot: &str, stored_rev: u64) -> Owed {
    owe(closer, &f_row(slot, stored_rev), Some(ACCOUNT_F)).unwrap()
}

fn owed(entries: &[Signed], slot: &str, stored_rev: u64) -> Owed {
    owed_by(&closer(entries, &device()), slot, stored_rev)
}

/// Opens a carried pair at `epoch` alone, checks its payload is the tombstone, then reads its `sig`
/// pair against `roster` as a reader does.
fn read(slot: &str, rev: u64, (pair, sig): (&EncryptedPair, &EncryptedPair), epoch: u32, key: [u8; 32], roster: &Roster) -> Result<SigPlain, Refused> {
    let f_addr = addr_of(ACCOUNT_F);
    let ids = addressed(&f_addr, ACCOUNT_F);
    let pick = move |at: u32| if at == epoch { Pick::Key(key) } else { Pick::Unreadable };
    let keys = Keys::Project { project: PROJECT_1, pick: &pick };
    let Opened::V2(payload) = open_slot(&Slot { name: slot, ids: &ids, rev: Some(rev) }, &keys, true, pair).map_err(Refused::Pair)? else {
        return Err(Refused::Slot);
    };
    assert_eq!(payload, padded(TOMBSTONE_JSON));
    let blob = Blob { project: PROJECT_1, slot, ids: &ids, rev: Some(rev), payload: &payload };
    let checked = open(&blob, &keys, sig, roster, None, None)?;
    membership_writer(&blob, &checked.plain, true, roster, FORMED)?;
    Ok(checked.plain)
}

fn write(project: Uuid, account: Uuid, listed: bool) -> Write<'static> {
    Write { project, account, epoch: 4, key: &K_4, listed }
}

fn c_left(roster: &Roster) -> Roster {
    let mut after = roster.clone();
    let leave = signed(&after.leave_entry(&account_ref(ACCOUNT_C)).unwrap(), &pik(), vec![]);
    after.append(&leave).unwrap();
    after
}

fn c_rejoined(roster: &Roster) -> Roster {
    let mut after = c_left(roster);
    let c = account_ref(ACCOUNT_C);
    let index = after.next_index(&c).unwrap();
    let (x25519, kem) = box_key(&[0x0c; 32], PROJECT_1, index);
    let back = Member { role: MEMBER, index, x25519, kem, ..carol_member() };
    after.append(&by_link(&after, back, &pik())).unwrap();
    assert!(after.live(&c));
    after
}

fn switched_to_4(roster: &Roster) -> Roster {
    let mut after = roster.clone();
    let rotation = Rotation { n: 3, m: 4, head_n: HEAD_2, live: 3, ..switch(device_signer()) };
    let mut entry = signed(&next(&after, Body::Rotation(rotation)), &device(), vec![]);
    entry.t = confirmation_tag(&K_4, &entry.e, &entry.sig).to_vec();
    after.append(&entry).unwrap();
    after
}

/// The chain to s = 5, f's member entry at 6, f's `leave` at 7, then c's switch to 3 at 8 listing
/// f's leave-ended instance as its closer.
fn f_left_then_switched() -> (Vec<Signed>, Roster) {
    let mut out = chain()[..6].to_vec();
    let mut roster = walked(&out).unwrap();
    let mut push = |roster: &mut Roster, entry: Signed| {
        roster.append(&entry).unwrap();
        out.push(entry);
    };
    let used = vouch_for(account_ref(ACCOUNT_F), MEMBER, &roster, &device());
    let joined = signed(&next(&roster, Body::Member(joiner(MEMBER, used))), &f_key(), vec![]);
    let instance = roster_hash(&joined.e, &joined.sig, &joined.t);
    push(&mut roster, joined);
    let left = signed(&next(&roster, Body::Leave { member: account_ref(ACCOUNT_F), instance }), &f_key(), vec![]);
    push(&mut roster, left);
    let closing = Rotation { n: 2, m: 3, head_n: HEAD_2, instances: vec![instance], ..switch(device_signer()) };
    let mut closing = signed(&next(&roster, Body::Rotation(closing)), &device(), vec![]);
    closing.t = confirmation_tag(&K_3, &closing.e, &closing.sig).to_vec();
    push(&mut roster, closing);
    (out, roster)
}

#[test]
fn an_owed_tombstone_is_signed_once_and_resealed_at_each_carrying_writes_epoch() {
    let (entries, roster) = f_removed(false);
    let owed = owed(&entries, "claim-label", 4);
    assert_eq!((owed.project, owed.closing_epoch), (PROJECT_1, 3));
    let at_3 = carry(&owed, PROJECT_1, 3, &K_3).unwrap();
    let at_4 = carry(&owed, PROJECT_1, 4, &K_4).unwrap();
    let signed_at_3 = read("claim-label", 5, (&at_3.0, &at_3.1), 3, K_3, &roster).unwrap();
    let signed_at_4 = read("claim-label", 5, (&at_4.0, &at_4.1), 4, K_4, &roster).unwrap();
    assert_eq!(signed_at_3, signed_at_4, "M leaves the epoch out: nothing is signed again");
    assert_eq!(signed_at_4.roster_head, prev(&entries[..7]));
    assert_eq!(read("claim-label", 5, (&at_4.0, &at_4.1), 3, K_3, &roster).err(), Some(Refused::Pair(EPOCH)), "sealed at the carrying write's epoch, not K_m's");
    assert_eq!(carry(&owed, PROJECT_1, 2, &[0x22; 32]).err(), Some(Refused::Pair(EPOCH)), "never below the closing m");
    assert_eq!(carry(&owed, PROJECT_2, 4, &K_4).err(), Some(Refused::Project));

    let closed = close(&closer(&entries, &device()), &f_row("claim-label", 4), Some(ACCOUNT_F)).unwrap();
    assert!(read("claim-label", 5, (&closed.0, &closed.1), 3, K_3, &roster).is_ok(), "a commit that writes listed rows carries them at m");

    let key = device();
    let by = closer(&entries, &key);
    assert_eq!(owe(&by, &f_row("claim-label", 4), Some(ACCOUNT_E)).err(), Some(Refused::Address));
    assert_eq!(owe(&by, &f_row("expense", 4), None).err(), Some(Refused::Slot));
    assert_eq!(owe(&by, &f_row("claim-label", i64::MAX as u64), None).err(), Some(Refused::Slot));
}

#[test]
fn a_listed_write_carries_them_only_from_the_closers_account_while_its_instance_runs() {
    let (entries, roster) = f_removed(false);
    let mut set = OwedSet::default();
    set.add(owed(&entries, "claim-label", 4), &roster);

    assert_eq!(set.carried(&write(PROJECT_1, ACCOUNT_C, false), &roster), Ok(vec![]), "a write of no listed row carries none");
    assert_eq!(set.carried(&write(PROJECT_2, ACCOUNT_C, true), &roster), Ok(vec![]), "nor a write of another project");
    assert_eq!(set.carried(&write(PROJECT_1, ACCOUNT_E, true), &roster), Ok(vec![]), "nor another account's session on this device");
    let carried = set.carried(&write(PROJECT_1, ACCOUNT_C, true), &roster).unwrap();
    assert_eq!(carried.len(), 1);
    let one = &carried[0];
    assert_eq!((one.slot.as_str(), one.addr, one.account, one.rev), ("claim-label", addr_of(ACCOUNT_F), ACCOUNT_F, 5));
    assert!(read("claim-label", 5, (&one.pair, &one.sig), 4, K_4, &roster).is_ok());

    for unknown in [walked(&entries[..6]).unwrap(), walked(&entries[..7]).unwrap()] {
        assert_eq!(set.owed(PROJECT_1)[0].runs(&unknown), None, "the closing entry is not verified");
        assert_eq!(set.carried(&write(PROJECT_1, ACCOUNT_C, true), &unknown), Ok(vec![]), "not resealed then");
        set.ended(PROJECT_1, &unknown);
        assert_eq!(set.owed(PROJECT_1).len(), 1, "nor dropped");
    }

    let after = c_left(&roster);
    assert_eq!(set.owed(PROJECT_1)[0].runs(&roster), Some(true));
    assert_eq!(set.owed(PROJECT_1)[0].runs(&after), Some(false));
    assert_eq!(set.carried(&write(PROJECT_1, ACCOUNT_C, true), &after), Ok(vec![]), "the closer's own end ends its resealing");
    set.ended(PROJECT_1, &roster);
    assert_eq!(set.owed(PROJECT_1).len(), 1);
    set.ended(PROJECT_1, &after);
    assert_eq!(set.owed(PROJECT_1), &[] as &[Owed]);
}

#[test]
fn the_closers_re_join_as_a_new_instance_stops_the_carry() {
    let (entries, roster) = f_removed(false);
    let mut set = OwedSet::default();
    set.add(owed(&entries, "claim-label", 4), &roster);
    let rejoined = c_rejoined(&roster);
    assert_eq!(set.owed(PROJECT_1)[0].runs(&rejoined), Some(false));
    assert_eq!(set.carried(&write(PROJECT_1, ACCOUNT_C, true), &rejoined), Ok(vec![]));
}

#[test]
fn a_tombstone_runs_only_from_the_entry_latest_ender_names() {
    let (entries, roster) = f_removed(false);
    let other = second_device();
    let by_other_signer = owed_by(&Closer { key: &other, ..closer(&entries, &device()) }, "claim-label", 4);
    assert_eq!(by_other_signer.runs(&roster), Some(false), "not signed by the removal's signer");
    let key = device();
    let before_the_join = owed_by(&closer_at(prev(&entries[..6]), &key), "claim-label", 4);
    assert_eq!(before_the_join.runs(&roster), Some(false), "the entry after that prev is f's join, which ends nothing");
}

#[test]
fn a_leave_ended_instance_closed_by_a_switch_is_carried() {
    let (entries, roster) = f_left_then_switched();
    let key = device();
    let owed = owed_by(&closer_at(prev(&entries[..8]), &key), "claim-label", 2);
    assert_eq!(owed.runs(&roster), Some(true));
    let mut set = OwedSet::default();
    set.add(owed, &roster);
    let carried = set.carried(&Write { project: PROJECT_1, account: ACCOUNT_C, epoch: 3, key: &K_3, listed: true }, &roster).unwrap();
    assert_eq!(carried.len(), 1);
    assert!(read("claim-label", 3, (&carried[0].pair, &carried[0].sig), 3, K_3, &roster).is_ok());
}

#[test]
fn after_an_intervening_rotation_they_are_carried_at_the_new_epoch() {
    let (entries, roster) = f_removed(false);
    let switched = switched_to_4(&roster);
    let mut set = OwedSet::default();
    set.add(owed(&entries, "claim-label", 4), &switched);
    assert_eq!(set.owed(PROJECT_1)[0].runs(&switched), Some(true), "a later key change closes nothing of f's");
    let carried = set.carried(&write(PROJECT_1, ACCOUNT_C, true), &switched).unwrap();
    assert_eq!(carried.len(), 1);
    assert!(read("claim-label", 5, (&carried[0].pair, &carried[0].sig), 4, K_4, &switched).is_ok());
}

#[test]
fn an_owed_tombstone_leaves_when_it_lands_the_server_rightly_drops_it_or_its_row_moves() {
    let (entries, roster) = f_removed(false);
    let (_, back) = f_removed(true);
    let (label, copy, badge) = (owed(&entries, "claim-label", 4), owed(&entries, "payment-copy", 2), owed(&entries, "badge-copy", 7));
    let key = device();
    let elsewhere = owed_by(&Closer { project: PROJECT_2, ..closer(&entries, &key) }, "claim-label", 4);
    let mut set = OwedSet::default();
    for one in [&label, &copy, &badge, &elsewhere] {
        set.add(one.clone(), &roster);
    }

    set.landed(PROJECT_1, ACCOUNT_E, &[label.row()]);
    assert_eq!(set.owed(PROJECT_1).len(), 3, "another account's answer drops nothing of c's");
    set.landed(PROJECT_1, ACCOUNT_C, &[f_row("claim-label", 3)]);
    assert_eq!(set.owed(PROJECT_1).len(), 3, "another version of the row is no answer to this one");
    set.landed(PROJECT_1, ACCOUNT_C, &[label.row()]);
    assert_eq!(set.owed(PROJECT_1), &[copy.clone(), badge.clone()]);
    assert_eq!(set.owed(PROJECT_2), std::slice::from_ref(&elsewhere), "another project's set is its own");

    assert_eq!(set.dropped(PROJECT_1, ACCOUNT_C, &[copy.row()], &roster), Err(Refused::Dropped), "f holds no live instance: no re-join wrote it again");
    assert_eq!(set.owed(PROJECT_1), &[copy.clone(), badge.clone()], "kept owed");
    assert_eq!(set.dropped(PROJECT_1, ACCOUNT_E, &[copy.row()], &back), Ok(()));
    assert_eq!(set.owed(PROJECT_1).len(), 2, "another account's answer drops nothing of c's");
    assert_eq!(set.dropped(PROJECT_1, ACCOUNT_C, &[copy.row()], &back), Ok(()));
    assert_eq!(set.owed(PROJECT_1), std::slice::from_ref(&badge), "f re-joined and wrote it again");

    set.add(copy.clone(), &roster);
    set.listed(PROJECT_1, Listing::Part(&[f_row("badge-copy", 7)]));
    assert_eq!(set.owed(PROJECT_1).len(), 2, "a partial listing says nothing of the rows it leaves out");
    set.listed(PROJECT_1, Listing::Full(&[f_row("badge-copy", 7)]));
    assert_eq!(set.owed(PROJECT_1), std::slice::from_ref(&badge), "the full listing lists the payment copy live no more");
    set.listed(PROJECT_1, Listing::Part(&[f_row("badge-copy", 8)]));
    assert_eq!(set.owed(PROJECT_1), &[] as &[Owed], "the badge copy's stored rev moved");

    set.forget(PROJECT_2);
    assert_eq!(set, OwedSet::default(), "a project that leaves the device takes its set");
}

#[test]
fn the_later_tombstone_over_a_row_stays_whatever_the_order_it_is_added_in() {
    let (entries, roster) = f_removed(false);
    let key = device();
    let (lower, higher) = (owed(&entries, "claim-label", 4), owed(&entries, "claim-label", 6));
    let (earlier, later) = (owed_by(&closer_at(prev(&entries[..6]), &key), "claim-label", 4), lower.clone());
    for (first, second, kept) in [(&lower, &higher, &higher), (&higher, &lower, &higher), (&earlier, &later, &later), (&later, &earlier, &later)] {
        let mut set = OwedSet::default();
        set.add(first.clone(), &roster);
        set.add(second.clone(), &roster);
        assert_eq!(set.owed(PROJECT_1), std::slice::from_ref(kept));
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_owed_set_is_changed_in_one_step_survives_a_restart_sealed_and_is_left_alone_while_locked() {
    use crate::common::store_seal::{self, StoreKey};
    let (entries, roster) = f_removed(false);
    let (label, copy) = (owed(&entries, "claim-label", 4), owed(&entries, "payment-copy", 2));
    crate::common::test_fixtures::with_data_dir("v2_owed", |_| {
        assert_eq!(OwedSet::change(|set| set.add(label.clone(), &roster)), Some(()));
        assert_eq!(OwedSet::change(|set| set.add(copy.clone(), &roster)), Some(()));
        let both = OwedSet::load();
        assert_eq!(both.owed(PROJECT_1), &[label.clone(), copy.clone()], "each step read what the one before wrote");

        let run = std::panic::catch_unwind(|| {
            store_seal::install(std::sync::Arc::new(|_| StoreKey::Ready { key: [7; 32], created: true }));
            assert_eq!(OwedSet::change(|_| ()), Some(()));
            let sealed = std::fs::read(persist::file_for(KEY)).unwrap();
            assert!(store_seal::is_sealed(&sealed), "sealed under the store key like every store");
            assert_eq!(store_seal::open(&[7; 32], KEY, &sealed).map(|json| serde_json::from_slice::<OwedSet>(&json).unwrap()), Some(both.clone()));

            store_seal::install(std::sync::Arc::new(|_| StoreKey::Locked));
            assert_eq!(OwedSet::load(), OwedSet::default(), "nothing read while locked");
            assert_eq!(OwedSet::change(|set| set.forget(PROJECT_1)), None, "nor written");
            assert_eq!(std::fs::read(persist::file_for(KEY)).unwrap(), sealed);

            store_seal::install(std::sync::Arc::new(|_| StoreKey::Ready { key: [7; 32], created: false }));
            assert_eq!(OwedSet::load(), both, "read again once the store opens");
        });
        store_seal::uninstall();
        run.unwrap();
    });
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn erase_device_takes_the_owed_set() {
    let (entries, roster) = f_removed(false);
    let label = owed(&entries, "claim-label", 4);
    let left = crate::common::test_fixtures::with_data_dir("v2_owed_erase", |_| {
        OwedSet::change(|set| set.add(label, &roster)).unwrap();
        crate::auth::erase_device::erase_device_stores();
        OwedSet::load()
    });
    assert_eq!(left, OwedSet::default());
}
