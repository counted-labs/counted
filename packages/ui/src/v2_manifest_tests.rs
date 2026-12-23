use super::*;
use crate::v2_pair::{open_slot, seal_slot, Field, Keys, Opened, Under};
use crate::v2_claims::{k_entry, manifest_secret};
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

const ROOT_OF_ONE: &str = "1446ce6311619229db8286ef15a5ab9c31840d4a25657dd803b9c897219f1966";
const ROOT_OF_TWO: &str = "6f6acadfb00dba6ec49b3a718b9232efcd8d39db0f5ab53748359d6e28614605";
const ROOT_OF_SIX: &str = "ef81e04f52c597d59d8b57ac500369cecc97838b9e2e89f395d0441044f818df";
const ROOT_UPDATED: &str = "3a54b6a211ab38b2c609766ba2fee1d8fa318d10b50d6f20a4e877ac848b1986";
const ENTRY_PROJECT: &str = "0000000770726f6a65637400000008000000000000000100000020033d8c1e912399f8660c3effac78a682848a023504ec5866b622476258723aab000000020002";
const ENTRY_PARTICIPANT: &str = "0000000b7061727469636970616e74000000100000000000000000000000000000000b0000000800000000000000010000002037949ccf253ea83c87dd61fa9ce929f10986fdd524193ee274aeb718773ba430000000020002";
const ENTRY_PARTICIPANT_REV_2: &str = "0000000b7061727469636970616e74000000100000000000000000000000000000000b000000080000000000000002000000207a268bb30efba8feaa58858083c4f5826fec9af8539b43a77a15839d7302da3d000000020002";
const SIX: [(&str, &str); 6] = [
    ("2ec5aced7f0fdaebe693558394938d1550dca4f3afb531c711e048448749a207", "00000007657870656e7365000000100000000000000000000000000000000a00000008000000000000000100000020e77c73c152a183c13bf45b74b24f7818ea456357a8a6eebc5be33f752336d1ec000000020001"),
    ("7b98aba7b7f3d6441b562174d883d44c33e8d7bb4c25c3256609f3068cc71b92", "0000000472756c650000001000000000000000000000000000000011000000080000000000000001000000206d622a555a9f8ca67627cc4a7f8eb644fe9574793ce6eaa58a3bd6463b7024c7000000020002"),
    ("ae7f2ee5ae534bf4403cd388c53d4e2b53ef1ca8b47fa6448e2ca15ea89108d4", "00000007657870656e7365000000100000000000000000000000000000001300000008000000000000000100000020bb08612d634a838934b06d65d2a1b5a899f042a74d37a7ed0b61192988e21910000000020002"),
    ("ae8c19ffe2b5c03ea29cc6831de9bc4ea1204122d934724636eab010ed9b9c43", "00000007686973746f7279000000100000000000000000000000000000001000000020e97ea41e01798c2edf5c836d4935a17fdb9e4c348cab5fc5aa41e142df3869cd000000020002"),
    ("d0e39b00ef365cbc89477b3324e7bb46317c7fe7e6598ded10071a977b3d8464", ENTRY_PROJECT),
    ("e39bd2d93bc537c0b41a7fd378caebc8a03021addf2dab91c6735b89e7da3505", ENTRY_PARTICIPANT),
];
const PATH_TO_EXPENSE_A: &str = "0000005500000007657870656e7365000000100000000000000000000000000000000a00000008000000000000000100000020e77c73c152a183c13bf45b74b24f7818ea456357a8a6eebc5be33f752336d1ec00000002000100000040c0e4632a9f67d2909e3f1034aa90a39154d882e71c2af7a673d5aaee9f5a66e26487178c5619d72854bbee1c34a398dc90813be2984cae18c2daccfd798e74ea";
const ABSENT_EXPENSE_18: &str = "00000000000000e031515cc2a49285be1a0e41c6ef167207d4cf7912e66970e3a3840596aeaa8393b201ba8830da8c659ac6b1a90d6839c8bb9609cdaf731c6d3b3c6daf9bed749ee3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855e22ea22c07da0162554788d9f96f20e23ad80189e789d8e9cfe3c22351aade9a";
const MANIFEST_1: &str = "00000013636f756e7465642f76322f6d616e696665737400000010000000000000000000000000000000010000000400000002000000040000000200000008000000000000000100000008000000000000000600000020ef81e04f52c597d59d8b57ac500369cecc97838b9e2e89f395d0441044f818df00000000";
const MAC_1: &str = "cfecf4136f346a0c47083b8d0149d4935bd83c636fa84719be47c1109983a4e7";
const MANIFEST_S_BELOW_E: &str = "00000013636f756e7465642f76322f6d616e696665737400000010000000000000000000000000000000010000000400000003000000040000000200000008000000000000000100000008000000000000000600000020ef81e04f52c597d59d8b57ac500369cecc97838b9e2e89f395d0441044f818df00000000";
const MAC_S_BELOW_E: &str = "ffe5e41aacc2b67f30d2eb9a6478ed66b67e38ba4f0d28c3b0c0b7511d7d4e7d";
const MANIFEST_2: &str = "00000013636f756e7465642f76322f6d616e6966657374000000100000000000000000000000000000000100000004000000020000000400000002000000080000000000000002000000080000000000000006000000203a54b6a211ab38b2c609766ba2fee1d8fa318d10b50d6f20a4e877ac848b198600000000";
const ADDR_E_F_UNDER_S_2: &str = "c70a0a4a54c14fbc9121ef274481993e06c2a57d514639f201d34fa0f66f3e33";
const MEMBERSHIP_ENTRIES: [(&str, &str); 3] = [
    ("0000000b636c61696d2d6c6162656c00000020c70a0a4a54c14fbc9121ef274481993e06c2a57d514639f201d34fa0f66f3e33000000080000000000000001000000202907f3f4ea75110d2f905dc089cd6201b9302980859e727b1cdfd59bea075c00000000020002", "e04ab0b6db1ce50cda35c0a61d8fcc07792e3ac56fcc3985ab97a68fc3539d71"),
    ("0000000c7061796d656e742d636f707900000020c70a0a4a54c14fbc9121ef274481993e06c2a57d514639f201d34fa0f66f3e3300000008000000000000000100000020e4b01058688555eb670564b44f460d638f78cfe0c1f60749a704c3b94f1cd80c000000020002", "78b9ff8ce5769a0312cf443d2649de41e8700d467370b1b2751e7983000349b1"),
    ("0000000a62616467652d636f707900000020c70a0a4a54c14fbc9121ef274481993e06c2a57d514639f201d34fa0f66f3e33000000080000000000000001000000202019f5adc4673db49348a8399fa104b47c505611f473c1cc61f3916018c80423000000020002", "154f5668b1645176b65a9f982d49c155b3143e165a51b07523c2dc8b0c54399d"),
];
const ROOT_OF_NINE: &str = "db75a7631ec23f0a0180a49dff6288ec071819593420ab32290e3c591669496f";
const MAC_2: &str = "f0ddd7fbd541f127530048c3643a6a4186e525bbac49ca7ac8a9af377366d585";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(text: &str) -> Vec<u8> {
    (0..text.len()).step_by(2).map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap()).collect()
}

