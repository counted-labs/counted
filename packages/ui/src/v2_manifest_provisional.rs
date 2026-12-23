//! SPEC §15.8.2 "The manifest's extension types" and "The window after a self-heal", §15.2.1's
//! history types (backlog 0.222 (c), 0.237, 0.247): the vectors of §16 "A provisional set" and the
//! property tests of §15.10.10.

use super::*;
use crate::v2_claims::{k_entry, manifest_secret};
use crate::v2_json::ext_bytes;
use crate::v2_shapes::{Action, Described, Target};
use proptest::prelude::*;

const PROJECT: Uuid = Uuid::from_u128(1);
const KEY_2: [u8; 32] = [0x09; 32];
const KEY_3: [u8; 32] = [0x23; 32];
const KEY_4: [u8; 32] = [0x24; 32];
const ROOT_OF_SIX: &str = "ef81e04f52c597d59d8b57ac500369cecc97838b9e2e89f395d0441044f818df";
const MANIFEST_1: &str = "00000013636f756e7465642f76322f6d616e696665737400000010000000000000000000000000000000010000000400000002000000040000000200000008000000000000000100000008000000000000000600000020ef81e04f52c597d59d8b57ac500369cecc97838b9e2e89f395d0441044f818df00000000";
const MAC_1: &str = "cfecf4136f346a0c47083b8d0149d4935bd83c636fa84719be47c1109983a4e7";

const DIGEST_1: &str = "514149b95c26c4ab994f8e894e29f1b75ce22831a728d8a893bf11bb28ba93e6";
const K_PROVISIONAL_2: &str = "9d63b6826af5242be6d7dc6ee47e4db56e4a3671e7e83f64413b4e592d129c9b";
const ELEMENT_1: &str = "00000002514149b95c26c4ab994f8e894e29f1b75ce22831a728d8a893bf11bb28ba93e600000003000000000000000200000000000000000000000000000020";
const MAC_P: &str = "dbb39db0d09e05b593ba366521ee059ea9a1436b3cdeb6d83fe32ee13d288a6c";
const TAG_1: &str = "8d63fc52c8d2fa6219f70d0fd558fa1201c2c916267bfc7861c0d6eee9f58d11";
const RECORD_1: &str = "00000002514149b95c26c4ab994f8e894e29f1b75ce22831a728d8a893bf11bb28ba93e60000000300000000000000028d63fc52c8d2fa6219f70d0fd558fa1201c2c916267bfc7861c0d6eee9f58d11";
const CHAIN_1: &str = "1f5b56f97768e3737654cbed670148f2596c5d2a57eede5f75e5cb92643d5361";
const DIGEST_2: &str = "ae3b655e085d1c4939f8a6a3f8f7795c0b6b16ddd390d97ddce6f8217c1d2af6";
const MAC_P2: &str = "205acfd93e78f6a1641ab11ad9fdeb5068641e46e8758729c6080e5d87ebc38e";
const RECORD_2: &str = "00000003ae3b655e085d1c4939f8a6a3f8f7795c0b6b16ddd390d97ddce6f8217c1d2af6000000040000000000000003315827dc4ad9a5654e2d39cdf7d196e5236ca0bee0a6e6348b98960d60e23e9c";
const CHAIN_2: &str = "5e392038c897f3c971f4102fe9a963da02afe21fa6b46d9800ee6c77f88247d0";
const EXT_P: &str = "0001020000004000000002514149b95c26c4ab994f8e894e29f1b75ce22831a728d8a893bf11bb28ba93e6000000030000000000000002000000000000000000000000000000200002020000000400000002";
const EXT_P2: &str = "0001020000008000000002514149b95c26c4ab994f8e894e29f1b75ce22831a728d8a893bf11bb28ba93e60000000300000000000000020000000000000000000000000000002000000003ae3b655e085d1c4939f8a6a3f8f7795c0b6b16ddd390d97ddce6f8217c1d2af6000000040000000000000003000000000000000000000000000000210002020000000400000002";
const EXT_CONFIRMED: &str = "0003000000002800000000000000025e392038c897f3c971f4102fe9a963da02afe21fa6b46d9800ee6c77f88247d0";
const HISTORY_COPY: &str = "0001000000002400000002514149b95c26c4ab994f8e894e29f1b75ce22831a728d8a893bf11bb28ba93e6";
const HISTORY_CONFIRMED: &str = "0002000000004800000002514149b95c26c4ab994f8e894e29f1b75ce22831a728d8a893bf11bb28ba93e600000003ae3b655e085d1c4939f8a6a3f8f7795c0b6b16ddd390d97ddce6f8217c1d2af6";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(text: &str) -> Vec<u8> {
    (0..text.len()).step_by(2).map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap()).collect()
}

fn unhex32(text: &str) -> [u8; 32] {
    unhex(text).try_into().unwrap()
}

fn k_entry_anchor() -> [u8; 32] {
    k_entry(&manifest_secret(&KEY_3))
}

fn k_entry_set() -> [u8; 32] {
    k_entry(&manifest_secret(&KEY_4))
}

fn anchor() -> Manifest {
    Manifest { project: PROJECT, epoch: 2, s: 2, mepoch: 1, count: 6, root: unhex32(ROOT_OF_SIX), ext: vec![] }
}

fn ext(provisional: &Provisional) -> Vec<u8> {
    ext_bytes(&provisional.entries()).unwrap()
}

/// The anchor A at (2, 1), the "Manifest" vector; P at (3, 2) re-anchoring it, its type 2 the
/// anchor's s 2; P2 at (4, 3) re-anchoring P after a key change; C at (4, 4), the bridge's
/// confirmation of both, restaging the claims.
struct Line {
    element_1: Pending,
    p: Manifest,
    mac_p: [u8; 32],
    element_2: Pending,
    p2: Manifest,
    mac_p2: [u8; 32],
    records: [Record; 2],
    c: Manifest,
}

fn line() -> Line {
    let a = anchor();
    let element_1 = Pending { anchor_epoch: 2, digest: anchor_digest(PROJECT, &a, &unhex32(MAC_1)), epoch: 3, mepoch: 2, history: Uuid::from_u128(0x20) };
    let at_p = Provisional { pending: vec![element_1], claims_at: Some(2), confirmed: None };
    let p = Manifest { epoch: 3, s: 3, mepoch: 2, ext: ext(&at_p), ..a.clone() };
    let mac_p = p.mac(&KEY_3);
    let element_2 = Pending { anchor_epoch: 3, digest: anchor_digest(PROJECT, &p, &mac_p), epoch: 4, mepoch: 3, history: Uuid::from_u128(0x21) };
    let at_p2 = Provisional { pending: vec![element_1, element_2], ..at_p };
    let p2 = Manifest { epoch: 4, s: 4, mepoch: 3, ext: ext(&at_p2), ..a.clone() };
    let mac_p2 = p2.mac(&KEY_4);
    let records = [element_1.record(&KEY_2, PROJECT, &mac_p), element_2.record(&KEY_3, PROJECT, &mac_p2)];
    let confirmed = Provisional { claims_at: None, ..at_p2.confirm(&records).unwrap() };
    let c = Manifest { epoch: 4, s: 4, mepoch: 4, ext: ext(&confirmed), ..a };
    Line { element_1, p, mac_p, element_2, p2, mac_p2, records, c }
}

fn pin_of(manifest: &Manifest, mac: [u8; 32]) -> Pin {
    Pin { epoch: manifest.epoch, mepoch: manifest.mepoch, mac, ext: manifest.ext.clone() }
}

fn about_no_row(ext: Vec<ExtEntry>) -> History {
    History { summary: String::new(), actor: None, action: None, at: 1, ext }
}

