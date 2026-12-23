//! SPEC §15.10.6 and §15.10.2 "The one exception" (backlog 0.231 (b), 0.232 (b)): a removal sets
//! aside junk, gap rows and rows below the previous `live`, and a reader opens a set-aside row only
//! through its carried entry.

use super::*;
use crate::crypto::{decrypt_bytes, encrypt, encrypt_bytes};
use crate::v2_manifest::{m_u, reported_carries, version_hash, Held, Served as Hash};
use crate::v2_sig;

const ROW_ID: Uuid = Uuid::from_u128(0xa);

fn expense_ids() -> [Field<'static>; 1] {
    [Field::Id(ROW_ID)]
}

fn sealed_at(epoch: u32, key: &[u8; 32], plaintext: &[u8]) -> EncryptedPair {
    let ids = expense_ids();
    seal_with(&Slot { name: "expense", ids: &ids, rev: Some(1) }, Under::Project { project: P, epoch, key }, plaintext, NONCE).unwrap()
}

fn expense_text() -> Vec<u8> {
    shared::pad_json(EXPENSE_JSON.into()).into_bytes()
}

fn stage_v2(keyring: &Keyring, pair: &EncryptedPair, ends: bool, k_m: &[u8; 32]) -> Result<Staged, Refused> {
    let ids = expense_ids();
    keyring.stage(Form::V2 { slot: &Slot { name: "expense", ids: &ids, rev: Some(1) }, sig: None }, pair, ends, keyring.pin(), k_m)
}

fn open_v2(key: &[u8; 32], epoch: u32, pair: &EncryptedPair) -> Option<Vec<u8>> {
    let ids = expense_ids();
    let pick = |at: u32| if at == epoch { Pick::Key(*key) } else { Pick::Unreadable };
    match open_slot(&Slot { name: "expense", ids: &ids, rev: Some(1) }, &Keys::Project { project: P, pick: &pick }, true, pair) {
        Ok(Opened::V2(plaintext)) => Some(plaintext),
        _ => None,
    }
}

fn resealed(staged: Result<Staged, Refused>) -> EncryptedPair {
    match staged {
        Ok(Staged::Resealed(pair, _)) => pair,
        other => panic!("{other:?}"),
    }
}

/// The self-heal history of §16 with the fill of 2 taken by the healer, which then removes at 5:
/// the device, its head at 5 and the whole chain with the removal's entry.
fn removal_at_5() -> (Keyring, Served, Page, Vec<crate::v2_roster::Signed>, Served, Served) {
    let (mut entries, head_1, head_3, head_4, healed) = self_heal_history();
    let roster = walked(&entries).unwrap();
    let mut healer = Keyring::first_sight(P, 1, k(1), &head_1, &none, &Evidence::Roster(&walked(&entries[..3]).unwrap()), &no_rows).unwrap();
    healer.follow(4, k(4), &head_4, &none, &Evidence::Roster(&roster), &no_rows).unwrap();
    healer.take_fill(2, k(2), &roster.rotation(2).unwrap().1.v_m).unwrap();
    let head_5 = next_head(P, Some((&healed, hash(&head_4))), k(4), 4, 5, 5, &|epoch| healer.key(epoch));
    let head_5_served = served(&head_5, &k(5));
    entries.push(rotation(&entries, crate::v2_roster::REMOVAL, &head_5_served, 5, hash(&head_4), removal_of_e));
    (healer, head_5_served, head_5, entries, head_3, head_4)
}

