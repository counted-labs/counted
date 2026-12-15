use super::*;
use crate::v2_pair::{open_slot, seal_slot, Field, Keys, Opened, Under};
use crate::v2_rev::k_manifest;
use proptest::prelude::*;
use shared::{pad_json, ExpensePayload};
use std::collections::BTreeMap;

const PROJECT: Uuid = Uuid::from_u128(1);
const ACCOUNT_C: Uuid = Uuid::from_u128(0xc);
const EPOCH_1_KEY: [u8; 32] = [8; 32];
const EPOCH_2_KEY: [u8; 32] = [9; 32];
const MASTER_KEY: [u8; 32] = [7; 32];
const OTHER_MASTER_KEY: [u8; 32] = [8; 32];
const MAX_REV: u64 = i64::MAX as u64;
const V1_EXPENSE: &str = r#"{"name":"Dinner","amount":12.5,"expenseType":"expense","date":"2026-12-08","eid":"00000000-0000-0000-0000-00000000000a","slot":"expense","kep":1}"#;
const DISPLAY_NAME: &str = r#""Carol""#;
const PREFERENCES: &str = r#"{"language":"fr"}"#;

const M_U_EXPENSE: &str = "0000000f636f756e7465642f76322f626c6f62000000100000000000000000000000000000000100000007657870656e7365000000100000000000000000000000000000000a000000080000000000000001000001007b226e616d65223a2244696e6e6572222c22616d6f756e74223a31322e352c22657870656e736554797065223a22657870656e7365222c2264617465223a22323032362d31322d3038222c22656964223a2230303030303030302d303030302d303030302d303030302d303030303030303030303061222c22736c6f74223a22657870656e7365222c226b6570223a317d202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020";
const M_U_NAME: &str = "0000000f636f756e7465642f76322f626c6f62000000100000000000000000000000000000000c0000000c646973706c61792d6e616d6500000100224361726f6c22202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020";
const M_U_PREFERENCES: &str = "0000000f636f756e7465642f76322f626c6f62000000100000000000000000000000000000000c0000000b707265666572656e636573000000080000000000000002000001007b226c616e6775616765223a226672227d2020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020";
const HASH_EXPENSE: &str = "865fe5761b26284e5aa1240f011fe535d076e8949bec52f140469906e57ed8e6";
const HASH_NAME: &str = "3492aae6ddb414075defb062cf5d90843e950fc196b70a8f5087b4c5c94e944c";
const HASH_PREFERENCES: &str = "59221139c535c1f4398421211276f527e7794fe03007c22bd762ed3d6542c00c";

const ROOT_OF_ONE: &str = "2c2d78bada8ae4dfd8a5ef4c2f28d93e32c8d7d565968e125e624b5c5eeff9c2";
const ROOT_OF_TWO: &str = "5b6b28dca72a62f3a2884c5eca1f73f1839510856bf3e6cb8fddf1a280a2249a";
const ROOT_OF_SIX: &str = "272e87750917f9ca06b1b179645338a79266cf2cd247c27a75990576958dd72c";
const ROOT_UPDATED: &str = "7f1fe1af6135aef3948b745b8d8bbb765566f1c133b291fa0e9ae6b928133ab8";
const ENTRY_PROJECT: &str = "0000000770726f6a656374000000080000000000000001000000208e0ed50e50da415e9d6fbcf251184558c66b2e5fe5150dc840beff55631ed34c000000020002";
const ENTRY_PARTICIPANT: &str = "0000000b7061727469636970616e74000000100000000000000000000000000000000b00000008000000000000000100000020f37b236e1014850264f2b3184b083f030fd21591bfe248a440a73ffcc3899730000000020002";
const ENTRY_PARTICIPANT_REV_2: &str = "0000000b7061727469636970616e74000000100000000000000000000000000000000b00000008000000000000000200000020b87b637ae0a41f1b090d6dbf3885fded40f2699e780450977e442d04596b26cd000000020002";
const SIX: [(&str, &str); 6] = [
    ("2ec5aced7f0fdaebe693558394938d1550dca4f3afb531c711e048448749a207", "00000007657870656e7365000000100000000000000000000000000000000a00000008000000000000000100000020415f4e1e2177b5c1726bd55de679c7ddd40d444d65f7c63acf7e0c4fab2c948a000000020001"),
    ("7b98aba7b7f3d6441b562174d883d44c33e8d7bb4c25c3256609f3068cc71b92", "0000000472756c65000000100000000000000000000000000000001100000008000000000000000100000020097bfb39e13a3e4fcefc82aa381bdaa1ce669ff5cffdec2ca37e5e8a100e9737000000020002"),
    ("ae7f2ee5ae534bf4403cd388c53d4e2b53ef1ca8b47fa6448e2ca15ea89108d4", "00000007657870656e7365000000100000000000000000000000000000001300000008000000000000000100000020fe71d985c8b332ae31014f87708abb1acbdaeb688d22e7a57c6cd0a127d2837e000000020002"),
    ("ae8c19ffe2b5c03ea29cc6831de9bc4ea1204122d934724636eab010ed9b9c43", "00000007686973746f72790000001000000000000000000000000000000010000000202e587b30048b8fa835046712c66d1518986d6ffb0ab62ef7b4de4af180f7802d000000020002"),
    ("d0e39b00ef365cbc89477b3324e7bb46317c7fe7e6598ded10071a977b3d8464", ENTRY_PROJECT),
    ("e39bd2d93bc537c0b41a7fd378caebc8a03021addf2dab91c6735b89e7da3505", ENTRY_PARTICIPANT),
];
const PATH_TO_EXPENSE_A: &str = "0000005500000007657870656e7365000000100000000000000000000000000000000a00000008000000000000000100000020415f4e1e2177b5c1726bd55de679c7ddd40d444d65f7c63acf7e0c4fab2c948a000000020001000000409743291f8d03bf312a251321de6e867fb85a63583d407a1d798568d7956c50a86892b65535f9e5b9bb64dadd9a75a40a2b638836492a23317485588153d47be8";
const ABSENT_EXPENSE_18: &str = "00000000000000e0868fedf9fcf1e56bdd5b5eec13f3148b55913bfe4690c2c4c41cea2a791f4babc25543763793dff219ae58ced99ee975b5f5c0371441333953fd081e0b92cdb2e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855a46dc16113680eea82d514c06145dd119da1facb666bb431da1f248e59bcee9f";
const MANIFEST_1: &str = "00000013636f756e7465642f76322f6d616e69666573740000001000000000000000000000000000000001000000040000000200000008000000000000000100000008000000000000000600000020272e87750917f9ca06b1b179645338a79266cf2cd247c27a75990576958dd72c00000000";
const MAC_1: &str = "7ce50b026232be793f351eba2cbf972a8025484e6945fe99f4c6a9e2de43d50c";
const MANIFEST_2: &str = "00000013636f756e7465642f76322f6d616e696665737400000010000000000000000000000000000000010000000400000002000000080000000000000002000000080000000000000006000000207f1fe1af6135aef3948b745b8d8bbb765566f1c133b291fa0e9ae6b928133ab800000000";
const MAC_2: &str = "c28c71b62e5c63bb1648310d346e4fe2c366142c45d3058e4758545e6a9a5473";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(text: &str) -> Vec<u8> {
    (0..text.len()).step_by(2).map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap()).collect()
}

