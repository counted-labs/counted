//! SPEC §15.8.2 "A row it cannot open is carried" (backlog 0.223 (b), 0.229 (b)): the reader's
//! carried-chain check and its report, over the vectors of §16 "A carried entry", and a bridge that
//! lacks a listed row's key; the property test of §15.10.10.

use super::*;
use crate::v2_keyring::{Listed, Page};
use crate::v2_claims::{k_entry, manifest_secret, Claims};
use proptest::prelude::*;

const PROJECT: Uuid = Uuid::from_u128(1);
const KEY_2: [u8; 32] = [0x09; 32];
const ENTRY_PROJECT: &str = "0000000770726f6a65637400000008000000000000000100000020033d8c1e912399f8660c3effac78a682848a023504ec5866b622476258723aab000000020002";
const CARRIED_PROJECT: &str = "0000000770726f6a656374000000080000000000000001000000200d772b3176e0328c7dac622e7e0e1c92a538c199a5f79e4d3c915d963f3367cf000000020002";
const CARRIED_AGAIN: &str = "0000000770726f6a6563740000000800000000000000010000002070a0f23c32e5bc2e4ea38821931df9004cf54bbbf5dbde4d67db537ad9c38777000000020002";
const PROJECT_HASH: [u8; 32] = [0xa1; 32];
const PROJECT_ROW: Row = Row { slot: "project", id: None, rev: Some(1), fmt: 2 };
const BLANK: EncryptedPair = EncryptedPair { ct: String::new(), iv: String::new() };
const NOTHING: Stored = Stored { blob: &BLANK, sig: None };

fn unhex(text: &str) -> Vec<u8> {
    (0..text.len()).step_by(2).map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap()).collect()
}

/// The §16 vectors' `k_entry` of each s: `[0x27; 32]` at 4, `[0x26; 32]` at 3, and the "Manifest"
/// vector's, of S_2, at 2; `[0x28; 32]` at 5 for a third carry.
fn vector_k_entry(s: u32) -> Option<[u8; 32]> {
    match s {
        5 => Some([0x28; 32]),
        4 => Some([0x27; 32]),
        3 => Some([0x26; 32]),
        2 => Some(k_entry(&manifest_secret(&KEY_2))),
        _ => None,
    }
}

fn link(s: u32, entry: &str) -> Link {
    Link { s, entry: unhex(entry) }
}

fn two_carries() -> (Entry, Vec<Link>) {
    (Entry::parse(&unhex(CARRIED_AGAIN)).unwrap(), vec![link(3, CARRIED_PROJECT), link(2, ENTRY_PROJECT)])
}

fn verified(carries: Vec<u32>) -> Result<Carried, Refused> {
    Ok(Carried { served: Served::Verified(PROJECT_HASH), carries, held: Held::Version })
}

#[test]
fn a_carried_row_opens_through_a_chain_of_two_carries() {
    let (listed, chain) = two_carries();
    let check = |listed: &Entry, chain: &[Link], row: &Row, hash: &[u8; 32]| check_carried(listed, 4, chain, vector_k_entry, None, row, hash, &NOTHING);
    assert_eq!(check(&listed, &chain, &PROJECT_ROW, &PROJECT_HASH), verified(vec![4, 3]), "carried again at 4, carried at 3, written at 2, which is no carry");
    let once = Entry::parse(&unhex(CARRIED_PROJECT)).unwrap();
    assert_eq!(check_carried(&once, 3, &chain[1..], vector_k_entry, None, &PROJECT_ROW, &PROJECT_HASH, &NOTHING), verified(vec![3]), "one carry");
    let twice_at_3 = Entry::carried(&[0x26; 32], &unhex(CARRIED_PROJECT)).unwrap();
    assert_eq!(check_carried(&twice_at_3, 3, &chain, vector_k_entry, None, &PROJECT_ROW, &PROJECT_HASH, &NOTHING), verified(vec![3]), "two carries under one s, told once");

    let thrice = Entry::carried(&[0x28; 32], &unhex(CARRIED_AGAIN)).unwrap();
    let three = [link(4, CARRIED_AGAIN), link(3, CARRIED_PROJECT), link(2, ENTRY_PROJECT)];
    let check_three = |chain: &[Link]| check_carried(&thrice, 5, chain, vector_k_entry, None, &PROJECT_ROW, &PROJECT_HASH, &NOTHING);
    assert_eq!(check_three(&three), verified(vec![5, 4, 3]));
    assert_eq!(check_three(&[three[0].clone(), three[2].clone()]), Err(Refused::Unreadable), "a middle link dropped");
    assert_eq!(check_three(&[three[1].clone(), three[0].clone(), three[2].clone()]), Err(Refused::Unreadable), "two links swapped");
    assert_eq!(check_three(&[three[2].clone(), three[1].clone(), three[0].clone()]), Err(Refused::Unreadable), "reversed");

    for (at, link) in chain.iter().enumerate() {
        for byte in 0..link.entry.len() {
            let mut changed = chain.clone();
            changed[at].entry[byte] ^= 1;
            assert_eq!(check(&listed, &changed, &PROJECT_ROW, &PROJECT_HASH), Err(Refused::Unreadable), "link {at}, byte {byte}");
        }
        let mut other_s = chain.clone();
        other_s[at].s += 1;
        assert_eq!(check(&listed, &other_s, &PROJECT_ROW, &PROJECT_HASH), Err(Refused::Unreadable), "link {at} under another secret");
    }
    let lacking = |s: u32| if s == 3 { None } else { vector_k_entry(s) };
    assert_eq!(check_carried(&listed, 4, &chain, lacking, None, &PROJECT_ROW, &PROJECT_HASH, &NOTHING), Err(Refused::Unreadable), "a link's secret the reader lacks");
    assert_eq!(check_carried(&listed, 3, &chain, vector_k_entry, None, &PROJECT_ROW, &PROJECT_HASH, &NOTHING), Err(Refused::Unreadable), "the listed entry under another secret");

    assert_eq!(check(&listed, &chain, &PROJECT_ROW, &[0xa2; 32]), Err(Refused::Unreadable), "another version hash");
    assert_eq!(check(&listed, &chain, &Row { rev: Some(2), ..PROJECT_ROW }, &PROJECT_HASH), Err(Refused::Unreadable), "another rev");
    assert_eq!(check(&listed, &chain, &Row { fmt: 1, ..PROJECT_ROW }, &PROJECT_HASH), Err(Refused::Unreadable), "another fmt");
    assert_eq!(check(&listed, &chain, &Row { slot: "participant", id: Some(Uuid::from_u128(0xb).into()), ..PROJECT_ROW }, &PROJECT_HASH), Err(Refused::Unreadable), "another row");
    assert_eq!(check(&listed, &chain[1..], &PROJECT_ROW, &PROJECT_HASH), Err(Refused::Unreadable), "a link dropped: the original never bound directly");
    assert_eq!(check(&listed, &[], &PROJECT_ROW, &PROJECT_HASH), Err(Refused::Unreadable), "no chain served");
    assert_eq!(check(&listed, &[chain.clone(), vec![link(2, ENTRY_PROJECT)]].concat(), &PROJECT_ROW, &PROJECT_HASH), Err(Refused::Unreadable), "a link added");
    let plain = Entry::parse(&unhex(ENTRY_PROJECT)).unwrap();
    assert_eq!(check_carried(&plain, 2, &chain[1..], vector_k_entry, None, &PROJECT_ROW, &PROJECT_HASH, &NOTHING), Err(Refused::Unreadable), "an entry that is not carried");
    assert_eq!(check_carried(&plain, 2, &[], vector_k_entry, None, &PROJECT_ROW, &PROJECT_HASH, &NOTHING), Err(Refused::Unreadable), "a plain entry with no chain is no carry");
}

