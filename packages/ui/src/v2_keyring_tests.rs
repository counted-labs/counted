use super::*;
use crate::v2_pair::{aad, open_escrow, Candidate};
use crate::v2_roster::tests::{box_key_0, chain, device, device_signer, hex, link_member, next, prev, sha256, signed, walked, ACCOUNT_C, ACCOUNT_E, BOX_MASTER_KEY, CLAIM_SECRET_HASH, PROJECT_1};
use crate::v2_roster::{account_ref, box_key_okm, confirmation_tag, confirms, genesis_instance, join_tag, Body, Member, Rotation, Signed, ADMIN, REMOVAL, REPAIR, SWITCH};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use proptest::prelude::*;

const P: Uuid = PROJECT_1;
const NONCE: [u8; 24] = [0x05; 24];
const DEVICE_D: Uuid = Uuid::from_u128(0xd);
const EXPENSE_ID: Uuid = Uuid::from_u128(0xa);
const EXPENSE_JSON: &str = r#"{"money":{"amount":1250,"expenseType":"expense","payers":[{"pid":"00000000-0000-0000-0000-00000000000b","amount":1250}],"debtors":[{"pid":"00000000-0000-0000-0000-00000000000b","amount":1250}]},"name":"Dinner","date":"2026-12-08","author":"00000000-0000-0000-0000-00000000000b","at":1796688000}"#;
const PARTICIPANT_JSON: &str = r#"{"name":"Alice","eid":"00000000-0000-0000-0000-00000000000b","slot":"participant"}"#;

/// The key of epoch `e` in the §16 vectors.
fn k(e: u32) -> [u8; 32] {
    match e {
        0 => [0x07; 32],
        1 => [0x08; 32],
        2 => [0x09; 32],
        3..=223 => [0x20 + e as u8; 32],
        _ => Sha256::new().chain_update(b"counted/v2/test-key").chain_update(e.to_be_bytes()).finalize().into(),
    }
}

/// The key of epoch `e` in the Pages vector: `u32_be(e)` eight times.
fn page_key(e: u32) -> [u8; 32] {
    e.to_be_bytes().repeat(8).try_into().unwrap()
}

fn head(epoch: u32, live: u32) -> Page {
    Page { project: P, epoch, live, prev: None, keys: (0..epoch).map(|e| Listed::Key(e, k(e))).collect(), ext: vec![] }
}

fn served(page: &Page, key: &[u8; 32]) -> Served {
    Served { pair: seal_page_with(page, key, NONCE).unwrap(), clear: page.clear() }
}

/// A page sealed from any plaintext, so that only the reader's checks refuse it.
fn raw(epoch: u32, clear: Clear, key: &[u8; 32], text: &str) -> Served {
    let ids = page_ids(&clear);
    let pair = seal_with(&Slot { name: "keyring", ids: &ids, rev: None }, Under::Project { project: P, epoch, key }, text.as_bytes(), NONCE).unwrap();
    Served { pair, clear }
}

fn hash(served: &Served) -> [u8; 32] {
    keyring_hash(&served.pair).unwrap()
}

fn none(_: &[u8; 32]) -> Option<Served> {
    None
}

fn no_rows(_: u32, _: &[u8; 32]) -> bool {
    false
}

fn store(pages: Vec<Served>) -> impl Fn(&[u8; 32]) -> Option<Served> {
    move |wanted: &[u8; 32]| pages.iter().find(|served| hash(served) == *wanted).cloned()
}

fn picked(pick: Pick) -> Result<[u8; 32], &'static str> {
    match pick {
        Pick::Key(key) => Ok(key),
        Pick::Follow => Err("follow"),
        Pick::Unreadable => Err("unreadable"),
    }
}

fn at(epoch: u32, key: [u8; 32]) -> Keyring {
    Keyring::held(P, epoch, key)
}

fn followed(mut keyring: Keyring, epoch: u32, head: &Served) -> Keyring {
    keyring.follow(epoch, k(epoch), head, &none, &Evidence::Listing, &no_rows).unwrap();
    keyring
}