#[test]
fn the_provisional_types_match_their_known_answers() {
    let line = line();
    assert_eq!(hex(&anchor().bytes()), MANIFEST_1);
    assert_eq!(hex(&anchor_digest(PROJECT, &anchor(), &unhex32(MAC_1))), DIGEST_1);
    assert_eq!(hex(&k_provisional(&KEY_2)), K_PROVISIONAL_2);
    assert_eq!(hex(&line.element_1.bytes()), ELEMENT_1);
    assert_eq!(hex(&line.p.ext), EXT_P);
    assert_eq!(hex(&line.mac_p), MAC_P);
    assert_eq!(hex(&line.element_1.tag(&KEY_2, PROJECT, &line.mac_p)), TAG_1);
    assert_eq!(hex(&line.records[0]), RECORD_1);
    assert_eq!(hex(&line.element_2.digest), DIGEST_2);
    assert_eq!(hex(&line.p2.ext), EXT_P2);
    assert_eq!(hex(&line.mac_p2), MAC_P2);
    assert_eq!(hex(&line.records[1]), RECORD_2);
    assert_eq!(hex(&chain([0; 32], &line.records[..1])), CHAIN_1);
    assert_eq!(hex(&chain(unhex32(CHAIN_1), &line.records[1..])), CHAIN_2);
    assert_eq!(chain([0; 32], &line.records), unhex32(CHAIN_2));
    assert_eq!(hex(&line.c.ext), EXT_CONFIRMED);
    assert_eq!(hex(&ext_bytes(&[anchor_copy(&line.element_1)]).unwrap()), HISTORY_COPY);
    assert_eq!(hex(&ext_bytes(&[anchor_confirmed(&line.records)]).unwrap()), HISTORY_CONFIRMED);

    let mut message = Vec::new();
    for field in [&b"counted/v2/anchor-copy"[..], PROJECT.as_bytes(), &anchor().bytes(), &unhex(MAC_1)] {
        push_field(&mut message, field);
    }
    assert_eq!(anchor_digest(PROJECT, &anchor(), &unhex32(MAC_1)), <[u8; 32]>::from(Sha256::digest(&message)));
    assert_eq!(&line.records[0][..48], &line.element_1.bytes()[..48], "a record's first 48 bytes are its element's");
    assert_eq!(&line.records[0][48..], &line.element_1.tag(&KEY_2, PROJECT, &line.mac_p));
}

#[test]
fn the_provisional_types_read_back_as_written() {
    let line = line();
    let at_p2 = Provisional::read(&line.p2.ext, 4, 4).unwrap();
    assert_eq!(at_p2, Provisional { pending: vec![line.element_1, line.element_2], claims_at: Some(2), confirmed: None });
    assert_eq!(ext(&at_p2), line.p2.ext);
    let at_c = Provisional::read(&line.c.ext, 4, 4).unwrap();
    assert_eq!(at_c, Provisional { pending: vec![], claims_at: None, confirmed: Some((2, unhex32(CHAIN_2))) });
    assert_eq!(Provisional::read(&[], 4, 4), Ok(Provisional::default()));
    assert_eq!(Provisional::read(&line.c.ext, 5, 5), Ok(at_c), "a confirmation in the rebuild owed after a later key change, s moved");
    let unknown = ext_bytes(&[ExtEntry { ty: 4, flags: 0, value: vec![1] }]).unwrap();
    assert_eq!(Provisional::read(&unknown, 4, 4), Ok(Provisional::default()), "another type is not this map's");
}

fn entry(ty: u16, flags: u8, value: Vec<u8>) -> Vec<u8> {
    ext_bytes(&[ExtEntry { ty, flags, value }]).unwrap()
}

#[test]
fn the_provisional_types_are_refused_in_any_other_form() {
    let line = line();
    let element = |anchor_epoch: u32, epoch: u32, mepoch: u64, history: u128| Pending { anchor_epoch, epoch, mepoch, history: Uuid::from_u128(history), ..line.element_1 }.bytes().to_vec();
    let good = element(2, 3, 2, 0x20);
    let refused = [
        ("type 1 empty", entry(1, 2, vec![])),
        ("type 1 short", entry(1, 2, good[..63].to_vec())),
        ("type 1 long", entry(1, 2, [good.clone(), vec![0]].concat())),
        ("type 1 flags 0", entry(1, 0, good.clone())),
        ("type 1 flags 1", entry(1, 1, good.clone())),
        ("e_A repeated", entry(1, 2, [good.clone(), good.clone()].concat())),
        ("e_A descending", entry(1, 2, [element(2, 4, 3, 0x21), element(1, 3, 2, 0x20)].concat())),
        ("e_P at e_A", entry(1, 2, element(3, 3, 2, 0x20))),
        ("e_P below e_A", entry(1, 2, element(3, 2, 2, 0x20))),
        ("e_P above e", entry(1, 2, element(2, 5, 2, 0x20))),
        ("mepoch_P 0", entry(1, 2, element(2, 3, 0, 0x20))),
        ("mepoch_P 2^63", entry(1, 2, element(2, 3, MAX_REV + 1, 0x20))),
        ("eid_H nil", entry(1, 2, element(2, 3, 2, 0))),
        ("type 2 short", entry(2, 2, vec![0, 0, 2])),
        ("type 2 long", entry(2, 2, vec![0, 0, 0, 2, 0])),
        ("type 2 above e", entry(2, 2, 5u32.to_be_bytes().to_vec())),
        ("type 2 above s", entry(2, 2, 4u32.to_be_bytes().to_vec())),
        ("type 2 flags 0", entry(2, 0, 2u32.to_be_bytes().to_vec())),
        ("type 3 short", entry(3, 0, vec![0; 39])),
        ("type 3 long", entry(3, 0, vec![0; 41])),
        ("type 3 n 0", entry(3, 0, vec![0; 40])),
        ("type 3 n 2^63", entry(3, 0, [(MAX_REV + 1).to_be_bytes().to_vec(), vec![0; 32]].concat())),
        ("type 3 flags 2", entry(3, 2, [1u64.to_be_bytes().to_vec(), vec![0; 32]].concat())),
        ("type 3 flags 1", entry(3, 1, [1u64.to_be_bytes().to_vec(), vec![0; 32]].concat())),
    ];
    for (what, bytes) in refused {
        assert_eq!(Provisional::read(&bytes, 4, 3), Err(Refused::Malformed), "{what}");
        let served = Manifest { epoch: 4, s: 3, mepoch: 3, ext: bytes, ..anchor() };
        assert_eq!(check_manifest(None, None, PROJECT, 4, &KEY_4, &served, &served.mac(&KEY_4)), Err(Refused::Malformed), "{what}");
    }
    let s_above_e = Manifest { epoch: 4, s: 5, mepoch: 3, ext: entry(2, 2, 4u32.to_be_bytes().to_vec()), ..anchor() };
    assert_eq!(check_manifest(None, None, PROJECT, 4, &KEY_4, &s_above_e, &s_above_e.mac(&KEY_4)), Err(Refused::Malformed), "s above e");
    assert!(Provisional::read(&entry(1, 2, [element(1, 2, 1, 0x1f), element(2, 4, 3, 0x20)].concat()), 4, 3).is_ok());
    assert!(Provisional::read(&entry(2, 2, 3u32.to_be_bytes().to_vec()), 4, 3).is_ok(), "s_claim at s");
    assert_eq!(Provisional::read(&entry(2, 2, 4u32.to_be_bytes().to_vec()), 4, 3), Err(Refused::Malformed), "s_claim above s");
    assert!(Provisional::read(&entry(3, 0, [MAX_REV.to_be_bytes().to_vec(), vec![0; 32]].concat()), 4, 3).is_ok());
}