fn v2_pair(fill: u8, len: usize) -> EncryptedPair {
    let body = [&2u32.to_be_bytes()[..], &vec![fill; len]].concat();
    EncryptedPair { ct: format!("v2:{}", STANDARD.encode(body)), iv: format!("v2:{}", STANDARD.encode([fill.wrapping_add(1); 24])) }
}

/// SPEC §15.8.2 "A sealed entry" (backlog 0.331 (d), 0.356 (b)): a first manifest at s 2 seals a
/// project row its writer could not open; a reader that opens it reads it through the stored bytes,
/// listed directly or as the last link of the chain later rebuilds carry, never as a carry of its own.
#[test]
fn a_chain_ending_at_a_sealed_entry_holds_against_the_stored_bytes() {
    let (blob, sig, resigned) = (v2_pair(0x5c, 48), v2_pair(0x5e, 64), v2_pair(0x60, 64));
    let stored = Stored { blob: &blob, sig: Some(&sig) };
    let sealed = Entry::sealed(&vector_k_entry(2).unwrap(), "project", None, Some(1), &stored, 2).unwrap();
    let check = |listed: &Entry, s: u32, chain: &[Link], stored: &Stored| check_carried(listed, s, chain, vector_k_entry, None, &PROJECT_ROW, &PROJECT_HASH, stored);
    let sealed_read = |carries: Vec<u32>| Ok(Carried { served: Served::Verified(PROJECT_HASH), carries, held: Held::Sealed });

    assert_eq!(check(&sealed, 2, &[], &stored), sealed_read(vec![]), "the first manifest's own entry");
    let once = Entry::carried(&vector_k_entry(3).unwrap(), &sealed.bytes()).unwrap();
    let chain = vec![Link { s: 2, entry: sealed.bytes() }];
    assert_eq!(check(&once, 3, &chain, &stored), sealed_read(vec![3]), "carried once");
    let twice = Entry::carried(&vector_k_entry(4).unwrap(), &once.bytes()).unwrap();
    let chain_2 = vec![Link { s: 3, entry: once.bytes() }, Link { s: 2, entry: sealed.bytes() }];
    assert_eq!(check(&twice, 4, &chain_2, &stored), sealed_read(vec![4, 3]), "carried twice");

    for (served, why) in [
        (Stored { blob: &v2_pair(0x5c, 49), sig: Some(&sig) }, "a swapped blob"),
        (Stored { blob: &blob, sig: Some(&resigned) }, "a re-signed sig pair"),
        (Stored { blob: &blob, sig: None }, "the sig pair stripped"),
    ] {
        assert_eq!(check(&sealed, 2, &[], &served), Err(Refused::Unreadable), "{why}, listed");
        assert_eq!(check(&twice, 4, &chain_2, &served), Err(Refused::Unreadable), "{why}, at the chain's end");
    }
    assert_eq!(check(&sealed, 3, &[], &stored), Err(Refused::Unreadable), "under another s");
    assert_eq!(check_carried(&sealed, 2, &[], vector_k_entry, None, &Row { rev: Some(2), ..PROJECT_ROW }, &PROJECT_HASH, &stored), Err(Refused::Unreadable), "another rev");
    let plain = Entry::new(&vector_k_entry(2).unwrap(), "project", None, Some(1), &PROJECT_HASH, 2).unwrap();
    assert_eq!(check(&plain, 2, &[], &stored), Err(Refused::Unreadable), "a plain entry with no chain is still no carry");
}