fn unhex32(text: &str) -> [u8; 32] {
    unhex(text).try_into().unwrap()
}

fn km() -> [u8; 32] {
    k_manifest(&EPOCH_2_KEY)
}

fn v1_expense_hash() -> [u8; 32] {
    let slot = Slot { name: "expense", ids: &[Field::Id(Uuid::from_u128(0xa))], rev: Some(1) };
    version_hash(&m_u(PROJECT, &slot, pad_json(V1_EXPENSE.into()).as_bytes()))
}

fn entry(slot: &str, id: Option<u128>, rev: Option<u64>, version_hash: [u8; 32], fmt: u16) -> Entry {
    Entry::new(&km(), slot, id.map(Uuid::from_u128), rev, &version_hash, fmt).unwrap()
}

fn project_p() -> Entry {
    entry("project", None, Some(1), [0xa1; 32], 2)
}

fn participant_b(rev: u64, version_hash: [u8; 32]) -> Entry {
    entry("participant", Some(0xb), Some(rev), version_hash, 2)
}

fn expense_a() -> Entry {
    entry("expense", Some(0xa), Some(1), v1_expense_hash(), 1)
}

fn history_h() -> Entry {
    entry("history", Some(0x10), None, [0xa4; 32], 2)
}

fn sorted(mut entries: Vec<Entry>) -> Vec<Entry> {
    entries.sort_by_key(Entry::key);
    entries
}

fn six() -> Vec<Entry> {
    sorted(vec![
        project_p(),
        participant_b(1, [0xa2; 32]),
        expense_a(),
        history_h(),
        entry("rule", Some(0x11), Some(1), [0xa5; 32], 2),
        entry("expense", Some(0x13), Some(1), [0xa6; 32], 2),
    ])
}

fn updated() -> Vec<Entry> {
    sorted(six().into_iter().map(|e| if e.slot == "participant" { participant_b(2, [0xb2; 32]) } else { e }).collect())
}

fn manifest(mepoch: u64, entries: &[Entry]) -> Manifest {
    Manifest { project: PROJECT, epoch: 2, mepoch, count: entries.len() as u64, root: root(entries).unwrap(), ext: vec![] }
}

fn list(entries: &[Entry]) -> Vec<Vec<u8>> {
    entries.iter().map(Entry::bytes).collect()
}

fn expense_key(id: u128) -> [u8; 32] {
    key("expense", Some(Uuid::from_u128(id)))
}

#[test]
fn an_unsigned_version_hash_matches_its_known_answer() {
    let payload = pad_json(V1_EXPENSE.into());
    let v1: ExpensePayload = serde_json::from_str(&payload).unwrap();
    assert_eq!((v1.extra["eid"].as_str(), v1.extra["slot"].as_str(), v1.extra["kep"].as_u64()), (Some("00000000-0000-0000-0000-00000000000a"), Some("expense"), Some(1)));
    let expense = m_u(PROJECT, &Slot { name: "expense", ids: &[Field::Id(Uuid::from_u128(0xa))], rev: Some(1) }, payload.as_bytes());
    assert_eq!(hex(&expense), M_U_EXPENSE);
    assert_eq!(hex(&version_hash(&expense)), HASH_EXPENSE);
    let name = m_u(ACCOUNT_C, &Slot { name: "display-name", ids: &[], rev: None }, pad_json(DISPLAY_NAME.into()).as_bytes());
    assert_eq!(hex(&name), M_U_NAME);
    assert_eq!(hex(&version_hash(&name)), HASH_NAME);
    let preferences = m_u(ACCOUNT_C, &Slot { name: "preferences", ids: &[], rev: Some(2) }, pad_json(PREFERENCES.into()).as_bytes());
    assert_eq!(hex(&preferences), M_U_PREFERENCES);
    assert_eq!(hex(&version_hash(&preferences)), HASH_PREFERENCES);
}