#[test]
fn the_keyring_page_matches_its_known_answers() {
    let head_2 = served(&head(2, 0), &k(2));
    let head_1 = served(&head(1, 0), &k(1));
    assert_eq!(head(2, 0).plaintext().unwrap(), r#"{"use":"keyring","project":"00000000-0000-0000-0000-000000000001","epoch":2,"live":0,"keys":[{"epoch":0,"key":"BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc"},{"epoch":1,"key":"CAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAg"}]}"#);
    assert_eq!(head(1, 0).plaintext().unwrap(), r#"{"use":"keyring","project":"00000000-0000-0000-0000-000000000001","epoch":1,"live":0,"keys":[{"epoch":0,"key":"BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc"}]}"#);
    assert_eq!(head(2, 1).plaintext().unwrap(), r#"{"use":"keyring","project":"00000000-0000-0000-0000-000000000001","epoch":2,"live":1,"keys":[{"epoch":0,"key":"BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc"},{"epoch":1,"key":"CAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAg"}]}"#);
    assert_eq!(head_2.pair.iv, "v2:BQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUF");
    assert_eq!(head_2.pair.ct, "v2:AAAAAj7emswfTQKF4YLTrcoUn3tQqIjCbzITPx9K1Iw0TqfGv+QB49IkmJOmPjgqgN0SOTqoQyOKtnVdHl3HkN93HoQhIWcF1dYu2Cmjzc1VRULXpkhHSTQ1E0S9O4Z/yktPGJJ2QOhRCqFX+1pDZHQxlleQgwuSnlz9OjaI63y0bS1CpQ/lOK9A0wD1dqwVHsHPmLOThZpbfMOm+tQE9355u9Ax7L+gROkY8VBy//LV0+wSxtzU7jE45dya5kEOYXZmNmRPkE7BNaOnXJr3HSnyw6lyDHypLA2R0h2wELH6Z8dPDN/nR36BtvfpDqVhsoASdh4gmpw3EXdO+9KqRHfgS+fXB+mVhuLW9c+nHEX2OQ==");
    assert_eq!((hex(&hash(&head_2)), hex(&hash(&head_1))), ("402d70d39dcc812aa1d7e61ecacdf9acf0a89e6b379f9eeeb2b8036966893344".to_string(), "0c0d1c6945e5a2f40f7e3a22b11cff7512f506611d37f4f96073b44519a5fcc3".to_string()));
    let ids = page_ids(&head_2.clear);
    let aad_2 = aad(&Slot { name: "keyring", ids: &ids, rev: None }, Some((P, 2)));
    assert_eq!(hex(&aad_2), "00000012636f756e7465642f76322f6b657972696e67000000100000000000000000000000000000000100000004000000020000000400000000000000000000000400000000");

    assert_eq!(open_page(P, 2, &k(2), &head_2.clear, &head_2.pair), Ok(head(2, 0)));
    assert!(open_escrow(&k(2), P, 2, &head_2.pair).is_err());
    assert!(open_page(P, 2, &k(1), &head_2.clear, &head_2.pair).is_err());
    assert!(open_page(P, 1, &k(2), &head_2.clear, &head_2.pair).is_err());
    assert!(open_page(P, 3, &k(2), &head_2.clear, &head_2.pair).is_err());
    let changed = [Clear { a: 1, ..head_2.clear }, Clear { prev: Some(hash(&head_1)), ..head_2.clear }, Clear { live: 1, ..head_2.clear }];
    for clear in changed {
        assert!(open_page(P, 2, &k(2), &clear, &head_2.pair).is_err(), "{clear:?}");
    }
}

#[test]
fn keyrings_refused_by_the_reader() {
    let clear = |a: u32, live: u32| Clear { a, prev: None, live };
    let key = |e: u32| URL_SAFE_NO_PAD.encode(k(e));
    let entries = |range: &[u32]| range.iter().map(|e| format!(r#"{{"epoch":{e},"key":"{}"}}"#, key(*e))).collect::<Vec<_>>().join(",");
    let text = |project: &str, epoch: u32, live: u32, keys: &str| format!(r#"{{"use":"keyring","project":"{project}","epoch":{epoch},"live":{live},"keys":[{keys}]}}"#);
    let p = "00000000-0000-0000-0000-000000000001";
    let opened = |served: &Served, epoch: u32| open_page(P, epoch, &k(epoch), &served.clear, &served.pair);
    let fresh = |epoch: u32, served: &Served| Keyring::first_sight(P, epoch, k(epoch), served, &none, &Evidence::Listing, &no_rows);

    assert_eq!(opened(&raw(3, clear(0, 0), &k(3), &text(p, 3, 0, &entries(&[0, 2]))), 3), Err(Refused::Malformed(Malformed::Order)));
    assert_eq!(opened(&raw(3, clear(0, 0), &k(3), &text(p, 3, 0, &entries(&[0, 1, 1, 2]))), 3), Err(Refused::Malformed(Malformed::Order)));
    let sealing = format!(r#"{{"epoch":0,"key":"{}"}},{{"epoch":1,"key":"{}"}}"#, key(0), key(2));
    assert_eq!(fresh(2, &raw(2, clear(0, 0), &k(2), &text(p, 2, 0, &sealing))), Err(Refused::Equal));
    let twice = format!(r#"{{"epoch":0,"key":"{}"}},{{"epoch":1,"key":"{}"}}"#, key(0), key(0));
    assert_eq!(fresh(2, &raw(2, clear(0, 0), &k(2), &text(p, 2, 0, &twice))), Err(Refused::Equal));
    assert_eq!(opened(&raw(2, clear(0, 0), &k(2), &text("00000000-0000-0000-0000-000000000002", 2, 0, &entries(&[0, 1]))), 2), Err(Refused::Binding));
    assert_eq!(opened(&raw(2, clear(0, 0), &k(2), &text(p, 3, 0, &entries(&[0, 1, 2]))), 2), Err(Refused::Binding));
    assert_eq!(opened(&raw(2, clear(0, 3), &k(2), &text(p, 2, 3, &entries(&[0, 1]))), 2), Err(Refused::Malformed(Malformed::Range)));
    let with_f_1 = Keyring::first_sight(P, 2, k(2), &served(&Page { keys: vec![Listed::Key(1, k(1))], ..head(2, 1) }, &k(2)), &none, &Evidence::Listing, &no_rows).unwrap();
    assert_eq!(with_f_1.f(), Some(1));
    let below_f = Page { keys: vec![Listed::Key(1, k(1)), Listed::Key(2, k(2))], ..head(3, 0) };
    assert_eq!(with_f_1.clone().follow(3, k(3), &served(&below_f, &k(3)), &none, &Evidence::Listing, &no_rows), Err(Refused::Live));
    let unknown = format!(r#"{{"use":"keyring","project":"{p}","epoch":2,"live":0,"keys":[{}],"note":1}}"#, entries(&[0, 1]));
    assert_eq!(opened(&raw(2, clear(0, 0), &k(2), &unknown), 2), Err(Refused::Malformed(Malformed::UnknownKey)));
    let short = format!(r#"{{"epoch":0,"key":"{}"}},{{"epoch":1,"key":"{}"}}"#, key(0), URL_SAFE_NO_PAD.encode([0x08; 31]));
    assert_eq!(opened(&raw(2, clear(0, 0), &k(2), &text(p, 2, 0, &short)), 2), Err(Refused::Malformed(Malformed::Form)));
    assert_eq!(opened(&raw(2, clear(2, 0), &k(2), &text(p, 2, 0, "")), 2), Err(Refused::Malformed(Malformed::Range)));
    let many: Vec<u32> = (0..513).collect();
    let big = raw(513, clear(0, 0), &k(513), &text(p, 513, 0, &entries(&many)));
    assert_eq!(opened(&big, 513), Err(Refused::Malformed(Malformed::Range)));
    let with_prev = Page { prev: Some([0x0d; 32]), ..head(2, 0) };
    assert_eq!(fresh(2, &served(&with_prev, &k(2))), Err(Refused::Missing));
    let above_f = Page { keys: vec![Listed::Key(2, k(2))], ..head(3, 0) };
    let after = followed(at(1, k(1)), 2, &served(&head(2, 0), &k(2)));
    assert_eq!(after.clone().follow(3, k(3), &served(&above_f, &k(3)), &none, &Evidence::Listing, &no_rows), Err(Refused::Missing));
    let ext = Page { ext: vec![ExtEntry { ty: 9, flags: 0, value: vec![1] }], ..head(2, 0) };
    assert_eq!(open_page(P, 2, &k(2), &ext.clear(), &served(&ext, &k(2)).pair), Ok(ext));
}

fn expense_pair() -> EncryptedPair {
    let ids = [Field::Id(EXPENSE_ID)];
    let slot = Slot { name: "expense", ids: &ids, rev: Some(1) };
    seal_with(&slot, Under::Project { project: P, epoch: 1, key: &k(1) }, shared::pad_json(EXPENSE_JSON.into()).as_bytes(), NONCE).unwrap()
}

fn open_expense(keyring: &Keyring, pair: &EncryptedPair) -> Result<Opened, crate::v2_pair::Refused> {
    let ids = [Field::Id(EXPENSE_ID)];
    let pick = |epoch: u32| keyring.pick(epoch);
    open_slot(&Slot { name: "expense", ids: &ids, rev: Some(1) }, &Keys::Project { project: P, pick: &pick }, true, pair)
}

fn with_clear_epoch(pair: &EncryptedPair, epoch: u32) -> EncryptedPair {
    let mut body = STANDARD.decode(pair.ct.strip_prefix(V2_MARKER).unwrap()).unwrap();
    body[..4].copy_from_slice(&epoch.to_be_bytes());
    EncryptedPair { ct: format!("{V2_MARKER}{}", STANDARD.encode(body)), iv: pair.iv.clone() }
}

#[test]
fn a_row_under_an_older_key_opens_through_the_keyring() {
    let pair = expense_pair();
    assert!(pair.ct.starts_with("v2:AAAAASV6Tj9FwvGJddF/msyrq07pfn0Z8bC7uzeT8Y7fhbWNvtJh"));
    let keyring = followed(at(1, k(1)), 2, &served(&head(2, 0), &k(2)));
    assert_eq!(picked(keyring.pick(1)), Ok(k(1)));
    assert!(matches!(open_expense(&keyring, &pair), Ok(Opened::V2(_))));
    assert!(open_expense(&keyring, &with_clear_epoch(&pair, 0)).is_err());
    assert!(open_expense(&keyring, &with_clear_epoch(&pair, 2)).is_err());
    assert_eq!(open_expense(&at(0, k(0)), &pair), Ok(Opened::Follow(1)));
}

#[test]
fn the_switch_rule() {
    let head_2 = served(&head(2, 0), &k(2));
    let mut device = at(1, k(1));
    device.follow(2, k(2), &head_2, &none, &Evidence::Listing, &no_rows).unwrap();
    assert_eq!((device.pin(), device.f(), device.live()), (2, Some(0), 0));
    assert_eq!(picked(device.pick(0)), Ok(k(0)));
    assert_eq!(picked(device.pick(3)), Err("follow"));
    let before = device.clone();
    assert_eq!(device.follow(2, k(2), &head_2, &none, &Evidence::Listing, &no_rows), Err(Refused::Candidate));
    assert_eq!(device, before);

    let other = Page { keys: vec![Listed::Key(0, k(0)), Listed::Key(1, [0x0c; 32])], ..head(2, 0) };
    assert_eq!(at(1, k(1)).follow(2, k(2), &served(&other, &k(2)), &none, &Evidence::Listing, &no_rows), Err(Refused::Unlisted));
    let box_3 = rotate_plaintext(P, Recipient::Account(ACCOUNT_C), 3, &k(2), None).unwrap();
    assert_eq!(read_rotate(box_3.as_bytes(), P, Recipient::Account(ACCOUNT_C), 2), Err(Refused::Binding));
    assert!(at(1, k(1)).follow(3, k(2), &head_2, &none, &Evidence::Listing, &no_rows).is_err());
}

fn box_secret() -> ([u8; 32], [u8; 64]) {
    let okm = box_key_okm(&BOX_MASTER_KEY, P, 0);
    (okm[..32].try_into().unwrap(), okm[32..].try_into().unwrap())
}

fn rotation_box(to: Recipient, epoch: u32) -> HybridBox {
    let (x25519, kem) = box_key_0();
    let plaintext = rotate_plaintext(P, to, epoch, &k(epoch), None).unwrap();
    crate::hybrid::seal_with(&x25519, &kem, BOX_CONTEXT, plaintext.as_bytes(), [0x03; 32], [0x04; 32], NONCE).unwrap()
}

#[test]
fn the_rotation_box_matches_its_known_answer() {
    let plaintext = rotate_plaintext(P, Recipient::Account(ACCOUNT_C), 2, &k(2), None).unwrap();
    assert_eq!(plaintext, r#"{"use":"rotate","project":"00000000-0000-0000-0000-000000000001","to":"00000000-0000-0000-0000-00000000000c","key_epoch":2,"key":"CQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQk="}"#);
    let sealed = rotation_box(Recipient::Account(ACCOUNT_C), 2);
    assert_eq!((hex(&sealed.ephemeral), sha256(&sealed.kem_ct), hex(&sealed.ct), hex(&box_hash(&sealed))), ("5dfedd3b6bd47f6fa28ee15d969d5bb0ea53774d488bdaf9df1c6e0124b3ef22".to_string(), "4ff6f348d5cfbb88b40f5b1a07dd21b8962f95f5cb879ef89a5669b70d185daa".to_string(), "dd8a3b0d3d2b9546ce301e0dcb993ea7063843cad96fae9b8c8f25766a924d2986889638b14bd35c9b255bc7d11a709e89480a2ef7f6ee53cedbf1f6dc6de391873847dd3903a7fb3f86989d6286c6775cd0f783f7c46d5d85362f810ca565cc7c6414f91e0046cb57f7de5ea5163e9742a2e3b178aec43673520a9abf7e23fee8b465e4cee0b72846a6c4d4b5216bc5b8bb81b7ab060a662e7030f931bf92dfe047f1d266028fd0d5bee20ca03178ff4f3ad12dc72570b6b9784d97358d46d2".to_string(), "067b38d4f0fe3346d08b58e3815206ca03ae6ae9675f039ddb3c2e75b96b2768".to_string()));
    let (x25519, kem_seed) = box_secret();
    assert_eq!(open_rotate(&x25519, &kem_seed, &sealed, P, Recipient::Account(ACCOUNT_C), 2), Ok(Candidate { key: k(2), min: 1 }));
    assert_eq!(open_rotate(&x25519, &kem_seed, &sealed, P, Recipient::Account(ACCOUNT_C), 3), Err(Refused::Binding));
    assert_eq!(open_rotate(&x25519, &kem_seed, &sealed, Uuid::from_u128(2), Recipient::Account(ACCOUNT_C), 2), Err(Refused::Binding));

    let to_device = rotate_plaintext(P, Recipient::Device(DEVICE_D), 2, &k(2), None).unwrap();
    assert_eq!(to_device, r#"{"use":"rotate","project":"00000000-0000-0000-0000-000000000001","to":"device:00000000-0000-0000-0000-00000000000d","key_epoch":2,"key":"CQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQk="}"#);
    let device_box = rotation_box(Recipient::Device(DEVICE_D), 2);
    assert_eq!(hex(&box_hash(&device_box)), "b0313d8c99099d89e626a37249fc1509cb8d387d41c89948546bc4a7a121bc74");
    assert_eq!(open_rotate(&x25519, &kem_seed, &device_box, P, Recipient::Device(DEVICE_D), 2), Ok(Candidate { key: k(2), min: 1 }));
    assert_eq!(open_rotate(&x25519, &kem_seed, &device_box, P, Recipient::Account(DEVICE_D), 2), Err(Refused::Binding));
    for to in ["device:00000000-0000-0000-0000-00000000000D", "device:0000000000000000000000000000000d"] {
        let text = to_device.replace("device:00000000-0000-0000-0000-00000000000d", to);
        assert_eq!(read_rotate(text.as_bytes(), P, Recipient::Device(DEVICE_D), 2), Err(Refused::Binding), "{to}");
    }
    let with_min = rotate_plaintext(P, Recipient::Account(ACCOUNT_C), 2, &k(2), Some(2)).unwrap();
    assert!(with_min.ends_with(r#"=","min":2}"#));
    assert_eq!(read_rotate(with_min.as_bytes(), P, Recipient::Account(ACCOUNT_C), 2), Ok(Candidate { key: k(2), min: 2 }));
    assert_eq!(rotate_plaintext(P, Recipient::Device(Uuid::nil()), 2, &k(2), None), Err(Malformed::Form));
}

fn v1_sealed(key: &[u8; 32], plaintext: &str) -> EncryptedPair {
    crate::crypto::encrypt(key, plaintext).unwrap()
}

fn v1_read(key: &[u8; 32], pair: &EncryptedPair, epoch: u32, stored: bool) -> Result<(), Kep> {
    let plaintext = crate::crypto::decrypt(key, pair).unwrap();
    check_kep(&plaintext, epoch, true, stored)
}

#[test]
fn the_sealed_epoch_matches_its_known_answers() {
    let kep_1 = with_kep(PARTICIPANT_JSON, 1).unwrap();
    assert_eq!(kep_1.trim_end(), r#"{"name":"Alice","eid":"00000000-0000-0000-0000-00000000000b","slot":"participant","kep":1}"#);
    assert_eq!(kep_1.len(), 256);
    assert_eq!(with_kep(&kep_1, 1).unwrap(), kep_1);
    let member_key = crate::crypto::decrypt(&k(1), &crate::rotation::member_key_entry(&k(1), Uuid::from_u128(2), &[0x01; 32], &[0x02; 1184]).unwrap()).unwrap();
    let member_kep = with_kep(&member_key, 1).unwrap();
    assert_eq!((member_kep.len(), sha256(member_kep.as_bytes())), (2048, "78362cb8a63031145b200aa1b7542af7146da6b266992c7306ec1de04708ac58".to_string()));
    assert!(member_kep.trim_end().ends_with(r#"","kep":1}"#));

    assert_eq!(v1_read(&k(1), &v1_sealed(&k(1), &kep_1), 1, true), Ok(()));
    assert_eq!(v1_read(&k(1), &v1_sealed(&k(1), &with_kep(PARTICIPANT_JSON, 2).unwrap()), 1, true), Err(Kep::Other));
    for refused in [r#""kep":"1""#, r#""kep":01"#, r#""kep":1.0"#, r#""kep":-1"#, r#""kep":1e0"#, r#""kep":2147483648"#, r#""kep":1,"kep":1"#] {
        let text = shared::pad_json(PARTICIPANT_JSON.replace('}', &format!(",{refused}}}")));
        assert!(v1_read(&k(1), &v1_sealed(&k(1), &text), 1, true).is_err(), "{refused}");
    }
    assert_eq!(check_kep(PARTICIPANT_JSON, 1, true, true), Err(Kep::Absent));
    assert_eq!(check_kep(PARTICIPANT_JSON, 1, true, false), Ok(()));
    assert_eq!(check_kep(r#""a label""#, 1, false, true), Ok(()));
    let kep_2 = with_kep(&kep_1, 2).unwrap();
    assert_eq!(kep_2.trim_end(), r#"{"name":"Alice","eid":"00000000-0000-0000-0000-00000000000b","slot":"participant","kep":2}"#);
    assert_eq!(with_kep("{}", 3).unwrap().trim_end(), r#"{"kep":3}"#);
    assert_eq!(with_kep(r#"{"kep":12,"a":[1,{"kep":4}]}"#, 5).unwrap().trim_end(), r#"{"kep":5,"a":[1,{"kep":4}]}"#);
    assert_eq!(with_kep("[1]", 3), None);
    assert_eq!(with_kep(PARTICIPANT_JSON, 1 << 31), None);

    let keyring = followed(at(1, k(1)), 2, &served(&head(2, 0), &k(2)));
    let old = v1_sealed(&k(0), PARTICIPANT_JSON);
    let epoch = keyring.v1_epoch(None);
    assert_eq!(epoch, 0);
    let Pick::Key(key) = keyring.pick(epoch) else { panic!("epoch 0") };
    assert_eq!(v1_read(&key, &old, epoch, false), Ok(()));
}

#[test]
fn live_bounds_every_served_row() {
    let head_2 = served(&head(2, 1), &k(2));
    let fresh = Keyring::first_sight(P, 2, k(2), &head_2, &none, &Evidence::Listing, &no_rows).unwrap();
    assert_eq!(fresh.live(), 1);
    assert_eq!(picked(fresh.pick(fresh.v1_epoch(None))), Err("unreadable"));
    assert_eq!(picked(fresh.pick_own(0)), Ok(k(0)));
    assert_eq!(picked(fresh.pick(1)), Ok(k(1)));
    let lower = Page { keys: (0..3).map(|e| Listed::Key(e, k(e))).collect(), ..head(3, 0) };
    assert_eq!(fresh.clone().follow(3, k(3), &served(&lower, &k(3)), &none, &Evidence::Listing, &no_rows), Err(Refused::Live));
    let not_own = Page { live: 1, ..head(3, 0) };
    let followed_2 = followed(at(1, k(1)), 2, &served(&head(2, 0), &k(2)));
    assert_eq!(followed_2.clone().follow(3, k(3), &served(&not_own, &k(3)), &none, &Evidence::Listing, &no_rows), Err(Refused::Live));
    assert!(followed_2.clone().follow(3, k(3), &served(&head(3, 3), &k(3)), &none, &Evidence::Listing, &no_rows).is_ok());
}

#[test]
fn the_escrow_epoch_matches_its_known_answer() {
    let wrap = crate::crypto::wrap_escrow_at(&[0x07; 32], P, 2, &k(2)).unwrap();
    assert_eq!(crate::crypto::decrypt(&[0x07; 32], &wrap).unwrap(), r#"{"use":"escrow","project":"00000000-0000-0000-0000-000000000001","epoch":2,"key":"CQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQk"}"#);
    assert_eq!(crate::crypto::open_escrow_at(&[0x07; 32], P, 2, &wrap), Some(k(2)));
    assert_eq!(crate::crypto::open_escrow_at(&[0x07; 32], P, 1, &wrap), None);
    assert_eq!(crate::crypto::open_escrow_at(&[0x07; 32], P, 3, &wrap), None);
    assert_eq!(crate::crypto::open_escrow_at(&[0x07; 32], Uuid::from_u128(2), 2, &wrap), None);
    let without = crate::crypto::wrap_key(&[0x07; 32], crate::crypto::WrapUse::Escrow(P), &k(2)).unwrap();
    assert_eq!(crate::crypto::open_escrow_at(&[0x07; 32], P, 2, &without), None);
}

fn pages_vector() -> (Page, Served, Page, Served) {
    let closed = Page { project: P, epoch: 512, live: 0, prev: None, keys: (0..512).map(|e| Listed::Key(e, page_key(e))).collect(), ext: vec![] };
    let closed_served = served(&closed, &page_key(512));
    let head = Page { project: P, epoch: 514, live: 0, prev: Some(hash(&closed_served)), keys: vec![Listed::Key(512, page_key(512)), Listed::Key(513, page_key(513))], ext: vec![] };
    let head_served = served(&head, &page_key(514));
    (closed, closed_served, head, head_served)
}

#[test]
fn a_chain_of_pages_opens_one_page_per_512_epochs() {
    let (closed, closed_served, head, head_served) = pages_vector();
    let (closed_text, head_text) = (closed.plaintext().unwrap(), head.plaintext().unwrap());
    let got = (closed_text.len(), sha256(closed_text.as_bytes()), hex(&hash(&closed_served)), head_text.len(), sha256(head_text.as_bytes()), hex(&hash(&head_served)));
    assert_eq!(got, (33778, "0187f1758a3bf9f16980d95f002ddecda3a61ffc7ab645745b9c0a35809481b0".to_string(), "48be514a956ce6947805041f1d8f2a3716099ed357b9fd91b38bff032e49ecbe".to_string(), 281, "d0039b0eb8a83284b39e740a8d707d20171029d7903985c03d4746053eef0f51".to_string(), "2001926048edbebe7c389b28278c7326c8b9a58a6195d1f88371d1c2348425ea".to_string()));

    let fetch = store(vec![closed_served.clone()]);
    let mut device = Keyring::held(P, 513, page_key(513));
    device.follow(514, page_key(514), &head_served, &fetch, &Evidence::Listing, &no_rows).unwrap();
    assert_eq!((device.f(), picked(device.pick(3))), (Some(0), Ok(page_key(3))));
    let ids = [Field::Id(Uuid::from_u128(0xb))];
    let slot = Slot { name: "participant", ids: &ids, rev: Some(1) };
    let row = seal_with(&slot, Under::Project { project: P, epoch: 3, key: &page_key(3) }, b"{}", NONCE).unwrap();
    let pick = |epoch: u32| device.pick(epoch);
    assert_eq!(open_slot(&slot, &Keys::Project { project: P, pick: &pick }, true, &row), Ok(Opened::V2(b"{}".to_vec())));

    let other = served(&Page { keys: (0..512).map(|e| Listed::Key(e, page_key(e + 1000))).collect(), ..closed.clone() }, &page_key(512));
    let wrong = |_: &[u8; 32]| Some(other.clone());
    assert_eq!(Keyring::held(P, 513, page_key(513)).follow(514, page_key(514), &head_served, &wrong, &Evidence::Listing, &no_rows), Err(Refused::Prev));
    assert_eq!(Keyring::held(P, 512, [0x0c; 32]).follow(514, page_key(514), &head_served, &fetch, &Evidence::Listing, &no_rows), Err(Refused::Unlisted));
    let at_511 = served(&Page { epoch: 511, keys: (0..511).map(|e| Listed::Key(e, page_key(e))).collect(), ..closed.clone() }, &page_key(511));
    let named_511 = served(&Page { prev: Some(hash(&at_511)), ..head.clone() }, &page_key(514));
    let fetch_511 = store(vec![at_511.clone()]);
    assert_eq!(Keyring::held(P, 513, page_key(513)).follow(514, page_key(514), &named_511, &fetch_511, &Evidence::Listing, &no_rows), Err(Refused::Prev));
    let repeated = served(&Page { keys: vec![Listed::Key(512, page_key(512)), Listed::Key(513, page_key(3))], ..head }, &page_key(514));
    assert_eq!(Keyring::held(P, 513, page_key(3)).follow(514, page_key(514), &repeated, &fetch, &Evidence::Listing, &no_rows), Err(Refused::Equal));
}

#[test]
fn a_rewind_is_a_server_fault() {
    let mut device = followed(at(1, k(1)), 2, &served(&head(2, 0), &k(2)));
    let before = device.clone();
    assert_eq!(device.served(1), Err(Refused::Rewind));
    assert_eq!(device.follow(1, k(1), &served(&head(1, 0), &k(1)), &none, &Evidence::Listing, &no_rows), Err(Refused::Rewind));
    assert_eq!((device.served(2), device.served(3)), (Ok(false), Ok(true)));
    assert_eq!(device, before);
}

/// SPEC §16 "A repair": the row under an older key decides between `[0x08; 32]` and `[0x0c; 32]`.
#[test]
fn a_repair_is_settled_by_the_rows_and_never_reverted() {
    let wrong = |epoch: u32| Page { keys: (0..epoch).map(|e| Listed::Key(e, if e == 1 { [0x0c; 32] } else { k(e) })).collect(), ..head(epoch, 0) };
    let row = expense_pair();
    let opens_row = |epoch: u32, key: &[u8; 32]| epoch == 1 && open_slot(&Slot { name: "expense", ids: &[Field::Id(EXPENSE_ID)], rev: Some(1) }, &Keys::Project { project: P, pick: &|_| Pick::Key(*key) }, true, &row).is_ok();
    let head_3 = served(&wrong(3), &k(3));

    let mut holder = followed(at(1, k(1)), 2, &served(&head(2, 0), &k(2)));
    holder.follow(3, k(3), &head_3, &none, &Evidence::Listing, &opens_row).unwrap();
    assert_eq!((holder.repairs_due(), picked(holder.pick(1))), (&[1][..], Ok(k(1))));
    let second_row = |epoch: u32, key: &[u8; 32]| opens_row(epoch, key) || (epoch == 1 && *key == [0x0c; 32]);
    let mut forked = followed(at(1, k(1)), 2, &served(&head(2, 0), &k(2)));
    assert_eq!(forked.follow(3, k(3), &head_3, &none, &Evidence::Listing, &second_row), Err(Refused::Fork));

    let mut fresh = Keyring::first_sight(P, 3, k(3), &head_3, &none, &Evidence::Listing, &opens_row).unwrap();
    assert_eq!(picked(fresh.pick(1)), Ok([0x0c; 32]));
    let repair = next_head(P, Some((&wrong(3), hash(&head_3))), k(3), 3, 4, 0, &|epoch| (epoch == 1).then_some(k(1)));
    let repair = Page { keys: (0..4).map(|e| Listed::Key(e, k(e))).collect(), ..repair };
    let head_4 = served(&repair, &k(4));
    fresh.follow(4, k(4), &head_4, &none, &Evidence::Listing, &opens_row).unwrap();
    assert_eq!(picked(fresh.pick(1)), Ok(k(1)));
    holder.follow(4, k(4), &head_4, &none, &Evidence::Listing, &opens_row).unwrap();

    let head_5 = served(&wrong(5), &k(5));
    assert_eq!(fresh.clone().follow(5, k(5), &head_5, &none, &Evidence::Listing, &opens_row), Err(Refused::Fork));
    assert_eq!(holder.clone().follow(5, k(5), &head_5, &none, &Evidence::Listing, &opens_row), Err(Refused::Fork));
    let at_pin = served(&Page { keys: (0..4).map(|e| Listed::Key(e, if e == 3 { [0x0c; 32] } else { k(e) })).collect(), ..head(4, 0) }, &k(4));
    assert!(at(3, k(3)).follow(4, k(4), &at_pin, &none, &Evidence::Listing, &opens_row).is_err());
}

/// The rotation entry of SPEC §15.10.4 that moves to `epoch` under the head `served`, signed by
/// c's device after `entries`, with one box to box key 0.
fn rotation(entries: &[Signed], kind: u8, served: &Served, epoch: u32, head_n: [u8; 32], change: impl FnOnce(&mut Rotation)) -> Signed {
    let (x25519, kem) = box_key_0();
    let mut body = Rotation {
        signer: device_signer(),
        kind,
        n: epoch - 1,
        head_n,
        m: epoch,
        head_m: hash(served),
        a: served.clear.a,
        page_prev: served.clear.prev,
        live: served.clear.live,
        v_m: claim_verifier(&k(epoch)),
        boxes: vec![(shared::box_key_hash(&x25519, &kem), box_hash(&rotation_box(Recipient::Account(ACCOUNT_C), epoch)))],
        instances: vec![],
        gap: None,
        notice: None,
        claim_secret_hash: None,
        s: None,
    };
    change(&mut body);
    let roster = walked(entries).unwrap();
    let mut out = signed(&next(&roster, Body::Rotation(body)), &device(), vec![]);
    out.t = confirmation_tag(&k(epoch), &out.e, &out.sig).to_vec();
    out
}

/// Genesis, c's member entry, then the switches to epochs 1 and 2 under their heads.
fn signed_history() -> (Vec<Signed>, Served, Served) {
    let base = chain();
    let (head_1, head_2) = (served(&head(1, 0), &k(1)), served(&head(2, 0), &k(2)));
    let mut entries = vec![base[0].clone(), base[1].clone()];
    entries.push(rotation(&entries, SWITCH, &head_1, 1, [0; 32], |_| {}));
    entries.push(rotation(&entries, SWITCH, &head_2, 2, hash(&head_1), |_| {}));
    (entries, head_1, head_2)
}

fn removal_of_e(rotation: &mut Rotation) {
    let genesis = &chain()[0];
    rotation.instances = vec![genesis_instance(&crate::v2_roster::roster_hash(&genesis.e, &genesis.sig, &genesis.t), &account_ref(ACCOUNT_E))];
    rotation.claim_secret_hash = Some(CLAIM_SECRET_HASH);
}

#[test]
fn the_signed_rotation_entry_matches_its_known_answers() {
    let (entries, head_1, _) = signed_history();
    let head_2_live_2 = served(&head(2, 2), &k(2));
    let removal = rotation(&entries[..3], REMOVAL, &head_2_live_2, 2, hash(&head_1), removal_of_e);
    let repair = rotation(&entries[..3], REPAIR, &served(&head(2, 0), &k(2)), 2, hash(&head_1), |_| {});
    let got: Vec<(usize, String, String, String)> = [&entries[2], &entries[3], &removal, &repair]
        .iter()
        .map(|signed| (signed.e.len(), hex(&signed.e), sha256(&signed.sig), hex(&crate::v2_roster::roster_hash(&signed.e, &signed.sig, &signed.t))))
        .collect();
    let want: Vec<(usize, String, String, String)> = vec![
        (371, "0000001a636f756e7465642f76322f726f737465722f726f746174696f6e0000001000000000000000000000000000000001000000080000000000000002000000208ea3e238173ddd9342fb3ba0dfb6e5dc0118b47f31110d6b8d9a7ccef7e8af3c00000020601d9804019ee6025fd62735b38b50d6f9ab9343666639f2752bdcc01bf5b5d0000000010100000004000000000000002000000000000000000000000000000000000000000000000000000000000000000000000400000001000000200c0d1c6945e5a2f40f7e3a22b11cff7512f506611d37f4f96073b44519a5fcc30000000400000000000000000000000400000000000000209f42b0c56c6be44366230c03c2a7da6b63eee1a4c243219d24b8245cd400c18b0000004043182b49d218558774865238f33b0c9405882611c9a28229e425aba8b47eeab09f5f54689867e143de3cae9ea0c8303e8b0b62ede3b079da49e035a4c15af0420000000000000000000000000000000000000000".to_string(), "bb25124417d558e4719807715bc777bb0a6ab29517957d26962ce142084cbaa6".to_string(), "38c5656a3609d7343260b2acaf7dda753b8efba2d23f577047b733ae68019efd".to_string()),
        (371, "0000001a636f756e7465642f76322f726f737465722f726f746174696f6e00000010000000000000000000000000000000010000000800000000000000030000002038c5656a3609d7343260b2acaf7dda753b8efba2d23f577047b733ae68019efd00000020601d9804019ee6025fd62735b38b50d6f9ab9343666639f2752bdcc01bf5b5d000000001010000000400000001000000200c0d1c6945e5a2f40f7e3a22b11cff7512f506611d37f4f96073b44519a5fcc3000000040000000200000020402d70d39dcc812aa1d7e61ecacdf9acf0a89e6b379f9eeeb2b8036966893344000000040000000000000000000000040000000000000020c7d71b34e0bc546eeeb242052f4bdee3a81b9ac6245b378ac3d4a76a119897e60000004043182b49d218558774865238f33b0c9405882611c9a28229e425aba8b47eeab0067b38d4f0fe3346d08b58e3815206ca03ae6ae9675f039ddb3c2e75b96b27680000000000000000000000000000000000000000".to_string(), "3ef63c262974d0811af02fa3169f9e9202ca26c4189f26e218755ca6d94a1ccf".to_string(), "d2b786399e1bb2feae8f42a72f58df921170cf2ad8010764448ecb21d9507621".to_string()),
        (435, "0000001a636f756e7465642f76322f726f737465722f726f746174696f6e00000010000000000000000000000000000000010000000800000000000000030000002038c5656a3609d7343260b2acaf7dda753b8efba2d23f577047b733ae68019efd00000020601d9804019ee6025fd62735b38b50d6f9ab9343666639f2752bdcc01bf5b5d000000001050000000400000001000000200c0d1c6945e5a2f40f7e3a22b11cff7512f506611d37f4f96073b44519a5fcc3000000040000000200000020dfbfd15fe91877f41d13acb7a715d9c02a89757a362c6a692e36901de24d50a6000000040000000000000000000000040000000200000020c7d71b34e0bc546eeeb242052f4bdee3a81b9ac6245b378ac3d4a76a119897e60000004043182b49d218558774865238f33b0c9405882611c9a28229e425aba8b47eeab0067b38d4f0fe3346d08b58e3815206ca03ae6ae9675f039ddb3c2e75b96b276800000020f4fe13508ac67f9b5e015f504157d28f9e57c2541e6fb6896d5b84e2b5855f600000000000000000000000202d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d00000000".to_string(), "b9220874996cf48a4f9a099abe250deaa6acef565931ea71c611d32ce408605a".to_string(), "635de642d110c051beb45b0bf8831eb87715bea94ec5de5836055eca8d52d0c9".to_string()),
        (371, "0000001a636f756e7465642f76322f726f737465722f726f746174696f6e00000010000000000000000000000000000000010000000800000000000000030000002038c5656a3609d7343260b2acaf7dda753b8efba2d23f577047b733ae68019efd00000020601d9804019ee6025fd62735b38b50d6f9ab9343666639f2752bdcc01bf5b5d000000001020000000400000001000000200c0d1c6945e5a2f40f7e3a22b11cff7512f506611d37f4f96073b44519a5fcc3000000040000000200000020402d70d39dcc812aa1d7e61ecacdf9acf0a89e6b379f9eeeb2b8036966893344000000040000000000000000000000040000000000000020c7d71b34e0bc546eeeb242052f4bdee3a81b9ac6245b378ac3d4a76a119897e60000004043182b49d218558774865238f33b0c9405882611c9a28229e425aba8b47eeab0067b38d4f0fe3346d08b58e3815206ca03ae6ae9675f039ddb3c2e75b96b27680000000000000000000000000000000000000000".to_string(), "96f81f8d768390b1b72fd38fd2e77704f534aaff02e448ac9e3472116d4db197".to_string(), "aabd601bf39a306a9f0380c127a8eeaa08ec1272063a6d99788267814fee15ab".to_string()),
    ];
    assert_eq!(got, want);
    let k_confirm: [u8; 32] = {
        let mut out = [0u8; 32];
        hkdf::Hkdf::<Sha256>::new(None, &k(2)).expand(b"counted/v2/confirm", &mut out).unwrap();
        out
    };
    assert_eq!((hex(&k_confirm), hex(&entries[3].t)), ("3eb8c92c85cfd58ad7a5820c518d1ca7b8c600b70e412eb66d0ce4ea2ed174d6".to_string(), "20f620af92aa1d197afed879dba36af01bbb507145c54e44c4b35960fce0485a".to_string()));
    let mut flipped = entries[3].clone();
    flipped.t[31] ^= 1;
    assert!(!confirms(&k(2), &flipped));
    for entry in [&removal, &repair] {
        assert!(walked(&[&entries[..3], &[entry.clone()][..]].concat()).is_ok());
    }

    let roster = walked(&entries).unwrap();
    assert_eq!(roster.fresh_view(&k(2), 2, None), Ok(3));
    assert_eq!(roster.fresh_view(&k(1), 2, None), Err(crate::v2_roster::Refused::Tag));
    assert_eq!(walked(&entries[..3]).unwrap().fresh_view(&k(2), 2, None), Err(crate::v2_roster::Refused::Short));
    let genesis_head = (0, prev(&entries[..1]));
    assert_eq!(roster.fresh_view(&k(2), 2, Some(genesis_head)), Ok(3));
    assert_eq!(walked(&entries[..2]).unwrap().fresh_view(&k(1), 1, Some((3, [0x01; 32]))), Err(crate::v2_roster::Refused::Short));
    assert_eq!(walked(&entries[..2]).unwrap().fresh_view(&k(0), 0, Some((1, prev(&entries[..2])))), Ok(1));
}

#[test]
fn a_device_follows_a_signed_chain() {
    let (entries, head_1, head_2) = signed_history();
    let roster = walked(&entries).unwrap();
    let mut device = Keyring::first_sight(P, 1, k(1), &head_1, &none, &Evidence::Roster(&walked(&entries[..3]).unwrap()), &no_rows).unwrap();
    device.follow(2, k(2), &head_2, &none, &Evidence::Roster(&roster), &no_rows).unwrap();
    assert_eq!(device.pin(), 2);

    let other_v = rotation(&entries[..3], SWITCH, &head_2, 2, hash(&head_1), |rotation| rotation.v_m = claim_verifier(&[0x0a; 32]));
    let at_1 = Keyring::first_sight(P, 1, k(1), &head_1, &none, &Evidence::Roster(&walked(&entries[..3]).unwrap()), &no_rows).unwrap();
    let copy = walked(&[&entries[..3], &[other_v][..]].concat()).unwrap();
    let refused = at_1.clone().follow(2, k(2), &head_2, &none, &Evidence::Roster(&copy), &no_rows);
    assert_eq!(refused, Err(Refused::Verifier));
    assert!(refused.unwrap_err().self_heals());

    let unbound = served(&Page { ext: vec![ExtEntry { ty: 9, flags: 0, value: vec![] }], ..head(2, 0) }, &k(2));
    let refused = at_1.clone().follow(2, k(2), &unbound, &none, &Evidence::Roster(&roster), &no_rows);
    assert_eq!(refused, Err(Refused::Chain(crate::v2_roster::Refused::Binding)));
    assert!(!refused.unwrap_err().self_heals());
    assert_eq!(at_1.clone().follow(2, k(2), &head_2, &none, &Evidence::Roster(&walked(&entries[..3]).unwrap()), &no_rows), Err(Refused::Chain(crate::v2_roster::Refused::Short)));
    let mut bad_tag = entries[3].clone();
    bad_tag.t = confirmation_tag(&[0x0a; 32], &bad_tag.e, &bad_tag.sig).to_vec();
    let bad_tag = walked(&[&entries[..3], &[bad_tag][..]].concat()).unwrap();
    assert_eq!(at_1.clone().follow(2, k(2), &head_2, &none, &Evidence::Roster(&bad_tag), &no_rows), Err(Refused::Chain(crate::v2_roster::Refused::Tag)));

    let jump = rotation(&entries, SWITCH, &served(&head(3, 0), &k(3)), 3, hash(&head_2), |rotation| rotation.n = 1);
    assert_eq!(walked(&entries).unwrap().append(&jump), Err(crate::v2_roster::Refused::Epoch));
}

#[test]
fn live_moves_only_by_a_signed_removal() {
    let (entries, _, head_2) = signed_history();
    let head_3 = served(&head(3, 3), &k(3));
    let removal = rotation(&entries, REMOVAL, &head_3, 3, hash(&head_2), removal_of_e);
    let with_removal = [&entries[..], &[removal][..]].concat();
    let mut device = followed(at(1, k(1)), 2, &head_2);
    let mut device_f2b = Keyring::first_sight(P, 2, k(2), &head_2, &none, &Evidence::Roster(&walked(&entries).unwrap()), &no_rows).unwrap();
    device_f2b.follow(3, k(3), &head_3, &none, &Evidence::Roster(&walked(&with_removal).unwrap()), &no_rows).unwrap();
    assert_eq!(device_f2b.live(), 3);
    assert_eq!(picked(device_f2b.pick(2)), Err("unreadable"));
    let switch = rotation(&entries, SWITCH, &head_3, 3, hash(&head_2), |_| {});
    assert_eq!(walked(&entries).unwrap().append(&switch), Err(crate::v2_roster::Refused::Live));
    device.follow(3, k(3), &served(&head(3, 2), &k(3)), &none, &Evidence::Listing, &no_rows).unwrap_err();
    let raised = followed(at(2, k(2)), 3, &served(&head(3, 3), &k(3)));
    assert_eq!(raised.clone().follow(4, k(4), &served(&head(4, 0), &k(4)), &none, &Evidence::Listing, &no_rows), Err(Refused::Live));
}

/// SPEC §16 "A self-heal": a device holding `[0x08; 32]` at epoch 1 that could follow neither
/// epoch 2 nor 3 writes the head of epoch 4, with the gap run 2 to 3.
fn self_heal_history() -> (Vec<Signed>, Served, Served, Served, Page) {
    let (mut entries, head_1, head_2) = signed_history();
    let head_3 = served(&head(3, 0), &k(3));
    entries.push(rotation(&entries, SWITCH, &head_3, 3, hash(&head_2), |_| {}));
    let healed = next_head(P, Some((&head(1, 0), hash(&head_1))), k(1), 1, 4, 0, &|_| None);
    let head_4 = served(&healed, &k(4));
    entries.push(rotation(&entries, SELF_HEAL, &head_4, 4, hash(&head_3), |rotation| {
        rotation.gap = Some((2, 3));
        rotation.notice = Some((2, hash(&head_2), 3));
    }));
    (entries, head_1, head_3, head_4, healed)
}

#[test]
fn a_self_heal_and_its_gap_fill_match_their_known_answers() {
    let (entries, head_1, _, head_4, healed) = self_heal_history();
    assert_eq!(healed.keys, vec![Listed::Key(0, k(0)), Listed::Key(1, k(1)), Listed::Gap(2, 3)]);
    assert_eq!((healed.plaintext().unwrap(), hex(&hash(&head_4))), (r#"{"use":"keyring","project":"00000000-0000-0000-0000-000000000001","epoch":4,"live":0,"keys":[{"epoch":0,"key":"BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc"},{"epoch":1,"key":"CAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAg"},{"from":2,"to":3,"gap":true}]}"#.to_string(), "4d895d32a08ff701ffc49a37b46765841f0f3c36ff69cf176c722964416aa959".to_string()));
    let roster = walked(&entries).unwrap();
    let mut behind = Keyring::first_sight(P, 1, k(1), &head_1, &none, &Evidence::Roster(&walked(&entries[..3]).unwrap()), &no_rows).unwrap();
    behind.follow(4, k(4), &head_4, &none, &Evidence::Roster(&roster), &no_rows).unwrap();
    assert_eq!(picked(behind.pick(2)), Err("unreadable"));

    let fill = seal_fill_with(P, 4, &k(4), 2, &k(2), NONCE).unwrap();
    let ids = [Field::U32(2)];
    assert_eq!(hex(&aad(&Slot { name: "keyring-fill", ids: &ids, rev: None }, Some((P, 4)))), "00000017636f756e7465642f76322f6b657972696e672d66696c6c000000100000000000000000000000000000000100000004000000040000000400000002");
    assert_eq!((fill_plaintext(P, 2, &k(2)).unwrap(), fill.ct.clone()), (r#"{"use":"fill","project":"00000000-0000-0000-0000-000000000001","epoch":2,"key":"CQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQk"}"#.to_string(), "v2:AAAABGPYTTX0fldxMLOWG4zAf04m6DGM52zVNEzSE6tAeAPeQmlq+1Z1k+QPcbzdSl6g8fOJPdn/UFk7HSUJO9CKfqBD721IAm75xGk568lbNmX2tJbL3flgZvC01ivN0+RrFbGUUFyD2JyFNK3ty1676WE/BIbSU1tVQ5hi0TcxzGiPtxy3mOWVOAkZi7cWrxv5cBosNCofcGJydM8XJtrLxfoKZaujBOLvMrycIPfj".to_string()));
    assert_eq!(open_fill(P, 2, &behind, &fill), Ok(k(2)));
    assert!(open_fill(P, 3, &behind, &fill).is_err());
    let v_2 = roster.rotation(2).unwrap().1.v_m;
    assert_eq!(behind.clone().take_fill(2, [0x0a; 32], &v_2), Err(Refused::Verifier));
    assert_eq!(behind.clone().take_fill(1, k(1), &roster.rotation(1).unwrap().1.v_m), Err(Refused::Gap));
    behind.take_fill(2, k(2), &v_2).unwrap();
    assert_eq!(picked(behind.pick(2)), Ok(k(2)));

    let head_5 = next_head(P, Some((&healed, hash(&head_4))), k(4), 4, 5, 0, &|epoch| behind.key(epoch));
    assert_eq!(head_5.keys, vec![Listed::Key(0, k(0)), Listed::Key(1, k(1)), Listed::Key(2, k(2)), Listed::Gap(3, 3), Listed::Key(4, k(4))]);
    let head_5_served = served(&head_5, &k(5));
    assert_eq!((head_5.plaintext().unwrap(), hex(&hash(&head_5_served))), (r#"{"use":"keyring","project":"00000000-0000-0000-0000-000000000001","epoch":5,"live":0,"keys":[{"epoch":0,"key":"BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc"},{"epoch":1,"key":"CAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAg"},{"epoch":2,"key":"CQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQk"},{"from":3,"to":3,"gap":true},{"epoch":4,"key":"JCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQ"}]}"#.to_string(), "34665b782150b7157e77a71f237db61e20cc8a070bec03d943f8bf60f85d2448".to_string()));

    let mut with_5 = entries.clone();
    with_5.push(rotation(&with_5, SWITCH, &head_5_served, 5, hash(&head_4), |_| {}));
    let mut missed = Keyring::first_sight(P, 1, k(1), &head_1, &none, &Evidence::Roster(&walked(&entries[..3]).unwrap()), &no_rows).unwrap();
    missed.follow(5, k(5), &head_5_served, &none, &Evidence::Roster(&walked(&with_5).unwrap()), &no_rows).unwrap();
    assert_eq!(picked(missed.pick(2)), Ok(k(2)));
    let over_1 = served(&Page { keys: vec![Listed::Key(0, k(0)), Listed::Gap(1, 1), Listed::Key(2, k(2)), Listed::Gap(3, 3), Listed::Key(4, k(4))], ..head_5.clone() }, &k(5));
    let mut with_over_1 = entries.clone();
    with_over_1.push(rotation(&with_over_1, SWITCH, &over_1, 5, hash(&head_4), |_| {}));
    let mut fresh_at_4 = Keyring::first_sight(P, 4, k(4), &head_4, &none, &Evidence::Roster(&roster), &no_rows).unwrap();
    assert_eq!(fresh_at_4.follow(5, k(5), &over_1, &none, &Evidence::Roster(&walked(&with_over_1).unwrap()), &no_rows), Err(Refused::Gap));

    let (mut base, _, head_3, ..) = self_heal_history();
    base.pop();
    let late = rotation(&base, SELF_HEAL, &head_4, 4, hash(&head_3), |rotation| {
        rotation.gap = Some((2, 2));
        rotation.notice = Some((2, hash(&head_3), 3));
    });
    assert_eq!(walked(&base).unwrap().append(&late), Err(crate::v2_roster::Refused::Gap));
    let raised = rotation(&base, SELF_HEAL, &head_4, 4, hash(&head_3), |rotation| {
        rotation.gap = Some((2, 3));
        rotation.notice = Some((2, hash(&head_3), 3));
        rotation.live = 2;
    });
    assert_eq!(walked(&base).unwrap().append(&raised), Err(crate::v2_roster::Refused::Live));
    let wrong_start = served(&Page { keys: vec![Listed::Key(0, k(0)), Listed::Gap(1, 3)], ..healed.clone() }, &k(4));
    let mut started = base.clone();
    started.push(rotation(&started, SELF_HEAL, &wrong_start, 4, hash(&head_3), |rotation| {
        rotation.gap = Some((2, 3));
        rotation.notice = Some((2, hash(&head_3), 3));
    }));
    let fresh = Keyring::first_sight(P, 4, k(4), &wrong_start, &none, &Evidence::Roster(&walked(&started).unwrap()), &no_rows);
    assert_eq!(fresh, Err(Refused::Chain(crate::v2_roster::Refused::Gap)));
    let gap_false = format!(r#"{{"use":"keyring","project":"{P}","epoch":4,"live":0,"keys":[{{"epoch":0,"key":"{}"}},{{"epoch":1,"key":"{}"}},{{"from":2,"to":3,"gap":false}}]}}"#, URL_SAFE_NO_PAD.encode(k(0)), URL_SAFE_NO_PAD.encode(k(1)));
    let gap_false = raw(4, healed.clear(), &k(4), &gap_false);
    assert_eq!(open_page(P, 4, &k(4), &gap_false.clear, &gap_false.pair), Err(Refused::Malformed(Malformed::Type)));
    let overlap = Page { keys: vec![Listed::Key(0, k(0)), Listed::Key(1, k(1)), Listed::Gap(1, 3)], ..healed };
    assert_eq!(overlap.plaintext(), Err(Malformed::Order));
}

/// SPEC §15.8.2 "The report", backlog 0.223 (b): the head this device opened at a carry's epoch,
/// read through the older pages it opened.
#[test]
fn a_head_lists_a_key_through_the_older_pages_it_opened() {
    let (_, closed_served, head, head_served) = pages_vector();
    let mut device = Keyring::held(P, 513, page_key(513));
    assert_eq!(device.head(513), None, "a one-key keyring opened no page");
    device.follow(514, page_key(514), &head_served, &store(vec![closed_served]), &Evidence::Listing, &no_rows).unwrap();
    assert_eq!(device.head(514), Some(&head));
    assert_eq!([3, 511, 512, 513, 514, 515].map(|epoch| device.lists_key(514, epoch)), [Some(true), Some(true), Some(true), Some(true), Some(true), Some(false)]);
    assert_eq!(Keyring::held(P, 513, page_key(513)).lists_key(514, 513), None, "no head it opened at 514");
    let mut partial = device.clone();
    partial.pages.retain(|_, page| page.epoch == 514);
    assert_eq!((partial.lists_key(514, 3), partial.lists_key(514, 512)), (None, Some(true)), "a closed page it does not hold");

    let (entries, head_1, _, head_4, healed) = self_heal_history();
    let roster = walked(&entries).unwrap();
    let mut behind = Keyring::first_sight(P, 1, k(1), &head_1, &none, &Evidence::Roster(&walked(&entries[..3]).unwrap()), &no_rows).unwrap();
    behind.follow(4, k(4), &head_4, &none, &Evidence::Roster(&roster), &no_rows).unwrap();
    behind.take_fill(2, k(2), &roster.rotation(2).unwrap().1.v_m).unwrap();
    let head_5 = next_head(P, Some((&healed, hash(&head_4))), k(4), 4, 5, 0, &|epoch| behind.key(epoch));
    let head_5_served = served(&head_5, &k(5));
    let mut with_5 = entries.clone();
    with_5.push(rotation(&with_5, SWITCH, &head_5_served, 5, hash(&head_4), |_| {}));
    behind.follow(5, k(5), &head_5_served, &none, &Evidence::Roster(&walked(&with_5).unwrap()), &no_rows).unwrap();
    let at_4 = behind.head(4).unwrap().clone();
    assert_eq!(at_4, healed);
    assert_eq!([1, 2, 3, 4].map(|epoch| behind.lists_key(4, epoch)), [Some(true), Some(false), Some(false), Some(true)], "the head at 4 marks 2 and 3 as a gap");
    assert_eq!([1, 2, 3, 4].map(|epoch| behind.lists_key(5, epoch)), [Some(true), Some(true), Some(false), Some(true)], "the head at 5 lists the filled 2");
    assert_eq!(behind.lists_key(3, 1), None, "no head it opened at 3");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    /// A chain of pages from f, each sealed at the epoch after its last, with gap markers, one page
    /// possibly missing: `lists_key` answers from the head through `prev`, `None` below f or past a
    /// page the device does not hold.
    #[test]
    fn a_head_lists_a_key_over_random_chains_of_pages(f in 0..50u32, sizes in proptest::collection::vec(1..6u32, 1..4), gaps in proptest::collection::vec(any::<bool>(), 15), dropped in proptest::option::of(0..3usize), epoch in 0..80u32) {
        let mut pages = vec![];
        let mut a = f;
        for (at, size) in sizes.iter().enumerate() {
            let keys = (a..a + size).map(|e| if gaps[(e - f) as usize] { Listed::Gap(e, e) } else { Listed::Key(e, k(e)) }).collect();
            pages.push(Page { project: P, epoch: a + size, live: 0, prev: (at > 0).then_some([at as u8; 32]), keys, ext: vec![] });
            a += size;
        }
        let c = a;
        let last = pages.len() - 1;
        let dropped = dropped.filter(|at| *at < last);
        let mut keyring = Keyring::held(P, c, k(c));
        keyring.heads.insert(c, [last as u8 + 1; 32]);
        keyring.pages = pages.iter().enumerate().filter(|(at, _)| Some(*at) != dropped).map(|(at, page)| ([at as u8 + 1; 32], page.clone())).collect();
        let expected = if epoch >= c {
            Some(epoch == c)
        } else if epoch < f {
            None
        } else {
            let holding = pages.iter().position(|page| (page.a()..page.epoch).contains(&epoch)).unwrap();
            dropped.is_none_or(|at| at < holding).then(|| !gaps[(epoch - f) as usize])
        };
        prop_assert_eq!(keyring.lists_key(c, epoch), expected);
    }
}

#[test]
fn a_long_gap_takes_one_entry() {
    let page = Page { project: P, epoch: 700, live: 0, prev: None, keys: vec![Listed::Key(0, k(0)), Listed::Key(1, k(1)), Listed::Gap(2, 699)], ext: vec![] };
    let head_700 = served(&page, &k(700));
    assert_eq!((page.plaintext().unwrap(), hex(&hash(&head_700))), (r#"{"use":"keyring","project":"00000000-0000-0000-0000-000000000001","epoch":700,"live":0,"keys":[{"epoch":0,"key":"BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc"},{"epoch":1,"key":"CAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAg"},{"from":2,"to":699,"gap":true}]}"#.to_string(), "ff0dc5794f36fa09e547e82ba11b3c8d515b398098a1fc973b9a01afad50e6b5".to_string()));
    let base = chain();
    let mut entries = vec![base[0].clone(), base[1].clone()];
    entries.push(rotation(&entries, SELF_HEAL, &head_700, 700, [0x0d; 32], |rotation| {
        rotation.gap = Some((2, 699));
        rotation.notice = Some((699, [0x0d; 32], 1));
    }));
    let device = Keyring::first_sight(P, 700, k(700), &head_700, &none, &Evidence::Roster(&walked(&entries).unwrap()), &no_rows).unwrap();
    assert_eq!((picked(device.pick(1)), picked(device.pick(2)), picked(device.pick(699))), (Ok(k(1)), Err("unreadable"), Err("unreadable")));
}

#[test]
fn bound_pages_and_verifiers() {
    let (entries, head_1, head_2) = signed_history();
    let wrong = Page { keys: vec![Listed::Key(0, k(0)), Listed::Key(1, [0x0c; 32]), Listed::Key(2, k(2))], ..head(3, 0) };
    let wrong_served = served(&wrong, &k(3));
    let mut with_3 = entries.clone();
    with_3.push(rotation(&with_3, SWITCH, &wrong_served, 3, hash(&head_2), |_| {}));
    let mut device = Keyring::first_sight(P, 1, k(1), &head_1, &none, &Evidence::Roster(&walked(&entries[..3]).unwrap()), &no_rows).unwrap();
    device.follow(2, k(2), &head_2, &none, &Evidence::Roster(&walked(&entries).unwrap()), &no_rows).unwrap();
    let refused = device.follow(3, k(3), &wrong_served, &none, &Evidence::Roster(&walked(&with_3).unwrap()), &no_rows);
    assert_eq!(refused, Err(Refused::Verifier));
    assert!(refused.unwrap_err().self_heals());

    let first_2 = Page { keys: vec![Listed::Key(2, k(2))], prev: Some(hash(&head_1)), ..head(3, 0) };
    let fetch = store(vec![head_1.clone()]);
    assert_eq!(at(2, k(2)).follow(3, k(3), &served(&first_2, &k(3)), &fetch, &Evidence::Listing, &no_rows), Err(Refused::Prev));
}

#[test]
fn a_walk_crosses_a_role_grant_with_no_key_of_the_epochs_it_crosses() {
    let (mut entries, head_1, head_2) = signed_history();
    let roster = walked(&entries).unwrap();
    entries.push(signed(&next(&roster, Body::Role { signer: device_signer(), member: account_ref(ACCOUNT_E), role: ADMIN }), &device(), vec![]));
    let head_3 = served(&head(3, 0), &k(3));
    entries.push(rotation(&entries, SWITCH, &head_3, 3, hash(&head_2), |_| {}));
    let head_4 = served(&head(4, 0), &k(4));
    entries.push(rotation(&entries, SWITCH, &head_4, 4, hash(&head_3), |_| {}));
    let mut device = Keyring::first_sight(P, 1, k(1), &head_1, &none, &Evidence::Roster(&walked(&entries[..3]).unwrap()), &no_rows).unwrap();
    device.follow(4, k(4), &head_4, &none, &Evidence::Roster(&walked(&entries).unwrap()), &no_rows).unwrap();
    assert_eq!((device.pin(), picked(device.pick(2)), picked(device.pick(3))), (4, Ok(k(2)), Ok(k(3))));
    assert_eq!(walked(&entries).unwrap().rotation(4).map(|(s, ..)| s), Some(6));
}

#[test]
fn the_walk_takes_a_join_below_the_first_rotation_entry_only_at_that_entrys_n() {
    let base = chain();
    let head_2 = served(&head(2, 0), &k(2));
    let d_key = shared::composite_sig::SigningKey::from_seed(&[0x42; 32]);
    let joined_at = |e: u32| {
        let mut entries = vec![base[0].clone(), base[1].clone()];
        let roster = walked(&entries).unwrap();
        let mut join = signed(&next(&roster, Body::Member(Member { join_epoch: Some(e), ..link_member(&d_key) })), &d_key, vec![]);
        join.t = join_tag(&k(e), &join.e, &join.sig).to_vec();
        entries.push(join);
        entries.push(rotation(&entries, SWITCH, &head_2, 2, [0; 32], |_| {}));
        at(1, k(1)).follow(2, k(2), &head_2, &none, &Evidence::Roster(&walked(&entries).unwrap()), &no_rows).map(|_| ())
    };
    assert_eq!(joined_at(1), Ok(()));
    assert_eq!(joined_at(0), Err(Refused::Chain(crate::v2_roster::Refused::Epoch)), "a tag under a key only an earlier member held (backlog 37.126)");
    assert_eq!(joined_at(2), Err(Refused::Chain(crate::v2_roster::Refused::Epoch)));
}

/// An honest history of `ops` key changes from epoch 0, a removal where `ops` says so, each head
/// built by [`next_head`] and kept by hash, the old head closed once 512 entries are passed.
fn history(ops: &[bool]) -> (Vec<Served>, BTreeMap<[u8; 32], Served>, u32) {
    let mut heads: Vec<Served> = vec![];
    let mut pages = BTreeMap::new();
    let mut live = 0;
    let mut base: Option<(Page, [u8; 32])> = None;
    for (n, removal) in ops.iter().enumerate() {
        let (n, m) = (n as u32, n as u32 + 1);
        if *removal {
            live = m;
        }
        let page = next_head(P, base.as_ref().map(|(page, hash)| (page, *hash)), k(n), n, m, live, &|_| None);
        let head = served(&page, &k(m));
        pages.insert(hash(&head), head.clone());
        base = Some((page, hash(&head)));
        heads.push(head);
    }
    (heads, pages, live)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]

    #[test]
    fn every_row_opens_at_every_epoch_after_any_mix_of_switches_and_removals(ops in proptest::collection::vec(proptest::bool::weighted(0.02), 1..560usize)) {
        let (heads, pages, live) = history(&ops);
        let fetch = |wanted: &[u8; 32]| pages.get(wanted).cloned();
        let last = heads.len() as u32;
        let mut follower = at(0, k(0));
        for (i, head) in heads.iter().enumerate() {
            follower.follow(i as u32 + 1, k(i as u32 + 1), head, &fetch, &Evidence::Listing, &no_rows).unwrap();
        }
        let fresh = Keyring::first_sight(P, last, k(last), heads.last().unwrap(), &fetch, &Evidence::Listing, &no_rows).unwrap();
        for device in [&follower, &fresh] {
            prop_assert_eq!(device.pin(), last);
            for e in 0..=last {
                let want = if e < live { Err("unreadable") } else { Ok(k(e)) };
                prop_assert_eq!(picked(device.pick(e)), want, "epoch {}", e);
                prop_assert_eq!(picked(device.pick_own(e)), Ok(k(e)));
            }
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn a_page_pair_with_any_one_bit_flipped_is_refused(at_byte in any::<usize>(), bit in 0..8u8, nonce_half in any::<bool>()) {
        let head_2 = served(&head(2, 0), &k(2));
        let flip = |text: &str| {
            let mut bytes = STANDARD.decode(text.strip_prefix(V2_MARKER).unwrap()).unwrap();
            let i = at_byte % bytes.len();
            bytes[i] ^= 1 << bit;
            format!("{V2_MARKER}{}", STANDARD.encode(bytes))
        };
        let pair = if nonce_half { EncryptedPair { iv: flip(&head_2.pair.iv), ..head_2.pair.clone() } } else { EncryptedPair { ct: flip(&head_2.pair.ct), ..head_2.pair.clone() } };
        prop_assert!(open_page(P, 2, &k(2), &head_2.clear, &pair).is_err());
        let fill = seal_fill_with(P, 4, &k(4), 2, &k(2), NONCE).unwrap();
        let fill = if nonce_half { EncryptedPair { iv: flip(&fill.iv), ..fill } } else { EncryptedPair { ct: flip(&fill.ct), ..fill } };
        let keyring = at(4, k(4));
        prop_assert!(open_fill(P, 2, &keyring, &fill).is_err());
    }

    #[test]
    fn a_served_rewind_or_fork_never_lowers_a_pin_or_rewrites_a_held_key(steps in 2..8u32, replay in any::<u32>(), forged_at in any::<u32>(), forged in any::<[u8; 32]>()) {
        let ops = vec![false; steps as usize];
        let (heads, pages, _) = history(&ops);
        let fetch = |wanted: &[u8; 32]| pages.get(wanted).cloned();
        let mut device = at(0, k(0));
        for (i, head) in heads.iter().enumerate() {
            device.follow(i as u32 + 1, k(i as u32 + 1), head, &fetch, &Evidence::Listing, &no_rows).unwrap();
        }
        let before = device.clone();
        let old = replay % steps;
        prop_assert_eq!(device.follow(old + 1, k(old + 1), &heads[old as usize], &fetch, &Evidence::Listing, &no_rows), if old + 1 == steps { Err(Refused::Candidate) } else { Err(Refused::Rewind) });
        prop_assert_eq!(&device, &before);
        let at_epoch = forged_at % (steps + 1);
        let fork = Page { keys: (0..=steps).map(|e| Listed::Key(e, if e == at_epoch { forged } else { k(e) })).collect(), ..head(steps + 1, 0) };
        let result = device.follow(steps + 1, k(steps + 1), &served(&fork, &k(steps + 1)), &fetch, &Evidence::Listing, &no_rows);
        prop_assert!(device.pin() >= before.pin() && device.live() >= before.live());
        if forged != k(at_epoch) {
            prop_assert!(result.is_err() || device.repairs_due() == [at_epoch]);
            prop_assert_eq!(picked(device.pick_own(steps)), Ok(k(steps)));
        }
    }

    #[test]
    fn a_fresh_device_never_takes_a_roster_shorter_than_its_key(m in 1..=6u32, cut in 3..=8usize, other in any::<[u8; 32]>()) {
        static LONG: std::sync::OnceLock<Vec<Signed>> = std::sync::OnceLock::new();
        let entries = LONG.get_or_init(|| {
            let (mut entries, _, head_2) = signed_history();
            let mut before = hash(&head_2);
            for epoch in 3..=6 {
                let head = served(&head(epoch, 0), &k(epoch));
                entries.push(rotation(&entries, SWITCH, &head, epoch, before, |_| {}));
                before = hash(&head);
            }
            entries
        });
        let roster = walked(&entries[..cut]).unwrap();
        let want = if cut >= m as usize + 2 { Ok(m as u64 + 1) } else { Err(crate::v2_roster::Refused::Short) };
        prop_assert_eq!(roster.fresh_view(&k(m), m, None), want);
        if cut >= m as usize + 2 && other != k(m) {
            prop_assert_eq!(roster.fresh_view(&other, m, None), Err(crate::v2_roster::Refused::Tag));
        }
        prop_assert!(!Refused::Chain(crate::v2_roster::Refused::Short).self_heals());
    }
}

#[test]
fn a_rotation_box_with_any_one_bit_flipped_does_not_open() {
    let sealed = rotation_box(Recipient::Account(ACCOUNT_C), 2);
    let (x25519, kem_seed) = box_secret();
    for part in 0..3 {
        for at_byte in [0usize, 7, 31] {
            let mut flipped = sealed.clone();
            let bytes = match part {
                0 => &mut flipped.ephemeral,
                1 => &mut flipped.kem_ct,
                _ => &mut flipped.ct,
            };
            bytes[at_byte] ^= 1;
            assert!(open_rotate(&x25519, &kem_seed, &flipped, P, Recipient::Account(ACCOUNT_C), 2).is_err());
        }
    }
}


#[path = "v2_keyring_aside.rs"]
mod aside;