/// Each carried link keeps the slot, ids, `rev` and `fmt` of the entry it binds: a carry whose
/// own fields moved, under keys the reader holds, fails although every MAC holds.
#[test]
fn a_carry_keeps_the_slot_ids_rev_and_fmt_it_binds() {
    let (_, chain) = two_carries();
    let check = |listed: &Entry, chain: &[Link], row: &Row, hash: &[u8; 32]| check_carried(listed, 4, chain, vector_k_entry, None, row, hash, &NOTHING);
    let moved = Entry { rev: Some(2), ..Entry::carried(&[0x27; 32], &unhex(CARRIED_PROJECT)).unwrap() };
    assert_eq!(check(&moved, &chain, &PROJECT_ROW, &PROJECT_HASH), Err(Refused::Unreadable), "the listed entry at another rev");
    assert_eq!(check(&moved, &chain, &Row { rev: Some(2), ..PROJECT_ROW }, &PROJECT_HASH), Err(Refused::Unreadable));

    let middle = |change: fn(Entry) -> Entry| {
        let changed = change(Entry::carried(&[0x26; 32], &unhex(ENTRY_PROJECT)).unwrap());
        (Entry::carried(&[0x27; 32], &changed.bytes()).unwrap(), vec![Link { s: 3, entry: changed.bytes() }, link(2, ENTRY_PROJECT)])
    };
    for (name, change) in [("fmt", (|entry| Entry { fmt: 1, ..entry }) as fn(Entry) -> Entry), ("rev", |entry| Entry { rev: Some(2), ..entry })] {
        let (listed, chain) = middle(change);
        assert_eq!(check(&listed, &chain, &PROJECT_ROW, &PROJECT_HASH), Err(Refused::Unreadable), "a middle link at another {name}");
    }

    let k_2 = k_entry(&manifest_secret(&KEY_2));
    let participant = Entry::new(&k_2, "participant", Some(Uuid::from_u128(0xb).into()), Some(1), &[0xa2; 32], 2).unwrap();
    let other_id = Entry { id: Some(Uuid::from_u128(0xc).into()), ..Entry::carried(&[0x26; 32], &participant.bytes()).unwrap() };
    let listed = Entry::carried(&[0x27; 32], &other_id.bytes()).unwrap();
    let chain = [Link { s: 3, entry: other_id.bytes() }, Link { s: 2, entry: participant.bytes() }];
    let row = Row { slot: "participant", id: Some(Uuid::from_u128(0xb).into()), rev: Some(1), fmt: 2 };
    assert_eq!(check(&listed, &chain, &row, &[0xa2; 32]), Err(Refused::Unreadable), "a middle link with another id");
    let honest = Entry::carried(&[0x27; 32], &Entry::carried(&[0x26; 32], &participant.bytes()).unwrap().bytes()).unwrap();
    let honest_chain = [Link { s: 3, entry: Entry::carried(&[0x26; 32], &participant.bytes()).unwrap().bytes() }, Link { s: 2, entry: participant.bytes() }];
    assert_eq!(check(&honest, &honest_chain, &row, &[0xa2; 32]), Ok(Carried { served: Served::Verified([0xa2; 32]), carries: vec![4, 3], held: Held::Version }));
}

const E: Uuid = Uuid::from_u128(0xe);
const F: Uuid = Uuid::from_u128(0xf);
const A: Uuid = Uuid::from_u128(0xa0);
const B: Uuid = Uuid::from_u128(0xb0);

fn secret_of(epoch: u32) -> [u8; 32] {
    manifest_secret(&[0x70 + epoch as u8; 32])
}

fn addr_of(epoch: u32, participant: Uuid, account: Uuid) -> [u8; 32] {
    Claims { secret: secret_of(epoch) }.addr(PROJECT, participant, account)
}

fn k_entry_at(s: u32) -> Option<[u8; 32]> {
    Some(k_entry(&secret_of(s)))
}

/// A row of `slot` written at `written_at` under `addr`, then carried at each s of `carries`, its
/// carry naming that `addr`: the listed entry, its s, the chain and the row.
fn membership_chain(slot: &'static str, written_at: u32, addr: [u8; 32], carries: &[(u32, [u8; 32])]) -> (Entry, u32, Vec<Link>, Row<'static>) {
    let original = Entry::new(&k_entry_at(written_at).unwrap(), slot, Some(Id::Addr(addr)), Some(1), &[0xa4; 32], 2).unwrap();
    let mut links = vec![Link { s: written_at, entry: original.bytes() }];
    let mut listed = original.clone();
    for (s, addr) in carries {
        listed = Entry { id: Some(Id::Addr(*addr)), ..Entry::carried(&k_entry_at(*s).unwrap(), &links.last().unwrap().entry).unwrap() };
        links.push(Link { s: *s, entry: listed.bytes() });
    }
    let s = links.pop().unwrap().s;
    links.reverse();
    (listed, s, links, row_of(&original))
}

fn held(epochs: impl Iterator<Item = u32>) -> Vec<(u32, [u8; 32])> {
    epochs.map(|epoch| (epoch, secret_of(epoch))).collect()
}