#[test]
fn k_pin_and_the_account_pins_match_their_known_answer() {
    let k = k_pin(&MASTER_KEY);
    assert_eq!(hex(&k), "ac27bc6dc84d07e7c9427356c5ed64511fe7a6ccac5453330032963e3ec07fac");
    assert_eq!(hex(&version_pin(&k, &unhex32(HASH_NAME))), "c7d41b346cdb6141c53f2e2f413200f71e87a489ea33e966659511e77ebcf6bf");
    assert_eq!(hex(&version_pin(&k, &unhex32(HASH_PREFERENCES))), "9afc123b3cf7eff012411e57c020b5ae7d06cf5dfcc492c4ccd7424cf587d70f");
    assert_ne!(k, k_manifest(&MASTER_KEY));
    assert_ne!(k, MASTER_KEY);
}

#[test]
fn a_reseal_under_another_master_key_keeps_the_hash_and_moves_the_pin() {
    let slot = Slot { name: "display-name", ids: &[], rev: None };
    let hash_under = |master: &[u8; 32]| {
        let pair = seal_slot(&slot, Under::Other(master), pad_json(DISPLAY_NAME.into()).as_bytes()).unwrap();
        let Ok(Opened::V2(plaintext)) = open_slot(&slot, &Keys::Other(master), true, &pair) else { panic!("the pair opens") };
        version_hash(&m_u(ACCOUNT_C, &slot, &plaintext))
    };
    assert_eq!(hex(&hash_under(&MASTER_KEY)), HASH_NAME);
    assert_eq!(hex(&hash_under(&OTHER_MASTER_KEY)), HASH_NAME);
    let k = k_pin(&OTHER_MASTER_KEY);
    assert_eq!(hex(&k), "2e00c3e9ea4ef6998664cb4cd28b569fa7bf8512ffd8b10e3f804a227ad4769f");
    assert_eq!(hex(&version_pin(&k, &unhex32(HASH_NAME))), "f1d9afa9832c47b3d74b0b50faea0d5780d5253b4ff96b0ecfbfc768a011acb7");
}