#[test]
fn a_manifest_with_type_1_is_accepted_once_the_types_are_understood() {
    let line = line();
    let check = |pinned: Option<Pin>, manifest: &Manifest, key: &[u8; 32], mac: &[u8; 32]| check_manifest(pinned, None, PROJECT, manifest.epoch, key, manifest, mac);
    assert_eq!(check(None, &line.p, &KEY_3, &line.mac_p), Ok(Checked::Pin(pin_of(&line.p, line.mac_p))));
    assert_eq!(check(None, &line.p2, &KEY_4, &line.mac_p2), Ok(Checked::Pin(pin_of(&line.p2, line.mac_p2))));
    let mac_c = line.c.mac(&KEY_4);
    assert_eq!(check(Some(pin_of(&line.p2, line.mac_p2)), &line.c, &KEY_4, &mac_c), Ok(Checked::Pin(pin_of(&line.c, mac_c))));
    let newer = Manifest { ext: [line.p.ext.clone(), entry(4, 2, vec![])].concat(), ..line.p.clone() };
    let mac = newer.mac(&KEY_3);
    assert_eq!(check(None, &newer, &KEY_3, &mac), Err(Refused::Newer(pin_of(&newer, mac))), "another flags-2 type still hides it");
}

#[test]
fn a_pin_and_a_floor_keep_their_manifests_ext() {
    let line = line();
    let Ok(Checked::Pin(pin)) = check_manifest(None, None, PROJECT, 3, &KEY_3, &line.p, &line.mac_p) else { panic!("accepted") };
    assert_eq!(pin.ext, line.p.ext);
    let hidden = Manifest { mepoch: 3, ext: entry(4, 2, vec![]), ..line.p.clone() };
    let Err(Refused::Newer(floor)) = check_manifest(Some(pin.clone()), None, PROJECT, 3, &KEY_3, &hidden, &hidden.mac(&KEY_3)) else { panic!("hidden") };
    assert_eq!(floor.ext, hidden.ext);
    let anchor = anchor();
    let Ok(Checked::Pin(anchor_pin)) = check_anchor(None, None, PROJECT, 3, Some(0), Some(&KEY_2), &anchor, &unhex32(MAC_1), true) else { panic!("anchor") };
    assert_eq!(anchor_pin, pin_of(&anchor, unhex32(MAC_1)));
}

#[test]
fn the_writer_and_the_confirmer_are_named_by_their_history_entries() {
    let line = line();
    let history = Entry::new(&k_entry_set(), "history", Some(line.element_1.history.into()), None, &[0x31; 32], 2).unwrap();
    let set = vec![history.clone()];
    let written = about_no_row(vec![anchor_copy(&line.element_1)]);
    assert!(names_writer(&set, &written, &line.element_1));
    assert!(!names_writer(&set, &written, &line.element_2), "another element");
    assert!(!names_writer(&[], &written, &line.element_1), "eid_H not in P's list");
    let other_row = Entry::new(&k_entry_set(), "history", Some(Uuid::from_u128(0x22).into()), None, &[0x31; 32], 2).unwrap();
    assert!(!names_writer(&[other_row], &written, &line.element_1));
    let about_a_row = History { action: Some((Action::Created, Target { row: Described::Project, rev: Some(1), ext: vec![] })), ..written.clone() };
    assert!(!names_writer(&set, &about_a_row, &line.element_1), "an entry about no row");
    let flagged = about_no_row(vec![ExtEntry { flags: 1, ..anchor_copy(&line.element_1) }]);
    assert!(!names_writer(&set, &flagged, &line.element_1), "flags 0");
    let stale = Pending { digest: [0; 32], ..line.element_1 };
    assert!(!names_writer(&set, &about_no_row(vec![anchor_copy(&stale)]), &line.element_1), "another digest");
    assert!(!names_writer(&set, &about_no_row(vec![]), &line.element_1));

    let confirmed = about_no_row(vec![anchor_confirmed(&line.records)]);
    assert!(names_confirmer(&confirmed, &line.records));
    assert!(!names_confirmer(&confirmed, &line.records[..1]), "exactly those e_A and digests");
    assert!(!names_confirmer(&about_no_row(vec![anchor_confirmed(&line.records[..1])]), &line.records));
    assert!(!names_confirmer(&about_no_row(vec![anchor_copy(&line.element_1)]), &line.records[..1]), "type 1 is not type 2");
    assert!(!names_confirmer(&History { action: about_a_row.action.clone(), ..confirmed }, &line.records));
}

#[test]
fn a_record_with_a_wrong_tag_is_the_server_or_the_confirmer() {
    let line = line();
    assert_eq!(check_record(&KEY_2, PROJECT, &line.records[0], &line.mac_p), Ok(()));
    assert_eq!(check_record(&KEY_3, PROJECT, &line.records[1], &line.mac_p2), Ok(()));
    assert_eq!(check_record(&KEY_3, PROJECT, &line.records[0], &line.mac_p), Err(Refused::Tag), "under another epoch's key");
    assert_eq!(check_record(&KEY_2, PROJECT, &line.records[0], &line.mac_p2), Err(Refused::Tag), "for another set");
    assert_eq!(check_record(&KEY_2, Uuid::from_u128(2), &line.records[0], &line.mac_p), Err(Refused::Tag));
    for at in 0..80 {
        let mut flipped = line.records[0];
        flipped[at] ^= 1;
        if at >= 4 {
            assert_eq!(check_record(&KEY_2, PROJECT, &flipped, &line.mac_p), Err(Refused::Tag), "byte {at}");
        }
    }
}

#[test]
fn a_confirmation_drops_its_elements_and_extends_the_chain() {
    let line = line();
    let at_p2 = Provisional::read(&line.p2.ext, 4, 4).unwrap();
    let first = at_p2.confirm(&line.records[..1]).unwrap();
    assert_eq!(first, Provisional { pending: vec![line.element_2], claims_at: Some(2), confirmed: Some((1, unhex32(CHAIN_1))) });
    let second = first.confirm(&line.records[1..]).unwrap();
    assert_eq!(second, Provisional { pending: vec![], claims_at: Some(2), confirmed: Some((2, unhex32(CHAIN_2))) });
    assert_eq!(at_p2.confirm(&line.records), Ok(second));
    assert_eq!(at_p2.confirm(&[line.records[1], line.records[0]]), Err(Refused::Malformed), "in their type-1 order");
    assert_eq!(at_p2.confirm(&[]), Err(Refused::Malformed));
    assert_eq!(at_p2.confirm(&[line.records[0], line.records[0]]), Err(Refused::Malformed));
    assert_eq!(first.confirm(&line.records[..1]), Err(Refused::Malformed), "an element already confirmed");
}