fn check_member(chain: &(Entry, u32, Vec<Link>, Row<'static>), owner: Option<&Owner>) -> Result<Carried, Refused> {
    let (listed, s, links, row) = chain;
    check_carried(listed, *s, links, k_entry_at, owner, row, &[0xa4; 32], &NOTHING)
}

fn verified_member(carries: Vec<u32>) -> Result<Carried, Refused> {
    Ok(Carried { served: Served::Verified([0xa4; 32]), carries, held: Held::Version })
}

/// SPEC §15.8.2 "The reader's check" (backlog 0.307 (a'), 0.330 (b)): in the three membership slots
/// two adjacent links may differ in `addr`, each holding as the row's (E, A) address under the S of
/// an epoch the reader holds at or below that link's s.
#[test]
fn a_membership_row_carried_by_re_addressing_rebuilds_opens_through_each_addr() {
    let every = held(0..8);
    let owner = Owner { project: PROJECT, participant: E, account: A, held: &every };
    let at = |epoch: u32| addr_of(epoch, E, A);
    for slot in MEMBERSHIP_SLOTS {
        let twice = membership_chain(slot, 2, at(2), &[(3, at(3)), (4, at(4))]);
        assert_eq!(check_member(&twice, Some(&owner)), verified_member(vec![4, 3]), "{slot}: three addrs down its chain");
        assert_eq!(check_member(&twice, None), Err(Refused::Unreadable), "{slot}: a moved addr with no (E, A) to check it");
    }
    let chain = |carries: &[(u32, [u8; 32])]| membership_chain("claim-label", 2, at(2), carries);
    assert_eq!(check_member(&chain(&[(3, at(2)), (4, at(2))]), None), verified_member(vec![4, 3]), "a tombstone's links keep their addr");
    assert_eq!(check_member(&chain(&[(3, addr_of(3, E, B)), (4, at(4))]), Some(&owner)), Err(Refused::Unreadable), "a middle link at another account's address under its s");
    assert_eq!(check_member(&chain(&[(3, at(3)), (4, addr_of(4, E, B))]), Some(&owner)), Err(Refused::Unreadable), "the listed entry at another account's address");
    assert_eq!(check_member(&chain(&[(3, at(3)), (4, at(5))]), Some(&owner)), Err(Refused::Unreadable), "an addr under an S above its link's s");
    let other = membership_chain("claim-label", 2, addr_of(2, F, A), &[(3, addr_of(3, F, A)), (4, addr_of(4, F, A))]);
    assert_eq!(check_member(&other, Some(&owner)), Err(Refused::Unreadable), "a chain of another participant's row");
    assert_eq!(check_member(&other, Some(&Owner { participant: F, ..owner })), verified_member(vec![4, 3]), "that row for its own (E, A)");
    let lacking_3 = held((0..8).filter(|epoch| *epoch != 3));
    assert_eq!(check_member(&chain(&[(3, at(3)), (4, at(4))]), Some(&Owner { held: &lacking_3, ..owner })), Err(Refused::Unreadable), "no held S at or below the link's s gives its addr");

    let across_p = chain(&[(4, at(2)), (5, at(5))]);
    assert_eq!(check_member(&across_p, Some(&owner)), verified_member(vec![5, 4]), "a provisional set at 4 carrying at type 2's addr, re-addressed at 5");
    assert_eq!(check_member(&across_p, Some(&Owner { held: &held((0..8).filter(|epoch| *epoch != 2)), ..owner })), Err(Refused::Unreadable), "without S_2");
    assert_eq!(check_member(&chain(&[(4, addr_of(2, F, A)), (5, at(5))]), Some(&owner)), Err(Refused::Unreadable), "P's link at another participant's address under S_2");
    let under_the_flag = membership_chain("payment-copy", 4, at(2), &[(5, at(5))]);
    assert_eq!(check_member(&under_the_flag, Some(&owner)), verified_member(vec![5]), "written at 4 under type 2's S_2, then re-addressed");

    let participant = Entry::new(&k_entry_at(2).unwrap(), "participant", Some(Uuid::from_u128(0xb).into()), Some(1), &[0xa2; 32], 2).unwrap();
    let moved = Entry { id: Some(Uuid::from_u128(0xc).into()), ..Entry::carried(&k_entry_at(3).unwrap(), &participant.bytes()).unwrap() };
    assert_eq!(check_carried(&moved, 3, &[Link { s: 2, entry: participant.bytes() }], k_entry_at, Some(&owner), &row_of(&participant), &[0xa2; 32], &NOTHING), Err(Refused::Unreadable), "another slot's id still equal");
}

fn head(epoch: u32, keys: Vec<Listed>) -> Page {
    Page { project: PROJECT, epoch, live: 0, prev: None, keys, ext: vec![] }
}

fn at(page: &Page) -> impl Fn(u32, u32) -> Option<bool> + '_ {
    move |c, epoch| if c == page.epoch { page.lists_key(epoch) } else { None }
}