fn unhex32(text: &str) -> [u8; 32] {
    unhex(text).try_into().unwrap()
}

fn k_entry_2() -> [u8; 32] {
    k_entry(&manifest_secret(&EPOCH_2_KEY))
}

fn v1_expense_hash() -> [u8; 32] {
    let slot = Slot { name: "expense", ids: &[Field::Id(Uuid::from_u128(0xa))], rev: Some(1) };
    version_hash(&m_u(PROJECT, &slot, pad_json(V1_EXPENSE.into()).as_bytes()))
}

fn entry(slot: &str, id: Option<u128>, rev: Option<u64>, version_hash: [u8; 32], fmt: u16) -> Entry {
    Entry::new(&k_entry_2(), slot, id.map(|id| Uuid::from_u128(id).into()), rev, &version_hash, fmt).unwrap()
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

pub(super) fn six() -> Vec<Entry> {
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
    Manifest { project: PROJECT, epoch: 2, s: 2, mepoch, count: entries.len() as u64, root: root(entries).unwrap(), ext: vec![] }
}

fn list(entries: &[Entry]) -> Vec<Vec<u8>> {
    entries.iter().map(Entry::bytes).collect()
}

fn expense_key(id: u128) -> [u8; 32] {
    key("expense", Some(Uuid::from_u128(id).into()))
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
fn k_entry_matches_its_known_answer() {
    let secret = manifest_secret(&EPOCH_2_KEY);
    assert_eq!(hex(&k_entry(&secret)), "dff7be14d6e002af6ba426ffa1c5f963ae6266868c145689bcb054567b67dd5d");
    let mut expected = [0u8; 32];
    Hkdf::<Sha256>::new(None, &secret).expand(b"counted/v2/manifest-entry", &mut expected).unwrap();
    assert_eq!(k_entry(&secret), expected);
    assert_ne!(k_entry(&secret), k_manifest(&EPOCH_2_KEY));
    assert_ne!(k_entry(&secret), secret);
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
    assert_eq!(Entry::new(&k_entry_2(), "history", Some(Uuid::from_u128(0x10).into()), Some(1), &[0xa4; 32], 2), Err(Refused::Malformed));
    let expense = expense_a();
    assert_eq!((expense.fmt, expense.mac), (1, entry_mac(&k_entry_2(), &unhex32(HASH_EXPENSE))));
    assert_eq!(hex(&expense.bytes()), SIX[0].1);
    assert_eq!(Entry::new(&k_entry_2(), "expense", Some(Uuid::from_u128(0xa).into()), None, &[0; 32], 1), Err(Refused::Malformed));
    assert!(Entry::new(&k_entry_2(), "rule", Some(Uuid::from_u128(0x11).into()), Some(0), &[0; 32], 1).is_ok(), "a v1 rule's version starts at 0");
    assert_eq!(Entry::new(&k_entry_2(), "rule", Some(Uuid::from_u128(0x11).into()), Some(0), &[0; 32], 2), Err(Refused::Malformed));
    assert_eq!(Entry::new(&k_entry_2(), "expense", Some(Uuid::from_u128(0xa).into()), Some(0), &[0; 32], 1), Err(Refused::Malformed));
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
    assert_eq!(apply_delta(&before, Answer::Delta(&delta), &manifest(2, &after)), Ok(after.clone()));
    assert_eq!(apply_delta(&before, Answer::Delta(&[]), &manifest(2, &after)), Err(Refused::Root));
    let mut grown = after.clone();
    grown.push(entry("expense", Some(0x18), Some(1), [0xa7; 32], 2));
    let grown = sorted(grown);
    let new_entry = vec![entry("expense", Some(0x18), Some(1), [0xa7; 32], 2).bytes()];
    assert_eq!(apply_delta(&after, Answer::Delta(&new_entry), &manifest(3, &grown)), Ok(grown.clone()));
    assert_eq!(apply_delta(&after, Answer::Delta(&new_entry), &manifest(3, &after)), Err(Refused::Count));
}

#[test]
fn a_delta_holding_unchanged_entries_and_a_whole_list_to_a_delta_request_are_read_against_the_manifest() {
    let (before, after) = (six(), updated());
    let served = manifest(2, &after);
    assert_eq!(delta_since(Some(&manifest(1, &before)), &served), Some(1));
    let with_one_unchanged = list(&sorted(vec![participant_b(2, [0xb2; 32]), project_p()]));
    let mut forged = after.clone();
    let project = forged.iter().position(|e| e.slot == "project").unwrap();
    forged[project] = entry("project", None, Some(1), [0xee; 32], 2);
    let mut twice = list(&after);
    twice.insert(1, twice[0].clone());
    let mut swapped = list(&after);
    swapped.swap(0, 1);
    let mut grown = after.clone();
    grown.push(entry("expense", Some(0x18), Some(1), [0xa7; 32], 2));
    let grown = list(&sorted(grown));
    let cases: [(Answer, Result<(), Refused>); 10] = [
        (Answer::Delta(&with_one_unchanged), Ok(())),
        (Answer::Delta(&list(&after)), Ok(())),
        (Answer::Delta(&list(&forged)), Err(Refused::Root)),
        (Answer::Delta(&twice), Err(Refused::Twice)),
        (Answer::Delta(&swapped), Err(Refused::Malformed)),
        (Answer::Delta(&grown), Err(Refused::Count)),
        (Answer::Whole(&list(&after)), Ok(())),
        (Answer::Whole(&list(&before)), Err(Refused::Root)),
        (Answer::Whole(&list(&after)[..5]), Err(Refused::Count)),
        (Answer::Whole(&twice), Err(Refused::Twice)),
    ];
    for (i, (answer, expected)) in cases.into_iter().enumerate() {
        assert_eq!(apply_delta(&before, answer, &served).map(|_| ()), expected, "case {i}");
        let mut tree = Tree::new(&before).unwrap();
        assert_eq!(tree.apply_delta(answer, &served), expected, "tree, case {i}");
        let held = if expected.is_ok() { &after } else { &before };
        assert_eq!(tree.entries(), *held, "tree, case {i}");
        if expected.is_ok() {
            assert_eq!(apply_delta(&before, answer, &served), Ok(after.clone()), "case {i}");
        }
    }
}

fn membership(secret: &[u8; 32], k_entry: &[u8; 32]) -> Vec<Entry> {
    let addr = Claims { secret: *secret }.addr(PROJECT, Uuid::from_u128(0xb), Uuid::from_u128(0x17));
    ["claim-label", "payment-copy", "badge-copy"].iter().zip([0xc1u8, 0xc2, 0xc3]).map(|(slot, hash)| Entry::new(k_entry, slot, Some(Id::Addr(addr)), Some(1), &[hash; 32], 2).unwrap()).collect()
}

fn rebuilt_at_3() -> (Vec<Entry>, Vec<Entry>, Manifest) {
    let (s_2, s_3) = (manifest_secret(&EPOCH_2_KEY), manifest_secret(&[0x23; 32]));
    let kept = sorted([six(), membership(&s_2, &k_entry(&s_2))].concat());
    let k_entry_3 = k_entry(&s_3);
    let hashes: [[u8; 32]; 6] = [[0xa1; 32], [0xa2; 32], v1_expense_hash(), [0xa4; 32], [0xa5; 32], [0xa6; 32]];
    let ids = [("project", None, Some(1), 2), ("participant", Some(0xb), Some(1), 2), ("expense", Some(0xa), Some(1), 1), ("history", Some(0x10), None, 2), ("rule", Some(0x11), Some(1), 2), ("expense", Some(0x13), Some(1), 2)];
    let renewed = ids.iter().zip(hashes).map(|((slot, id, rev, fmt), hash)| Entry::new(&k_entry_3, slot, id.map(|id: u128| Uuid::from_u128(id).into()), *rev, &hash, *fmt).unwrap());
    let rebuilt = sorted(renewed.chain(membership(&s_3, &k_entry_3)).collect());
    let manifest = Manifest { epoch: 3, s: 3, ..manifest(2, &rebuilt) };
    (kept, rebuilt, manifest)
}

#[test]
fn a_marked_whole_list_across_a_rebuild_replaces_the_kept_list() {
    let (kept, rebuilt, after) = rebuilt_at_3();
    assert_eq!(kept.len(), 9);
    assert!(rebuilt.iter().all(|e| !kept.contains(e)), "every entry renewed");
    let whole = list(&rebuilt);
    assert_eq!(apply_delta(&kept, Answer::Whole(&whole), &after), Ok(rebuilt.clone()));
    assert_eq!(apply_delta(&kept, Answer::Delta(&whole), &after), Err(Refused::Count), "merged, the old addresses stay");
    assert_eq!(apply_delta(&kept, Answer::Whole(&whole[..8]), &after), Err(Refused::Count));
    assert_eq!(apply_delta(&kept, Answer::Whole(&list(&kept)), &after), Err(Refused::Root));
    let mut tree = Tree::new(&kept).unwrap();
    assert_eq!(tree.apply_delta(Answer::Whole(&whole[..8]), &after), Err(Refused::Count));
    assert_eq!(tree.entries(), kept, "a refused whole list leaves the tree as it was");
    assert_eq!(tree.apply_delta(Answer::Delta(&whole), &after), Err(Refused::Count));
    assert_eq!(tree.entries(), kept);
    assert_eq!(tree.apply_delta(Answer::Whole(&whole), &after), Ok(()));
    assert_eq!((tree.entries(), tree.root(), tree.count()), (rebuilt.clone(), after.root, 9));
}

#[test]
fn a_device_that_sees_s_change_asks_for_the_whole_list() {
    let (kept, rebuilt, after) = rebuilt_at_3();
    let before = Manifest { epoch: 2, s: 2, ..manifest(1, &kept) };
    assert_eq!(delta_since(Some(&before), &after), None);
    assert_eq!(delta_since(None, &after), None);
    assert_eq!(delta_since(Some(&before), &Manifest { s: 2, ..after.clone() }), Some(1), "a switch that kept s");
    assert_eq!(delta_since(Some(&manifest(1, &six())), &manifest(2, &updated())), Some(1));
    assert_eq!(delta_since(Some(&after), &Manifest { mepoch: 3, ..after.clone() }), Some(2));
    assert_eq!(read_list(&after, &list(&rebuilt)), Ok(rebuilt));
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
    assert_eq!(apply_delta(&six, Answer::Delta(&delta), &manifest(2, &updated())), Err(Refused::Malformed));
}

#[test]
fn the_manifest_bytes_and_mac_match_their_known_answer() {
    let first = manifest(1, &six());
    assert_eq!(hex(&first.bytes()), MANIFEST_1);
    assert_eq!(hex(&first.mac(&EPOCH_2_KEY)), MAC_1);
    assert_ne!(Manifest { s: 1, ..first.clone() }.mac(&EPOCH_2_KEY), first.mac(&EPOCH_2_KEY), "s is MACed");
    let below_e = Manifest { epoch: 3, ..first.clone() };
    assert_eq!(hex(&below_e.bytes()), MANIFEST_S_BELOW_E, "e, then s");
    assert_eq!(hex(&below_e.mac(&[0x23; 32])), MAC_S_BELOW_E);
    let second = manifest(2, &updated());
    assert_eq!(hex(&second.bytes()), MANIFEST_2);
    assert_eq!(hex(&second.mac(&EPOCH_2_KEY)), MAC_2);
}

const K_ENTRY: [u8; 32] = [0x26; 32];
const K_ENTRY_AGAIN: [u8; 32] = [0x27; 32];
const CARRIED_PROJECT: &str = "0000000770726f6a656374000000080000000000000001000000200d772b3176e0328c7dac622e7e0e1c92a538c199a5f79e4d3c915d963f3367cf000000020002";
const CARRIED_AGAIN: &str = "0000000770726f6a6563740000000800000000000000010000002070a0f23c32e5bc2e4ea38821931df9004cf54bbbf5dbde4d67db537ad9c38777000000020002";
const CARRIED_HISTORY: &str = "00000007686973746f7279000000100000000000000000000000000000001000000020e9bbe70fd6855820128ede155a0ec9498670c96857b96dd327c1f04006b70af3000000020002";

#[test]
fn a_carried_entry_matches_its_known_answers() {
    let stored = unhex(ENTRY_PROJECT);
    let carried = Entry::carried(&K_ENTRY, &stored).unwrap();
    assert_eq!(hex(&carried.bytes()), CARRIED_PROJECT);
    assert_eq!(Entry { mac: project_p().mac, ..carried.clone() }, project_p(), "its slot, ids, rev and fmt kept");
    let mut message = Vec::new();
    push_field(&mut message, b"counted/v2/carried-entry");
    push_field(&mut message, &stored);
    assert_eq!(carried.mac, hmac(&K_ENTRY, &message));
    assert_eq!(carried.mac, carried_mac(&K_ENTRY, &stored));
    let mut unlabelled = Vec::new();
    push_field(&mut unlabelled, &stored);
    assert_ne!(carried.mac, hmac(&K_ENTRY, &unlabelled), "under its label");

    let again = Entry::carried(&K_ENTRY_AGAIN, &carried.bytes()).unwrap();
    assert_eq!(hex(&again.bytes()), CARRIED_AGAIN, "a carry of a carried entry binds it as served");
    assert_ne!(again.mac, carried_mac(&K_ENTRY_AGAIN, &stored), "not the original directly (backlog 0.223)");

    let history = Entry::carried(&K_ENTRY, &history_h().bytes()).unwrap();
    assert_eq!(hex(&history.bytes()), CARRIED_HISTORY);
    assert_eq!((history.slot, history.id, history.rev, history.fmt), ("history", Some(Uuid::from_u128(0x10).into()), None, 2));

    for at in 0..stored.len() {
        let mut flipped = stored.clone();
        flipped[at] ^= 1;
        if let Ok(other) = Entry::carried(&K_ENTRY, &flipped) {
            assert_ne!(other.mac, carried.mac, "byte {at}");
        }
    }
    assert_eq!(Entry::carried(&K_ENTRY, &stored[..stored.len() - 1]), Err(Refused::Malformed));
    assert_eq!(Entry::carried(&K_ENTRY, &[stored.clone(), vec![0]].concat()), Err(Refused::Malformed));
}

#[test]
fn a_device_pins_epoch_mepoch_and_mac() {
    let (first, second) = (manifest(1, &six()), manifest(2, &updated()));
    let (mac_1, mac_2) = (unhex32(MAC_1), unhex32(MAC_2));
    let pin_1 = Pin { epoch: 2, mepoch: 1, mac: mac_1, ext: vec![] };
    let pin_2 = Pin { epoch: 2, mepoch: 2, mac: mac_2, ext: vec![] };
    let check = |pinned, manifest: &Manifest, mac: &[u8; 32]| check_manifest(pinned, None, PROJECT, 2, &EPOCH_2_KEY, manifest, mac);
    assert_eq!(check(None, &first, &mac_1), Ok(Checked::Pin(pin_1.clone())));
    assert_eq!(check(Some(pin_1.clone()), &first, &mac_1), Ok(Checked::Same));
    assert_eq!(check(Some(pin_1.clone()), &second, &mac_2), Ok(Checked::Pin(pin_2.clone())));
    assert_eq!(check(Some(pin_2.clone()), &first, &mac_1), Err(Refused::Rollback));
    let fork = Manifest { root: second.root, ..first.clone() };
    assert_eq!(check(Some(pin_1.clone()), &fork, &fork.mac(&EPOCH_2_KEY)), Err(Refused::Fork));
    let poisoned = Pin { epoch: 1, mepoch: MAX_REV, mac: [0; 32], ext: vec![] };
    assert_eq!(check(Some(poisoned.clone()), &first, &mac_1), Ok(Checked::Pin(pin_1.clone())), "a higher verified epoch beats any mepoch under an older one");
    let mut flipped = mac_1;
    flipped[31] ^= 1;
    assert_eq!(check(None, &first, &flipped), Err(Refused::Mac));
    assert_eq!(check(None, &first, &first.mac(&EPOCH_1_KEY)), Err(Refused::Mac));
    assert_eq!(check(None, &Manifest { project: Uuid::from_u128(2), ..first.clone() }, &mac_1), Err(Refused::Project));
    assert_eq!(check_manifest(None, None, PROJECT, 1, &EPOCH_1_KEY, &first, &mac_1), Ok(Checked::Wait));
    assert_eq!(check_manifest(None, None, PROJECT, 3, &[0x23; 32], &first, &mac_1), Err(Refused::Epoch));
    assert_eq!(check_manifest(Some(pin_2.clone()), None, PROJECT, 3, &[0x23; 32], &first, &mac_1), Err(Refused::Epoch));
    for mepoch in [0, MAX_REV + 1] {
        let odd = Manifest { mepoch, ..first.clone() };
        assert_eq!(check(None, &odd, &odd.mac(&EPOCH_2_KEY)), Err(Refused::Malformed), "{mepoch}");
    }
    let skipped = Manifest { ext: unhex("00040000000000"), ..first.clone() };
    assert!(matches!(check(None, &skipped, &skipped.mac(&EPOCH_2_KEY)), Ok(Checked::Pin(_))));
    let truncated = Manifest { ext: vec![0, 1], ..first.clone() };
    assert_eq!(check(None, &truncated, &truncated.mac(&EPOCH_2_KEY)), Err(Refused::Malformed));
}

#[test]
fn a_manifest_hidden_by_a_newer_writer_asks_for_an_update_only_once_its_mac_and_pin_hold() {
    let first = manifest(1, &six());
    let pin_1 = Pin { epoch: 2, mepoch: 1, mac: unhex32(MAC_1), ext: vec![] };
    let check = |pinned, manifest: &Manifest, mac: &[u8; 32]| check_manifest(pinned, None, PROJECT, 2, &EPOCH_2_KEY, manifest, mac);
    let read_only = Manifest { ext: unhex("00040100000000"), ..first.clone() };
    assert!(matches!(check(None, &read_only, &read_only.mac(&EPOCH_2_KEY)), Ok(Checked::Pin(_))));
    let hidden = Manifest { mepoch: 2, ext: unhex("00040200000000"), ..first.clone() };
    let mac = hidden.mac(&EPOCH_2_KEY);
    let floor = Pin { epoch: 2, mepoch: 2, mac, ext: hidden.ext.clone() };
    assert_eq!(check(None, &hidden, &mac), Err(Refused::Newer(floor.clone())));
    assert_eq!(check(Some(pin_1.clone()), &hidden, &mac), Err(Refused::Newer(floor.clone())));
    assert_eq!(on_refusal(None, None, Refused::Newer(floor.clone())), OnRefusal::UpdateApp);
    assert_eq!(on_refusal(Some(pin_1.clone()), None, Refused::Newer(floor.clone())), OnRefusal::UpdateApp);

    let mut forged = mac;
    forged[0] ^= 1;
    assert_eq!(check(Some(pin_1.clone()), &hidden, &forged), Err(Refused::Mac));
    assert_eq!(check(Some(pin_1.clone()), &hidden, &hidden.mac(&EPOCH_1_KEY)), Err(Refused::Mac));
    let pin_2 = Pin { epoch: 2, mepoch: 3, mac: [0; 32], ext: vec![] };
    assert_eq!(check(Some(pin_2.clone()), &hidden, &mac), Err(Refused::Rollback));
    let pin_fork = Pin { epoch: 2, mepoch: 2, mac: [0; 32], ext: vec![] };
    assert_eq!(check(Some(pin_fork.clone()), &hidden, &mac), Err(Refused::Fork));
    assert_eq!(check(Some(pin_1.clone()), &Manifest { project: Uuid::from_u128(2), ..hidden.clone() }, &mac), Err(Refused::Project));
    for refused in [Refused::Mac, Refused::Rollback, Refused::Fork, Refused::Project] {
        assert_eq!(on_refusal(Some(pin_1.clone()), None, refused.clone()), OnRefusal::ServerFault);
    }
}

#[test]
fn the_update_state_sticks_until_a_manifest_at_or_above_its_floor_is_accepted() {
    let first = manifest(1, &six());
    let (mac_1, pin_1) = (unhex32(MAC_1), Pin { epoch: 2, mepoch: 1, mac: unhex32(MAC_1), ext: vec![] });
    let check = |pinned, floor, manifest: &Manifest, mac: &[u8; 32]| check_manifest(pinned, floor, PROJECT, 2, &EPOCH_2_KEY, manifest, mac);
    let hidden = Manifest { mepoch: 2, ext: unhex("00040200000000"), ..first.clone() };
    let Err(Refused::Newer(floor)) = check(Some(pin_1.clone()), None, &hidden, &hidden.mac(&EPOCH_2_KEY)) else { panic!("hidden") };
    for pinned in [Some(pin_1.clone()), None] {
        assert_eq!(check(pinned.clone(), Some(floor.clone()), &first, &mac_1), Err(Refused::Rollback), "{pinned:?}");
        assert_eq!(on_refusal(pinned.clone(), Some(floor.clone()), Refused::Rollback), OnRefusal::UpdateAppAndServerFault, "{pinned:?}");
        let other = Manifest { mepoch: 2, ..first.clone() };
        assert_eq!(check(pinned.clone(), Some(floor.clone()), &other, &other.mac(&EPOCH_2_KEY)), Err(Refused::Fork), "{pinned:?}");
        assert_eq!(on_refusal(pinned.clone(), Some(floor.clone()), Refused::Fork), OnRefusal::UpdateAppAndServerFault, "{pinned:?}");
        assert_eq!(check(pinned.clone(), Some(floor.clone()), &hidden, &floor.mac), Err(Refused::Newer(floor.clone())), "{pinned:?}");
        let next = Manifest { mepoch: 3, ..first.clone() };
        let mac_3 = next.mac(&EPOCH_2_KEY);
        assert_eq!(check(pinned.clone(), Some(floor.clone()), &next, &mac_3), Ok(Checked::Pin(Pin { epoch: 2, mepoch: 3, mac: mac_3, ext: vec![] })), "{pinned:?}");
    }
    let next = Manifest { mepoch: 3, ..first.clone() };
    let pin_3 = Pin { epoch: 2, mepoch: 3, mac: next.mac(&EPOCH_2_KEY), ext: vec![] };
    assert_eq!(check(Some(pin_3.clone()), Some(floor.clone()), &next, &pin_3.mac), Ok(Checked::Same), "a pin above a stale floor wins");
    assert_eq!(check(Some(pin_3.clone()), Some(floor.clone()), &hidden, &floor.mac), Err(Refused::Rollback));
}

#[test]
fn the_update_state_matches_its_known_answers() {
    let first = manifest(1, &six());
    let pin_1 = Pin { epoch: 2, mepoch: 1, mac: unhex32(MAC_1), ext: vec![] };
    let check = |pinned, floor, manifest: &Manifest, mac: &[u8; 32]| check_manifest(pinned, floor, PROJECT, 2, &EPOCH_2_KEY, manifest, mac);
    let hidden = Manifest { mepoch: 2, ext: unhex("00040200000000"), ..first.clone() };
    let other = Manifest { mepoch: 2, ..first.clone() };
    let next = Manifest { mepoch: 3, ..first.clone() };
    assert_eq!(hex(&hidden.bytes()), "00000013636f756e7465642f76322f6d616e696665737400000010000000000000000000000000000000010000000400000002000000040000000200000008000000000000000200000008000000000000000600000020ef81e04f52c597d59d8b57ac500369cecc97838b9e2e89f395d0441044f818df0000000700040200000000");
    let (mac_hidden, mac_other, mac_next) = (hidden.mac(&EPOCH_2_KEY), other.mac(&EPOCH_2_KEY), next.mac(&EPOCH_2_KEY));
    assert_eq!([hex(&mac_hidden), hex(&mac_other), hex(&mac_next)], ["0e183186081d8b801126dfcdec82fb68a6609f8bcffa370321740a9eff578740", "07b937ab00a3323f27b4607d1525aa357db7463c46943e0831d9aefda4e8d03d", "5cf974cfcf9855196103694b4a0b40404f58c4b9f88ec193ed8a545fa1b58603"]);

    let floor = Pin { epoch: 2, mepoch: 2, mac: mac_hidden, ext: hidden.ext.clone() };
    assert_eq!(check(Some(pin_1.clone()), None, &hidden, &mac_hidden), Err(Refused::Newer(floor.clone())));
    assert_eq!(on_refusal(Some(pin_1.clone()), Some(floor.clone()), Refused::Newer(floor.clone())), OnRefusal::UpdateApp);
    assert_eq!(check(Some(pin_1.clone()), Some(floor.clone()), &first, &pin_1.mac), Err(Refused::Rollback));
    assert_eq!(on_refusal(Some(pin_1.clone()), Some(floor.clone()), Refused::Rollback), OnRefusal::UpdateAppAndServerFault);
    assert_eq!(check(Some(pin_1.clone()), Some(floor.clone()), &other, &mac_other), Err(Refused::Fork));
    assert_eq!(on_refusal(Some(pin_1.clone()), Some(floor.clone()), Refused::Fork), OnRefusal::UpdateAppAndServerFault);
    assert_eq!(check(Some(pin_1.clone()), Some(floor.clone()), &hidden, &mac_hidden), Err(Refused::Newer(floor.clone())));
    let pin_3 = Pin { epoch: 2, mepoch: 3, mac: mac_next, ext: vec![] };
    assert_eq!(check(Some(pin_1.clone()), Some(floor.clone()), &next, &mac_next), Ok(Checked::Pin(pin_3.clone())));
    assert_eq!(check(Some(pin_3.clone()), None, &hidden, &mac_hidden), Err(Refused::Rollback));
    let mut forged = mac_hidden;
    forged[0] ^= 1;
    assert_eq!(check(None, Some(floor.clone()), &hidden, &forged), Err(Refused::Mac));
    assert_eq!(on_refusal(None, Some(floor.clone()), Refused::Mac), OnRefusal::UpdateAppAndServerFault);
}

#[test]
fn a_refusal_in_the_update_state_adds_the_server_fault_beside_update_the_app() {
    let pin_1 = Pin { epoch: 2, mepoch: 1, mac: unhex32(MAC_1), ext: vec![] };
    let floor = Pin { epoch: 2, mepoch: 2, mac: [0x2f; 32], ext: vec![] };
    let others = [Refused::Malformed, Refused::Twice, Refused::Count, Refused::Root, Refused::OtherKey, Refused::Present, Refused::Way, Refused::Project, Refused::Epoch, Refused::Mac, Refused::Rollback, Refused::Fork, Refused::Entries, Refused::Row];
    for refused in others {
        assert_eq!(on_refusal(None, Some(floor.clone()), refused.clone()), OnRefusal::UpdateAppAndServerFault, "{refused:?}");
        assert_eq!(on_refusal(Some(pin_1.clone()), Some(floor.clone()), refused.clone()), OnRefusal::UpdateAppAndServerFault, "{refused:?}");
        assert_eq!(on_refusal(Some(pin_1.clone()), None, refused.clone()), OnRefusal::ServerFault, "{refused:?}");
        assert_eq!(on_refusal(None, None, refused.clone()), OnRefusal::AsWithoutManifest, "{refused:?}");
    }
    for (pinned, held) in [(None, None), (Some(pin_1.clone()), None), (None, Some(floor.clone())), (Some(pin_1.clone()), Some(floor.clone()))] {
        assert_eq!(on_refusal(pinned.clone(), held.clone(), Refused::Newer(floor.clone())), OnRefusal::UpdateApp, "{pinned:?} {held:?}");
    }
}

#[test]
fn a_refusal_after_a_pin_is_a_server_fault() {
    assert_eq!(on_refusal(None, None, Refused::Mac), OnRefusal::AsWithoutManifest);
    assert_eq!(on_refusal(Some(Pin { epoch: 2, mepoch: 1, mac: unhex32(MAC_1), ext: vec![] }), None, Refused::Mac), OnRefusal::ServerFault);
}

#[test]
fn eight_slots_are_listed() {
    assert_eq!(LISTED.len(), 8);
    for slot in ["project", "participant", "expense", "rule", "history", "claim-label", "payment-copy", "badge-copy"] {
        assert!(is_listed(slot), "{slot}");
    }
    for slot in ["member-key", "sig", "roster-sealed", "keyring", "keyring-fill", "display-name", "preferences", ""] {
        assert!(!is_listed(slot), "{slot}");
        assert_eq!(Entry::new(&k_entry_2(), slot, Some(Uuid::from_u128(0xb).into()), Some(1), &[0; 32], 2), Err(Refused::Malformed), "{slot}");
    }
    let member_key = [&10u32.to_be_bytes()[..], b"member-key", &unhex(ENTRY_PARTICIPANT)[15..]].concat();
    assert_eq!(Entry::parse(&member_key), Err(Refused::Malformed));
}

#[test]
fn a_membership_entry_names_addr_alone_and_matches_its_known_answers() {
    let mut nine = six();
    for (bytes, key) in MEMBERSHIP_ENTRIES {
        let entry = Entry::parse(&unhex(bytes)).unwrap();
        assert_eq!(hex(&entry.bytes()), bytes);
        assert_eq!(hex(&entry.key()), key);
        nine.push(entry);
    }
    assert_eq!(hex(&root(&sorted(nine)).unwrap()), ROOT_OF_NINE);
    let fields = |parts: &[&[u8]]| parts.iter().flat_map(|part| [&(part.len() as u32).to_be_bytes()[..], part].concat()).collect::<Vec<u8>>();
    let (addr, id, mac, rev, fmt) = (unhex(ADDR_E_F_UNDER_S_2), Uuid::from_u128(0xb), [0xc1; 32], 1u64.to_be_bytes(), 2u16.to_be_bytes());
    for slot in ["claim-label", "payment-copy", "badge-copy"] {
        assert!(Entry::parse(&fields(&[slot.as_bytes(), &addr, &rev, &mac, &fmt])).is_ok(), "{slot}");
        assert_eq!(Entry::parse(&fields(&[slot.as_bytes(), id.as_bytes(), &rev, &mac, &fmt])), Err(Refused::Malformed), "{slot}: an entity id in place of addr");
        assert_eq!(Entry::parse(&fields(&[slot.as_bytes(), &addr, &addr, &rev, &mac, &fmt])), Err(Refused::Malformed), "{slot}: two ids");
        assert_eq!(Entry::parse(&fields(&[slot.as_bytes(), &addr, id.as_bytes(), &rev, &mac, &fmt])), Err(Refused::Malformed), "{slot}: addr then an entity id");
        assert_eq!(Entry::parse(&fields(&[slot.as_bytes(), &addr[..31], &rev, &mac, &fmt])), Err(Refused::Malformed), "{slot}");
        assert_eq!(Entry::parse(&fields(&[slot.as_bytes(), &addr, &mac, &fmt])), Err(Refused::Malformed), "{slot}: no rev");
        assert_eq!(Entry::parse(&fields(&[slot.as_bytes(), &addr, &0u64.to_be_bytes(), &mac, &1u16.to_be_bytes()])), Err(Refused::Malformed), "{slot}: rev 0 at fmt 1");
        assert_eq!(Entry::parse(&fields(&[slot.as_bytes(), &addr, &0u64.to_be_bytes(), &mac, &fmt])), Err(Refused::Malformed), "{slot}: rev 0 at fmt 2");
        assert_eq!(Entry::parse(&fields(&[slot.as_bytes(), &rev, &mac, &fmt])), Err(Refused::Malformed), "{slot}: no id");
        assert_eq!(Entry::parse(&fields(&[slot.as_bytes(), &[0; 32], &rev, &mac, &fmt])), Err(Refused::Malformed), "{slot}: an all-zero addr");
        assert_eq!(Entry::new(&k_entry_2(), slot, Some(Id::Addr([0; 32])), Some(1), &mac, 2), Err(Refused::Malformed), "{slot}: an all-zero addr");
    }
    assert_eq!(Entry::parse(&fields(&[b"expense", &addr, &rev, &mac, &fmt])), Err(Refused::Malformed), "an addr in an entity slot");
    let addr = Id::Addr(unhex32(ADDR_E_F_UNDER_S_2));
    assert_eq!(Entry::new(&k_entry_2(), "expense", Some(addr), Some(1), &mac, 2), Err(Refused::Malformed), "an addr in an entity slot");
    assert_eq!(Entry::new(&k_entry_2(), "project", Some(addr), Some(1), &mac, 2), Err(Refused::Malformed), "an addr in project");
    assert!(Entry::new(&k_entry_2(), "claim-label", Some(addr), Some(1), &mac, 2).is_ok());
}

#[test]
fn a_write_carries_one_entry_for_each_listed_row_it_writes_and_no_other() {
    let a = Uuid::from_u128(0xa);
    let rows = [
        Row { slot: "expense", id: Some(a.into()), rev: Some(2), fmt: 2 },
        Row { slot: "member-key", id: Some(Uuid::from_u128(0xc).into()), rev: Some(1), fmt: 2 },
        Row { slot: "history", id: Some(Uuid::from_u128(0x10).into()), rev: None, fmt: 2 },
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
    let addr = unhex32(ADDR_E_F_UNDER_S_2);
    let with_label = [
        Row { slot: "expense", id: Some(a.into()), rev: Some(2), fmt: 2 },
        Row { slot: "claim-label", id: Some(Id::Addr(addr)), rev: Some(1), fmt: 2 },
        Row { slot: "history", id: Some(Uuid::from_u128(0x10).into()), rev: None, fmt: 2 },
    ];
    let label = |id: Id| Entry::new(&k_entry_2(), "claim-label", Some(id), Some(1), &[0xc1; 32], 2);
    assert_eq!(check_write_entries(&with_label, &[edit.clone(), history_h()]), Err(Refused::Entries), "a claim label is a listed row");
    assert_eq!(check_write_entries(&with_label, &[edit.clone(), label(Id::Addr(addr)).unwrap(), history_h()]), Ok(()));
    assert_eq!(label(Uuid::from_u128(0xb).into()), Err(Refused::Malformed), "the participant's entity id in place of addr");
    assert_eq!(check_write_entries(&with_label, &[edit.clone(), label(Id::Addr([0xc7; 32])).unwrap(), history_h()]), Err(Refused::Entries), "another addr");
}

#[test]
fn a_row_is_checked_against_its_entry() {
    let (k, a) = (k_entry_2(), expense_a());
    let hash = unhex32(HASH_EXPENSE);
    assert_eq!(check_row(&k, Some(&a), Some(1), &hash, 1), Ok(()));
    assert_eq!(check_row(&k, Some(&a), Some(2), &hash, 1), Err(Refused::Row));
    assert_eq!(check_row(&k, Some(&a), Some(0), &hash, 1), Err(Refused::Row));
    assert_eq!(check_row(&k, Some(&a), Some(1), &[0xa1; 32], 1), Err(Refused::Row));
    assert_eq!(check_row(&k, Some(&a), Some(1), &hash, 2), Err(Refused::Row));
    assert_eq!(check_row(&k, None, Some(1), &hash, 1), Err(Refused::Row));
    assert_eq!(check_row(&k_entry(&manifest_secret(&EPOCH_1_KEY)), Some(&a), Some(1), &hash, 1), Err(Refused::Row));
    assert_eq!(check_row(&k_manifest(&EPOCH_2_KEY), Some(&a), Some(1), &hash, 1), Err(Refused::Row), "under k_entry, not k_manifest");
}

const STORED_V1: &str = "42e542495c64dcf0c83ae9d58cb5253f8efe552622d6815eb458a42654bd2bd1";
const SEALED_V1: &str = "00000007657870656e7365000000100000000000000000000000000000000a000000080000000000000001000000203dbd6578e01ee59c9ad910bc59392f0bddcb97d37df04c0f4898e03e80c6696d000000020001";
const STORED_V2: &str = "df2d9ba8d6e3cf522951afefa1ac9c2272ec9bc64ed8e72e3ad4162535bd4f68";
const SEALED_V2: &str = "00000007657870656e7365000000100000000000000000000000000000001300000008000000000000000100000020fdc35e111d37cfd20176ce82f8210c5bec48cc4201b04d871929d2c59b818519000000020002";
const STORED_SWAPPED: &str = "1a196794ef2d7593381eb8c8a97070764fdd15b87637452dc4df0f09b0d30624";
const SEALED_SWAPPED: &str = "00000007657870656e7365000000100000000000000000000000000000001300000008000000000000000100000020e5bbb521c78e73939138c07bb375d6a68afdae96abbb89782196c516eb7fdb05000000020002";

fn v2_pair(body: &[u8], nonce: &[u8]) -> EncryptedPair {
    EncryptedPair { ct: format!("v2:{}", STANDARD.encode(body)), iv: format!("v2:{}", STANDARD.encode(nonce)) }
}

fn epoch_2_body(fill: u8, len: usize) -> Vec<u8> {
    [&2u32.to_be_bytes()[..], &vec![fill; len]].concat()
}

/// The junk rows of §16 "A sealed entry": a v1 expense pair, and a v2 expense pair with its `sig`
/// pair and a re-signed one in its place.
fn junk_pairs() -> (EncryptedPair, EncryptedPair, EncryptedPair, EncryptedPair) {
    let v1 = EncryptedPair { ct: STANDARD.encode([0x5a; 40]), iv: STANDARD.encode([0x5b; 24]) };
    let v2 = v2_pair(&epoch_2_body(0x5c, 48), &[0x5d; 24]);
    let sig = v2_pair(&epoch_2_body(0x5e, 64), &[0x5f; 24]);
    let swapped = v2_pair(&epoch_2_body(0x60, 64), &[0x5f; 24]);
    (v1, v2, sig, swapped)
}

fn sealed_expense(id: u128, stored: &Stored, fmt: u16) -> Result<Entry, Refused> {
    Entry::sealed(&k_entry_2(), "expense", Some(Uuid::from_u128(id).into()), Some(1), stored, fmt)
}

#[test]
fn a_sealed_entry_matches_its_known_answers() {
    let (v1, v2, sig, swapped) = junk_pairs();
    let v1_stored = Stored { blob: &v1, sig: None };
    assert_eq!(hex(&v1_stored.hash().unwrap()), STORED_V1);
    let v1_entry = sealed_expense(0xa, &v1_stored, 1).unwrap();
    assert_eq!(hex(&v1_entry.bytes()), SEALED_V1);
    let mut stored = Vec::new();
    push_field(&mut stored, &[0x5a; 40]);
    push_field(&mut stored, &[0x5b; 24]);
    assert_eq!(v1_stored.hash().unwrap(), <[u8; 32]>::from(Sha256::digest(&stored)), "field(ct_bytes) || field(nonce), decoded as 5.1 reads them");
    let mut message = Vec::new();
    for part in [&b"counted/v2/sealed-entry"[..], b"expense", Uuid::from_u128(0xa).as_bytes(), &1u64.to_be_bytes(), &unhex(STORED_V1)] {
        push_field(&mut message, part);
    }
    assert_eq!(v1_entry.mac, hmac(&k_entry_2(), &message));
    message.drain(..4 + 23);
    assert_ne!(v1_entry.mac, hmac(&k_entry_2(), &message), "under its label");
    assert_eq!(Stored { blob: &v1, sig: Some(&sig) }.hash(), v1_stored.hash(), "a v1 row appends nothing, whatever is served beside it");

    let v2_stored = Stored { blob: &v2, sig: Some(&sig) };
    assert_eq!(hex(&v2_stored.hash().unwrap()), STORED_V2);
    assert_eq!(hex(&sealed_expense(0x13, &v2_stored, 2).unwrap().bytes()), SEALED_V2);
    let mut stored = Vec::new();
    for part in [epoch_2_body(0x5c, 48), vec![0x5d; 24], epoch_2_body(0x5e, 64), vec![0x5f; 24]] {
        push_field(&mut stored, &part);
    }
    assert_eq!(v2_stored.hash().unwrap(), <[u8; 32]>::from(Sha256::digest(&stored)), "the blob's fields after the marker, then its sig pair's");
    let swapped_stored = Stored { blob: &v2, sig: Some(&swapped) };
    assert_eq!(hex(&swapped_stored.hash().unwrap()), STORED_SWAPPED);
    assert_eq!(hex(&sealed_expense(0x13, &swapped_stored, 2).unwrap().bytes()), SEALED_SWAPPED, "a re-signed sig pair moves the MAC");

    assert_eq!(Stored { blob: &v2, sig: None }.hash(), Err(Refused::Unreadable), "a v2 row served without its sig pair");
    let unmarked_sig = EncryptedPair { ct: STANDARD.encode(epoch_2_body(0x5e, 64)), iv: STANDARD.encode([0x5f; 24]) };
    assert_eq!(Stored { blob: &v2, sig: Some(&unmarked_sig) }.hash(), Err(Refused::Unreadable), "a sig pair decoded as a v2 pair");
    let half = EncryptedPair { ct: v2.ct.clone(), iv: STANDARD.encode([0x5d; 24]) };
    assert_eq!(Stored { blob: &half, sig: Some(&sig) }.hash(), Err(Refused::Unreadable), "the marker on one half only");
    let not_base64 = EncryptedPair { ct: "v2:*".into(), iv: v2.iv.clone() };
    assert_eq!(Stored { blob: &not_base64, sig: Some(&sig) }.hash(), Err(Refused::Unreadable));
    for at in 3..v2.ct.len() {
        let mut flipped = v2.clone();
        let text = flipped.ct.as_bytes()[at];
        let other = if text == b'A' { 'B' } else { 'A' };
        flipped.ct.replace_range(at..at + 1, &other.to_string());
        if let Ok(hash) = (Stored { blob: &flipped, sig: Some(&sig) }).hash() {
            assert_ne!(hash, v2_stored.hash().unwrap(), "character {at}");
        }
    }
}

#[test]
fn a_row_under_a_sealed_entry_opens_through_its_stored_bytes() {
    let (v1, v2, sig, swapped) = junk_pairs();
    let k = k_entry_2();
    let row = Row { slot: "expense", id: Some(Uuid::from_u128(0x13).into()), rev: Some(1), fmt: 2 };
    let hash = [0xa6; 32];
    let stored = Stored { blob: &v2, sig: Some(&sig) };
    let sealed = sealed_expense(0x13, &stored, 2).unwrap();
    assert_eq!(check_opened(&k, Some(&sealed), &row, &[0xb6; 32], &stored), Ok(Held::Sealed), "any version hash: the stored bytes hold");
    let listed = entry("expense", Some(0x13), Some(1), hash, 2);
    assert_eq!(check_opened(&k, Some(&listed), &row, &hash, &stored), Ok(Held::Version));
    assert_eq!(check_opened(&k, Some(&listed), &row, &hash, &Stored { blob: &v1, sig: None }), Ok(Held::Version), "the version hash first, the bytes unread");

    let v1_row = Row { slot: "expense", id: Some(Uuid::from_u128(0xa).into()), rev: Some(1), fmt: 1 };
    let v1_stored = Stored { blob: &v1, sig: None };
    assert_eq!(check_opened(&k, Some(&sealed_expense(0xa, &v1_stored, 1).unwrap()), &v1_row, &unhex32(HASH_EXPENSE), &v1_stored), Ok(Held::Sealed));

    let other_blob = v2_pair(&epoch_2_body(0x5c, 49), &[0x5d; 24]);
    assert_eq!(check_opened(&k, Some(&sealed), &row, &hash, &Stored { blob: &other_blob, sig: Some(&sig) }), Err(Refused::Row), "a swapped stored row: a server fault");
    assert_eq!(check_opened(&k, Some(&sealed), &row, &hash, &Stored { blob: &v2, sig: Some(&swapped) }), Err(Refused::Row), "a re-signed sig pair after the seal: a server fault");
    assert_eq!(check_opened(&k, Some(&sealed), &row, &hash, &Stored { blob: &v2, sig: None }), Err(Refused::Unreadable), "stripped: unreadable (15.4.1)");
    assert_eq!(check_opened(&k, Some(&sealed), &Row { rev: Some(2), ..row }, &hash, &stored), Err(Refused::Row), "another rev");
    assert_eq!(check_opened(&k, Some(&sealed), &Row { fmt: 1, ..row }, &hash, &stored), Err(Refused::Row), "another fmt");
    assert_eq!(check_opened(&k, Some(&sealed), &Row { id: Some(Uuid::from_u128(0x14).into()), ..row }, &hash, &stored), Err(Refused::Row), "another row's bytes");
    assert_eq!(check_opened(&k_entry(&manifest_secret(&EPOCH_1_KEY)), Some(&sealed), &row, &hash, &stored), Err(Refused::Row), "under another k_entry");
    assert_eq!(check_opened(&k, None, &row, &hash, &stored), Err(Refused::Row));
    let carried = Entry::carried(&k, &sealed.bytes()).unwrap();
    assert_eq!(check_opened(&k, Some(&carried), &row, &hash, &stored), Err(Refused::Row), "a carried entry holds only through its chain");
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
        let id = match slot {
            "project" => None,
            slot if MEMBERSHIP_SLOTS.contains(&slot) => Some(Id::Addr([id.to_be_bytes(), [0; 16]].concat().try_into().unwrap())),
            _ => Some(Uuid::from_u128(id.max(1)).into()),
        };
        Entry::new(&k_entry_2(), slot, id, (slot != "history").then_some(rev), &hash, fmt).unwrap()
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
            grown = apply_delta(&grown, Answer::Delta(&[e.bytes()]), &Manifest { count: grown.len() as u64 + 1, root: root(&sorted([grown.clone(), vec![e.clone()]].concat())).unwrap(), ..manifest(1, &[]) }).unwrap();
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
    fn a_delta_applied_equals_the_list_rebuilt(kept in arb_set(), changes in proptest::collection::vec((any::<prop::sample::Index>(), any::<[u8; 32]>()), 0..8), added in arb_set(), unchanged_too in any::<u64>()) {
        let mut next: BTreeMap<[u8; 32], Entry> = kept.iter().map(|e| (e.key(), e.clone())).collect();
        if !kept.is_empty() {
            for (pick, hash) in &changes {
                let old = &kept[pick.index(kept.len())];
                let rev = old.rev.map(|rev| rev.saturating_add(1).min(MAX_REV));
                next.insert(old.key(), Entry { mac: entry_mac(&k_entry_2(), hash), rev, ..old.clone() });
            }
        }
        for e in &added {
            next.entry(e.key()).or_insert_with(|| e.clone());
        }
        let rebuilt: Vec<Entry> = next.into_values().collect();
        let delta: Vec<Vec<u8>> = rebuilt.iter().filter(|e| !kept.contains(e)).map(Entry::bytes).collect();
        prop_assert_eq!(apply_delta(&kept, Answer::Delta(&delta), &manifest(2, &rebuilt)), Ok(rebuilt.clone()));
        prop_assert_eq!(read_list(&manifest(2, &rebuilt), &list(&rebuilt)), Ok(rebuilt.clone()));
        let superset: Vec<Vec<u8>> = rebuilt.iter().enumerate().filter(|(i, e)| !kept.contains(e) || (unchanged_too >> (i % 64)) & 1 == 1).map(|(_, e)| e.bytes()).collect();
        prop_assert_eq!(apply_delta(&kept, Answer::Delta(&superset), &manifest(2, &rebuilt)), Ok(rebuilt.clone()));
        prop_assert_eq!(apply_delta(&kept, Answer::Whole(&list(&rebuilt)), &manifest(2, &rebuilt)), Ok(rebuilt.clone()));
        let mut tree = Tree::new(&kept).unwrap();
        prop_assert_eq!(tree.apply_delta(Answer::Delta(&superset), &manifest(2, &rebuilt)), Ok(()));
        prop_assert_eq!(tree.entries(), rebuilt);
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
    assert_eq!(tree.apply_delta(Answer::Delta(&delta), &manifest(2, &before)), Err(Refused::Root));
    assert_eq!((hex(&tree.root()), tree.entries()), (ROOT_OF_SIX.to_string(), before.clone()));
    assert_eq!(tree.apply_delta(Answer::Delta(&delta), &manifest(2, &after)), Ok(()));
    assert_eq!((hex(&tree.root()), tree.entries()), (ROOT_UPDATED.to_string(), after.clone()));
    let added = entry("expense", Some(0x18), Some(1), [0xa7; 32], 2);
    assert_eq!(tree.apply_delta(Answer::Delta(&[added.bytes()]), &manifest(3, &after)), Err(Refused::Count));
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
    let reference = hashes(|| assert_eq!(apply_delta(&entries, Answer::Delta(&delta), &served), Ok(grown.clone())));
    let delta = hashes(|| assert_eq!(tree.apply_delta(Answer::Delta(&delta), &served), Ok(())));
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
                    let reference = apply_delta(&plain, Answer::Delta(&delta), &held);
                    prop_assert_eq!(tree.apply_delta(Answer::Delta(&delta), &held).map(|()| tree.entries()), reference.clone());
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