#[test]
fn a_later_manifest_keeps_every_pinned_element_and_record() {
    let line = line();
    let (pin_p, pin_c) = (pin_of(&line.p, line.mac_p), pin_of(&line.c, [0; 32]));
    assert_eq!(check_kept(&pin_p, &line.p2, &[]), Ok(()), "an element appended after P's");
    assert_eq!(check_kept(&pin_p, &line.c, &line.records), Ok(()), "dropped with its record in the chain");
    assert_eq!(check_kept(&pin_p, &line.c, &line.records[1..]), Err(Refused::Dropped));
    assert_eq!(check_kept(&pin_p, &line.c, &[line.records[1], line.records[0]]), Err(Refused::Dropped));
    let dropped = Manifest { ext: vec![], ..line.c.clone() };
    assert_eq!(check_kept(&pin_p, &dropped, &[]), Err(Refused::Dropped), "a later manifest without a pinned element");
    let changed = Pending { digest: [0x55; 32], ..line.element_1 };
    let moved = Manifest { ext: ext(&Provisional { pending: vec![changed], claims_at: Some(2), confirmed: None }), ..line.p2.clone() };
    assert_eq!(check_kept(&pin_p, &moved, &[]), Err(Refused::Dropped), "an element changed");
    assert_eq!(check_kept(&pin_p, &line.c, &[line.records[0], Pending { mepoch: 9, ..line.element_2 }.record(&KEY_3, PROJECT, &line.mac_p2)]), Err(Refused::Dropped), "records that do not reach chain_n");

    assert_eq!(check_kept(&pin_c, &line.c, &line.records), Ok(()), "every record served from the first, as check_copy takes them");
    assert_eq!(check_copy(PROJECT, &KEY_2, &line.element_1, &anchor(), &unhex32(MAC_1), Some(&pin_c), None, &line.records), Ok(()));
    assert_eq!(check_kept(&pin_c, &Manifest { ext: vec![], ..line.c.clone() }, &line.records), Err(Refused::Dropped), "type 3 gone");
    let lower = Provisional { confirmed: Some((1, unhex32(CHAIN_1))), ..Provisional::default() };
    assert_eq!(check_kept(&pin_c, &Manifest { ext: ext(&lower), ..line.c.clone() }, &line.records[..1]), Err(Refused::Dropped), "a lower n");
    let third = Pending { anchor_epoch: 4, epoch: 5, mepoch: 5, ..line.element_2 }.record(&KEY_4, PROJECT, &[0x5f; 32]);
    let extended = Provisional { confirmed: Some((3, chain(unhex32(CHAIN_2), &[third]))), ..Provisional::default() };
    let next = Manifest { epoch: 5, mepoch: 6, ext: ext(&extended), ..line.c.clone() };
    let all = [line.records[0], line.records[1], third];
    assert_eq!(check_kept(&pin_c, &next, &all), Ok(()), "reached from the pinned chain by the records after its n-th");
    assert_eq!(check_kept(&pin_c, &next, &[third]), Err(Refused::Dropped), "fewer than the pinned n");
    assert_eq!(check_kept(&pin_c, &next, &line.records), Err(Refused::Dropped));
    let forked = Provisional { confirmed: Some((3, [0x66; 32])), ..Provisional::default() };
    assert_eq!(check_kept(&pin_c, &Manifest { ext: ext(&forked), ..next.clone() }, &all), Err(Refused::Dropped));
    let half = pin_of(&Manifest { ext: ext(&Provisional { pending: vec![line.element_2], claims_at: Some(2), confirmed: Some((1, unhex32(CHAIN_1))) }), ..line.p2.clone() }, [0; 32]);
    assert_eq!(check_kept(&half, &line.c, &line.records), Ok(()));
    let none_new = Manifest { ext: ext(&Provisional { confirmed: Some((1, unhex32(CHAIN_1))), ..Provisional::default() }), ..line.c.clone() };
    assert_eq!(check_kept(&half, &none_new, &line.records[1..]), Err(Refused::Dropped), "a record before the pinned n holds no element");
    assert_eq!(check_kept(&pin_of(&anchor(), unhex32(MAC_1)), &line.p, &[]), Ok(()), "nothing pinned");
}

#[test]
fn the_copy_check_compares_the_pin_and_the_floor_at_e_m_only() {
    let line = line();
    let (anchor, mac) = (anchor(), unhex32(MAC_1));
    let copy = |pinned: Option<&Pin>, floor: Option<&Pin>, records: &[Record]| check_copy(PROJECT, &KEY_2, &line.element_1, &anchor, &mac, pinned, floor, records);
    let at = |epoch: u32, mepoch: u64, mac: [u8; 32]| Pin { epoch, mepoch, mac, ext: vec![] };

    assert_eq!(copy(None, None, &[]), Ok(()));
    for held in [at(1, MAX_REV, [1; 32]), at(2, 1, mac), at(2, 0, [1; 32])] {
        assert_eq!(copy(Some(&held), None, &[]), Ok(()), "{held:?}");
        assert_eq!(copy(None, Some(&held), &[]), Ok(()), "{held:?}");
    }
    for (held, refused) in [(at(2, 2, [1; 32]), Refused::Rollback), (at(2, 1, [1; 32]), Refused::Fork), (at(3, 1, [1; 32]), Refused::Rollback)] {
        assert_eq!(copy(Some(&held), None, &[]), Err(refused.clone()), "pin {held:?}");
        assert_eq!(copy(None, Some(&held), &[]), Err(refused.clone()), "floor {held:?}");
        assert_eq!(copy(Some(&at(1, 1, [1; 32])), Some(&held), &[]), Err(refused), "floor beside a low pin {held:?}");
    }

    let pinned_p = pin_of(&line.p, line.mac_p);
    assert_eq!(copy(Some(&pinned_p), None, &[]), Ok(()), "a device that pinned a manifest carrying this copy");
    assert_eq!(copy(None, Some(&pinned_p), &[]), Ok(()), "a floor an older build took from P");
    assert_eq!(copy(Some(&pin_of(&line.p2, line.mac_p2)), None, &[]), Ok(()));
    let pinned_c = pin_of(&line.c, [0x44; 32]);
    assert_eq!(copy(Some(&pinned_c), None, &line.records), Ok(()), "a pin at c from a manifest whose type 3 chains the copy's record");
    assert_eq!(copy(Some(&pinned_c), None, &line.records[..1]), Err(Refused::Rollback), "records that do not reach chain_n");
    assert_eq!(copy(Some(&pinned_c), None, &[]), Err(Refused::Rollback));
    assert_eq!(copy(Some(&pin_of(&Manifest { ext: vec![], ..line.c.clone() }, [0x44; 32])), None, &line.records), Err(Refused::Rollback), "above e_M from a manifest without this copy");
    assert_eq!(copy(Some(&at(2, 5, [1; 32])), None, &line.records), Err(Refused::Rollback), "a later device with a higher pin at e_M reports the copy a record names");

    let later = Manifest { mepoch: 2, ..anchor.clone() };
    let later_mac = later.mac(&KEY_2);
    assert_eq!(check_copy(PROJECT, &KEY_2, &line.element_1, &later, &later_mac, None, None, &[]), Err(Refused::Digest), "a set naming a stale anchor");
    let mut flipped = mac;
    flipped[0] ^= 1;
    assert_eq!(check_copy(PROJECT, &KEY_2, &line.element_1, &anchor, &flipped, None, None, &[]), Err(Refused::Digest));
    let unverified = Pending { digest: anchor_digest(PROJECT, &anchor, &flipped), ..line.element_1 };
    assert_eq!(check_copy(PROJECT, &KEY_2, &unverified, &anchor, &flipped, None, None, &[]), Err(Refused::Mac), "the copy's mac under K_{{e_M}}");
    assert_eq!(check_copy(PROJECT, &KEY_3, &line.element_1, &anchor, &mac, None, None, &[]), Err(Refused::Mac));
    let elsewhere = Pending { anchor_epoch: 1, ..line.element_1 };
    assert_eq!(check_copy(PROJECT, &KEY_2, &elsewhere, &anchor, &mac, None, None, &[]), Err(Refused::Digest), "a copy at another epoch than e_A");

    let wrong_chain = Pin { ext: ext(&Provisional { confirmed: Some((2, [0x66; 32])), ..Provisional::default() }), ..pinned_c.clone() };
    assert_eq!(copy(Some(&wrong_chain), None, &line.records), Err(Refused::Rollback), "n records whose chain is not chain_n");
    let other_copy = Pin { ext: ext(&Provisional { confirmed: Some((1, chain([0; 32], &line.records[1..]))), ..Provisional::default() }), ..pinned_c.clone() };
    assert_eq!(copy(Some(&other_copy), None, &line.records[1..]), Err(Refused::Rollback), "a valid chain whose records name another copy");
}

fn listed(k_entry: &[u8; 32], rows: &[(&str, u128, Option<u64>, u8)]) -> Vec<Entry> {
    let mut entries: Vec<Entry> = rows.iter().map(|(slot, id, rev, hash)| Entry::new(k_entry, slot, (*id != 0).then(|| Uuid::from_u128(*id).into()), *rev, &[*hash; 32], 2).unwrap()).collect();
    entries.sort_by_key(Entry::key);
    entries
}

fn listed_manifest(epoch: u32, entries: &[Entry]) -> (Manifest, Vec<Vec<u8>>) {
    (Manifest { project: PROJECT, epoch, s: epoch, mepoch: 2, count: entries.len() as u64, root: root(entries).unwrap(), ext: vec![] }, entries.iter().map(Entry::bytes).collect())
}