#[test]
fn a_carry_is_reported_at_a_listed_key_and_not_at_a_gap_marker() {
    let listing_2 = head(4, vec![Listed::Key(0, [0x40; 32]), Listed::Key(1, [0x41; 32]), Listed::Key(2, [0x42; 32]), Listed::Key(3, [0x43; 32])]);
    let gap_at_2 = head(4, vec![Listed::Key(0, [0x40; 32]), Listed::Key(1, [0x41; 32]), Listed::Gap(2, 3)]);
    assert_eq!((listing_2.lists_key(2), gap_at_2.lists_key(2), gap_at_2.lists_key(3), gap_at_2.lists_key(1)), (Some(true), Some(false), Some(false), Some(true)));
    assert_eq!((gap_at_2.lists_key(4), gap_at_2.lists_key(5)), (Some(true), Some(false)), "its own epoch's key opens it; none above");
    assert_eq!(head(4, vec![Listed::Key(3, [0x43; 32])]).lists_key(2), None, "below its first epoch: an older page's");

    let once = Carried { served: Served::Verified(PROJECT_HASH), carries: vec![4], held: Held::Version };
    assert_eq!(reported_carries(&once, 2, at(&listing_2)), vec![4], "the head at the carry lists the row's epoch as a key");
    assert_eq!(reported_carries(&once, 2, at(&gap_at_2)), Vec::<u32>::new(), "a gap marker: an honest carry");
    assert_eq!(reported_carries(&once, 4, at(&gap_at_2)), vec![4], "a row at the carrying epoch itself");
    assert_eq!(reported_carries(&once, 2, |_, _| None), Vec::<u32>::new(), "no head at the carry: nothing told");

    let (listed, chain) = two_carries();
    let twice = check_carried(&listed, 4, &chain, vector_k_entry, None, &PROJECT_ROW, &PROJECT_HASH, &NOTHING).unwrap();
    let listing_at_3 = head(3, vec![Listed::Key(0, [0x40; 32]), Listed::Key(1, [0x41; 32]), Listed::Key(2, [0x42; 32])]);
    let gap_at_3 = head(3, vec![Listed::Key(0, [0x40; 32]), Listed::Gap(1, 2)]);
    let heads = |four: Page, three: Page| move |c: u32, epoch: u32| [&four, &three].into_iter().find(|page| page.epoch == c).and_then(|page| page.lists_key(epoch));
    assert_eq!(reported_carries(&twice, 2, heads(listing_2.clone(), listing_at_3.clone())), vec![4, 3], "each verified carry");
    assert_eq!(reported_carries(&twice, 2, heads(listing_2.clone(), gap_at_3.clone())), vec![4]);
    assert_eq!(reported_carries(&twice, 2, heads(gap_at_2.clone(), listing_at_3)), vec![3]);
    assert_eq!(reported_carries(&twice, 2, heads(gap_at_2, gap_at_3)), Vec::<u32>::new());
    assert_eq!(reported_carries(&twice, 2, |c, _| Some(c == 2)), Vec::<u32>::new(), "the write at 2 is no carry");
}

const K_ENTRY_2: [u8; 32] = [0x25; 32];
const K_ENTRY_4: [u8; 32] = [0x26; 32];
const ROWS: [(&str, u128, Option<u64>, u8); 3] = [("project", 0, Some(1), 0xa1), ("participant", 0xb, Some(1), 0xa2), ("expense", 0xa, Some(3), 0xa3)];

fn listed_rows(k_entry: &[u8; 32]) -> Vec<Entry> {
    let mut entries: Vec<Entry> = ROWS.iter().map(|(slot, id, rev, hash)| Entry::new(k_entry, slot, (*id != 0).then(|| Uuid::from_u128(*id).into()), *rev, &[*hash; 32], 2).unwrap()).collect();
    entries.sort_by_key(Entry::key);
    entries
}

fn row_of(entry: &Entry) -> Row<'static> {
    Row { slot: entry.slot, id: entry.id, rev: entry.rev, fmt: entry.fmt }
}

fn hash_of(entry: &Entry) -> [u8; 32] {
    let (.., hash) = ROWS.iter().find(|(slot, id, ..)| key(slot, (*id != 0).then(|| Uuid::from_u128(*id).into())) == entry.key()).unwrap();
    [*hash; 32]
}

/// The anchor at 2 lists an expense sealed at epoch 1, which the head at 4 marks as a gap: a
/// device holding K_2 and K_4 but not K_1 is a bridge, accepts the anchor and rebuilds at 4 with the
/// expense carried; a reader that took K_1 by a fill opens it through its chain and reports nothing,
/// and would report the carry had the head at 4 listed K_1.
#[test]
fn a_bridge_lacking_a_listed_rows_key_accepts_the_anchor_and_carries_that_row() {
    let anchor_entries = listed_rows(&K_ENTRY_2);
    let anchor = Manifest { project: PROJECT, epoch: 2, s: 2, mepoch: 3, count: 3, root: root(&anchor_entries).unwrap(), ext: vec![] };
    let mac = anchor.mac(&KEY_2);
    let list: Vec<Vec<u8>> = anchor_entries.iter().map(Entry::bytes).collect();
    assert_eq!(check_anchor(None, None, PROJECT, 4, Some(0), Some(&KEY_2), &anchor, &mac, true), Ok(Checked::Pin(Pin { epoch: 2, mepoch: 3, mac, ext: vec![] })), "no listed row's key asked");

    let expense = key("expense", Some(Uuid::from_u128(0xa).into()));
    let opens = |entry: &Entry| entry.key() != expense;
    let rebuilt: Vec<Entry> = read_list(&anchor, &list)
        .unwrap()
        .into_iter()
        .map(|entry| {
            if opens(&entry) {
                check_row(&K_ENTRY_2, Some(&entry), entry.rev, &hash_of(&entry), entry.fmt).unwrap();
                Entry::new(&K_ENTRY_4, entry.slot, entry.id, entry.rev, &hash_of(&entry), entry.fmt).unwrap()
            } else {
                Entry::carried(&K_ENTRY_4, &entry.bytes()).unwrap()
            }
        })
        .collect();
    let at_4 = Manifest { epoch: 4, s: 4, mepoch: 4, root: root(&rebuilt).unwrap(), ..anchor.clone() };
    let listed = read_list(&at_4, &rebuilt.iter().map(Entry::bytes).collect::<Vec<_>>()).unwrap();
    let carried = listed.iter().find(|entry| entry.key() == expense).unwrap();
    let stored = anchor_entries.iter().find(|entry| entry.key() == expense).unwrap();

    let k_entry = |s: u32| [(2, K_ENTRY_2), (4, K_ENTRY_4)].into_iter().find(|(at, _)| *at == s).map(|(_, key)| key);
    let chain = [Link { s: 2, entry: stored.bytes() }];
    let read = check_carried(carried, 4, &chain, k_entry, None, &row_of(stored), &[0xa3; 32], &NOTHING).unwrap();
    assert_eq!(read, Carried { served: Served::Verified([0xa3; 32]), carries: vec![4], held: Held::Version });
    assert_eq!(check_carried(carried, 4, &chain, k_entry, None, &row_of(stored), &[0xb3; 32], &NOTHING), Err(Refused::Unreadable), "bytes the server swapped");
    for entry in listed.iter().filter(|entry| entry.key() != expense) {
        assert_eq!(check_row(&K_ENTRY_4, Some(entry), entry.rev, &hash_of(entry), entry.fmt), Ok(()), "{}", entry.slot);
    }

    let gap = head(4, vec![Listed::Key(0, [0x40; 32]), Listed::Gap(1, 1), Listed::Key(2, [0x42; 32]), Listed::Key(3, [0x43; 32])]);
    assert_eq!(reported_carries(&read, 1, at(&gap)), Vec::<u32>::new());
    let listing = head(4, vec![Listed::Key(0, [0x40; 32]), Listed::Key(1, [0x41; 32]), Listed::Key(2, [0x42; 32]), Listed::Key(3, [0x43; 32])]);
    assert_eq!(reported_carries(&read, 1, at(&listing)), vec![4], "the server or the rebuilder");
}