#[test]
fn a_removal_sets_aside_junk_gap_rows_and_rows_below_the_previous_live() {
    let (healer, _, head_5, ..) = removal_at_5();
    assert_eq!(head_5.keys, vec![Listed::Key(0, k(0)), Listed::Key(1, k(1)), Listed::Key(2, k(2)), Listed::Gap(3, 3), Listed::Key(4, k(4))]);
    let text = expense_text();
    for epoch in [1, 2, 4] {
        let pair = resealed(stage_v2(&healer, &sealed_at(epoch, &k(epoch), &text), false, &k(5)));
        assert_eq!(open_v2(&k(5), 5, &pair), Some(text.clone()), "the row at {epoch}, its fill's key at 2, resealed at 5 byte for byte");
    }
    assert_eq!(stage_v2(&healer, &sealed_at(3, &k(3), &text), false, &k(5)), Ok(Staged::Aside(Aside::Gap)), "an epoch its head at 5 marks as a gap");
    assert_eq!(head_5.lists_key(3), Some(false));
    assert_eq!(stage_v2(&healer, &sealed_at(4, &[0x0a; 32], &text), false, &k(5)), Ok(Staged::Aside(Aside::Junk)), "a pair that does not open under its epoch's key");
    let mut tag = sealed_at(4, &k(4), &text);
    tag.ct.replace_range(tag.ct.len() - 4.., "AAA=");
    assert_eq!(stage_v2(&healer, &tag, false, &k(5)), Ok(Staged::Aside(Aside::Junk)), "a tag that fails");
    let no_epoch = EncryptedPair { ct: format!("{V2_MARKER}AAA="), iv: tag.iv.clone() };
    assert_eq!(stage_v2(&healer, &no_epoch, false, &k(5)), Ok(Staged::Aside(Aside::Junk)));
    for epoch in [3, 4] {
        assert_eq!(stage_v2(&healer, &sealed_at(epoch, &k(epoch), &text), true, &k(5)), Ok(Staged::Ended), "the removed member's own membership row, ended unread, never set aside");
    }

    let mut below = at(1, k(1));
    below.follow(2, k(2), &served(&head(2, 2), &k(2)), &none, &Evidence::Listing, &no_rows).unwrap();
    assert_eq!(below.live(), 2);
    for epoch in [0, 1] {
        assert_eq!(stage_v2(&below, &sealed_at(epoch, &k(epoch), &text), false, &k(3)), Ok(Staged::Aside(Aside::BelowLive)), "a row at {epoch}, whose key the device holds");
    }
    assert_eq!(stage_v2(&below, &sealed_at(1, &k(1), &text), true, &k(3)), Ok(Staged::Ended));
    assert_eq!(open_v2(&k(3), 3, &resealed(stage_v2(&below, &sealed_at(2, &k(2), &text), false, &k(3)))), Some(text));
}