const ROWS: [(&str, u128, Option<u64>, u8); 4] = [("project", 0, Some(1), 0xa1), ("participant", 0xb, Some(1), 0xa2), ("expense", 0xa, Some(3), 0xa3), ("history", 0x10, None, 0xa4)];
const PRIOR_K_ENTRY: [u8; 32] = [0x24; 32];

fn hash_of(entry: &Entry) -> Option<[u8; 32]> {
    ROWS.iter().find(|(slot, id, _, _)| key(slot, (*id != 0).then(|| Uuid::from_u128(*id).into())) == entry.key()).map(|(_, _, _, hash)| [*hash; 32])
}

fn opened(entry: &Entry) -> Option<Served> {
    hash_of(entry).map(Served::Row)
}

fn replaced(entries: &[Entry], slot: &str, by: impl Fn(&Entry) -> Entry) -> Vec<Entry> {
    entries.iter().map(|entry| if entry.slot == slot { by(entry) } else { entry.clone() }).collect()
}

#[test]
fn a_provisional_set_mirrors_its_anchor_list_but_for_its_written_and_readdressed_keys() {
    let anchor = listed(&k_entry_anchor(), &ROWS);
    let mut set = listed(&k_entry_set(), &ROWS);
    let history = Entry::new(&k_entry_set(), "history", Some(Uuid::from_u128(0x20).into()), None, &[0x31; 32], 2).unwrap();
    set.push(history.clone());
    set.sort_by_key(Entry::key);
    let carried_key = key("expense", Some(Uuid::from_u128(0xa).into()));
    let stored = anchor.iter().find(|entry| entry.key() == carried_key).unwrap().bytes();
    let set = replaced(&set, "expense", |_| Entry::carried(&k_entry_set(), &stored).unwrap());
    let cannot_open = |entry: &Entry| if entry.key() == carried_key { None } else { opened(entry) };
    let (a, a_list) = listed_manifest(2, &anchor);
    let check = |set: &[Entry], written: &[[u8; 32]], readdressed: &[[u8; 32]], open: &dyn Fn(&Entry) -> Option<Served>| {
        let (p, p_list) = listed_manifest(3, set);
        check_mirror((&a, &a_list), (&p, &p_list), written, readdressed, (&k_entry_anchor(), &k_entry_set()), open)
    };
    let written = [history.key()];
    assert_eq!(check(&set, &written, &[], &cannot_open), Ok(()));
    assert_eq!(check(&set, &[], &[], &cannot_open), Err(Refused::Mirror), "the history row its element names");
    assert_eq!(check(&set, &written, &[], &opened), Ok(()), "a row its writer could not open, carried, which the bridge can");

    let participant = key("participant", Some(Uuid::from_u128(0xb).into()));
    let without: Vec<Entry> = set.iter().filter(|entry| entry.slot != "participant").cloned().collect();
    assert_eq!(check(&without, &written, &[], &cannot_open), Err(Refused::Mirror), "a row dropped");
    assert_eq!(check(&without, &[history.key(), participant], &[], &cannot_open), Err(Refused::Mirror), "a row its request writes is still there");
    assert_eq!(check(&without, &written, &[participant], &cannot_open), Ok(()), "a row re-addressed away");
    let added = listed(&k_entry_set(), &[("rule", 0x11, Some(1), 0xa5)]).remove(0);
    let mut with = set.clone();
    with.push(added.clone());
    with.sort_by_key(Entry::key);
    assert_eq!(check(&with, &written, &[], &cannot_open), Err(Refused::Mirror), "a row added");
    assert_eq!(check(&with, &[history.key(), added.key()], &[], &cannot_open), Ok(()), "a row its request writes");
    assert_eq!(check(&with, &written, &[added.key()], &cannot_open), Ok(()), "a row re-addressed to");
    let at_rev = |rev: u64| replaced(&set, "participant", |entry| Entry::new(&k_entry_set(), "participant", entry.id, Some(rev), &[0xb2; 32], 2).unwrap());
    assert_eq!(check(&at_rev(2), &written, &[], &cannot_open), Err(Refused::Mirror), "rev for rev");
    assert_eq!(check(&at_rev(2), &[history.key(), participant], &[], &cannot_open), Ok(()), "a row its request writes, at a higher rev");
    let expense_below = replaced(&set, "expense", |entry| Entry::new(&k_entry_set(), "expense", entry.id, Some(2), &[0xb3; 32], 2).unwrap());
    assert_eq!(check(&expense_below, &[history.key(), carried_key], &[], &cannot_open), Err(Refused::Mirror), "a row its request writes, below the anchor's rev");

    let remaced = replaced(&set, "participant", |entry| Entry::new(&k_entry_set(), "participant", entry.id, Some(1), &[0xb2; 32], 2).unwrap());
    assert_eq!(check(&remaced, &written, &[], &cannot_open), Err(Refused::Mirror), "another version hash than the one served");
    let claims_b2 = |entry: &Entry| if entry.slot == "participant" { Some(Served::Row([0xb2; 32])) } else { cannot_open(entry) };
    assert_eq!(check(&remaced, &written, &[], &claims_b2), Err(Refused::Mirror), "the hash P MACed, which the anchor's entry does not");
    let verified_b2 = |entry: &Entry| if entry.slot == "participant" { Some(Served::Verified([0xb2; 32])) } else { cannot_open(entry) };
    assert_eq!(check(&remaced, &written, &[], &verified_b2), Ok(()), "one the caller verified against the anchor");
    let other_fmt = replaced(&set, "participant", |entry| Entry::new(&k_entry_set(), "participant", entry.id, Some(1), &[0xa2; 32], 1).unwrap());
    assert_eq!(check(&other_fmt, &written, &[], &cannot_open), Err(Refused::Mirror), "fmt for fmt");
    let recarried = replaced(&set, "expense", |_| Entry::carried(&k_entry_anchor(), &stored).unwrap());
    assert_eq!(check(&recarried, &written, &[], &cannot_open), Err(Refused::Mirror), "carried under another key");

    let (p, mut p_list) = listed_manifest(3, &set);
    p_list.pop();
    assert_eq!(check_mirror((&a, &a_list), (&p, &p_list), &written, &[], (&k_entry_anchor(), &k_entry_set()), cannot_open), Err(Refused::Count));
    let (_, other_list) = listed_manifest(3, &at_rev(2));
    assert_eq!(check_mirror((&a, &a_list), (&p, &other_list), &written, &[], (&k_entry_anchor(), &k_entry_set()), cannot_open), Err(Refused::Root));
}

#[test]
fn an_anchor_that_carried_a_row_mirrors_into_a_set_that_opens_it() {
    let prior = listed(&PRIOR_K_ENTRY, &ROWS);
    let carried_key = key("expense", Some(Uuid::from_u128(0xa).into()));
    let anchor = replaced(&listed(&k_entry_anchor(), &ROWS), "expense", |_| Entry::carried(&k_entry_anchor(), &prior.iter().find(|entry| entry.key() == carried_key).unwrap().bytes()).unwrap());
    let set = listed(&k_entry_set(), &ROWS);
    let (a, a_list) = listed_manifest(2, &anchor);
    let (p, p_list) = listed_manifest(3, &set);
    let verified = |entry: &Entry| hash_of(entry).map(|hash| if entry.key() == carried_key { Served::Verified(hash) } else { Served::Row(hash) });
    assert_eq!(check_mirror((&a, &a_list), (&p, &p_list), &[], &[], (&k_entry_anchor(), &k_entry_set()), verified), Ok(()), "its hash verified through the carried chain");
    assert_eq!(check_mirror((&a, &a_list), (&p, &p_list), &[], &[], (&k_entry_anchor(), &k_entry_set()), opened), Err(Refused::Mirror), "a raw hash never matches a carried MAC");
}