fn k_entry_of(s: u32) -> [u8; 32] {
    let mut key = [0x60; 32];
    key[..4].copy_from_slice(&s.to_be_bytes());
    key
}

/// A head at `c` listing each epoch below it as a key or, where `gaps` says, a one-epoch marker.
fn random_head(c: u32, gaps: &[bool]) -> Page {
    let keys = (0..c).map(|epoch| if gaps[epoch as usize] { Listed::Gap(epoch, epoch) } else { Listed::Key(epoch, k_entry_of(epoch + 100)) }).collect();
    head(c, keys)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn the_carried_chain_check_and_report_hold_over_random_heads_with_gap_markers(
        steps in proptest::collection::vec(0..3u32, 1..5),
        written_at in 0..4u32,
        row_epoch in 0..20u32,
        gaps in proptest::collection::vec(proptest::collection::vec(any::<bool>(), 20), 5),
        kept in proptest::collection::vec(any::<bool>(), 5),
        flip in any::<prop::sample::Index>(),
        lacking in any::<prop::sample::Index>(),
        moved in any::<prop::sample::Index>(),
        shift in 1..4u32,
    ) {
        let secrets: Vec<u32> = steps.iter().scan(written_at, |s, step| { *s += step; Some(*s) }).collect();
        let original = Entry::new(&k_entry_of(written_at), "expense", Some(Uuid::from_u128(0xa).into()), Some(2), &[0xa3; 32], 2).unwrap();
        let mut links = vec![Link { s: written_at, entry: original.bytes() }];
        let mut listed = original.clone();
        for s in &secrets {
            listed = Entry::carried(&k_entry_of(*s), &links.last().unwrap().entry).unwrap();
            links.push(Link { s: *s, entry: listed.bytes() });
        }
        links.pop();
        links.reverse();
        let s = *secrets.last().unwrap();
        let row = row_of(&original);
        let every = |s: u32| Some(k_entry_of(s));
        let mut carries: Vec<u32> = vec![];
        for c in std::iter::once(s).chain(links[..links.len() - 1].iter().map(|link| link.s)) {
            if !carries.contains(&c) {
                carries.push(c);
            }
        }
        let read = check_carried(&listed, s, &links, every, None, &row, &[0xa3; 32], &NOTHING);
        prop_assert_eq!(read.clone(), Ok(Carried { served: Served::Verified([0xa3; 32]), carries: carries.clone(), held: Held::Version }));

        let mut flipped = links.clone();
        let bytes: Vec<(usize, usize)> = flipped.iter().enumerate().flat_map(|(at, link)| (0..link.entry.len()).map(move |byte| (at, byte))).collect();
        let (at, byte) = bytes[flip.index(bytes.len())];
        flipped[at].entry[byte] ^= 1;
        prop_assert_eq!(check_carried(&listed, s, &flipped, every, None, &row, &[0xa3; 32], &NOTHING), Err(Refused::Unreadable));
        let used: Vec<u32> = std::iter::once(s).chain(links.iter().map(|link| link.s)).collect();
        let missing = used[lacking.index(used.len())];
        prop_assert_eq!(check_carried(&listed, s, &links, |at: u32| (at != missing).then(|| k_entry_of(at)), None, &row, &[0xa3; 32], &NOTHING), Err(Refused::Unreadable));
        let mut other_s = links.clone();
        other_s[moved.index(links.len())].s += shift;
        prop_assert_eq!(check_carried(&listed, s, &other_s, every, None, &row, &[0xa3; 32], &NOTHING), Err(Refused::Unreadable), "a link's s moved to one the reader holds");

        let heads: Vec<Option<Page>> = (0..5).map(|at| {
            let c = secrets.get(at).copied()?;
            (kept[at] && secrets.iter().position(|s| *s == c) == Some(at)).then(|| random_head(c, &gaps[at]))
        }).collect();
        let lists_key = |c: u32, epoch: u32| heads.iter().flatten().find(|page| page.epoch == c).and_then(|page| page.lists_key(epoch));
        let expected: Vec<u32> = carries.iter().copied().filter(|c| {
            let at = secrets.iter().position(|s| s == c).unwrap();
            kept[at] && (row_epoch == *c || (row_epoch < *c && !gaps[at][row_epoch as usize]))
        }).collect();
        prop_assert_eq!(reported_carries(&read.unwrap(), row_epoch, lists_key), expected);
    }

    #[test]
    fn the_carried_chain_check_holds_over_random_re_addressed_membership_chains(
        slot in proptest::sample::select(MEMBERSHIP_SLOTS.to_vec()),
        steps in proptest::collection::vec(0..3u32, 1..5),
        written_at in 0..4u32,
        moves in proptest::collection::vec(any::<bool>(), 5),
        older in proptest::collection::vec(0..3u32, 5),
        hostile in any::<prop::sample::Index>(),
        lacking in any::<prop::sample::Index>(),
    ) {
        let secrets: Vec<u32> = steps.iter().scan(written_at, |s, step| { *s += step; Some(*s) }).collect();
        let every = held(0..16);
        let owner = Owner { project: PROJECT, participant: E, account: A, held: &every };
        let addr_epochs: Vec<u32> = std::iter::once(written_at).chain(secrets.iter().copied()).collect();
        let under: Vec<u32> = addr_epochs.iter().enumerate().scan(written_at, |previous, (at, s)| {
            if at > 0 && moves[at - 1] {
                *previous = s.saturating_sub(older[at - 1]);
            }
            Some(*previous)
        }).collect();
        let carries: Vec<(u32, [u8; 32])> = secrets.iter().zip(&under[1..]).map(|(s, epoch)| (*s, addr_of(*epoch, E, A))).collect();
        let honest = membership_chain(slot, written_at, addr_of(under[0], E, A), &carries);
        let read = check_member(&honest, Some(&owner));
        prop_assert!(read.is_ok(), "{:?}", read);

        let at = hostile.index(carries.len());
        let mut swapped = carries.clone();
        swapped[at].1 = addr_of(under[at + 1], E, B);
        prop_assert_eq!(check_member(&membership_chain(slot, written_at, addr_of(under[0], E, A), &swapped), Some(&owner)), Err(Refused::Unreadable));
        prop_assert_eq!(check_member(&honest, Some(&Owner { participant: F, ..owner })), if under.iter().all(|epoch| *epoch == under[0]) { read.clone() } else { Err(Refused::Unreadable) });

        let distinct: Vec<usize> = (0..under.len()).filter(|at| (*at > 0 && under[*at] != under[*at - 1]) || (*at + 1 < under.len() && under[*at] != under[*at + 1])).collect();
        if !distinct.is_empty() {
            let gone = under[distinct[lacking.index(distinct.len())]];
            let without = held((0..16).filter(|epoch| *epoch != gone));
            prop_assert_eq!(check_member(&honest, Some(&Owner { held: &without, ..owner })), Err(Refused::Unreadable));
        }
    }
}