#[test]
fn the_tree_roots_match_their_known_answer() {
    assert_eq!(hex(&empty()), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    assert_eq!(root(&[]), Ok(empty()));
    assert_eq!(hex(&project_p().bytes()), ENTRY_PROJECT);
    assert_eq!(hex(&project_p().key()), SIX[4].0);
    assert_eq!(hex(&root(&[project_p()]).unwrap()), ROOT_OF_ONE);
    let two = sorted(vec![project_p(), participant_b(1, [0xa2; 32])]);
    assert_eq!(hex(&two[1].bytes()), ENTRY_PARTICIPANT);
    assert_eq!(hex(&root(&two).unwrap()), ROOT_OF_TWO);
    let six = six();
    for (entry, (key, bytes)) in six.iter().zip(SIX) {
        assert_eq!((hex(&entry.key()), hex(&entry.bytes())), (key.to_string(), bytes.to_string()));
    }
    assert_eq!(hex(&root(&six).unwrap()), ROOT_OF_SIX);
    assert_eq!(six[2].key()[0], six[3].key()[0], "two keys share their first eight bits");
    assert_eq!(read_list(&manifest(1, &six), &SIX.map(|(_, bytes)| unhex(bytes))), Ok(six.clone()));
}

#[test]
fn a_history_entry_has_no_rev_and_a_v1_expense_entry_macs_its_m_u_hash() {
    let history = history_h();
    assert_eq!(history.rev, None);
    assert_eq!(hex(&history.bytes()), SIX[3].1);
    assert_eq!(Entry::new(&km(), "history", Some(Uuid::from_u128(0x10)), Some(1), &[0xa4; 32], 2), Err(Refused::Malformed));
    let expense = expense_a();
    assert_eq!((expense.fmt, expense.mac), (1, entry_mac(&km(), &unhex32(HASH_EXPENSE))));
    assert_eq!(hex(&expense.bytes()), SIX[0].1);
    assert_eq!(Entry::new(&km(), "expense", Some(Uuid::from_u128(0xa)), None, &[0; 32], 1), Err(Refused::Malformed));
    assert!(Entry::new(&km(), "rule", Some(Uuid::from_u128(0x11)), Some(0), &[0; 32], 1).is_ok(), "a v1 rule's version starts at 0");
    assert_eq!(Entry::new(&km(), "rule", Some(Uuid::from_u128(0x11)), Some(0), &[0; 32], 2), Err(Refused::Malformed));
    assert_eq!(Entry::new(&km(), "expense", Some(Uuid::from_u128(0xa)), Some(0), &[0; 32], 1), Err(Refused::Malformed));
}

#[test]
fn a_path_and_an_absent_match_their_known_answer() {
    let six = six();
    let root = root(&six).unwrap();
    let path = way(&six, &expense_a().key()).unwrap();
    assert_eq!(hex(&path), PATH_TO_EXPENSE_A);
    assert_eq!(check_path(&root, &expense_a().key(), &path), Ok(expense_a()));
    assert_eq!(check_path(&root, &expense_key(0x14), &path), Err(Refused::OtherKey));
    assert_eq!(check_absent(&root, &expense_key(0x14), &path), Ok(()), "the entry stands alone where k's way ends");
    assert_eq!(way(&six, &expense_key(0x14)).unwrap(), path);
    assert_eq!(check_absent(&root, &expense_a().key(), &path), Err(Refused::Present));
    assert_eq!(check_path(&root, &participant_b(1, [0xa2; 32]).key(), &path), Err(Refused::OtherKey));
    let absent = way(&six, &expense_key(0x18)).unwrap();
    assert_eq!(hex(&absent), ABSENT_EXPENSE_18);
    assert_eq!(check_absent(&root, &expense_key(0x18), &absent), Ok(()));
    assert_eq!(check_path(&root, &expense_key(0x18), &absent), Err(Refused::Way));
    assert_eq!(check_absent(&unhex32(ROOT_UPDATED), &expense_key(0x18), &absent), Err(Refused::Way));
    assert_eq!(check_absent(&root, &expense_key(0x14), &absent), Err(Refused::Way));
}

#[test]
fn an_update_moves_the_root_and_its_delta_rebuilds_it() {
    let (before, after) = (six(), updated());
    assert_eq!(hex(&root(&before).unwrap()), ROOT_OF_SIX);
    assert_eq!(hex(&root(&after).unwrap()), ROOT_UPDATED);
    assert_eq!(hex(&participant_b(2, [0xb2; 32]).bytes()), ENTRY_PARTICIPANT_REV_2);
    let delta = vec![unhex(ENTRY_PARTICIPANT_REV_2)];
    assert_eq!(apply_delta(&before, &delta, &manifest(2, &after)), Ok(after.clone()));
    assert_eq!(apply_delta(&before, &[], &manifest(2, &after)), Err(Refused::Root));
    let mut grown = after.clone();
    grown.push(entry("expense", Some(0x18), Some(1), [0xa7; 32], 2));
    let grown = sorted(grown);
    let new_entry = vec![entry("expense", Some(0x18), Some(1), [0xa7; 32], 2).bytes()];
    assert_eq!(apply_delta(&after, &new_entry, &manifest(3, &grown)), Ok(grown.clone()));
    assert_eq!(apply_delta(&after, &new_entry, &manifest(3, &after)), Err(Refused::Count));
}

#[test]
fn a_list_with_another_root_or_count_is_refused() {
    let six = six();
    let wrong_root = Manifest { root: unhex32(ROOT_UPDATED), ..manifest(1, &six) };
    assert_eq!(read_list(&wrong_root, &list(&six)), Err(Refused::Root));
    assert_eq!(read_list(&manifest(1, &six), &list(&six[..5])), Err(Refused::Count));
    let mut twice = list(&six);
    twice.insert(1, twice[0].clone());
    assert_eq!(read_list(&Manifest { count: 7, ..manifest(1, &six) }, &twice), Err(Refused::Twice));
    let mut swapped = list(&six);
    swapped.swap(0, 1);
    assert_eq!(read_list(&manifest(1, &six), &swapped), Err(Refused::Malformed));
    let mut delta = list(&updated()[..2]);
    delta.reverse();
    assert_eq!(apply_delta(&six, &delta, &manifest(2, &updated())), Err(Refused::Malformed));
}

#[test]
fn the_manifest_bytes_and_mac_match_their_known_answer() {
    let first = manifest(1, &six());
    assert_eq!(hex(&first.bytes()), MANIFEST_1);
    assert_eq!(hex(&first.mac(&EPOCH_2_KEY)), MAC_1);
    let second = manifest(2, &updated());
    assert_eq!(hex(&second.bytes()), MANIFEST_2);
    assert_eq!(hex(&second.mac(&EPOCH_2_KEY)), MAC_2);
}

#[test]
fn a_device_pins_epoch_mepoch_and_mac() {
    let (first, second) = (manifest(1, &six()), manifest(2, &updated()));
    let (mac_1, mac_2) = (unhex32(MAC_1), unhex32(MAC_2));
    let pin_1 = Pin { epoch: 2, mepoch: 1, mac: mac_1 };
    let pin_2 = Pin { epoch: 2, mepoch: 2, mac: mac_2 };
    let check = |pinned, manifest: &Manifest, mac: &[u8; 32]| check_manifest(pinned, PROJECT, 2, &EPOCH_2_KEY, manifest, mac);
    assert_eq!(check(None, &first, &mac_1), Ok(Checked::Pin(pin_1)));
    assert_eq!(check(Some(pin_1), &first, &mac_1), Ok(Checked::Same));
    assert_eq!(check(Some(pin_1), &second, &mac_2), Ok(Checked::Pin(pin_2)));
    assert_eq!(check(Some(pin_2), &first, &mac_1), Err(Refused::Rollback));
    let fork = Manifest { root: second.root, ..first.clone() };
    assert_eq!(check(Some(pin_1), &fork, &fork.mac(&EPOCH_2_KEY)), Err(Refused::Fork));
    let poisoned = Pin { epoch: 1, mepoch: MAX_REV, mac: [0; 32] };
    assert_eq!(check(Some(poisoned), &first, &mac_1), Ok(Checked::Pin(pin_1)), "a higher verified epoch beats any mepoch under an older one");
    let mut flipped = mac_1;
    flipped[31] ^= 1;
    assert_eq!(check(None, &first, &flipped), Err(Refused::Mac));
    assert_eq!(check(None, &first, &first.mac(&EPOCH_1_KEY)), Err(Refused::Mac));
    assert_eq!(check(None, &Manifest { project: Uuid::from_u128(2), ..first.clone() }, &mac_1), Err(Refused::Project));
    assert_eq!(check_manifest(None, PROJECT, 1, &EPOCH_1_KEY, &first, &mac_1), Ok(Checked::Wait));
    assert_eq!(check_manifest(None, PROJECT, 3, &[0x23; 32], &first, &mac_1), Err(Refused::Epoch));
    assert_eq!(check_manifest(Some(pin_2), PROJECT, 3, &[0x23; 32], &first, &mac_1), Err(Refused::Epoch));
    for mepoch in [0, MAX_REV + 1] {
        let odd = Manifest { mepoch, ..first.clone() };
        assert_eq!(check(None, &odd, &odd.mac(&EPOCH_2_KEY)), Err(Refused::Malformed), "{mepoch}");
    }
    let skipped = Manifest { ext: unhex("00010000000000"), ..first.clone() };
    assert!(matches!(check(None, &skipped, &skipped.mac(&EPOCH_2_KEY)), Ok(Checked::Pin(_))));
    let truncated = Manifest { ext: vec![0, 1], ..first.clone() };
    assert_eq!(check(None, &truncated, &truncated.mac(&EPOCH_2_KEY)), Err(Refused::Malformed));
}

#[test]
fn a_manifest_hidden_by_a_newer_writer_asks_for_an_update_only_once_its_mac_and_pin_hold() {
    let first = manifest(1, &six());
    let pin_1 = Pin { epoch: 2, mepoch: 1, mac: unhex32(MAC_1) };
    let check = |pinned, manifest: &Manifest, mac: &[u8; 32]| check_manifest(pinned, PROJECT, 2, &EPOCH_2_KEY, manifest, mac);
    let read_only = Manifest { ext: unhex("00010100000000"), ..first.clone() };
    assert!(matches!(check(None, &read_only, &read_only.mac(&EPOCH_2_KEY)), Ok(Checked::Pin(_))));
    let hidden = Manifest { mepoch: 2, ext: unhex("00010200000000"), ..first.clone() };
    let mac = hidden.mac(&EPOCH_2_KEY);
    assert_eq!(check(None, &hidden, &mac), Err(Refused::Newer));
    assert_eq!(check(Some(pin_1), &hidden, &mac), Err(Refused::Newer));
    assert_eq!(on_refusal(None, Refused::Newer), OnRefusal::UpdateApp);
    assert_eq!(on_refusal(Some(pin_1), Refused::Newer), OnRefusal::UpdateApp);

    let mut forged = mac;
    forged[0] ^= 1;
    assert_eq!(check(Some(pin_1), &hidden, &forged), Err(Refused::Mac));
    assert_eq!(check(Some(pin_1), &hidden, &hidden.mac(&EPOCH_1_KEY)), Err(Refused::Mac));
    let pin_2 = Pin { epoch: 2, mepoch: 3, mac: [0; 32] };
    assert_eq!(check(Some(pin_2), &hidden, &mac), Err(Refused::Rollback));
    let pin_fork = Pin { epoch: 2, mepoch: 2, mac: [0; 32] };
    assert_eq!(check(Some(pin_fork), &hidden, &mac), Err(Refused::Fork));
    assert_eq!(check(Some(pin_1), &Manifest { project: Uuid::from_u128(2), ..hidden.clone() }, &mac), Err(Refused::Project));
    for refused in [Refused::Mac, Refused::Rollback, Refused::Fork, Refused::Project] {
        assert_eq!(on_refusal(Some(pin_1), refused), OnRefusal::ServerFault);
    }
}

#[test]
fn a_refusal_after_a_pin_is_a_server_fault() {
    assert_eq!(on_refusal(None, Refused::Mac), OnRefusal::AsWithoutManifest);
    assert_eq!(on_refusal(Some(Pin { epoch: 2, mepoch: 1, mac: unhex32(MAC_1) }), Refused::Mac), OnRefusal::ServerFault);
}

#[test]
fn only_five_slots_are_listed() {
    for slot in LISTED {
        assert!(is_listed(slot), "{slot}");
    }
    for slot in ["member-key", "sig", "roster-sealed", "keyring", "keyring-fill", "display-name", "preferences", ""] {
        assert!(!is_listed(slot), "{slot}");
        assert_eq!(Entry::new(&km(), slot, Some(Uuid::from_u128(0xb)), Some(1), &[0; 32], 2), Err(Refused::Malformed), "{slot}");
    }
    for slot in ["claim-label", "payment-copy", "badge-copy"] {
        assert!(!is_listed(slot), "{slot}: listed by SPEC 15.8.2 once backlog 0.152 fixes their entries' ids");
    }
    let member_key = [&10u32.to_be_bytes()[..], b"member-key", &unhex(ENTRY_PARTICIPANT)[15..]].concat();
    assert_eq!(Entry::parse(&member_key), Err(Refused::Malformed));
}

#[test]
fn a_write_carries_one_entry_for_each_listed_row_it_writes_and_no_other() {
    let a = Uuid::from_u128(0xa);
    let rows = [
        Row { slot: "expense", id: Some(a), rev: Some(2), fmt: 2 },
        Row { slot: "member-key", id: Some(Uuid::from_u128(0xc)), rev: Some(1), fmt: 2 },
        Row { slot: "history", id: Some(Uuid::from_u128(0x10)), rev: None, fmt: 2 },
    ];
    let edit = entry("expense", Some(0xa), Some(2), [0xa8; 32], 2);
    assert_eq!(check_write_entries(&rows, &[edit.clone(), history_h()]), Ok(()));
    assert_eq!(check_write_entries(&rows, &[history_h(), edit.clone()]), Ok(()));
    assert_eq!(check_write_entries(&rows, std::slice::from_ref(&edit)), Err(Refused::Entries));
    assert_eq!(check_write_entries(&rows, &[edit.clone(), history_h(), project_p()]), Err(Refused::Entries));
    assert_eq!(check_write_entries(&rows, &[edit.clone(), edit.clone()]), Err(Refused::Entries));
    assert_eq!(check_write_entries(&rows, &[entry("expense", Some(0xa), Some(3), [0xa8; 32], 2), history_h()]), Err(Refused::Entries));
    assert_eq!(check_write_entries(&rows, &[entry("expense", Some(0xa), Some(2), [0xa8; 32], 1), history_h()]), Err(Refused::Entries));
    assert_eq!(check_write_entries(&rows[1..2], &[]), Ok(()), "a write of unlisted slots alone carries no entry");
}

#[test]
fn a_row_is_checked_against_its_entry() {
    let (k, a) = (km(), expense_a());
    let hash = unhex32(HASH_EXPENSE);
    assert_eq!(check_row(&k, Some(&a), Some(1), &hash, 1), Ok(()));
    assert_eq!(check_row(&k, Some(&a), Some(2), &hash, 1), Err(Refused::Row));
    assert_eq!(check_row(&k, Some(&a), Some(0), &hash, 1), Err(Refused::Row));
    assert_eq!(check_row(&k, Some(&a), Some(1), &[0xa1; 32], 1), Err(Refused::Row));
    assert_eq!(check_row(&k, Some(&a), Some(1), &hash, 2), Err(Refused::Row));
    assert_eq!(check_row(&k, None, Some(1), &hash, 1), Err(Refused::Row));
    assert_eq!(check_row(&k_manifest(&EPOCH_1_KEY), Some(&a), Some(1), &hash, 1), Err(Refused::Row));
}

#[test]
fn malformed_entries_and_ways_are_refused() {
    let a = unhex(SIX[0].1);
    assert_eq!(Entry::parse(&a), Ok(expense_a()));
    assert_eq!(Entry::parse(&[a.clone(), vec![0]].concat()), Err(Refused::Malformed));
    assert_eq!(Entry::parse(&a[..a.len() - 1]), Err(Refused::Malformed));
    let fields = |parts: &[&[u8]]| parts.iter().flat_map(|part| [&(part.len() as u32).to_be_bytes()[..], part].concat()).collect::<Vec<u8>>();
    let mac = [0xa1; 32];
    let rev = |n: u64| n.to_be_bytes();
    assert!(Entry::parse(&fields(&[b"expense", &[0; 15], &[1; 1], &rev(1), &mac, &2u16.to_be_bytes()])).is_err());
    assert_eq!(Entry::parse(&fields(&[b"expense", &[0; 15], &rev(1), &mac, &2u16.to_be_bytes()])), Err(Refused::Malformed));
    assert_eq!(Entry::parse(&fields(&[b"expense", &[0; 16], &rev(1), &mac, &2u16.to_be_bytes()])), Err(Refused::Malformed), "a nil id");
    let id = Uuid::from_u128(0xa);
    assert!(Entry::parse(&fields(&[b"expense", id.as_bytes(), &rev(1), &mac, &2u16.to_be_bytes()])).is_ok());
    assert_eq!(Entry::parse(&fields(&[b"expense", id.as_bytes(), &rev(0), &mac, &2u16.to_be_bytes()])), Err(Refused::Malformed));
    assert_eq!(Entry::parse(&fields(&[b"expense", id.as_bytes(), &rev(1 << 63), &mac, &2u16.to_be_bytes()])), Err(Refused::Malformed));
    assert_eq!(Entry::parse(&fields(&[b"expense", id.as_bytes(), &rev(1), &mac[..31], &2u16.to_be_bytes()])), Err(Refused::Malformed));
    assert_eq!(Entry::parse(&fields(&[b"expense", id.as_bytes(), &rev(1), &mac, &[2]])), Err(Refused::Malformed));
    assert_eq!(Entry::parse(&fields(&[b"expense", id.as_bytes(), &rev(1), &mac, &0u16.to_be_bytes()])), Err(Refused::Malformed));
    assert_eq!(Entry::parse(&fields(&[b"history", id.as_bytes(), &rev(1), &mac, &2u16.to_be_bytes()])), Err(Refused::Malformed));
    assert_eq!(Entry::parse(&fields(&[b"project", id.as_bytes(), &rev(1), &mac, &2u16.to_be_bytes()])), Err(Refused::Malformed));
    let root = root(&six()).unwrap();
    let k = expense_a().key();
    assert_eq!(check_path(&root, &k, &fields(&[&a, &[0; 33]])), Err(Refused::Malformed));
    assert_eq!(check_path(&root, &k, &fields(&[&a, &[0; 32 * 257]])), Err(Refused::Malformed));
    assert_eq!(check_absent(&root, &k, &fields(&[&[], &[0; 32 * 257]])), Err(Refused::Malformed));
    assert_eq!(check_path(&root, &k, &[unhex(PATH_TO_EXPENSE_A), vec![0]].concat()), Err(Refused::Malformed));
}

fn literal_root(set: &[&Entry], depth: usize) -> [u8; 32] {
    match set {
        [] => empty(),
        [one] => leaf(&one.bytes()),
        _ => {
            let side = |b: u8| set.iter().copied().filter(|e| bit(&e.key(), depth) == b).collect::<Vec<_>>();
            node(&literal_root(&side(0), depth + 1), &literal_root(&side(1), depth + 1))
        }
    }
}

fn arb_entry() -> impl Strategy<Value = Entry> {
    (0..LISTED.len(), any::<u128>(), 1..=MAX_REV, any::<[u8; 32]>(), 1..=2u16).prop_map(|(slot, id, rev, hash, fmt)| {
        let slot = LISTED[slot];
        let id = (slot != "project").then(|| Uuid::from_u128(id.max(1)));
        Entry::new(&km(), slot, id, (slot != "history").then_some(rev), &hash, fmt).unwrap()
    })
}

fn arb_set() -> impl Strategy<Value = Vec<Entry>> {
    proptest::collection::vec(arb_entry(), 0..48).prop_map(|entries| {
        let mut set = sorted(entries);
        set.dedup_by_key(|e| e.key());
        set
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn the_root_does_not_depend_on_the_order_of_insertion(shuffled in arb_set().prop_shuffle()) {
        let set = sorted(shuffled.clone());
        let built = root(&set).unwrap();
        prop_assert_eq!(built, literal_root(&shuffled.iter().collect::<Vec<_>>(), 0));
        let mut grown = Vec::new();
        for e in &shuffled {
            grown = apply_delta(&grown, &[e.bytes()], &Manifest { count: grown.len() as u64 + 1, root: root(&sorted([grown.clone(), vec![e.clone()]].concat())).unwrap(), ..manifest(1, &[]) }).unwrap();
        }
        prop_assert_eq!(root(&grown).unwrap(), built);
    }

    #[test]
    fn any_flipped_bit_of_a_listed_entry_or_a_way_is_refused(set in arb_set(), pick in any::<prop::sample::Index>(), flip in any::<prop::sample::Index>(), probe in any::<u128>()) {
        let held = manifest(1, &set);
        if !set.is_empty() {
            let mut served = list(&set);
            let i = pick.index(served.len());
            let at = flip.index(served[i].len() * 8);
            served[i][at / 8] ^= 1 << (at % 8);
            prop_assert!(read_list(&held, &served).is_err());
            let k = set[i].key();
            let mut path = way(&set, &k).unwrap();
            prop_assert_eq!(check_path(&held.root, &k, &path), Ok(set[i].clone()));
            let at = flip.index(path.len() * 8);
            path[at / 8] ^= 1 << (at % 8);
            prop_assert!(check_path(&held.root, &k, &path).is_err());
            prop_assert!(check_absent(&held.root, &k, &path).is_err());
        }
        let k = expense_key(probe.max(1));
        if set.iter().all(|e| e.key() != k) {
            let mut absent = way(&set, &k).unwrap();
            prop_assert_eq!(check_absent(&held.root, &k, &absent), Ok(()));
            let at = flip.index(absent.len() * 8);
            absent[at / 8] ^= 1 << (at % 8);
            prop_assert!(check_absent(&held.root, &k, &absent).is_err());
            prop_assert!(check_path(&held.root, &k, &absent).is_err());
        }
    }

    #[test]
    fn a_delta_applied_equals_the_list_rebuilt(kept in arb_set(), changes in proptest::collection::vec((any::<prop::sample::Index>(), any::<[u8; 32]>()), 0..8), added in arb_set()) {
        let mut next: BTreeMap<[u8; 32], Entry> = kept.iter().map(|e| (e.key(), e.clone())).collect();
        if !kept.is_empty() {
            for (pick, hash) in &changes {
                let old = &kept[pick.index(kept.len())];
                let rev = old.rev.map(|rev| rev.saturating_add(1).min(MAX_REV));
                next.insert(old.key(), Entry { mac: entry_mac(&km(), hash), rev, ..old.clone() });
            }
        }
        for e in &added {
            next.entry(e.key()).or_insert_with(|| e.clone());
        }
        let rebuilt: Vec<Entry> = next.into_values().collect();
        let delta: Vec<Vec<u8>> = rebuilt.iter().filter(|e| !kept.contains(e)).map(Entry::bytes).collect();
        prop_assert_eq!(apply_delta(&kept, &delta, &manifest(2, &rebuilt)), Ok(rebuilt.clone()));
        prop_assert_eq!(read_list(&manifest(2, &rebuilt), &list(&rebuilt)), Ok(rebuilt));
    }
}

fn hashes(run: impl FnOnce()) -> u64 {
    let before = HASHES.with(|hashes| hashes.get());
    run();
    HASHES.with(|hashes| hashes.get()) - before
}

#[test]
fn a_kept_tree_matches_the_known_roots_and_stays_as_it_was_on_a_refusal() {
    let (before, after) = (six(), updated());
    let mut tree = Tree::read_list(&manifest(1, &before), &list(&before)).unwrap();
    assert_eq!(hex(&tree.root()), ROOT_OF_SIX);
    let delta = vec![unhex(ENTRY_PARTICIPANT_REV_2)];
    assert_eq!(tree.apply_delta(&delta, &manifest(2, &before)), Err(Refused::Root));
    assert_eq!((hex(&tree.root()), tree.entries()), (ROOT_OF_SIX.to_string(), before.clone()));
    assert_eq!(tree.apply_delta(&delta, &manifest(2, &after)), Ok(()));
    assert_eq!((hex(&tree.root()), tree.entries()), (ROOT_UPDATED.to_string(), after.clone()));
    let added = entry("expense", Some(0x18), Some(1), [0xa7; 32], 2);
    assert_eq!(tree.apply_delta(&[added.bytes()], &manifest(3, &after)), Err(Refused::Count));
    assert_eq!(tree.entries(), after);
    assert_eq!(tree.remove(&added.key()), None);
    assert_eq!(tree.put(added.clone()), None);
    assert_eq!(tree.remove(&added.key()), Some(added));
    assert_eq!((hex(&tree.root()), tree.count()), (ROOT_UPDATED.to_string(), 6));
    for e in &after {
        tree.remove(&e.key());
    }
    assert_eq!((tree.root(), tree.count()), (empty(), 0));
}

struct Calls {
    reference: u64,
    delta: u64,
    insert: u64,
    replace: u64,
    remove: u64,
}

fn calls_per_change(n: u64) -> Calls {
    let entries = sorted((1..=n).map(|i| entry("expense", Some(u128::from(i)), Some(1), [0xc0; 32], 2)).collect());
    let mut tree = Tree::new(&entries).unwrap();
    let added = entry("expense", Some(u128::from(n) + 1), Some(1), [0xc1; 32], 2);
    let grown = sorted([entries.clone(), vec![added.clone()]].concat());
    let served = manifest(2, &grown);
    let delta = vec![added.bytes()];
    let reference = hashes(|| assert_eq!(apply_delta(&entries, &delta, &served), Ok(grown.clone())));
    let delta = hashes(|| assert_eq!(tree.apply_delta(&delta, &served), Ok(())));
    assert_eq!(tree.root(), served.root);
    let replaced = Entry { rev: Some(2), ..added.clone() };
    let replace = hashes(|| assert!(tree.put(replaced).is_some()));
    let new = entry("expense", Some(u128::from(n) + 2), Some(1), [0xc2; 32], 2);
    let insert = hashes(|| assert!(tree.put(new).is_none()));
    let key = added.key();
    let remove = hashes(|| assert!(tree.remove(&key).is_some()));
    Calls { reference, delta, insert, replace, remove }
}

#[test]
fn a_single_change_to_a_kept_tree_costs_log_count_hashes() {
    for n in [100, 10_000] {
        let calls = calls_per_change(n);
        let bound = 4 * n.ilog2() as u64 + 8;
        for (what, cost) in [("delta", calls.delta), ("insert", calls.insert), ("replace", calls.replace), ("remove", calls.remove)] {
            assert!(cost < bound, "n {n}: {what} took {cost} hashes, bound {bound}");
        }
        assert!(calls.reference > 3 * n, "n {n}: the reference path took {}", calls.reference);
    }
}

#[test]
#[ignore]
fn tree_hash_calls_measure() {
    println!("| n | apply_delta | Tree::apply_delta | put new | put replace | remove |\n| --- | --- | --- | --- | --- | --- |");
    for n in [100, 10_000, 50_000] {
        let c = calls_per_change(n);
        println!("| {n} | {} | {} | {} | {} | {} |", c.reference, c.delta, c.insert, c.replace, c.remove);
    }
}

#[derive(Clone, Debug)]
enum Change {
    Put(prop::sample::Index, u8),
    Remove(prop::sample::Index),
    Delta(Vec<(prop::sample::Index, u8)>, bool, u8),
}

fn arb_change() -> impl Strategy<Value = Change> {
    prop_oneof![
        (any::<prop::sample::Index>(), any::<u8>()).prop_map(|(pick, mac)| Change::Put(pick, mac)),
        any::<prop::sample::Index>().prop_map(Change::Remove),
        (proptest::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 0..6), any::<bool>(), 0..8u8).prop_map(|(picks, sort, served)| Change::Delta(picks, sort, served)),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn a_tree_that_keeps_its_hashes_matches_the_reference(pool in arb_set().prop_filter("an entry", |set| !set.is_empty()), start in proptest::collection::vec(any::<bool>(), 48), changes in proptest::collection::vec(arb_change(), 0..24)) {
        let with_mac = |pick: &prop::sample::Index, mac: u8| Entry { mac: [mac; 32], ..pool[pick.index(pool.len())].clone() };
        let mut plain: Vec<Entry> = pool.iter().zip(&start).filter(|(_, kept)| **kept).map(|(e, _)| e.clone()).collect();
        prop_assert_eq!(Tree::read_list(&manifest(1, &plain), &list(&plain)).map(|tree| tree.entries()), Ok(plain.clone()));
        let mut tree = Tree::new(&plain).unwrap();
        for change in &changes {
            match change {
                Change::Put(pick, mac) => {
                    let e = with_mac(pick, *mac);
                    let mut next: BTreeMap<[u8; 32], Entry> = plain.iter().map(|e| (e.key(), e.clone())).collect();
                    let old = next.insert(e.key(), e.clone());
                    prop_assert_eq!(tree.put(e), old);
                    plain = next.into_values().collect();
                }
                Change::Remove(pick) => {
                    let key = pool[pick.index(pool.len())].key();
                    let old = plain.iter().position(|e| e.key() == key).map(|at| plain.remove(at));
                    prop_assert_eq!(tree.remove(&key), old);
                }
                Change::Delta(picks, sort, served) => {
                    let mut changed: Vec<Entry> = picks.iter().map(|(pick, mac)| with_mac(pick, *mac)).collect();
                    if *sort {
                        changed = sorted(changed);
                        changed.dedup_by_key(|e| e.key());
                    }
                    let mut next: BTreeMap<[u8; 32], Entry> = plain.iter().map(|e| (e.key(), e.clone())).collect();
                    next.extend(changed.iter().map(|e| (e.key(), e.clone())));
                    let merged: Vec<Entry> = next.into_values().collect();
                    let mut delta = list(&changed);
                    let held = match served {
                        5 => Manifest { count: merged.len() as u64 + 1, ..manifest(2, &merged) },
                        6 => Manifest { count: merged.len() as u64, ..manifest(2, &plain) },
                        7 => {
                            delta.push(vec![0]);
                            manifest(2, &merged)
                        }
                        _ => manifest(2, &merged),
                    };
                    let reference = apply_delta(&plain, &delta, &held);
                    prop_assert_eq!(tree.apply_delta(&delta, &held).map(|()| tree.entries()), reference.clone());
                    if let Ok(next) = reference {
                        plain = next;
                    }
                }
            }
            prop_assert_eq!(tree.entries(), plain.clone());
            prop_assert_eq!(tree.count(), plain.len() as u64);
            prop_assert_eq!(tree.root(), root(&plain).unwrap());
        }
    }
}