#[test]
fn a_device_that_keeps_a_list_takes_no_set_below_it() {
    let kept = listed(&k_entry_anchor(), &ROWS);
    assert_eq!(check_not_below(&kept, &listed(&k_entry_set(), &ROWS)), Ok(()));
    let mut above = ROWS;
    above[2].2 = Some(4);
    assert_eq!(check_not_below(&kept, &listed(&k_entry_set(), &above)), Ok(()));
    let mut below = ROWS;
    below[2].2 = Some(2);
    assert_eq!(check_not_below(&kept, &listed(&k_entry_set(), &below)), Err(Refused::Rollback), "a row below its pinned rev");
    assert_eq!(check_not_below(&kept, &listed(&k_entry_set(), &ROWS[..3])), Err(Refused::Rollback), "an entry left out");
    assert_eq!(check_not_below(&kept, &listed(&k_entry_set(), &[ROWS[0], ROWS[1], ROWS[2], ROWS[3], ("rule", 0x11, Some(1), 0xa5)])), Ok(()));
}

fn history_row(id: u128) -> Entry {
    Entry::new(&k_entry_set(), "history", Some(Uuid::from_u128(id).into()), None, &[0x31; 32], 2).unwrap()
}

fn row_of(entry: &Entry) -> Row<'static> {
    Row { slot: entry.slot, id: entry.id, rev: entry.rev, fmt: entry.fmt }
}

fn served_row(entry: &Entry) -> Option<(Row<'static>, [u8; 32])> {
    hash_of(entry).map(|hash| (row_of(entry), hash))
}

const EXPENSE: u128 = 0xa;