fn served_links(chain: &[Link]) -> Vec<shared::ServedLink> {
    chain.iter().map(|link| shared::ServedLink { s: link.s.into(), entry: STANDARD.encode(&link.entry) }).collect()
}

fn served_at(epoch: u32, opened: Option<[u8; 32]>, row: Row<'static>) -> ServedRow<'static> {
    ServedRow { row, epoch, opened, stored: NOTHING }
}

/// SPEC §15.8.2 "Rows against entries" and "The chain served with a carried row" (backlog 0.272,
/// 0.589 (a)): `rev` and `fmt` against the listed entry first, a fault whatever chain is served,
/// then the row against that entry, and only when it fails through the chain served, a carry
/// reported only at a key its head lists, or at once for a resealed row served with no copy.
#[test]
fn a_listed_row_is_read_against_its_entry_then_through_the_chain_served() {
    let read = |listed: Option<&Entry>, s: u32, served: &ServedRow, chain: Option<&[shared::ServedLink]>| read_row(listed, s, served, chain, vector_k_entry, None, |_, _| None);
    let plain = Entry::parse(&unhex(ENTRY_PROJECT)).unwrap();
    let (carried, links) = two_carries();
    let chain = served_links(&links);
    let at_2 = served_at(2, Some(PROJECT_HASH), PROJECT_ROW);
    let read_with = |reported: Vec<u32>| RowRead::Read { held: Held::Version, reported };

    assert_eq!(read(Some(&plain), 2, &at_2, None), read_with(vec![]), "the entry holds");
    assert_eq!(read(Some(&plain), 2, &at_2, Some(&chain)), read_with(vec![]), "an entry that holds needs no chain");
    assert_eq!(read(None, 2, &at_2, None), RowRead::Fault, "a row with no entry");
    let other_row = served_at(2, Some(PROJECT_HASH), Row { slot: "participant", id: Some(Uuid::from_u128(0xb).into()), ..PROJECT_ROW });
    assert_eq!(read(Some(&plain), 2, &other_row, None), RowRead::Fault, "an entry under another key");
    for row in [Row { rev: Some(2), ..PROJECT_ROW }, Row { rev: None, ..PROJECT_ROW }, Row { fmt: 1, ..PROJECT_ROW }] {
        assert_eq!(read(Some(&carried), 4, &served_at(2, Some(PROJECT_HASH), row), Some(&chain)), RowRead::Fault, "rev or fmt differ, whatever chain is served");
        assert_eq!(read(Some(&carried), 4, &served_at(2, None, row), None), RowRead::Fault, "rev or fmt differ on a row it cannot open");
    }

    assert_eq!(read(Some(&plain), 2, &served_at(2, None, PROJECT_ROW), None), RowRead::Unreadable, "a row it cannot open");
    assert_eq!(read(Some(&carried), 4, &served_at(2, None, PROJECT_ROW), Some(&chain)), RowRead::Unreadable, "a carried row it cannot open");
    assert_eq!(read(Some(&plain), 2, &served_at(2, Some([0xa2; 32]), PROJECT_ROW), None), RowRead::Unreadable, "0.589 (a): an entry that fails, no chain served");
    assert_eq!(read(Some(&carried), 4, &at_2, None), RowRead::Unreadable, "a carried entry served with no chain");
    assert_eq!(read(Some(&plain), 9, &at_2, None), RowRead::Unreadable, "the listed secret the reader lacks");

    assert_eq!(read(Some(&carried), 4, &at_2, Some(&chain)), read_with(vec![]), "through two carries, with no head that lists the key");
    let lists_at = |key_at: u32| move |c: u32, epoch: u32| Some(c == key_at && epoch == 2);
    assert_eq!(read_row(Some(&carried), 4, &at_2, Some(&chain), vector_k_entry, None, lists_at(4)), read_with(vec![4]), "the head at 4 lists 2 as a key");
    assert_eq!(read_row(Some(&carried), 4, &at_2, Some(&chain), vector_k_entry, None, lists_at(3)), read_with(vec![3]));
    assert_eq!(read_row(Some(&carried), 4, &at_2, Some(&chain), vector_k_entry, None, |_, _| Some(false)), read_with(vec![]), "a gap marker at 2 in every head");
    let resealed = served_at(5, Some(PROJECT_HASH), PROJECT_ROW);
    assert_eq!(read(Some(&carried), 4, &resealed, Some(&chain)), read_with(vec![4, 3]), "resealed above the chain's last s and served with no copy");

    let mut other_s = chain.clone();
    other_s[0].s = 4;
    let mut changed = chain.clone();
    changed[1].entry = STANDARD.encode([&unhex(ENTRY_PROJECT)[..10], &[0u8][..], &unhex(ENTRY_PROJECT)[11..]].concat());
    let unpadded = vec![shared::ServedLink { entry: chain[0].entry.trim_end_matches('=').to_string(), ..chain[0].clone() }, chain[1].clone()];
    for (bad, why) in [
        (vec![], "[], malformed"),
        (vec![chain[1].clone()], "a link dropped"),
        (other_s, "a link under another s"),
        (changed, "a link changed"),
        (vec![shared::ServedLink { entry: "not b64".into(), ..chain[0].clone() }, chain[1].clone()], "not b64"),
        (unpadded, "b64 that is not canonical"),
        (vec![shared::ServedLink { s: -2, ..chain[0].clone() }, chain[1].clone()], "a negative s"),
    ] {
        assert_eq!(read(Some(&carried), 4, &at_2, Some(&bad)), RowRead::Unreadable, "{why}");
    }
    assert_eq!(served_chain(&chain), Some(links.clone()));
    assert_eq!(served_chain(&[]), None);
    let one = |s: i64, entry: &str| served_chain(&[shared::ServedLink { s, entry: entry.into() }]);
    assert_eq!(one(i64::from(i32::MAX), &chain[0].entry).map(|links| links[0].s), Some(i32::MAX as u32));
    for (s, entry, why) in [(1i64 << 31, chain[0].entry.as_str(), "an s above 2^31 - 1"), (-1, chain[0].entry.as_str(), "a negative s"), (3, "not b64", "not b64"), (3, chain[0].entry.trim_end_matches('='), "unpadded")] {
        assert_eq!(one(s, entry), None, "{why}");
    }

    let resealed_at_3 = served_at(3, Some(PROJECT_HASH), PROJECT_ROW);
    assert_eq!(read_row(Some(&carried), 4, &resealed_at_3, Some(&chain), vector_k_entry, None, |_, _| Some(false)), read_with(vec![3]), "resealed at 3: the carry at 3 reported with no copy, the one at 4 judged at 3 under a gap marker");
    assert_eq!(read_row(Some(&carried), 4, &resealed_at_3, Some(&chain), vector_k_entry, None, |c, epoch| Some(c == 4 && epoch == 3)), read_with(vec![4, 3]));
    let mut broken = chain.clone();
    broken[0].s = 4;
    assert_eq!(read(Some(&carried), 4, &resealed, Some(&broken)), RowRead::Resealer, "a resealed row whose chain does not hold");
    assert_eq!(read(Some(&carried), 4, &at_2, Some(&broken)), RowRead::Unreadable, "the same chain on a row never resealed");

    let (blob, sig) = (v2_pair(0x5c, 48), v2_pair(0x5e, 64));
    let stored = Stored { blob: &blob, sig: Some(&sig) };
    let sealed = Entry::sealed(&vector_k_entry(2).unwrap(), "project", None, Some(1), &stored, 2).unwrap();
    let sealed_row = ServedRow { row: PROJECT_ROW, epoch: 2, opened: Some(PROJECT_HASH), stored };
    assert_eq!(read(Some(&sealed), 2, &sealed_row, None), RowRead::Read { held: Held::Sealed, reported: vec![] }, "a sealed entry over the bytes served");
    let carried_sealed = Entry::carried(&vector_k_entry(3).unwrap(), &sealed.bytes()).unwrap();
    let to_sealed = served_links(&[Link { s: 2, entry: sealed.bytes() }]);
    assert_eq!(read(Some(&carried_sealed), 3, &sealed_row, Some(&to_sealed)), RowRead::Read { held: Held::Sealed, reported: vec![] }, "a chain ending at a sealed entry");
    let swapped = v2_pair(0x5c, 49);
    assert_eq!(read(Some(&sealed), 2, &ServedRow { stored: Stored { blob: &swapped, sig: Some(&sig) }, ..sealed_row }, None), RowRead::Unreadable, "0.800: a sealed entry over swapped bytes, no chain");
}