#[test]
fn a_removal_writes_kep_as_its_epoch_in_a_v1_row_and_sets_aside_one_whose_kep_fails() {
    let (healer, ..) = removal_at_5();
    let stage = |stored: Option<u32>, kep: bool, pair: &EncryptedPair| healer.stage(Form::V1 { stored, kep }, pair, false, 4, &k(5));
    let read = |staged: Result<Staged, Refused>| String::from_utf8(decrypt_bytes(&k(5), &resealed(staged)).unwrap()).unwrap();

    let with_kep_4 = with_kep(PARTICIPANT_JSON, 4).unwrap();
    assert_eq!(read(stage(Some(4), true, &encrypt(&k(4), &with_kep_4).unwrap())).trim_end(), r#"{"name":"Alice","eid":"00000000-0000-0000-0000-00000000000b","slot":"participant","kep":5}"#);
    assert_eq!(read(stage(None, true, &encrypt(&k(0), PARTICIPANT_JSON).unwrap())).trim_end(), r#"{"name":"Alice","eid":"00000000-0000-0000-0000-00000000000b","slot":"participant","kep":5}"#, "no stored epoch: f's key, kep inserted");
    assert_eq!(read(stage(Some(4), false, &encrypt(&k(4), r#""Alice""#).unwrap())), r#""Alice""#, "a claim label, byte for byte");
    let not_json = encrypt_bytes(&k(2), b"\xff\x00").unwrap();
    assert_eq!(decrypt_bytes(&k(5), &resealed(stage(Some(2), true, &not_json))).unwrap(), b"\xff\x00", "a payload that is no JSON object, byte for byte");

    let kep_3_at_4 = encrypt(&k(4), &with_kep(PARTICIPANT_JSON, 3).unwrap()).unwrap();
    assert_eq!(stage(Some(4), true, &kep_3_at_4), Ok(Staged::Aside(Aside::Junk)), "kep names another epoch: unreadable, as if its tag had failed");
    assert_eq!(stage(Some(4), true, &encrypt(&k(4), PARTICIPANT_JSON).unwrap()), Ok(Staged::Aside(Aside::Junk)), "no kep in a row with a stored epoch");
    assert_eq!(stage(Some(4), true, &encrypt(&k(3), &with_kep_4).unwrap()), Ok(Staged::Aside(Aside::Junk)));
    assert_eq!(stage(Some(3), true, &encrypt(&k(3), &with_kep(PARTICIPANT_JSON, 3).unwrap()).unwrap()), Ok(Staged::Aside(Aside::Gap)));
}

fn k_entry(s: u32) -> Option<[u8; 32]> {
    let mut key = [0x60; 32];
    key[..4].copy_from_slice(&s.to_be_bytes());
    Some(key)
}

fn hash_of(plaintext: &[u8]) -> [u8; 32] {
    let ids = expense_ids();
    version_hash(&m_u(P, &Slot { name: "expense", ids: &ids, rev: Some(1) }, plaintext))
}

/// The entry written at `written` and the entry a removal at `s` lists in its place, carried.
fn carried_at(written: u32, s: u32, plaintext: &[u8]) -> (Entry, Vec<Link>) {
    let stored = Entry::new(&k_entry(written).unwrap(), "expense", Some(ROW_ID.into()), Some(1), &hash_of(plaintext), 2).unwrap();
    (Entry::carried(&k_entry(s).unwrap(), &stored.bytes()).unwrap(), vec![Link { s: written, entry: stored.bytes() }])
}

fn row() -> Row<'static> {
    Row { slot: "expense", id: Some(ROW_ID.into()), rev: Some(1), fmt: 2 }
}

fn through<'a>(listed: &'a Entry, chain: &'a [Link], blob: &'a EncryptedPair) -> Through<'a> {
    Through { listed, s: 5, chain, owner: None, row: row(), stored: Stored { blob, sig: None } }
}

fn opener(epoch: u32, pair: &EncryptedPair) -> impl FnOnce(&[u8; 32]) -> Option<(Vec<u8>, [u8; 32])> + '_ {
    move |key| open_v2(key, epoch, pair).map(|plaintext| (plaintext.clone(), hash_of(&plaintext)))
}

/// A holder of K_3 that followed the self-heal at 4 and the removal at 5 step by step.
fn holder(entries: &[crate::v2_roster::Signed], head_3: &Served, head_4: &Served, head_5: &Served) -> Keyring {
    let mut holder = Keyring::first_sight(P, 3, k(3), head_3, &none, &Evidence::Roster(&walked(&entries[..5]).unwrap()), &no_rows).unwrap();
    holder.follow(4, k(4), head_4, &none, &Evidence::Roster(&walked(&entries[..6]).unwrap()), &no_rows).unwrap();
    holder.follow(5, k(5), head_5, &none, &Evidence::Roster(&walked(entries).unwrap()), &no_rows).unwrap();
    holder
}

#[test]
fn a_set_aside_row_opens_only_through_its_carried_entry_at_or_above_the_live_its_removal_moved_from() {
    let (healer, head_5, _, entries, head_3, head_4) = removal_at_5();
    let holder = holder(&entries, &head_3, &head_4, &head_5);
    assert_eq!((holder.live(), holder.live_at(3), holder.live_at(4), holder.live_at(5), holder.live_at(2)), (5, Some(0), Some(0), Some(5), None));
    let text = expense_text();
    let row_3 = sealed_at(3, &k(3), &text);
    let (listed, chain) = carried_at(3, 5, &text);
    let at_3 = through(&listed, &chain, &row_3);
    let open = |keyring: &Keyring, epoch: u32, pair: &EncryptedPair, through: &Through, live_at: &dyn Fn(u32) -> Option<u32>| keyring.open_set_aside(epoch, live_at, through, k_entry, opener(epoch, pair));
    let own = |h: u32| holder.live_at(h);

    let opened = open(&holder, 3, &row_3, &at_3, &own).unwrap();
    assert_eq!(opened, SetAside { plaintext: text.clone(), carried: Carried { served: Hash::Verified(hash_of(&text)), carries: vec![5], held: Held::Version } });
    let pick = |epoch: u32| holder.pick(epoch);
    let ids = expense_ids();
    assert_eq!(open_slot(&Slot { name: "expense", ids: &ids, rev: Some(1) }, &Keys::Project { project: P, pick: &pick }, true, &row_3), Err(crate::v2_pair::Refused::Epoch), "pick alone refuses it");
    assert_eq!(reported_carries(&opened.carried, 3, |c, epoch| holder.lists_key(c, epoch)), Vec::<u32>::new(), "set aside at a gap its head marks: honest");

    let mut flipped = chain.clone();
    flipped[0].entry[40] ^= 1;
    assert_eq!(open(&holder, 3, &row_3, &through(&listed, &flipped, &row_3), &own), None, "a link changed");
    assert_eq!(open(&holder, 3, &row_3, &through(&listed, &[], &row_3), &own), None, "no chain: an entry that is not carried");
    let plain = Entry::new(&k_entry(5).unwrap(), "expense", Some(ROW_ID.into()), Some(1), &hash_of(&text), 2).unwrap();
    assert_eq!(open(&holder, 3, &row_3, &through(&plain, &[], &row_3), &own), None, "a plain entry under s = 5");
    let other = shared::pad_json(EXPENSE_JSON.replace("Dinner", "Lunch")).into_bytes();
    assert_eq!(open(&holder, 3, &sealed_at(3, &k(3), &other), &at_3, &own), None, "another version under K_3, which the stored entry pins");
    assert_eq!(open(&holder, 3, &sealed_at(3, &[0x0a; 32], &text), &at_3, &own), None, "a row that does not open");
    let rev_2 = Through { row: Row { rev: Some(2), ..row() }, ..through(&listed, &chain, &row_3) };
    assert_eq!(open(&holder, 3, &row_3, &rev_2, &own), None, "another rev");

    let row_5 = sealed_at(5, &k(5), &text);
    let (listed_5, chain_5) = carried_at(4, 5, &text);
    assert_eq!(open(&holder, 5, &row_5, &through(&listed_5, &chain_5, &row_5), &own), None, "at or above live: no exception");
    assert_eq!(open(&holder, 6, &sealed_at(6, &k(6), &text), &at_3, &own), None, "above the pin");
    let roster = walked(&entries).unwrap();
    let mut remover = healer.clone();
    remover.follow(5, k(5), &head_5, &none, &Evidence::Roster(&roster), &no_rows).unwrap();
    assert_eq!((remover.pin(), remover.live(), remover.live_at(4), remover.key(3)), (5, 5, Some(0), None));
    assert_eq!(open(&remover, 3, &row_3, &at_3, &|h| remover.live_at(h)), None, "a device at 5 with both heads but without K_3 or a fill");

    let bound = |h: u32| roster.rotation(h).map(|(_, rotation, _)| rotation.live);
    let mut fresh = Keyring::first_sight(P, 5, k(5), &head_5, &none, &Evidence::Roster(&roster), &no_rows).unwrap();
    assert_eq!(open(&fresh, 3, &row_3, &at_3, &bound), None, "no key of 3, the lives bound");
    fresh.take_fill(3, k(3), &roster.rotation(3).unwrap().1.v_m).unwrap();
    assert_eq!(fresh.live_at(4), None);
    assert_eq!(open(&fresh, 3, &row_3, &at_3, &|h| fresh.live_at(h)), None, "a fill, but not the head before the removal");
    assert_eq!(open(&fresh, 3, &row_3, &at_3, &bound), Some(opened.clone()), "the counted rotation entries bind each head's live");

    let row_1 = sealed_at(1, &k(1), &text);
    let (listed_1, chain_1) = carried_at(1, 5, &text);
    let through_1 = through(&listed_1, &chain_1, &row_1);
    let lives = |known: &'static [(u32, u32)]| move |h: u32| known.iter().find(|(at, _)| *at == h).map(|(_, live)| *live);
    assert_eq!(open(&holder, 1, &row_1, &through_1, &lives(&[(3, 2), (4, 4), (5, 4)])), None, "the first removal it knows, at 4, moved from 2, above the row's 1");
    assert!(open(&holder, 1, &row_1, &through_1, &lives(&[(1, 0), (2, 2), (3, 2), (4, 4), (5, 4)])).is_some(), "the removal at 2 moved from 0");
    assert_eq!(open(&holder, 1, &row_1, &through_1, &lives(&[(2, 2), (3, 2), (4, 4), (5, 4)])), None, "the head before the removal at 2 unknown");
}

#[test]
fn a_reseal_keeps_the_version_hash_and_the_carried_chain_and_a_junk_one_leaves_the_kept_copy() {
    let (_, head_5, _, entries, head_3, head_4) = removal_at_5();
    let holder = holder(&entries, &head_3, &head_4, &head_5);
    let text = expense_text();
    let kept = sealed_at(3, &k(3), &text);
    let (listed, chain) = carried_at(3, 5, &text);
    let at_3 = through(&listed, &chain, &kept);
    let own = |h: u32| holder.live_at(h);
    let opened = holder.open_set_aside(3, own, &at_3, k_entry, opener(3, &kept)).unwrap();

    let ids = expense_ids();
    let slot = Slot { name: "expense", ids: &ids, rev: Some(1) };
    let reseal = seal_slot(&slot, Under::Project { project: P, epoch: 5, key: &k(5) }, &opened.plaintext).unwrap();
    let pick = |epoch: u32| holder.pick(epoch);
    let Ok(Opened::V2(read)) = open_slot(&slot, &Keys::Project { project: P, pick: &pick }, true, &reseal) else { panic!("the reseal opens at 5") };
    assert_eq!(check_carried(&listed, 5, &chain, k_entry, None, &row(), &hash_of(&read), &Stored { blob: &reseal, sig: None }), Ok(opened.carried.clone()), "same M, the same carried chain");

    let junk = seal_slot(&slot, Under::Project { project: P, epoch: 5, key: &k(5) }, b"{}").unwrap();
    let Ok(Opened::V2(read)) = open_slot(&slot, &Keys::Project { project: P, pick: &pick }, true, &junk) else { panic!("a junk reseal opens at 5") };
    assert_eq!(check_carried(&listed, 5, &chain, k_entry, None, &row(), &hash_of(&read), &Stored { blob: &junk, sig: None }), Err(crate::v2_manifest::Refused::Unreadable), "the server or the resealer");
    assert_eq!(holder.open_set_aside(3, own, &at_3, k_entry, opener(3, &kept)), Some(opened), "the kept copy still opens");
}

#[test]
fn a_set_aside_v1_row_opens_at_its_stored_epoch_after_the_kep_check() {
    let (_, head_5, _, entries, head_3, head_4) = removal_at_5();
    let holder = holder(&entries, &head_3, &head_4, &head_5);
    let text = with_kep(PARTICIPANT_JSON, 3).unwrap();
    let pair = encrypt(&k(3), &text).unwrap();
    let v1 =|pair: &EncryptedPair| {
        let pair = pair.clone();
        move |key: &[u8; 32]| {
            let plaintext = decrypt_bytes(key, &pair).ok()?;
            check_kep(std::str::from_utf8(&plaintext).ok()?, 3, true, true).ok()?;
            Some((plaintext.clone(), hash_of(&plaintext)))
        }
    };
    let stored = Entry::new(&k_entry(3).unwrap(), "expense", Some(ROW_ID.into()), Some(1), &hash_of(text.as_bytes()), 1).unwrap();
    let listed_v1 = Entry::carried(&k_entry(5).unwrap(), &stored.bytes()).unwrap();
    let chain_v1 = [Link { s: 3, entry: stored.bytes() }];
    let through_v1 = Through { listed: &listed_v1, s: 5, chain: &chain_v1, owner: None, row: Row { fmt: 1, ..row() }, stored: Stored { blob: &pair, sig: None } };
    assert_eq!(holder.open_set_aside(3, |h| holder.live_at(h), &through_v1, k_entry, v1(&pair)).map(|opened| opened.plaintext), Some(text.into_bytes()));
    let kep_4 = encrypt(&k(3), &with_kep(PARTICIPANT_JSON, 4).unwrap()).unwrap();
    assert_eq!(holder.open_set_aside(3, |h| holder.live_at(h), &through_v1, k_entry, v1(&kep_4)), None);
}

/// SPEC §15.10.2: the first removal above a row is at or below the device's `live`, so no head
/// above it, whatever `live_at` claims, binds the row's exception.
#[test]
fn the_removal_binding_a_set_aside_row_is_sought_only_up_to_live() {
    let (_, head_5, head_5_page, mut entries, head_3, head_4) = removal_at_5();
    let mut holder = holder(&entries, &head_3, &head_4, &head_5);
    let head_6 = next_head(P, Some((&head_5_page, hash(&head_5))), k(5), 5, 6, 5, &|epoch| holder.key(epoch));
    let head_6_served = served(&head_6, &k(6));
    entries.push(rotation(&entries, SWITCH, &head_6_served, 6, hash(&head_5), |_| {}));
    holder.follow(6, k(6), &head_6_served, &none, &Evidence::Roster(&walked(&entries).unwrap()), &no_rows).unwrap();
    assert_eq!((holder.pin(), holder.live()), (6, 5));
    let text = expense_text();
    let (listed, chain) = carried_at(3, 5, &text);
    let row_3 = sealed_at(3, &k(3), &text);
    let open = |live_at: &dyn Fn(u32) -> Option<u32>| holder.open_set_aside(3, live_at, &through(&listed, &chain, &row_3), k_entry, opener(3, &row_3));
    assert!(open(&|h| holder.live_at(h)).is_some());
    assert_eq!(open(&|h| [(5, 3), (6, 6)].into_iter().find(|(at, _)| *at == h).map(|(_, live)| live)), None, "a removal at 6 above live 5");
}

#[test]
fn a_row_above_the_pin_is_junk_when_the_served_key_epoch_is_the_pin() {
    let (healer, ..) = removal_at_5();
    let ids = expense_ids();
    let slot = Slot { name: "expense", ids: &ids, rev: Some(1) };
    let above = sealed_at(6, &k(6), &expense_text());
    let v2 = |key_epoch: u32| healer.stage(Form::V2 { slot: &slot, sig: None }, &above, false, key_epoch, &k(5));
    assert_eq!(v2(4), Ok(Staged::Aside(Aside::Junk)), "a server fault (§15.10.7), which never stalls the removal");
    assert_eq!(v2(5), Ok(Staged::Follow(6)), "the project's key moved: the device follows first");
    assert_eq!(v2(3), Err(Refused::Rewind));
    let v1 = encrypt(&k(4), &with_kep(PARTICIPANT_JSON, 4).unwrap()).unwrap();
    assert_eq!(healer.stage(Form::V1 { stored: Some(6), kep: true }, &v1, false, 4, &k(5)), Ok(Staged::Aside(Aside::Junk)));
    assert_eq!(healer.stage(Form::V1 { stored: Some(6), kep: true }, &v1, false, 6, &k(5)), Ok(Staged::Follow(6)));
}

#[test]
fn a_v1_row_naming_kep_in_a_slot_without_it_is_set_aside() {
    let (healer, ..) = removal_at_5();
    let stage = |pair: &EncryptedPair| healer.stage(Form::V1 { stored: Some(4), kep: false }, pair, false, 4, &k(5));
    assert_eq!(stage(&encrypt(&k(4), &with_kep(PARTICIPANT_JSON, 4).unwrap()).unwrap()), Ok(Staged::Aside(Aside::Junk)), "every reader refuses it at 5");
    assert_eq!(stage(&encrypt(&k(4), r#"{"a":{"kep":4}}"#).unwrap()).map(|staged| matches!(staged, Staged::Resealed(..))), Ok(true), "a nested kep is no top-level key");
    let plain = resealed(stage(&encrypt(&k(4), PARTICIPANT_JSON).unwrap()));
    assert_eq!(decrypt_bytes(&k(5), &plain).unwrap(), PARTICIPANT_JSON.as_bytes(), "without kep, byte for byte");
}

fn sig_pair(epoch: u32, key: &[u8; 32], id: Uuid) -> EncryptedPair {
    let ids = [Field::Bytes(b"expense"), Field::Id(id)];
    seal_with(&Slot { name: "sig", ids: &ids, rev: Some(1) }, Under::Project { project: P, epoch, key }, b"sig_plain", NONCE).unwrap()
}

/// SPEC §15.4.1: a v2 blob without its `sig` pair is unreadable, so a removal reseals the two
/// together or sets both aside.
#[test]
fn a_blob_and_its_sig_pair_are_resealed_or_set_aside_together() {
    let (healer, ..) = removal_at_5();
    let text = expense_text();
    let ids = expense_ids();
    let slot = Slot { name: "expense", ids: &ids, rev: Some(1) };
    let stage = |blob: &EncryptedPair, sig: &EncryptedPair| healer.stage(Form::V2 { slot: &slot, sig: Some(sig) }, blob, false, 4, &k(5));

    let Ok(Staged::Resealed(blob, Some(sig))) = stage(&sealed_at(4, &k(4), &text), &sig_pair(4, &k(4), ROW_ID)) else { panic!("both open at 4") };
    assert_eq!(open_v2(&k(5), 5, &blob), Some(text.clone()));
    let sig_ids = [Field::Bytes(b"expense"), Field::Id(ROW_ID)];
    let pick = |epoch: u32| if epoch == 5 { Pick::Key(k(5)) } else { Pick::Unreadable };
    assert_eq!(open_slot(&Slot { name: "sig", ids: &sig_ids, rev: Some(1) }, &Keys::Project { project: P, pick: &pick }, true, &sig), Ok(Opened::V2(b"sig_plain".to_vec())), "the sig pair resealed at 5 byte for byte");

    let junk = Ok(Staged::Aside(Aside::Junk));
    assert_eq!(stage(&sealed_at(4, &k(4), &text), &sig_pair(4, &[0x0a; 32], ROW_ID)), junk, "a sig pair that does not open");
    assert_eq!(stage(&sealed_at(4, &[0x0a; 32], &text), &sig_pair(4, &k(4), ROW_ID)), junk, "a blob that does not open");
    assert_eq!(stage(&sealed_at(4, &k(4), &text), &sig_pair(4, &k(4), Uuid::from_u128(0xc))), junk, "another blob's sig pair");
    assert_eq!(stage(&sealed_at(4, &k(4), &text), &sig_pair(2, &k(2), ROW_ID)), junk, "a sig pair at another epoch, though it opens");
    assert_eq!(stage(&sealed_at(3, &k(3), &text), &sig_pair(3, &k(3), ROW_ID)), Ok(Staged::Aside(Aside::Gap)));
    assert_eq!(stage(&sealed_at(4, &k(4), &text), &sig_pair(3, &k(3), ROW_ID)), junk, "a sig pair at a gap, its blob opening");
}

/// SPEC §15.10.2 "The one exception" with §15.8.2 "A sealed entry" (backlog 0.331 (d), 0.345): a
/// first manifest at 5 whose writer lacks K_3 seals the set-aside row; a holder of K_3 opens it
/// through that entry, or through a later rebuild's carry of it, against the blob and `sig` pair as
/// stored.
#[test]
fn a_set_aside_row_opens_through_the_sealed_entry_of_a_first_manifest() {
    let (_, head_5, _, entries, head_3, head_4) = removal_at_5();
    let holder = holder(&entries, &head_3, &head_4, &head_5);
    let text = expense_text();
    let (row_3, sig_3) = (sealed_at(3, &k(3), &text), sig_pair(3, &k(3), ROW_ID));
    let stored = Stored { blob: &row_3, sig: Some(&sig_3) };
    let sealed = Entry::sealed(&k_entry(5).unwrap(), "expense", Some(ROW_ID.into()), Some(1), &stored, 2).unwrap();
    let open = |listed: &Entry, s: u32, chain: &[Link], stored: Stored| holder.open_set_aside(3, |h| holder.live_at(h), &Through { listed, s, chain, owner: None, row: row(), stored }, k_entry, opener(3, stored.blob));
    let opened = |carries: Vec<u32>| Some(SetAside { plaintext: text.clone(), carried: Carried { served: Hash::Verified(hash_of(&text)), carries, held: Held::Sealed } });

    assert_eq!(open(&sealed, 5, &[], stored), opened(vec![]));
    let carried = Entry::carried(&k_entry(6).unwrap(), &sealed.bytes()).unwrap();
    assert_eq!(open(&carried, 6, &[Link { s: 5, entry: sealed.bytes() }], stored), opened(vec![6]), "a rebuild at 6 carried it");

    let other = sealed_at(3, &k(3), &shared::pad_json(EXPENSE_JSON.replace("Dinner", "Lunch")).into_bytes());
    assert_eq!(open(&sealed, 5, &[], Stored { blob: &other, sig: Some(&sig_3) }), None, "another version under K_3, which the stored bytes pin");
    let resigned = sig_pair(3, &k(3), Uuid::from_u128(0xc));
    assert_eq!(open(&sealed, 5, &[], Stored { blob: &row_3, sig: Some(&resigned) }), None, "another sig pair after the seal");
    assert_eq!(open(&sealed, 5, &[], Stored { blob: &row_3, sig: None }), None, "the sig pair stripped");
    assert_eq!(open(&sealed, 6, &[], stored), None, "under another s");
}

/// SPEC §15.10.6 and §15.4.1 (backlog 0.316 (a)): the removal reseals on AEAD tags alone, so a
/// garbage signature reaches m, where the reader refuses it.
#[test]
fn a_garbage_signature_resealed_by_a_removal_is_refused_by_the_reader_at_m() {
    let (healer, _, _, entries, ..) = removal_at_5();
    let roster = walked(&entries).unwrap();
    let text = expense_text();
    let ids = expense_ids();
    let slot = Slot { name: "expense", ids: &ids, rev: Some(1) };
    let blob = v2_sig::Blob { project: P, slot: "expense", ids: &ids, rev: Some(1), payload: &text };
    let unsigned = v2_sig::SigPlain { kind: v2_sig::Kind::Row, author: account_ref(ACCOUNT_C), signer: [0; 32], seq: 1, parent: [0; 32], roster_head: walked(&entries[..entries.len() - 1]).unwrap().head().unwrap().1, ext: vec![], signature: vec![] };
    let honest = v2_sig::sign(&blob, unsigned, &device()).unwrap();
    let mut garbage = honest.clone();
    garbage.signature[0] ^= 1;
    let pick = |epoch: u32| if epoch == 5 { Pick::Key(k(5)) } else { Pick::Unreadable };
    let read_at_5 = |plain: &v2_sig::SigPlain| {
        let sig = v2_sig::seal(&blob, 4, &k(4), plain).unwrap();
        let Ok(Staged::Resealed(resealed, Some(sig))) = healer.stage(Form::V2 { slot: &slot, sig: Some(&sig) }, &sealed_at(4, &k(4), &text), false, 4, &k(5)) else { panic!("both open at 4") };
        assert_eq!(open_v2(&k(5), 5, &resealed), Some(text.clone()));
        v2_sig::open(&blob, &Keys::Project { project: P, pick: &pick }, &sig, &roster, None, None).map(|checked| checked.standing)
    };
    assert_eq!(read_at_5(&honest), Ok(v2_sig::Standing::Verified));
    assert_eq!(read_at_5(&garbage), Err(v2_sig::Refused::Signature));
}