/// SPEC §16, backlog 0.252 (b) with 0.278, 0.293: the anchor at 3 of `rows`, c's rebuild, and e's set
/// at 4 over it, e opening every row `open` gives, written with its history row and `written`.
fn heal_set(rows: &[(&str, u128, Option<u64>, u8)], ext: Vec<u8>, held: (Option<Pin>, Option<Pin>), written: &[Entry], open: impl Fn(&Entry) -> Option<(Row<'static>, [u8; 32])>) -> (Manifest, [u8; 32], Vec<Vec<u8>>, Result<Set, Refused>) {
    let (a, a_list) = listed_manifest(3, &listed(&k_entry_anchor(), rows));
    let a = Manifest { ext, ..a };
    let a_mac = a.mac(&KEY_3);
    let written = [&[history_row(0x20)], written].concat();
    let set = provisional_set(PROJECT, held, (&a, &a_mac, &a_list), None, |_| None, 4, &KEY_4, Uuid::from_u128(0x20), &written, open);
    (a, a_mac, a_list, set)
}

#[test]
fn a_self_heals_provisional_set_mirrors_the_anchor_it_cannot_check() {
    let anchor_list = listed(&k_entry_anchor(), &ROWS);
    let (a, a_list) = listed_manifest(3, &anchor_list);
    let a_mac = a.mac(&KEY_3);
    let eid_h = Uuid::from_u128(0x20);
    let carried_key = key("expense", Some(Uuid::from_u128(EXPENSE).into()));
    let cannot_open = |entry: &Entry| if entry.key() == carried_key { None } else { served_row(entry) };
    let build = |served: &[Vec<u8>], epoch: u32, written: &[Entry]| provisional_set(PROJECT, (None, None), (&a, &a_mac, served), None, |_| None, epoch, &KEY_4, eid_h, written, cannot_open);
    let set = build(&a_list, 4, &[history_row(0x20)]).unwrap();

    let element = Pending { anchor_epoch: 3, digest: anchor_digest(PROJECT, &a, &a_mac), epoch: 4, mepoch: 3, history: eid_h };
    assert_eq!(set.pending, element);
    assert_eq!((set.manifest.project, set.manifest.epoch, set.manifest.s, set.manifest.mepoch, set.manifest.count), (PROJECT, 4, 4, 3, 5), "a rebuild's s is its epoch");
    assert_eq!(set.mac, set.manifest.mac(&KEY_4));
    assert_eq!(Provisional::read(&set.manifest.ext, 4, 4), Ok(Provisional { pending: vec![element], claims_at: Some(3), confirmed: None }), "type 2 the anchor's s");
    let p_list: Vec<Vec<u8>> = set.list.iter().map(Entry::bytes).collect();
    assert_eq!(read_list(&set.manifest, &p_list), Ok(set.list.clone()));
    let stored = anchor_list.iter().find(|entry| entry.key() == carried_key).unwrap().bytes();
    assert!(set.list.contains(&Entry::carried(&k_entry_set(), &stored).unwrap()), "the row it cannot open carried");
    assert!(set.list.contains(&history_row(0x20)));
    assert_eq!(check_mirror((&a, &a_list), (&set.manifest, &p_list), &[history_row(0x20).key()], &[], (&k_entry_anchor(), &k_entry_set()), opened), Ok(()), "a bridge's check of the kept lists");
    assert_eq!(check_copy(PROJECT, &KEY_3, &element, &a, &a_mac, None, None, &[]), Ok(()), "and of the anchor's copy");
    assert!(names_writer(&set.list, &about_no_row(vec![anchor_copy(&element)]), &element), "its history row names the writer");
    assert_eq!(check_manifest(None, None, PROJECT, 4, &KEY_4, &set.manifest, &set.mac).map(|_| ()), Ok(()), "a reader at 4 accepts it");

    let rule = Entry::new(&k_entry_set(), "rule", Some(Uuid::from_u128(0x11).into()), Some(1), &[0xa5; 32], 2).unwrap();
    let participant = Entry::new(&k_entry_set(), "participant", Some(Uuid::from_u128(0xb).into()), Some(2), &[0xb2; 32], 2).unwrap();
    let writing = build(&a_list, 4, &[history_row(0x20), participant.clone(), rule.clone()]).unwrap();
    assert!(writing.list.contains(&participant) && writing.list.contains(&rule) && writing.list.len() == 6, "the rows its request writes in place of the anchor's");

    assert_eq!(build(&a_list[1..], 4, &[history_row(0x20)]), Err(Refused::Count), "a list that is not the anchor's");
    assert_eq!(build(&a_list, 4, &[history_row(0x21)]), Err(Refused::Entries), "no history row eid_H");
    assert_eq!(build(&a_list, 4, &[]), Err(Refused::Entries));
    assert_eq!(build(&a_list, 3, &[history_row(0x20)]), Err(Refused::Malformed), "not above the anchor's epoch");
}

#[test]
fn a_set_refuses_an_anchor_ext_whose_unknown_type_a_reader_would_not_write_under() {
    for flags in [1, 2] {
        let (.., set) = heal_set(&ROWS, vec![0, 4, flags, 0, 0, 0, 0], (None, None), &[], served_row);
        assert_eq!(set, Err(Refused::Malformed), "type 4, flags {flags}: P would MAC it under K_c, every reader updating for good");
    }
    let unknown = ExtEntry { ty: 4, flags: 0, value: vec![0xaa] };
    let (.., set) = heal_set(&ROWS, ext_bytes(std::slice::from_ref(&unknown)).unwrap(), (None, None), &[], served_row);
    let set = set.unwrap();
    let types = Provisional::read(&set.manifest.ext, 4, 4).unwrap();
    assert_eq!(set.manifest.ext, ext_bytes(&[types.entries(), vec![unknown]].concat()).unwrap(), "flags 0 kept, after types 1 and 2");
}

#[test]
fn a_set_refuses_an_opened_row_that_is_not_its_entrys() {
    let rows = [("project", 0, Some(1), 0xa1), ("expense", EXPENSE, Some(5), 0xa3), ("history", 0x10, None, 0xa4)];
    let served = |rev: Option<u64>, fmt: u16, id: Option<Id>| move |entry: &Entry| if entry.slot == "expense" { Some((Row { rev, fmt, id, ..row_of(entry) }, [0xa3; 32])) } else { served_row(entry) };
    let expense = Some(Uuid::from_u128(EXPENSE).into());
    assert!(heal_set(&rows, vec![], (None, None), &[], served(Some(5), 2, expense)).3.is_ok());
    assert_eq!(heal_set(&rows, vec![], (None, None), &[], served(Some(4), 2, expense)).3, Err(Refused::Row), "served at rev 4 under the anchor's rev 5");
    assert_eq!(heal_set(&rows, vec![], (None, None), &[], served(Some(5), 1, expense)).3, Err(Refused::Row), "another fmt");
    assert_eq!(heal_set(&rows, vec![], (None, None), &[], served(Some(5), 2, Some(Uuid::from_u128(0x13).into()))).3, Err(Refused::Row), "another row");
}

#[test]
fn a_set_refuses_another_projects_anchor_or_one_below_the_pin() {
    let (a, a_mac, a_list, _) = heal_set(&ROWS, vec![], (None, None), &[], served_row);
    let other = Manifest { project: Uuid::from_u128(2), ..a.clone() };
    let at = |held: (Option<Pin>, Option<Pin>), anchor: &Manifest, mac: &[u8; 32]| provisional_set(PROJECT, held, (anchor, mac, &a_list), None, |_| None, 4, &KEY_4, Uuid::from_u128(0x20), &[history_row(0x20)], served_row);
    assert_eq!(at((None, None), &other, &other.mac(&KEY_3)), Err(Refused::Project));
    let pin = |mepoch: u64, mac: [u8; 32]| Pin { epoch: 3, mepoch, mac, ext: vec![] };
    assert!(at((Some(pin(2, a_mac)), None), &a, &a_mac).is_ok(), "the anchor it pinned");
    assert!(at((Some(Pin { epoch: 2, ..pin(9, a_mac) }), None), &a, &a_mac).is_ok(), "a pin below the anchor's epoch");
    assert_eq!(at((Some(pin(5, a_mac)), None), &a, &a_mac), Err(Refused::Rollback), "below the pin");
    assert_eq!(at((None, Some(pin(5, a_mac))), &a, &a_mac), Err(Refused::Rollback), "below the floor");
    assert_eq!(at((Some(pin(2, [0x66; 32])), None), &a, &a_mac), Err(Refused::Fork));
}

#[test]
fn a_sets_type_2_is_its_anchors_s_and_an_anchor_whose_s_is_above_its_e_is_malformed() {
    let (a, _, a_list, _) = heal_set(&ROWS, vec![], (None, None), &[], served_row);
    let at = |anchor: &Manifest| provisional_set(PROJECT, (None, None), (anchor, &anchor.mac(&KEY_3), &a_list), None, |_| None, 4, &KEY_4, Uuid::from_u128(0x20), &[history_row(0x20)], served_row);
    let below = Manifest { s: 2, ..a.clone() };
    let set = at(&below).unwrap();
    assert_eq!(Provisional::read(&set.manifest.ext, 4, 4).unwrap().claims_at, Some(2), "no type 2 in the anchor: its s, not its e");
    assert_eq!(at(&Manifest { s: 4, ..a.clone() }), Err(Refused::Malformed), "an anchor whose s is above its e");
}

#[test]
fn a_set_refuses_a_written_row_below_the_anchors_rev() {
    let below = Entry::new(&k_entry_set(), "expense", Some(Uuid::from_u128(EXPENSE).into()), Some(2), &[0xb3; 32], 2).unwrap();
    assert_eq!(heal_set(&ROWS, vec![], (None, None), std::slice::from_ref(&below), served_row).3, Err(Refused::Mirror), "the anchor's expense is at rev 3");
    let at = Entry { rev: Some(3), ..below };
    assert!(heal_set(&ROWS, vec![], (None, None), &[at], served_row).3.is_ok());
}

/// The "A provisional set" vectors written by the writer: P over the anchor A and P2 over P.
#[test]
fn the_provisional_sets_writer_appends_its_element_and_keeps_the_stored_types() {
    let line = line();
    let six: Vec<Vec<u8>> = super::tests::six().iter().map(Entry::bytes).collect();
    let write = |anchor: &Manifest, mac: &[u8; 32], epoch: u32, key: &[u8; 32], history: u128| provisional_set(PROJECT, (None, None), (anchor, mac, &six), None, |_| None, epoch, key, Uuid::from_u128(history), &[history_row(history)], |_| None).unwrap();
    let p = write(&anchor(), &unhex32(MAC_1), 3, &KEY_3, 0x20);
    assert_eq!((hex(&p.manifest.ext), p.pending), (EXT_P.to_string(), line.element_1));
    let p2 = write(&line.p, &line.mac_p, 4, &KEY_4, 0x21);
    assert_eq!((hex(&p2.manifest.ext), p2.pending), (EXT_P2.to_string(), line.element_2), "type 2 the stored one, not P's s");
    let confirmed = write(&line.c, &line.c.mac(&KEY_4), 5, &[0x25; 32], 0x22);
    let read = Provisional::read(&confirmed.manifest.ext, 5, 5).unwrap();
    assert_eq!((read.pending, read.claims_at, read.confirmed), (vec![confirmed.pending], Some(4), Some((2, unhex32(CHAIN_2)))), "type 3 byte for byte");
}

#[allow(clippy::too_many_arguments)]
fn restaged_set(anchor: &Manifest, mac: &[u8; 32], restaged: Option<(&Claims, &Claims)>, held: &[(u32, [u8; 32])], epoch: u32, key: &[u8; 32], history: u128) -> Result<Set, Refused> {
    let six: Vec<Vec<u8>> = super::tests::six().iter().map(Entry::bytes).collect();
    let lookup = |at: u32| held.iter().find(|(epoch, _)| *epoch == at).map(|(_, key)| *key);
    provisional_set(PROJECT, (None, None), (anchor, mac, &six), restaged, lookup, epoch, key, Uuid::from_u128(history), &[history_row(history)], |_| None)
}

#[test]
fn a_set_whose_writer_holds_the_claims_key_restages_them_and_writes_no_type_2() {
    let line = line();
    let [s_2, s_3, s_4] = [KEY_2, KEY_3, KEY_4].map(|key| Claims { secret: manifest_secret(&key) });
    let all = [(2, KEY_2), (3, KEY_3), (4, KEY_4)];
    let types = |set: Result<Set, Refused>| set.and_then(|set| Provisional::read(&set.manifest.ext, set.manifest.epoch, set.manifest.epoch));
    let over_a = restaged_set(&anchor(), &unhex32(MAC_1), Some((&s_2, &s_3)), &all, 3, &KEY_3, 0x20);
    assert_eq!(types(over_a), Ok(Provisional { pending: vec![line.element_1], claims_at: None, confirmed: None }), "over an anchor with no type 2, from the anchor's s");
    let over_p = |restaged: Option<(&Claims, &Claims)>, held: &[(u32, [u8; 32])]| types(restaged_set(&line.p, &line.mac_p, restaged, held, 4, &KEY_4, 0x21));
    assert_eq!(over_p(Some((&s_2, &s_4)), &all), Ok(Provisional { pending: vec![line.element_1, line.element_2], claims_at: None, confirmed: None }), "P's type 2 dropped");
    assert_eq!(over_p(Some((&s_3, &s_4)), &all), Err(Refused::Claims), "restaged from P's own s 3, not its type 2's 2");
    assert_eq!(over_p(Some((&s_2, &s_4)), &[(3, KEY_3), (4, KEY_4)]), Err(Refused::Claims), "a writer lacking K_2");
    assert_eq!(over_p(Some((&s_2, &s_3)), &all), Err(Refused::Claims), "restaged to a secret other than the set's own at 4");
    assert_eq!(over_p(None, &[(3, KEY_3), (4, KEY_4)]).map(|types| types.claims_at), Ok(Some(2)), "a writer lacking it carries type 2 on");
}

fn arb_pending() -> impl Strategy<Value = Vec<Pending>> {
    proptest::collection::btree_map(0..MAX_EPOCH - 1, (any::<[u8; 32]>(), 1..=8u32, 1..=MAX_REV, 1..=u128::MAX), 0..5).prop_map(|elements| {
        elements.into_iter().map(|(anchor_epoch, (digest, above, mepoch, history))| Pending { anchor_epoch, digest, epoch: anchor_epoch.saturating_add(above).min(MAX_EPOCH), mepoch, history: Uuid::from_u128(history) }).collect()
    })
}

fn arb_provisional() -> impl Strategy<Value = Provisional> {
    (arb_pending(), proptest::option::of(0..=MAX_EPOCH), proptest::option::of((1..=MAX_REV, any::<[u8; 32]>()))).prop_map(|(pending, claims_at, confirmed)| Provisional { pending, claims_at, confirmed })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn the_provisional_types_parse_only_their_own_form(provisional in arb_provisional(), cut in any::<prop::sample::Index>(), flip in any::<prop::sample::Index>()) {
        let bytes = ext(&provisional);
        prop_assert_eq!(Provisional::read(&bytes, MAX_EPOCH, MAX_EPOCH), Ok(provisional.clone()));
        if !bytes.is_empty() {
            prop_assert_ne!(Provisional::read(&bytes[..cut.index(bytes.len())], MAX_EPOCH, MAX_EPOCH), Ok(provisional.clone()));
            let mut flipped = bytes.clone();
            flipped[flip.index(bytes.len())] ^= 1;
            prop_assert_ne!(Provisional::read(&flipped, MAX_EPOCH, MAX_EPOCH), Ok(provisional.clone()));
        }
        if let Some(top) = provisional.pending.last() {
            prop_assert_eq!(Provisional::read(&bytes, top.epoch - 1, MAX_EPOCH), Err(Refused::Malformed), "e_P above e");
        }
        if let Some(s) = provisional.claims_at.filter(|s| *s > 0) {
            prop_assert_eq!(Provisional::read(&bytes, MAX_EPOCH, s - 1), Err(Refused::Malformed), "s_claim above s");
        }
    }

    #[test]
    fn the_copy_check_holds_over_random_pins_and_floors(held in proptest::collection::vec((0..5u32, 0..4u64, any::<bool>(), 0..3u8), 0..=2)) {
        let line = line();
        let (anchor, mac) = (anchor(), unhex32(MAC_1));
        let pins: Vec<Pin> = held.iter().map(|(epoch, mepoch, same_mac, carried)| Pin {
            epoch: *epoch,
            mepoch: *mepoch,
            mac: if *same_mac { mac } else { [0x5a; 32] },
            ext: match carried { 0 => vec![], 1 => line.p.ext.clone(), _ => line.c.ext.clone() },
        }).collect();
        let checked = check_copy(PROJECT, &KEY_2, &line.element_1, &anchor, &mac, pins.first(), pins.get(1), &line.records);
        let fault = pins.iter().any(|pin| match pin.epoch.cmp(&2) {
            Ordering::Less => false,
            Ordering::Greater => pin.ext.is_empty(),
            Ordering::Equal => pin.mepoch > 1 || (pin.mepoch == 1 && pin.mac != mac),
        });
        prop_assert_eq!(checked.is_err(), fault, "{:?}", pins);
    }

    #[test]
    fn the_mirror_check_passes_every_honest_set_and_fails_one_row_moved(change in 0..3u8, pick in any::<prop::sample::Index>(), anchor_carried in proptest::collection::vec(any::<bool>(), 4), set_carried in proptest::collection::vec(any::<bool>(), 4), written_at in proptest::option::of(0..4usize), readdressed_at in proptest::option::of(0..4usize)) {
        let prior = listed(&PRIOR_K_ENTRY, &ROWS);
        let anchor: Vec<Entry> = listed(&k_entry_anchor(), &ROWS).into_iter().zip(&prior).zip(&anchor_carried).map(|((entry, prior), carry)| if *carry { Entry::carried(&k_entry_anchor(), &prior.bytes()).unwrap() } else { entry }).collect();
        let position = |entry: &Entry| anchor.iter().position(|kept| kept.key() == entry.key());
        let open = |entry: &Entry| position(entry).filter(|at| !set_carried[*at]).and_then(|at| hash_of(entry).map(|hash| if anchor_carried[at] { Served::Verified(hash) } else { Served::Row(hash) }));
        let mut set: Vec<Entry> = anchor.iter().zip(&set_carried).map(|(entry, carry)| if *carry { Entry::carried(&k_entry_set(), &entry.bytes()).unwrap() } else { Entry { mac: entry_mac(&k_entry_set(), &hash_of(entry).unwrap()), ..entry.clone() } }).collect();
        let (mut written, mut readdressed) = (vec![], vec![]);
        if let Some(at) = written_at {
            written.push(set[at].key());
            set[at].rev = set[at].rev.map(|rev| rev + 1);
        }
        if let Some(at) = readdressed_at.filter(|at| Some(*at) != written_at) {
            let moved = Entry::new(&k_entry_set(), "rule", Some(Uuid::from_u128(0x100).into()), Some(1), &[0x77; 32], 2).unwrap();
            readdressed.extend([set[at].key(), moved.key()]);
            set[at] = moved;
        }
        set.sort_by_key(Entry::key);
        let (a, a_list) = listed_manifest(2, &anchor);
        let mirror = |set: &[Entry]| {
            let (p, p_list) = listed_manifest(3, set);
            check_mirror((&a, &a_list), (&p, &p_list), &written, &readdressed, (&k_entry_anchor(), &k_entry_set()), open)
        };
        prop_assert_eq!(mirror(&set), Ok(()));
        let plain: Vec<usize> = (0..set.len()).filter(|at| !written.contains(&set[*at].key()) && !readdressed.contains(&set[*at].key()) && set[*at].slot != "history").collect();
        let mut changed = set.clone();
        match change {
            0 if !plain.is_empty() => { changed.remove(plain[pick.index(plain.len())]); }
            1 => changed.push(listed(&k_entry_set(), &[("rule", 0x11, Some(1), 0xa5)]).remove(0)),
            _ if !plain.is_empty() => { let at = plain[pick.index(plain.len())]; changed[at].rev = changed[at].rev.map(|rev| rev + 1); }
            _ => return Ok(()),
        }
        changed.sort_by_key(Entry::key);
        prop_assert_eq!(mirror(&changed), Err(Refused::Mirror));
    }

    #[test]
    fn type_3_counts_and_chains_every_record_confirmed(k in 1..6usize, split in 0..6usize, drop in any::<prop::sample::Index>()) {
        let elements: Vec<Pending> = (0..k).map(|i| Pending { anchor_epoch: i as u32 + 1, digest: [i as u8; 32], epoch: 10, mepoch: 2 + i as u64, history: Uuid::from_u128(0x30 + i as u128) }).collect();
        let records: Vec<Record> = elements.iter().map(|element| element.record(&[element.anchor_epoch as u8; 32], PROJECT, &[0x5e; 32])).collect();
        let pending = Provisional { pending: elements, claims_at: None, confirmed: None };
        let whole = pending.confirm(&records).unwrap();
        prop_assert_eq!(whole.clone(), Provisional { pending: vec![], claims_at: None, confirmed: Some((k as u64, chain([0; 32], &records))) });
        let split = split.min(k);
        let first = if split == 0 { pending.clone() } else { pending.confirm(&records[..split]).unwrap() };
        let last = if split == k { first.clone() } else { first.confirm(&records[split..]).unwrap() };
        prop_assert_eq!(&last, &whole);
        let manifest = |provisional: &Provisional| Manifest { epoch: 10, mepoch: 3, ext: ext(provisional), ..anchor() };
        let pinned = pin_of(&manifest(&first), [0; 32]);
        prop_assert_eq!(check_kept(&pinned, &manifest(&whole), &records), Ok(()));
        let mut short = records.clone();
        short.remove(drop.index(k));
        prop_assert_eq!(check_kept(&pinned, &manifest(&whole), &short), Err(Refused::Dropped));
        if k - split > 1 {
            let mut swapped = records.clone();
            swapped.swap(split, k - 1);
            prop_assert_eq!(check_kept(&pinned, &manifest(&whole), &swapped), Err(Refused::Dropped));
        }
    }
}
