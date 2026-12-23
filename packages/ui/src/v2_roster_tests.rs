use super::*;
use crate::v2_identity::{cert_bytes, cert_hash, device_key_seed, Cert, IDENTITY_CONTEXT};
use crate::v2_shapes::project_identity_seed;
use proptest::prelude::*;
use shared::composite_sig::SigningKey;
use crate::v2_pair::{open_slot, Field, Keys, Opened, Pick, Slot, Under};
use crate::v2_shapes::{sealed_hash, write_roster_sealed, Entry as SealedEntry, RosterSealed};
use shared::recovery_sign::{commitment, rpk, rsk, trailer};

pub(crate) const PROJECT_1: Uuid = Uuid::from_u128(1);
pub(crate) const ACCOUNT_C: Uuid = Uuid::from_u128(0xc);
pub(crate) const ACCOUNT_E: Uuid = Uuid::from_u128(0xe);
pub(crate) const ACCOUNT_F: Uuid = Uuid::from_u128(0x17);
const MASTER_KEY: [u8; 32] = [0x07; 32];
pub(crate) const BOX_MASTER_KEY: [u8; 32] = [0x0e; 32];
const RECOVERY_KEY: [u8; 32] = [0x1a; 32];
const NEW_RECOVERY_KEY: [u8; 32] = [0x20; 32];
const EPOCH_2_KEY: [u8; 32] = [0x09; 32];
pub(crate) const RND: [u8; 32] = [0x13; 32];
pub(crate) const HEAD_2: [u8; 32] = [0x2b; 32];
const BOX_HASH: [u8; 32] = [0x2c; 32];
pub(crate) const CLAIM_SECRET_HASH: [u8; 32] = [0x2d; 32];
const SEALED: [u8; 32] = [
    0x19, 0x04, 0xc0, 0xf4, 0x40, 0x2f, 0x26, 0x6c, 0x9f, 0xc0, 0x14, 0xda, 0xf4, 0x9a, 0x8d, 0xe8, 0x9e, 0x87, 0xf7, 0xb2, 0x74, 0x99, 0xb5, 0x1e,
    0x1c, 0x75, 0xa4, 0x14, 0x94, 0x1e, 0xbf, 0x3d,
];

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn sha256(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

pub(crate) fn pik() -> SigningKey {
    SigningKey::from_seed(&project_identity_seed(&MASTER_KEY, PROJECT_1))
}

pub(crate) fn new_pik() -> SigningKey {
    SigningKey::from_seed(&[0x18; 32])
}

pub(crate) fn device() -> SigningKey {
    SigningKey::from_seed(&device_key_seed(&[0x14; 32], PROJECT_1))
}

pub(crate) fn second_device() -> SigningKey {
    SigningKey::from_seed(&device_key_seed(&[0x15; 32], PROJECT_1))
}

pub(crate) fn public(key: &SigningKey) -> Vec<u8> {
    key.verifying_key().to_bytes()
}

pub(crate) fn cert_of(device: &SigningKey, by: &SigningKey) -> (Vec<u8>, Vec<u8>) {
    let cert = Cert { project: PROJECT_1, account: ACCOUNT_C, device_key: public(device), project_identity_key: public(by), ext: vec![] };
    let bytes = cert_bytes(&cert).unwrap();
    let signature = by.sign_for_vectors(IDENTITY_CONTEXT, &bytes, RND).unwrap().to_bytes();
    (bytes, signature)
}

pub(crate) fn signed(entry: &Entry, by: &SigningKey, t: Vec<u8>) -> Signed {
    let e = entry.bytes().unwrap();
    let sig = by.sign_for_vectors(ROSTER_CONTEXT, &e, RND).unwrap().to_bytes();
    Signed { e, sig, t }
}

pub(crate) fn entry(s: u64, prev: [u8; 32], body: Body) -> Entry {
    Entry { project: PROJECT_1, s, prev, body, ext: vec![] }
}

fn genesis_with(memberships: Vec<(MemberRef, u8)>) -> Signed {
    let (cert, cert_sig) = cert_of(&device(), &pik());
    signed(&entry(0, ZERO, Body::Genesis { memberships, omitted: vec![], cert, cert_sig }), &device(), vec![])
}

pub(crate) fn genesis() -> Signed {
    genesis_with(vec![(account_ref(ACCOUNT_C), ADMIN), (account_ref(ACCOUNT_E), MEMBER)])
}

pub(crate) fn box_key_0() -> ([u8; 32], Vec<u8>) {
    box_key(&BOX_MASTER_KEY, PROJECT_1, 0)
}

pub(crate) fn c_p(generation: u32) -> [u8; 32] {
    commitment(PROJECT_1, &rpk(&RECOVERY_KEY, ACCOUNT_C, generation))
}

fn c_p_new() -> [u8; 32] {
    commitment(PROJECT_1, &rpk(&NEW_RECOVERY_KEY, ACCOUNT_C, 0))
}

pub(crate) fn carol_member() -> Member {
    let (x25519, kem) = box_key_0();
    Member {
        member: account_ref(ACCOUNT_C),
        signing_key: public(&pik()),
        role: ADMIN,
        index: 0,
        x25519,
        kem,
        fetch: None,
        c_p: Some(c_p(0)),
        sealed: Some(SEALED),
        vouch: vec![],
        join_epoch: None,
    }
}

pub(crate) fn device_signer() -> [u8; 32] {
    signer(&public(&device()))
}

pub(crate) fn switch(signer: [u8; 32]) -> Rotation {
    let (x25519, kem) = box_key_0();
    Rotation {
        signer,
        kind: SWITCH,
        n: 1,
        head_n: ZERO,
        m: 2,
        head_m: HEAD_2,
        a: 0,
        page_prev: None,
        live: 0,
        v_m: Sha256::digest(crate::crypto::claim_token(&EPOCH_2_KEY)).into(),
        boxes: vec![(shared::box_key_hash(&x25519, &kem), BOX_HASH)],
        instances: vec![],
        gap: None,
        notice: None,
        claim_secret_hash: None,
        s: None,
    }
}

fn revoke() -> Revoke {
    let (x25519, kem) = box_key_0();
    let mut certs = vec![cert_hash(&cert_of(&device(), &pik()).0), cert_hash(&cert_of(&second_device(), &pik()).0)];
    certs.sort();
    Revoke {
        replaced: public(&pik()),
        new: public(&new_pik()),
        certs,
        box_keys: vec![shared::box_key_hash(&x25519, &kem)],
        generation: 0,
        c_p_next: c_p_new(),
    }
}

pub(crate) fn revoke_trailer(e: &[u8], generation: u32) -> Vec<u8> {
    let rsig = rsk(&RECOVERY_KEY, ACCOUNT_C, generation).sign_for_vectors(ROSTER_CONTEXT, e, RND).unwrap();
    trailer(&rpk(&RECOVERY_KEY, ACCOUNT_C, generation), &rsig)
}

/// The chain of the vectors: genesis, c's member entry, `format {2}`, c's second device, e made
/// admin, the switch from epoch 1 to 2 and c's revocation, one entry of each kind.
pub(crate) fn chain() -> Vec<Signed> {
    let mut out = vec![genesis()];
    let p = prev(&out);
    out.push(signed(&entry(1, p, Body::Member(carol_member())), &pik(), vec![]));
    let p = prev(&out);
    out.push(signed(&entry(2, p, Body::Format { signer: device_signer(), min: 2 }), &device(), vec![]));
    let (cert, cert_sig) = cert_of(&second_device(), &pik());
    let p = prev(&out);
    out.push(signed(&entry(3, p, Body::Device { cert, cert_sig }), &second_device(), vec![]));
    let p = prev(&out);
    out.push(signed(&entry(4, p, Body::Role { signer: device_signer(), member: account_ref(ACCOUNT_E), role: ADMIN }), &device(), vec![]));
    let p = prev(&out);
    let mut rotation = signed(&entry(5, p, Body::Rotation(switch(device_signer()))), &device(), vec![]);
    rotation.t = confirmation_tag(&EPOCH_2_KEY, &rotation.e, &rotation.sig).to_vec();
    out.push(rotation);
    let p = prev(&out);
    let mut revocation = signed(&entry(6, p, Body::Revoke(revoke())), &new_pik(), vec![]);
    revocation.t = revoke_trailer(&revocation.e, 0);
    out.push(revocation);
    out
}

pub(crate) fn prev(out: &[Signed]) -> [u8; 32] {
    let last = out.last().unwrap();
    roster_hash(&last.e, &last.sig, &last.t)
}

pub(crate) fn walked(entries: &[Signed]) -> Result<Roster, Refused> {
    let mut roster = Roster::new(PROJECT_1);
    for signed in entries {
        roster.append(signed)?;
    }
    Ok(roster)
}

pub(crate) fn next(roster: &Roster, body: Body) -> Entry {
    let (s, hash) = roster.head().unwrap();
    entry(s + 1, hash, body)
}

#[test]
fn every_kind_matches_its_known_answer() {
    let chain = chain();
    let expected: [(&str, usize, &str, &str, &str); 7] = [
        ("genesis", 7572, "24ad8e68c590b9953bb185fc6f6092847d0fd63eec32d07232eba594921f1e37", "927d72ead14f937d734213bbf82e9285b5481afc56feb2abd4f0b7ffe078415c", "cef9698fa1b4526f1eb21e4301748dd1e9c62572376aeab98d6e01da94bb9601"),
        ("member", 3430, "3ab4a05b68da1b537dfe3c136bf9b67cdb84196a196ee3c2498ad9e6379f3039", "1cf169ac8e49be07a2bd9aeb629d76d6dab5574e432916b628d10b5e4ae518b1", "8ea3e238173ddd9342fb3ba0dfb6e5dc0118b47f31110d6b8d9a7ccef7e8af3c"),
        ("format", 142, "598e42e5dea7825616c898be675ab06b08bf7f424bbe40ddfe0c8210930e87a2", "390f324c9b28f357afc2dd800cd39b840877079aeadb1bebeeff098f6ed08963", "5ad40b95de9f81d173791c1c0f5425f183350ed8ce45528f2747b06426e3b446"),
        ("device", 7527, "1ab7af58fdb4f96116165eb5f15deb93fd794785e8c5d966052f95f36aea687a", "210d81c1b2602a660d88b786413126bd6a3118b5cebd62f04226aa83898d7088", "4ffb6adb9091f858faf4f3c93a176e28478941bf8a3645d11424cf53e7af570f"),
        ("role", 160, "55b0be96053a0801856f5a6d5208fa06dea2d745eeb803591da662483aef57b8", "19accea145eb31a8b7e660ee3d6444399e3d834682ce191e267ef80992d8e034", "085ce4ebc4dbd57f28c0efa4c78a56190b3ea0507863b6b35ab3773227d33ad2"),
        ("rotation", 371, "348ae57340f91cad97431b0abd7717d975e88f59039b1d42ed6d9adad1e6e39d", "764b336dc5305d4f1e27d1c2ee9f143aa9aca309a25b164e31346dfa1623f373", "12d4b9e16556d1025980ffa57c62a57d5aacb2901078a4097862782062f72bc6"),
        ("revoke", 4224, "3fb1615dcb444b9e230bb713f5f807bcd3384da278deb630fa6d620ac3004f42", "cd5254cda1bbc2ad540c03ddb61974513a8353aacfb5668804d796632dcb9577", "1759f90b1ec486888d230ea9f0b23c8dee1d9a1b9c0d21f11daf6ebb88de2263"),
    ];
    let got: Vec<(&str, usize, String, String, String)> = chain
        .iter()
        .zip(expected.iter())
        .map(|(signed, (kind, ..))| (*kind, signed.e.len(), sha256(&signed.e), sha256(&signed.sig), hex(&roster_hash(&signed.e, &signed.sig, &signed.t))))
        .collect();
    let expected: Vec<(&str, usize, String, String, String)> =
        expected.iter().map(|(kind, len, e, sig, hash)| (*kind, *len, e.to_string(), sig.to_string(), hash.to_string())).collect();
    assert_eq!(got, expected);
    assert_eq!(hex(&chain[2].e), "00000018636f756e7465642f76322f726f737465722f666f726d61740000001000000000000000000000000000000001000000080000000000000002000000208ea3e238173ddd9342fb3ba0dfb6e5dc0118b47f31110d6b8d9a7ccef7e8af3c00000020601d9804019ee6025fd62735b38b50d6f9ab9343666639f2752bdcc01bf5b5d000000002000200000000");
    assert_eq!(hex(&chain[5].t), "99fb15eadc5056b248ded34dbf01e8b4954f68a28fa5c1671b5275d225e712e4");
    assert_eq!(hex(&chain[4].e), "00000016636f756e7465642f76322f726f737465722f726f6c650000001000000000000000000000000000000001000000080000000000000004000000204ffb6adb9091f858faf4f3c93a176e28478941bf8a3645d11424cf53e7af570f00000020601d9804019ee6025fd62735b38b50d6f9ab9343666639f2752bdcc01bf5b5d000000011010000000000000000000000000000000e000000010200000000");
    for (s, signed) in chain.iter().enumerate() {
        let read = Entry::read(&signed.e).unwrap();
        assert_eq!((read.s, read.bytes().unwrap()), (s as u64, signed.e.clone()));
    }
    let roster = walked(&chain).unwrap();
    assert_eq!(roster.head().map(|(s, _)| s), Some(6));

    let (x25519, kem) = box_key_0();
    assert_eq!((hex(&x25519).as_str(), sha256(&kem).as_str()), ("6602e3493237d4abb0e48bd0a5377d51757a893f31db3c9942db5959ad424d77", "10b577340b51961af61185442667d3046475e0d5dcbae75fc33d999144f633ff"));
    assert_eq!(hex(&shared::box_key_hash(&x25519, &kem)), "43182b49d218558774865238f33b0c9405882611c9a28229e425aba8b47eeab0");
    let record = box_key_record(PROJECT_1, &account_ref(ACCOUNT_C), 0, &x25519, &kem, &[]).unwrap();
    let record_sig = pik().sign_for_vectors(ROSTER_CONTEXT, &record, RND).unwrap().to_bytes();
    assert_eq!((record.len(), sha256(&record).as_str(), sha256(&record_sig).as_str()), (1306, "7c044bfe784961b3654176def27bbcba13a41d8abd96d6920af0375967bbdfc6", "a0e6c6ce49b6e83753f9129ad4b238bc92426eadc096dd15dec741e4fec4928d"));
    assert!(record_verifies(&record, &record_sig, &public(&pik())));
    assert!(!record_verifies(&record, &record_sig, &public(&device())));
    assert_eq!(hex(&genesis_instance(&roster_hash(&chain[0].e, &chain[0].sig, &chain[0].t), &account_ref(ACCOUNT_C))), "6ecba6b39bbcd5948029bcd71b3742a86d05427b476f6d3f4f17a01612ed5472");
}

#[test]
fn the_member_entry_names_its_join_epoch_after_its_vouch() {
    let c_entry = &chain()[1].e;
    assert_eq!(c_entry.len(), 3430);
    assert_eq!(&c_entry[3418..], &[0u8; 12][..], "empty vouch, empty join epoch at byte 3,422, empty ext");
    let link_join = entry(1, prev(&chain()[..1]), Body::Member(Member { join_epoch: Some(7), ..carol_member() })).bytes().unwrap();
    assert_eq!(link_join.len(), 3434);
    assert_eq!(&link_join[3418..], &[0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 7, 0, 0, 0, 0][..], "empty vouch, join epoch 7 at byte 3,422, empty ext");
}

fn carol_sealed_part() -> String {
    let identity = SigningKey::from_seed(&[0x12; 32]);
    let pcert = crate::v2_shapes::pcert(PROJECT_1, ACCOUNT_C, &public(&pik()), &public(&identity), &[]).unwrap();
    let pcert_sig = identity.sign_for_vectors(b"project-identity", &pcert, RND).unwrap().to_bytes();
    let sealed = RosterSealed { salt: [0x1d; 32], name: "Carol".into(), pcert: Some((pcert, pcert_sig)), rpk: Some((rpk(&RECOVERY_KEY, ACCOUNT_C, 0), 0)), ext: vec![] };
    write_roster_sealed(&sealed, SealedEntry { project: PROJECT_1, account_member: true, c_p: Some(&c_p(0)) }).unwrap()
}

#[test]
fn the_sealed_part_binds_its_entry() {
    let chain = chain();
    let plaintext = carol_sealed_part();
    assert_eq!(sealed_hash(plaintext.as_bytes()), SEALED);
    let entry_hash = roster_hash(&chain[1].e, &chain[1].sig, &chain[1].t);
    let ids = [Field::Bytes(&entry_hash)];
    let slot = Slot { name: "roster-sealed", ids: &ids, rev: None };
    let under = Under::Project { project: PROJECT_1, epoch: 1, key: &[0x08; 32] };
    let pair = crate::v2_pair::seal_with(&slot, under, plaintext.as_bytes(), [0x05; 24]).unwrap();
    assert_eq!((pair.ct.len(), sha256(pair.ct.as_bytes()).as_str()), (21919, "1a14819ab4e9d073dc6fdc75471b1417882a2216cdafdc394519ef012afd2fb5"));
    let pick = |epoch: u32| if epoch == 1 { Pick::Key([0x08; 32]) } else { Pick::Unreadable };
    let keys = Keys::Project { project: PROJECT_1, pick: &pick };
    assert_eq!(open_slot(&slot, &keys, true, &pair), Ok(Opened::V2(plaintext.into_bytes())));
    let other = prev(&chain[..3]);
    let ids = [Field::Bytes(&other)];
    assert_eq!(open_slot(&Slot { name: "roster-sealed", ids: &ids, rev: None }, &keys, true, &pair), Err(crate::v2_pair::Refused::Aead));
}

fn malformed(kind: Malformed) -> Result<Entry, Malformed> {
    Err(kind)
}

#[test]
fn entries_refused_by_the_reader() {
    let chain = chain();
    let trailing = [&chain[1].e[..], &[0]].concat();
    assert_eq!(Entry::read(&trailing), malformed(Malformed::Form));
    let mut unordered = chain[0].e.clone();
    let (c, e) = (unordered[101..119].to_vec(), unordered[119..137].to_vec());
    unordered[101..119].copy_from_slice(&e);
    unordered[119..137].copy_from_slice(&c);
    assert!(Entry::read(&unordered).is_ok(), "in join order, backlog 37.67 (c2)");

    let mut at_1 = Entry::read(&chain[0].e).unwrap();
    at_1.s = 1;
    at_1.prev = [0x01; 32];
    assert_eq!(at_1.bytes(), Err(Malformed::Form));
    let mut member_at_0 = Entry::read(&chain[1].e).unwrap();
    member_at_0.s = 0;
    member_at_0.prev = ZERO;
    assert_eq!(member_at_0.bytes(), Err(Malformed::Form));

    let with_notice = Rotation { notice: Some((1, [0x0d; 32], 1)), ..switch(device_signer()) };
    assert_eq!(entry(5, [0x01; 32], Body::Rotation(with_notice)).bytes(), Err(Malformed::Form));
    let kind_3 = Rotation { kind: 3, ..switch(device_signer()) };
    assert_eq!(entry(5, [0x01; 32], Body::Rotation(kind_3)).bytes(), Err(Malformed::Range));
    let removal = Rotation { kind: REMOVAL, instances: vec![[0x0f; 32]], ..switch(device_signer()) };
    assert_eq!(entry(5, [0x01; 32], Body::Rotation(removal.clone())).bytes(), Err(Malformed::Form));
    let removal = Rotation { claim_secret_hash: Some(CLAIM_SECRET_HASH), ..removal };
    assert!(entry(5, [0x01; 32], Body::Rotation(removal.clone())).bytes().is_ok());
    let empty_removal = Rotation { instances: vec![], ..removal };
    assert!(entry(5, [0x01; 32], Body::Rotation(empty_removal)).bytes().is_ok(), "a plain staged rewrite's, backlog 0.188");
    let heal = Rotation { kind: SELF_HEAL, gap: Some((3, 2)), notice: Some((1, [0x0d; 32], 1)), ..switch(device_signer()) };
    assert_eq!(entry(5, [0x01; 32], Body::Rotation(heal.clone())).bytes(), Err(Malformed::Range));
    let heal = Rotation { gap: Some((2, 3)), notice: Some((1, [0x0d; 32], 7)), ..heal };
    assert_eq!(entry(5, [0x01; 32], Body::Rotation(heal)).bytes(), Err(Malformed::Range));
    let epoch = Rotation { m: 1 << 31, ..switch(device_signer()) };
    assert_eq!(entry(5, [0x01; 32], Body::Rotation(epoch)).bytes(), Err(Malformed::Range));

    let role_3 = Body::Role { signer: device_signer(), member: account_ref(ACCOUNT_E), role: 3 };
    assert_eq!(entry(4, [0x01; 32], role_3).bytes(), Err(Malformed::Range));
    let mut bad_ref = account_ref(ACCOUNT_E);
    bad_ref[0] = 3;
    assert_eq!(entry(4, [0x01; 32], Body::Role { signer: device_signer(), member: bad_ref, role: MEMBER }).bytes(), Err(Malformed::Form));
    assert_eq!(entry(2, [0x01; 32], Body::Format { signer: device_signer(), min: 0 }).bytes(), Err(Malformed::Range));
    let link_without_fetch = Member { member: device_ref(Uuid::from_u128(0xd)), role: MEMBER, c_p: None, ..carol_member() };
    assert_eq!(entry(1, [0x01; 32], Body::Member(link_without_fetch)).bytes(), Err(Malformed::Form));
    let account_with_fetch = Member { fetch: Some([0x0f; 32]), ..carol_member() };
    assert_eq!(entry(1, [0x01; 32], Body::Member(account_with_fetch)).bytes(), Err(Malformed::Form));
    let bad_key = Member { signing_key: vec![0; PUBLIC_KEY_LENGTH], ..carol_member() };
    assert_eq!(entry(1, [0x01; 32], Body::Member(bad_key)).bytes(), Err(Malformed::Form));
    let mut both = Entry::read(&chain[0].e).unwrap();
    if let Body::Genesis { omitted, .. } = &mut both.body {
        omitted.push(account_ref(ACCOUNT_E));
    }
    assert_eq!(both.bytes(), Err(Malformed::Form));
    let mut label = chain[4].e.clone();
    label[22] = b'R';
    assert_eq!(Entry::read(&label), malformed(Malformed::Form));
}

fn with_last_field(e: &[u8], field: &[u8]) -> Vec<u8> {
    let (head, ext) = e.split_at(e.len() - 4);
    [&head[..head.len() - 4], field, ext].concat()
}

fn bound(rotation: Rotation) -> Result<u32, Malformed> {
    match Entry::read(&entry(5, [0x01; 32], Body::Rotation(rotation)).bytes()?)?.body {
        Body::Rotation(rotation) => Ok(rotation.binds()),
        _ => Err(Malformed::Form),
    }
}

#[test]
fn every_kind_reads_with_the_4_byte_form_of_its_last_field() {
    let switch_e = chain()[5].e.clone();
    assert!(switch_e.ends_with(&[0; 8]));
    let four = with_last_field(&switch_e, &[0, 0, 0, 4, 0, 0, 0, 1]);
    assert!(Entry::read(&four).is_ok());
    assert_eq!(Entry::read(&with_last_field(&switch_e, &[0, 0, 0, 3, 0, 0, 1])), Err(Malformed::Form));
    assert_eq!(Entry::read(&with_last_field(&switch_e, &[0, 0, 0, 5, 0, 0, 0, 0, 1])), Err(Malformed::Form));

    let switch_3 = Rotation { n: 2, m: 3, head_n: HEAD_2, ..switch(device_signer()) };
    let removal = Rotation { kind: REMOVAL, live: 3, instances: vec![[0x0f; 32]], ..switch_3.clone() };
    let heal = Rotation { kind: SELF_HEAL, gap: Some((2, 2)), notice: Some((2, HEAD_2, 3)), ..switch_3.clone() };
    let repair = Rotation { kind: REPAIR, ..switch_3.clone() };
    for (rotation, expected) in [
        (switch_3.clone(), Ok(3)),
        (Rotation { claim_secret_hash: Some(CLAIM_SECRET_HASH), ..removal.clone() }, Ok(3)),
        (Rotation { s: Some(2), ..switch_3.clone() }, Ok(2)),
        (Rotation { s: Some(3), ..removal.clone() }, Ok(3)),
        (Rotation { s: Some(2), ..heal.clone() }, Ok(2)),
        (Rotation { s: Some(2), ..repair.clone() }, Ok(2)),
        (heal, Ok(3)),
        (repair, Ok(3)),
        (Rotation { s: Some(0), ..switch_3.clone() }, Ok(0)),
        (Rotation { s: Some(i32::MAX as u32), ..switch_3.clone() }, Err(Malformed::Range)),
        (Rotation { s: Some(1 << 31), ..switch_3.clone() }, Err(Malformed::Range)),
        (removal.clone(), Err(Malformed::Form)),
        (Rotation { claim_secret_hash: Some(CLAIM_SECRET_HASH), ..switch_3.clone() }, Err(Malformed::Form)),
        (Rotation { s: Some(3), claim_secret_hash: Some(CLAIM_SECRET_HASH), ..removal }, Err(Malformed::NotCanonical)),
    ] {
        assert_eq!(bound(rotation.clone()), expected, "{rotation:?}");
    }
}

/// The chain to s = 5, its switch to epoch 2 in the v1 form, then a switch to 3 binding the kept s
/// 2 at 6 and a removal of e to 4 binding 4 at 7, both in the 4-byte form, as after a first
/// manifest at epoch 2.
fn manifested() -> (Vec<Signed>, Roster) {
    let mut out = chain()[..6].to_vec();
    let mut roster = walked(&out).unwrap();
    let switch_3 = Rotation { n: 2, m: 3, head_n: HEAD_2, s: Some(2), ..switch(device_signer()) };
    let e = genesis_instance(&prev(&out[..1]), &account_ref(ACCOUNT_E));
    let removal_4 = Rotation { kind: REMOVAL, n: 3, m: 4, head_n: HEAD_2, live: 4, instances: vec![e], s: Some(4), ..switch(device_signer()) };
    for (rotation, k_m) in [(switch_3, [0x23; 32]), (removal_4, [0x24; 32])] {
        let signed = tagged(&roster, rotation, &device(), k_m);
        roster.append(&signed).unwrap();
        out.push(signed);
    }
    (out, roster)
}

#[test]
fn the_4_byte_form_matches_its_known_answers() {
    let (entries, roster) = manifested();
    assert_eq!(roster.head().map(|(s, _)| s), Some(7));
    let expected = vec![
        known_answer(375, "5cecc7c263d623251616de7600d42f8dd238ec33fb8ae1d7096345eb5b405a6a", "c487fe1c0251055148d038941c4d5a7203038e4e2f77ebf928a7b5c009862b93", "60bbf11edfaf423ab9a2cf287a827355225bea5e96b6bb576a7e1b65d873a03f"),
        known_answer(407, "4d876793abe16c7635b336026417a8eb22d0d428799f7642c0b87e83240cbedc", "50bf18453cfc4709244225d57498d4df379ec1dbebfe11f3d75e2ffce206556c", "5c3d95108fab6289e954a516ceac2a00d6b0c057e3feea2a4cd97659c9ee3bc7"),
    ];
    assert_eq!(entries[6..].iter().map(known).collect::<Vec<_>>(), expected);
    assert_eq!(hex(&entries[6].e[entries[6].e.len() - 12..]), "000000040000000200000000");
    assert_eq!(hex(&entries[6].t), "5d0a7796293978cd868e2ed11c17a1a938c4fa31202bec571a03ec865df0d510");
    assert_eq!(hex(&entries[7].t), "b078280a7f34ddf3c6bdef2ec5a9660a194c38f0145b7e874ba57751127ec37a");
}

fn secret_at(s: u32, epoch: u32) -> crate::v2_manifest::Manifest {
    crate::v2_manifest::Manifest { project: PROJECT_1, epoch, s, mepoch: 1, count: 0, root: crate::v2_manifest::empty(), ext: vec![] }
}

#[test]
fn a_manifest_is_checked_against_the_s_its_epochs_entry_binds() {
    use crate::v2_manifest::{check_secret, on_refusal, Checked, OnRefusal, Pin, Refused as ManifestRefused};
    let pin = Pin { epoch: 2, mepoch: 1, mac: [0x01; 32], ext: vec![] };
    let check_secret = |s: u32, e: u32, bound: Option<u32>| check_secret(Checked::Pin(pin.clone()), &secret_at(s, e), bound).map(|_| ());
    let (_, roster) = manifested();
    let binds = |e: u32| roster.rotation(e).map(|(_, rotation, _)| rotation.binds());
    assert_eq!((binds(1), binds(2), binds(3), binds(4)), (None, Some(2), Some(2), Some(4)));

    assert_eq!(check_secret(2, 2, binds(2)), Ok(()), "the first manifest's s, against the v1-form entry at its epoch");
    assert_eq!(check_secret(1, 2, binds(2)), Err(ManifestRefused::Secret), "a v1-form switch binds its m");
    assert_eq!(check_secret(2, 3, binds(3)), Ok(()), "a switch's commit keeps s, owing its rebuild");
    assert_eq!(check_secret(3, 3, binds(3)), Ok(()), "the rebuild after it");
    assert_eq!(check_secret(1, 3, binds(3)), Err(ManifestRefused::Secret));
    assert_eq!(check_secret(4, 4, binds(4)), Ok(()), "a removal rebuilds in its commit");
    assert_eq!(check_secret(2, 4, binds(4)), Err(ManifestRefused::Secret), "a removal's commit that keeps the old s");
    assert_eq!(check_secret(5, 4, binds(4)), Err(ManifestRefused::Malformed), "s above e");
    assert_eq!(check_secret(0, 1, binds(1)), Ok(()), "an epoch with no entry binds nothing");

    for (checked, s) in [(Checked::Same, 2), (Checked::Pin(pin.clone()), 2), (Checked::Same, 1), (Checked::Wait, 1), (Checked::Wait, 9)] {
        let expected = if s == 1 && checked != Checked::Wait { Err(ManifestRefused::Secret) } else { Ok(checked.clone()) };
        assert_eq!(crate::v2_manifest::check_secret(checked.clone(), &secret_at(s, 2), binds(2)), expected, "{checked:?} s {s}");
    }
    for pinned in [None, Some(pin.clone())] {
        assert_eq!(on_refusal(pinned.clone(), None, ManifestRefused::Secret), OnRefusal::Rebuild);
        assert_eq!(on_refusal(pinned.clone(), Some(pin.clone()), ManifestRefused::Secret), OnRefusal::UpdateAppAndServerFault, "a floor writes nothing");
    }
}

#[test]
fn a_projects_v1_form_entries_still_verify_after_its_first_manifest() {
    let (entries, _) = manifested();
    let roster = walked(&entries).unwrap();
    assert_eq!(roster.anchored_in(|m| [(2, EPOCH_2_KEY), (3, [0x23; 32]), (4, [0x24; 32])].into_iter().find(|(epoch, _)| *epoch == m).map(|(_, key)| key), 4), Ok(()));
    let v1_after = tagged(&roster, Rotation { n: 4, m: 5, head_n: HEAD_2, live: 4, ..switch(device_signer()) }, &device(), [0x25; 32]);
    let mut after = roster;
    assert_eq!(after.append(&v1_after).map(|_| ()), Ok(()), "the form is the server's check, never the device's");
    assert_eq!(after.rotation(5).map(|(_, rotation, _)| rotation.binds()), Some(5));
}

/// The chain to s = 5, its switch to epoch 2 binding 2 as a first manifest's s, then by c's first
/// device a self-heal from 2 to 3 binding the anchor's s 2 and one from 3 to 4 binding `second`.
fn healed_twice(second: u32) -> Roster {
    let mut roster = walked(&chain()[..6]).unwrap();
    let heal_3 = Rotation { kind: SELF_HEAL, n: 2, m: 3, head_n: HEAD_2, gap: Some((2, 2)), notice: Some((2, HEAD_2, 3)), s: Some(2), ..switch(device_signer()) };
    let heal_4 = Rotation { n: 3, m: 4, gap: Some((3, 3)), notice: Some((3, HEAD_2, 3)), s: Some(second), ..heal_3.clone() };
    for (rotation, k_m) in [(heal_3, [0x23; 32]), (heal_4, [0x24; 32])] {
        let signed = tagged(&roster, rotation, &device(), k_m);
        roster.append(&signed).unwrap();
    }
    roster
}

#[test]
fn an_anchor_holds_across_two_self_heals_until_an_entry_above_it_binds_another_s() {
    use crate::v2_manifest::{check_anchor, check_manifest, check_secret, empty, Checked, Manifest, Pin, Refused as ManifestRefused};
    let anchor = Manifest { project: PROJECT_1, epoch: 2, s: 2, mepoch: 3, count: 0, root: empty(), ext: vec![] };
    let mac = anchor.mac(&EPOCH_2_KEY);
    let pin = Pin { epoch: 2, mepoch: 3, mac, ext: vec![] };
    let roster = healed_twice(2);
    let open = roster.anchors(2, 2);
    assert!(open, "the entry at 3 a self-heal, 3 and 4 binding the anchor's s");
    let check = |pinned: Option<Pin>, key: Option<&[u8; 32]>, manifest: &Manifest, mac: &[u8; 32], open: bool| check_anchor(pinned, None, PROJECT_1, 4, Some(0), key, manifest, mac, open);

    assert_eq!(check_manifest(Some(pin.clone()), None, PROJECT_1, 4, &[0x24; 32], &anchor, &mac), Err(ManifestRefused::Epoch), "below the current epoch");
    assert_eq!(check(Some(pin.clone()), Some(&EPOCH_2_KEY), &anchor, &mac, open), Ok(Checked::Same), "accepted at 4 under the key of 2");
    assert_eq!(check(None, Some(&EPOCH_2_KEY), &anchor, &mac, open), Ok(Checked::Pin(pin.clone())));
    assert_eq!(check(Some(pin.clone()), None, &anchor, &mac, open), Ok(Checked::Window), "without the key of 2: waiting, neither accepted nor refused");
    assert_eq!(check(Some(pin.clone()), Some(&[0x24; 32]), &anchor, &mac, open), Err(ManifestRefused::Mac), "its mac under the current key");
    assert_eq!(check(Some(Pin { mepoch: 4, ..pin.clone() }), Some(&EPOCH_2_KEY), &anchor, &mac, open), Err(ManifestRefused::Rollback));
    let fork = Manifest { count: 1, ..anchor.clone() };
    assert_eq!(check(Some(pin.clone()), Some(&EPOCH_2_KEY), &fork, &fork.mac(&EPOCH_2_KEY), open), Err(ManifestRefused::Fork));
    let other = Manifest { project: Uuid::from_u128(2), ..anchor.clone() };
    assert_eq!(check(Some(pin.clone()), Some(&EPOCH_2_KEY), &other, &other.mac(&EPOCH_2_KEY), open), Err(ManifestRefused::Project));
    let at_4 = Manifest { epoch: 4, ..anchor.clone() };
    assert_eq!(check(Some(pin.clone()), Some(&[0x24; 32]), &at_4, &at_4.mac(&[0x24; 32]), open), Err(ManifestRefused::Epoch), "the current epoch is check_manifest's");

    let raised = healed_twice(3);
    assert!(!raised.anchors(2, 2), "the entry at 4 binds 3: a rebuild at 3 came between");
    assert_eq!(check(Some(pin.clone()), Some(&EPOCH_2_KEY), &anchor, &mac, raised.anchors(2, 2)), Err(ManifestRefused::Epoch), "served again, refused as any other");
    assert_eq!(check(Some(pin.clone()), None, &anchor, &mac, raised.anchors(2, 2)), Err(ManifestRefused::Epoch));
    assert!(!roster.anchors(2, 1), "an anchor whose s the entries above do not bind");
    let (_, switched) = manifested();
    assert!(!switched.anchors(2, 2) && !switched.anchors(3, 2), "the removal at 4 binds its m");
    assert!(!roster.anchors(4, 2) && !roster.anchors(u32::MAX, 2), "no entry above");
    assert!(!roster.anchors(3, 2), "the self-heal at 4 moved from inside the window, not from an anchor at 3");
    let mut bridged = walked(&chain()[..6]).unwrap();
    let bridge_heal = Rotation { kind: SELF_HEAL, n: 2, m: 3, head_n: HEAD_2, gap: Some((2, 2)), notice: Some((2, HEAD_2, 3)), s: Some(3), ..switch(device_signer()) };
    bridged.append(&tagged(&bridged, bridge_heal, &device(), [0x23; 32])).unwrap();
    assert!(!bridged.anchors(2, 3) && !bridged.anchors(2, 2), "a bridge's self-heal binds its own m and closes the window");

    let rebuilt = Pin { epoch: 4, mepoch: 4, mac: [0x44; 32], ext: vec![] };
    assert_eq!(check(Some(rebuilt.clone()), None, &anchor, &mac, open), Err(ManifestRefused::Rollback), "a pinned rebuild, no rotation entry, still bounds the anchor without its key");
    assert_eq!(check_anchor(None, Some(rebuilt.clone()), PROJECT_1, 4, Some(0), None, &anchor, &mac, open), Err(ManifestRefused::Rollback), "and so does a floor");
    assert_eq!(check(Some(Pin { mepoch: 4, ..pin.clone() }), None, &anchor, &mac, open), Err(ManifestRefused::Rollback));
    assert_eq!(check(Some(Pin { mac: [0x44; 32], ..pin.clone() }), None, &anchor, &mac, open), Err(ManifestRefused::Fork), "another mac at the pinned pair");
    assert_eq!(check(Some(Pin { mepoch: 2, ..pin.clone() }), None, &anchor, &mac, open), Ok(Checked::Window));

    assert_eq!(check_secret(Checked::Window, &secret_at(3, 2), Some(2)), Err(ManifestRefused::Malformed), "s above e, whatever the key");
    for checked in [Checked::Window, Checked::Wait] {
        assert_eq!(check_secret(checked.clone(), &secret_at(1, 2), roster.rotation(2).map(|(_, rotation, _)| rotation.binds())), Ok(checked), "unchecked without the key");
    }
    assert_eq!(check_secret(Checked::Same, &secret_at(1, 2), roster.rotation(2).map(|(_, rotation, _)| rotation.binds())), Err(ManifestRefused::Secret));
}

#[test]
fn an_anchor_holds_under_a_switch_or_a_repair_above_it_and_never_under_a_removal() {
    use crate::v2_manifest::{check_anchor, empty, Checked, Manifest, Pin};
    let anchor = Manifest { project: PROJECT_1, epoch: 2, s: 2, mepoch: 3, count: 0, root: empty(), ext: vec![] };
    let mac = anchor.mac(&EPOCH_2_KEY);
    let (entries, _) = manifested();
    assert!(walked(&entries[..7]).unwrap().anchors(2, 2), "the switch at 6 binding the kept s 2");

    let base = walked(&chain()[..6]).unwrap();
    let switch_3 = Rotation { n: 2, m: 3, head_n: HEAD_2, s: Some(2), ..switch(device_signer()) };
    for kind in [SWITCH, REPAIR] {
        let roster = appended(&base, Rotation { kind, ..switch_3.clone() }, [0x23; 32]).unwrap();
        assert!(roster.anchors(2, 2), "kind {kind}");
        assert_eq!(check_anchor(None, None, PROJECT_1, 3, Some(0), Some(&EPOCH_2_KEY), &anchor, &mac, roster.anchors(2, 2)), Ok(Checked::Pin(Pin { epoch: 2, mepoch: 3, mac, ext: vec![] })));
        assert_eq!(check_anchor(None, None, PROJECT_1, 3, Some(0), None, &anchor, &mac, roster.anchors(2, 2)), Ok(Checked::Window));
        let held = appended(&roster, Rotation { n: 3, m: 4, ..switch_3.clone() }, [0x24; 32]).unwrap();
        assert!(held.anchors(2, 2), "a second key change binding the anchor's s");
        let rebuilt = appended(&roster, Rotation { n: 3, m: 4, s: Some(3), ..switch_3.clone() }, [0x24; 32]).unwrap();
        assert!(!rebuilt.anchors(2, 2) && rebuilt.anchors(3, 3), "a rebuild at 3 came between, the switch at 4 leaving it the anchor");
    }
    let erin = genesis_instance(&prev(&chain()[..1]), &account_ref(ACCOUNT_E));
    let removed = appended(&base, Rotation { kind: REMOVAL, live: 3, instances: vec![erin], s: Some(3), ..switch_3.clone() }, [0x23; 32]).unwrap();
    assert!(!removed.anchors(2, 2) && !removed.anchors(2, 3), "a removal rebuilds in its commit");
    assert_eq!(check_anchor(None, None, PROJECT_1, 3, Some(0), Some(&EPOCH_2_KEY), &anchor, &mac, removed.anchors(2, 2)), Err(crate::v2_manifest::Refused::Epoch));
}

fn uncounted(s: u64, rotation: Rotation) -> Signed {
    Signed { e: entry(s, [0x5a; 32], Body::Rotation(rotation)).bytes().unwrap(), sig: vec![], t: vec![] }
}

#[test]
fn below_the_f2b_floor_an_anchor_holds_under_an_uncounted_switch_or_repair_and_never_under_a_removal() {
    use crate::v2_manifest::{check_anchor, empty, on_refusal, Checked, Manifest, OnRefusal, Pin, Refused as ManifestRefused};
    let anchor = Manifest { project: PROJECT_1, epoch: 2, s: 2, mepoch: 3, count: 0, root: empty(), ext: vec![] };
    let mac = anchor.mac(&EPOCH_2_KEY);
    let pin = Pin { epoch: 2, mepoch: 3, mac, ext: vec![] };
    let anchors = |served: &[Signed]| Roster::anchors_uncounted(PROJECT_1, served, 2, 2);
    let switch_3 = Rotation { n: 2, m: 3, head_n: HEAD_2, s: Some(2), ..switch(device_signer()) };
    for kind in [SWITCH, REPAIR] {
        let served = [uncounted(6, Rotation { kind, ..switch_3.clone() })];
        assert!(anchors(&served), "kind {kind}, unsigned and unchained: no entry is counted below the floor");
        assert_eq!(check_anchor(None, None, PROJECT_1, 3, Some(0), Some(&EPOCH_2_KEY), &anchor, &mac, anchors(&served)), Ok(Checked::Pin(pin.clone())));
        assert_eq!(check_anchor(Some(pin.clone()), None, PROJECT_1, 3, Some(0), None, &anchor, &mac, anchors(&served)), Ok(Checked::Window));
    }
    let heal_3 = Rotation { kind: SELF_HEAL, gap: Some((2, 2)), notice: Some((2, HEAD_2, 3)), ..switch_3.clone() };
    assert!(anchors(&[uncounted(6, heal_3)]), "a self-heal is no removal");

    let erin = [0x0e; 32];
    let removal_3 = Rotation { kind: REMOVAL, live: 3, instances: vec![erin], s: Some(3), ..switch_3.clone() };
    let removed = [uncounted(6, removal_3.clone())];
    assert!(!anchors(&removed));
    assert!(!Roster::anchors_uncounted(PROJECT_1, &removed, 2, 3), "by its kind byte, though it binds that s");
    assert_eq!(check_anchor(Some(pin.clone()), None, PROJECT_1, 3, Some(0), Some(&EPOCH_2_KEY), &anchor, &mac, anchors(&removed)), Err(ManifestRefused::Epoch));
    assert_eq!(check_anchor(Some(pin.clone()), None, PROJECT_1, 3, Some(0), None, &anchor, &mac, anchors(&removed)), Err(ManifestRefused::Epoch), "without the key of 2 too");
    assert_eq!(on_refusal(Some(pin.clone()), None, ManifestRefused::Epoch), OnRefusal::ServerFault, "as a withheld manifest");
    let v1_removal = Rotation { s: None, claim_secret_hash: Some(CLAIM_SECRET_HASH), ..removal_3.clone() };
    assert!(!anchors(&[uncounted(6, v1_removal)]));

    let switch_4 = Rotation { n: 3, m: 4, ..switch_3.clone() };
    assert!(anchors(&[uncounted(6, switch_3.clone()), uncounted(7, switch_4.clone())]), "a second key change binding the anchor's s");
    assert!(!anchors(&[uncounted(6, switch_3.clone()), uncounted(7, Rotation { s: Some(3), ..switch_4.clone() })]), "a rebuild at 3 came between");
    assert!(!anchors(&[uncounted(6, removal_3.clone()), uncounted(7, switch_4.clone())]));
    let removal_4 = Rotation { n: 3, m: 4, live: 4, s: Some(4), ..removal_3.clone() };
    assert!(!anchors(&[uncounted(6, switch_3.clone()), uncounted(7, removal_4)]), "a removal above binds its m");
    assert!(!anchors(&[uncounted(6, Rotation { s: None, ..switch_3.clone() })]), "a v1-form switch binds its own m");
    assert!(!anchors(&[uncounted(7, switch_4.clone())]) && !anchors(&[]), "no entry served at e_M + 1");
    assert!(anchors(&[uncounted(4, Rotation { n: 1, m: 2, s: None, ..switch_3.clone() }), uncounted(6, switch_3.clone())]), "an entry at or below e_M bears on nothing");

    let other = Entry { project: Uuid::from_u128(2), ..entry(6, [0x5a; 32], Body::Rotation(switch_3.clone())) };
    assert!(!anchors(&[Signed { e: other.bytes().unwrap(), sig: vec![], t: vec![] }]), "another project's entry");
    assert!(!anchors(&[uncounted(6, switch_3.clone()), Signed { e: vec![0; 8], sig: vec![], t: vec![] }]), "an entry that does not read");
}

#[test]
fn below_the_f2b_floor_an_anchor_below_the_heads_live_is_refused_as_a_withheld_removal_manifest() {
    use crate::v2_manifest::{check_anchor, empty, on_refusal, Checked, Manifest, OnRefusal, Pin, Refused as ManifestRefused};
    let anchor = Manifest { project: PROJECT_1, epoch: 2, s: 2, mepoch: 3, count: 0, root: empty(), ext: vec![] };
    let mac = anchor.mac(&EPOCH_2_KEY);
    let pin = Pin { epoch: 2, mepoch: 3, mac, ext: vec![] };
    let switch_3 = Rotation { n: 2, m: 3, head_n: HEAD_2, s: Some(2), ..switch(device_signer()) };
    let open = Roster::anchors_uncounted(PROJECT_1, &[uncounted(6, switch_3.clone())], 2, 2);
    assert!(open, "the withheld removal from 2 to 3 served as a switch");

    for key in [Some(&EPOCH_2_KEY), None] {
        assert_eq!(check_anchor(Some(pin.clone()), None, PROJECT_1, 3, Some(3), key, &anchor, &mac, open), Err(ManifestRefused::Epoch), "below the live 3 the removal's head raised, key {}", key.is_some());
        assert_eq!(check_anchor(None, None, PROJECT_1, 3, Some(3), key, &anchor, &mac, open), Err(ManifestRefused::Epoch), "with no pin either");
        assert_eq!(check_anchor(Some(pin.clone()), None, PROJECT_1, 3, None, key, &anchor, &mac, open), Err(ManifestRefused::Epoch), "no keyring: the bound is the current epoch 3");
    }
    assert_eq!(on_refusal(Some(pin.clone()), None, ManifestRefused::Epoch), OnRefusal::ServerFault, "as a withheld manifest");

    for live in [0, 2] {
        assert_eq!(check_anchor(None, None, PROJECT_1, 3, Some(live), Some(&EPOCH_2_KEY), &anchor, &mac, open), Ok(Checked::Pin(pin.clone())), "at or above live {live}");
        assert_eq!(check_anchor(Some(pin.clone()), None, PROJECT_1, 3, Some(live), None, &anchor, &mac, open), Ok(Checked::Window));
    }

    let key_3 = [0x23; 32];
    let removals = Manifest { epoch: 3, s: 3, ..anchor.clone() };
    let removals_mac = removals.mac(&key_3);
    let switch_4 = Rotation { n: 3, m: 4, s: Some(3), ..switch_3.clone() };
    assert!(Roster::anchors_uncounted(PROJECT_1, &[uncounted(7, switch_4)], 3, 3));
    assert_eq!(
        check_anchor(None, None, PROJECT_1, 4, Some(3), Some(&key_3), &removals, &removals_mac, true),
        Ok(Checked::Pin(Pin { epoch: 3, mepoch: 3, mac: removals_mac, ext: vec![] })),
        "the removal's own manifest at its live 3 still holds under the switch above it"
    );
}

const HEAD_3: [u8; 32] = [0x3b; 32];

/// c and e, e's switch from 1 to 2 binding 2, a first manifest's s, then c's switch from 2 to 3
/// binding 2, its box to e one that does not open.
fn switched_by_c() -> Roster {
    let mut roster = c_and_e();
    let mut boxes = vec![(c_box_key(), BOX_HASH), (e_box_key(), BOX_HASH)];
    boxes.sort();
    let by_e_at_2 = Rotation { boxes: boxes.clone(), s: Some(2), ..switch(device_signer()) };
    roster.append(&by_e(&roster, by_e_at_2, EPOCH_2_KEY)).unwrap();
    let by_c_at_3 = Rotation { n: 2, m: 3, head_n: HEAD_2, head_m: HEAD_3, boxes, s: Some(2), ..switch(device_signer()) };
    roster.append(&tagged(&roster, by_c_at_3, &device(), [0x23; 32])).unwrap();
    roster
}

fn heal_by_e(roster: &Roster, notice: (u32, [u8; 32], u8), s: u32) -> Result<Roster, Refused> {
    let heal = Rotation { kind: SELF_HEAL, n: 3, m: 4, head_n: HEAD_3, gap: Some((3, 3)), notice: Some(notice), s: Some(s), ..switch(device_signer()) };
    let mut out = roster.clone();
    out.append(&by_e(roster, heal, [0x24; 32]))?;
    Ok(out)
}

#[test]
fn a_self_heal_naming_the_signer_of_the_anchors_key_change_writes_the_provisional_set_at_once() {
    let roster = switched_by_c();
    let names_c = |reason: u8| (3, HEAD_3, reason);
    for reason in [3, 4] {
        assert_eq!(roster.heal_commit(names_c(reason), 3, false, false), HealCommit::Provisional, "c's rebuild at 3 is the anchor, reason {reason}");
    }
    for reason in [1, 2, 5, 6] {
        assert_eq!(roster.heal_commit(names_c(reason), 3, false, false), HealCommit::Window, "reason {reason} names the server or a V_e");
    }
    assert_eq!(roster.heal_commit((3, [0x66; 32], 3), 3, false, false), HealCommit::Window, "another head hash names no entry at 3");
    assert_eq!(roster.heal_commit((4, HEAD_3, 3), 3, false, false), HealCommit::Window, "no entry at the notice's epoch");
    assert_eq!(roster.heal_commit(names_c(3), 2, false, false), HealCommit::Window, "before c's rebuild the anchor is e's at 2: another signer waits T");
    assert_eq!(roster.heal_commit(names_c(3), 1, false, false), HealCommit::Window, "no counted entry at the anchor's epoch");
    assert_eq!(roster.heal_commit(names_c(3), 2, false, true), HealCommit::Provisional, "after T");
    assert_eq!(roster.heal_commit(names_c(1), 3, false, true), HealCommit::Provisional, "after T, whatever it names");
    for (notice, anchor) in [(names_c(3), 3), (names_c(3), 2), (names_c(1), 3)] {
        assert_eq!(roster.heal_commit(notice, anchor, true, false), HealCommit::Rebuild, "a bridge rebuilds in its commit");
    }

    assert_eq!(HealCommit::Provisional.s(4, 3), 4);
    assert_eq!(HealCommit::Rebuild.s(4, 2), 4);
    assert_eq!(HealCommit::Window.s(4, 3), 3);
    let healed = heal_by_e(&roster, names_c(3), HealCommit::Provisional.s(4, 3)).unwrap();
    assert!(!healed.anchors(3, 3) && !healed.anchors(2, 2), "its provisional set closes the window in its commit");
    let waiting = heal_by_e(&roster, names_c(1), HealCommit::Window.s(4, 3)).unwrap();
    assert!(waiting.anchors(3, 3), "c's rebuild at 3 stays the anchor, waiting T");
}

#[test]
fn inside_a_window_a_bridges_key_change_with_bad_boxes_is_answered_by_the_provisional_set_at_once() {
    let mut roster = switched_by_c();
    assert!(roster.anchors(2, 2), "c's switch at 3 opened the window over e's manifest at 2");
    let by_c_at_4 = Rotation { n: 3, m: 4, head_n: HEAD_3, head_m: [0x4b; 32], s: Some(4), ..switch(device_signer()) };
    roster.append(&tagged(&roster, by_c_at_4, &device(), [0x24; 32])).unwrap();
    assert!(!roster.anchors(2, 2), "c, a bridge, rebuilt in its commit at 4");
    assert_eq!(roster.heal_commit((4, [0x4b; 32], 3), 4, false, false), HealCommit::Provisional);
    assert_eq!(roster.heal_commit((4, [0x4b; 32], 4), 4, false, false), HealCommit::Provisional);
    assert_eq!(roster.heal_commit((3, HEAD_3, 3), 4, false, false), HealCommit::Provisional, "c signed the entry at 3 too");
    assert_eq!(roster.heal_commit((4, [0x4b; 32], 3), 2, false, false), HealCommit::Window, "e's anchor at 2, another signer");
}

#[test]
fn a_notice_naming_another_device_of_the_anchor_signers_account_writes_the_set_at_once() {
    let mut roster = c_and_e();
    let (cert, cert_sig) = cert_of(&second_device(), &pik());
    roster.append(&signed(&next(&roster, Body::Device { cert, cert_sig }), &second_device(), vec![])).unwrap();
    let mut boxes = vec![(c_box_key(), BOX_HASH), (e_box_key(), BOX_HASH)];
    boxes.sort();
    let by_d1_at_2 = Rotation { boxes: boxes.clone(), s: Some(2), ..switch(device_signer()) };
    roster.append(&tagged(&roster, by_d1_at_2, &device(), EPOCH_2_KEY)).unwrap();
    let by_d2_at_3 = Rotation { signer: signer(&public(&second_device())), n: 2, m: 3, head_n: HEAD_2, head_m: HEAD_3, boxes, s: Some(2), ..switch(device_signer()) };
    roster.append(&tagged(&roster, by_d2_at_3, &second_device(), [0x23; 32])).unwrap();
    assert_eq!(roster.heal_commit((2, HEAD_2, 3), 3, false, false), HealCommit::Provisional, "c's first device's entry at 2, the anchor at 3 c's second device's: one member");
    assert_eq!(roster.heal_commit((3, HEAD_3, 4), 2, false, false), HealCommit::Provisional);
}

#[test]
fn chains_refused_by_the_walk() {
    let chain = chain();
    let mut roster = walked(&chain[..2]).unwrap();
    assert_eq!(roster.append(&chain[3]), Err(Refused::Sequence));
    let rotation_at_3 = signed(&entry(3, roster_hash(&chain[1].e, &chain[1].sig, &chain[1].t), Body::Rotation(switch(device_signer()))), &device(), vec![0; 32]);
    assert_eq!(roster.append(&rotation_at_3), Err(Refused::Sequence));
    roster.append(&chain[2]).unwrap();
    let second_at_2 = signed(&entry(2, roster_hash(&chain[1].e, &chain[1].sig, &chain[1].t), Body::Format { signer: device_signer(), min: 3 }), &device(), vec![]);
    assert_eq!(roster.append(&second_at_2), Err(Refused::Sequence));
    let wrong_prev = signed(&entry(3, [0x01; 32], Body::Format { signer: device_signer(), min: 3 }), &device(), vec![]);
    assert_eq!(roster.append(&wrong_prev), Err(Refused::Prev));

    let mut by_other = chain[3].clone();
    by_other.sig = device().sign_for_vectors(ROSTER_CONTEXT, &by_other.e, RND).unwrap().to_bytes();
    assert_eq!(roster.append(&by_other), Err(Refused::Signature));
    let mut under_identity = chain[3].clone();
    under_identity.sig = second_device().sign_for_vectors(IDENTITY_CONTEXT, &under_identity.e, RND).unwrap().to_bytes();
    assert_eq!(roster.append(&under_identity), Err(Refused::Signature));
    let mut with_trailer = chain[3].clone();
    with_trailer.t = vec![0; 32];
    assert_eq!(roster.append(&with_trailer), Err(Refused::Trailer));

    let stranger = SigningKey::from_seed(&[0x17; 32]);
    let (x25519, kem) = box_key(&BOX_MASTER_KEY, PROJECT_1, 1);
    let joiner = Member { member: account_ref(ACCOUNT_F), signing_key: public(&stranger), role: MEMBER, index: 1, x25519, kem, fetch: None, c_p: None, sealed: Some(SEALED), vouch: vec![], join_epoch: None };
    let no_proof = signed(&next(&roster, Body::Member(joiner.clone())), &stranger, vec![]);
    assert_eq!(roster.append(&no_proof), Err(Refused::Proof));
    let link_join = by_link(&roster, joiner, &stranger);
    let mut joined = walked(&chain[..3]).unwrap();
    assert!(joined.append(&link_join).is_ok());

    let other_key = Member { signing_key: public(&new_pik()), ..carol_member() };
    let rekeyed = signed(&next(&roster, Body::Member(other_key)), &new_pik(), vec![]);
    assert_eq!(roster.append(&rekeyed), Err(Refused::Binding));
    let promoted = Member { role: ADMIN, member: account_ref(ACCOUNT_E), signing_key: public(&stranger), ..carol_member() };
    let promoted = signed(&next(&roster, Body::Member(Member { c_p: None, ..promoted })), &stranger, vec![]);
    assert_eq!(roster.append(&promoted), Err(Refused::Role));
    let late_c_p = Member { c_p: Some(c_p(1)), ..carol_member() };
    let late_c_p = signed(&next(&roster, Body::Member(late_c_p)), &pik(), vec![]);
    assert_eq!(roster.append(&late_c_p), Err(Refused::Authority));

    let roster = walked(&chain[..4]).unwrap();
    let by_member = walked(&[genesis_with(vec![(account_ref(ACCOUNT_C), MEMBER), (account_ref(ACCOUNT_E), ADMIN)])]).unwrap();
    let format = signed(&next(&by_member, Body::Format { signer: device_signer(), min: 2 }), &device(), vec![]);
    let mut by_member = by_member;
    assert_eq!(by_member.append(&format), Err(Refused::Role));
    let no_admin = walked(&[genesis_with(vec![(account_ref(ACCOUNT_C), MEMBER)])]).unwrap();
    let format = signed(&next(&no_admin, Body::Format { signer: device_signer(), min: 2 }), &device(), vec![]);
    let mut no_admin = no_admin;
    assert!(no_admin.append(&format).is_ok());
    let mut roster = roster;
    for min in [1, 2, 4] {
        let format = signed(&next(&roster, Body::Format { signer: device_signer(), min }), &device(), vec![]);
        assert_eq!(roster.append(&format), Err(Refused::Format), "{min}");
    }
    let format = signed(&next(&roster, Body::Format { signer: device_signer(), min: 3 }), &device(), vec![]);
    assert!(roster.append(&format).is_ok());

    let mut roster = walked(&chain[..3]).unwrap();
    let by_member = signed(&next(&roster, Body::Role { signer: signer(&public(&stranger)), member: account_ref(ACCOUNT_E), role: ADMIN }), &stranger, vec![]);
    assert_eq!(roster.append(&by_member), Err(Refused::Signer));
    let demote_absent = signed(&next(&roster, Body::Role { signer: device_signer(), member: account_ref(ACCOUNT_F), role: ADMIN }), &device(), vec![]);
    assert_eq!(roster.append(&demote_absent), Err(Refused::Binding));
}

/// Backlog 0.99 (a), SPEC 15.8.4: a genesis-named member's first entry binds `c_P`, which her
/// revocation is then checked against; a first entry with none leaves it unbound for good.
#[test]
fn a_genesis_named_members_first_entry_binds_c_p_and_no_later_entry_does() {
    assert!(walked(&chain()).is_ok());
    let erin = SigningKey::from_seed(&[0x1e; 32]);
    let unbound = Member { member: account_ref(ACCOUNT_E), signing_key: public(&erin), role: MEMBER, c_p: None, ..carol_at(2, &erin, MEMBER) };
    let mut roster = walked(&chain()[..2]).unwrap();
    let first = signed(&next(&roster, Body::Member(unbound.clone())), &erin, vec![]);
    assert!(roster.append(&first).is_ok());
    let late = signed(&next(&roster, Body::Member(Member { c_p: Some(c_p(0)), ..unbound })), &erin, vec![]);
    assert_eq!(roster.append(&late), Err(Refused::Authority));
}

#[test]
fn a_revocation_replaces_the_key_and_its_certificates() {
    let chain = chain();
    let roster = walked(&chain).unwrap();
    assert!(roster.signer_at(5, &device_signer()).is_some());
    assert!(roster.signer_at(6, &device_signer()).is_none());
    assert!(roster.revoked(&device_signer()));
    assert!(!roster.revoked(&signer(&public(&new_pik()))));
    assert_eq!((roster.min_at(1), roster.min_at(2), roster.min_at(6)), (1, 1, 1));
    let before = walked(&chain[..6]).unwrap();
    assert_eq!((before.min_at(1), before.min_at(2), before.min_at(5)), (1, 2, 2));

    let mut roster = roster;
    let old_device = signed(&next(&roster, Body::Rotation(Rotation { m: 3, n: 2, ..switch(device_signer()) })), &device(), vec![0; 32]);
    assert_eq!(roster.append(&old_device), Err(Refused::Signer));
    let third = SigningKey::from_seed(&device_key_seed(&[0x19; 32], PROJECT_1));
    let (cert, cert_sig) = cert_of(&third, &pik());
    let by_old_key = signed(&next(&roster, Body::Device { cert, cert_sig }), &third, vec![]);
    assert_eq!(roster.append(&by_old_key), Err(Refused::Binding));
    let (cert, cert_sig) = cert_of(&third, &new_pik());
    let by_new_key = signed(&next(&roster, Body::Device { cert, cert_sig }), &third, vec![]);
    assert!(roster.append(&by_new_key).is_ok());

    let mut before = walked(&chain[..6]).unwrap();
    let mut wrong_generation = chain[6].clone();
    wrong_generation.t = revoke_trailer(&wrong_generation.e, 1);
    assert_eq!(before.append(&wrong_generation), Err(Refused::Authority));
    let mut no_trailer = chain[6].clone();
    no_trailer.t = vec![];
    assert_eq!(before.append(&no_trailer), Err(Refused::Trailer));
    let mut by_replaced = chain[6].clone();
    by_replaced.sig = pik().sign_for_vectors(ROSTER_CONTEXT, &by_replaced.e, RND).unwrap().to_bytes();
    assert_eq!(before.append(&by_replaced), Err(Refused::Signature));
    assert!(before.append(&chain[6]).is_ok());
}

#[test]
fn the_confirmation_tag_binds_the_key_and_the_entry() {
    let chain = chain();
    let rotation = &chain[5];
    assert!(confirms(&EPOCH_2_KEY, rotation));
    assert!(!confirms(&[0x08; 32], rotation));
    let mut flipped = rotation.clone();
    flipped.t[0] ^= 1;
    assert!(!confirms(&EPOCH_2_KEY, &flipped));
    let link_join = signed(&entry(1, prev(&chain[..1]), Body::Member(Member { join_epoch: Some(1), ..carol_member() })), &pik(), vec![]);
    let tag = join_tag(&[0x08; 32], &link_join.e, &link_join.sig);
    let got = (link_join.e.len(), sha256(&link_join.e), sha256(&link_join.sig), hex(&tag), hex(&roster_hash(&link_join.e, &link_join.sig, &tag)));
    assert_eq!(got, (3434, "d35446a96f034553300ca9585ed9ac600b1b45e78ce9d7bce34a493a5b542701".to_string(), "8ffd5b07148b89d4267a0e660e34a691c51820b320085144151831af15aaf965".to_string(), "fb342a6f995856dcfd6b068f0fbf315cf402114d773a87c28f6a77915003311c".to_string(), "c6634fc0fde8fe1e7e1174f8a9505d3bdebfa12e9de4bbe706c54e3438e61bda".to_string()));
}

fn flipped(bytes: &[u8], at: usize, bit: u8) -> Vec<u8> {
    let mut bytes = bytes.to_vec();
    let at = at % bytes.len();
    bytes[at] ^= 1 << (bit % 8);
    bytes
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn an_entry_with_any_one_bit_flipped_is_refused(which in 0..7usize, at in any::<usize>(), bit in any::<u8>(), part in 0..3u8) {
        let chain = chain();
        let mut roster = walked(&chain[..which]).unwrap();
        let mut entry = chain[which].clone();
        match part {
            0 => entry.e = flipped(&entry.e, at, bit),
            1 => entry.sig = flipped(&entry.sig, at, bit),
            _ if !entry.t.is_empty() => entry.t = flipped(&entry.t, at, bit),
            _ => entry.t = vec![bit],
        }
        let rotation_tag = which == 5 && part == 2;
        if rotation_tag {
            prop_assert!(!confirms(&EPOCH_2_KEY, &entry));
        } else {
            prop_assert!(roster.append(&entry).is_err());
        }
    }
}

pub(crate) fn vouch_for(member: MemberRef, role: u8, at: &Roster, by: &SigningKey) -> Vec<u8> {
    let (head_s, head_hash) = at.head().unwrap();
    let mut vouch = Vouch {
        signer: signer(&public(by)),
        project: PROJECT_1,
        member,
        invitee_identity_key: public(&SigningKey::from_seed(&[0x16; 32])),
        role,
        head_s,
        head_hash,
        signature: vec![],
    };
    vouch.signature = by.sign_for_vectors(ROSTER_CONTEXT, &vouch_message(&vouch).unwrap(), RND).unwrap().to_bytes();
    vouch_bytes(&vouch).unwrap()
}

/// f under box key `index`, a new key for each of its instances (SPEC §15.10.4 "A box key is
/// registered once").
pub(crate) fn joiner_at(index: u32, role: u8, vouch: Vec<u8>) -> Member {
    let (x25519, kem) = box_key(&BOX_MASTER_KEY, PROJECT_1, index);
    Member { index, x25519, kem, ..joiner(role, vouch) }
}

pub(crate) fn joiner(role: u8, vouch: Vec<u8>) -> Member {
    let (x25519, kem) = box_key(&BOX_MASTER_KEY, PROJECT_1, 1);
    let key = SigningKey::from_seed(&[0x17; 32]);
    Member { member: account_ref(ACCOUNT_F), signing_key: public(&key), role, index: 1, x25519, kem, fetch: None, c_p: None, sealed: Some(SEALED), vouch, join_epoch: None }
}

#[test]
fn a_vouch_counts_only_from_a_member_at_a_head_of_the_chain() {
    let key = SigningKey::from_seed(&[0x17; 32]);
    let chain = chain();
    let join = |roster: &mut Roster, role: u8, vouch: Vec<u8>| {
        let entry = signed(&next(roster, Body::Member(joiner(role, vouch))), &key, vec![]);
        roster.append(&entry)
    };
    let mut roster = walked(&chain[..3]).unwrap();
    let vouch = vouch_for(account_ref(ACCOUNT_F), MEMBER, &walked(&chain[..2]).unwrap(), &device());
    assert!(join(&mut walked(&chain[..3]).unwrap(), MEMBER, vouch.clone()).is_ok());
    assert_eq!(join(&mut roster, ADMIN, vouch), Err(Refused::Role));
    let admin = vouch_for(account_ref(ACCOUNT_F), ADMIN, &roster, &device());
    assert!(join(&mut walked(&chain[..3]).unwrap(), ADMIN, admin).is_ok());
    let other_member = vouch_for(account_ref(ACCOUNT_E), MEMBER, &roster, &device());
    assert_eq!(join(&mut roster, MEMBER, other_member), Err(Refused::Proof));
    let stranger = vouch_for(account_ref(ACCOUNT_F), MEMBER, &roster, &key);
    assert_eq!(join(&mut roster, MEMBER, stranger), Err(Refused::Proof));
    let mut forked = Vouch { head_hash: [0x01; 32], ..read_vouch(&vouch_for(account_ref(ACCOUNT_F), MEMBER, &roster, &device())).unwrap() };
    forked.signature = device().sign_for_vectors(ROSTER_CONTEXT, &vouch_message(&forked).unwrap(), RND).unwrap().to_bytes();
    assert_eq!(join(&mut roster, MEMBER, vouch_bytes(&forked).unwrap()), Err(Refused::Proof));
    let mut resigned = read_vouch(&vouch_for(account_ref(ACCOUNT_F), MEMBER, &roster, &device())).unwrap();
    resigned.signature = device().sign_for_vectors(IDENTITY_CONTEXT, &vouch_message(&resigned).unwrap(), RND).unwrap().to_bytes();
    assert_eq!(join(&mut roster, MEMBER, vouch_bytes(&resigned).unwrap()), Err(Refused::Proof));
    let with_tag = signed(&next(&roster, Body::Member(joiner(MEMBER, vouch_for(account_ref(ACCOUNT_F), MEMBER, &roster, &device())))), &key, vec![0x0a; 32]);
    assert_eq!(roster.append(&with_tag), Err(Refused::Malformed(Malformed::Form)), "a vouched entry with a 32-byte trailer");
    let link_admin = by_link(&roster, joiner(ADMIN, vec![]), &key);
    assert_eq!(roster.append(&link_admin), Err(Refused::Role));

    let mut by_member = walked(&[genesis_with(vec![(account_ref(ACCOUNT_C), MEMBER), (account_ref(ACCOUNT_E), ADMIN)])]).unwrap();
    let as_admin = vouch_for(account_ref(ACCOUNT_F), ADMIN, &by_member, &device());
    assert_eq!(join(&mut by_member, ADMIN, as_admin), Err(Refused::Role));
    let as_member = vouch_for(account_ref(ACCOUNT_F), MEMBER, &by_member, &device());
    assert!(join(&mut by_member, MEMBER, as_member).is_ok());
    assert_eq!(read_vouch(&[0; 3]), Err(Malformed::Truncated));
}

#[test]
fn a_vouch_counts_only_while_its_voucher_still_counts_at_the_entry() {
    let key = SigningKey::from_seed(&[0x17; 32]);
    let chain = chain();
    let join = |roster: &mut Roster, vouch: Vec<u8>| {
        let entry = signed(&next(roster, Body::Member(joiner(MEMBER, vouch))), &key, vec![]);
        roster.append(&entry)
    };
    let early = vouch_for(account_ref(ACCOUNT_F), MEMBER, &walked(&chain[..2]).unwrap(), &device());
    assert!(join(&mut walked(&chain[..6]).unwrap(), early.clone()).is_ok());
    assert_eq!(join(&mut walked(&chain).unwrap(), early.clone()), Err(Refused::Proof));
    let by_second = vouch_for(account_ref(ACCOUNT_F), MEMBER, &walked(&chain[..4]).unwrap(), &second_device());
    assert!(join(&mut walked(&chain[..6]).unwrap(), by_second.clone()).is_ok());
    assert_eq!(join(&mut walked(&chain).unwrap(), by_second), Err(Refused::Proof));

    let mut removed = walked(&chain[..6]).unwrap();
    let carol = genesis_instance(&prev(&chain[..1]), &account_ref(ACCOUNT_C));
    let removal = Rotation { kind: REMOVAL, n: 2, m: 3, head_n: HEAD_2, live: 3, instances: vec![carol], claim_secret_hash: Some(CLAIM_SECRET_HASH), boxes: vec![], ..switch(device_signer()) };
    removed.append(&at_6(removal)).unwrap();
    assert_eq!(join(&mut removed, early), Err(Refused::Proof));
}

#[test]
fn an_admin_vouch_counts_only_from_a_voucher_admin_at_its_head_and_at_the_entry() {
    let key = SigningKey::from_seed(&[0x17; 32]);
    let join = |roster: &mut Roster, role: u8, vouch: Vec<u8>| {
        let entry = signed(&next(roster, Body::Member(joiner(role, vouch))), &key, vec![]);
        roster.append(&entry)
    };
    let before = walked(&chain()[..5]).unwrap();
    let as_admin = vouch_for(account_ref(ACCOUNT_F), ADMIN, &before, &device());
    let as_member = vouch_for(account_ref(ACCOUNT_F), MEMBER, &before, &device());
    assert!(join(&mut walked(&chain()[..5]).unwrap(), ADMIN, as_admin.clone()).is_ok());
    let demoted = || {
        let mut roster = walked(&chain()[..5]).unwrap();
        let demotion = signed(&next(&roster, Body::Role { signer: device_signer(), member: account_ref(ACCOUNT_C), role: MEMBER }), &device(), vec![]);
        roster.append(&demotion).unwrap();
        roster
    };
    assert_eq!(join(&mut demoted(), ADMIN, as_admin.clone()), Err(Refused::Role));
    assert_eq!(join(&mut demoted(), MEMBER, as_admin), Err(Refused::Role), "the cap judges the role the vouch states");
    assert!(join(&mut demoted(), MEMBER, as_member).is_ok());
}

#[test]
fn a_vouch_starts_at_most_one_instance() {
    let key = SigningKey::from_seed(&[0x17; 32]);
    let join = |roster: &mut Roster, vouch: Vec<u8>| {
        let entry = signed(&next(roster, Body::Member(joiner(MEMBER, vouch))), &key, vec![]);
        roster.append(&entry)
    };
    let mut joined = walked(&chain()[..6]).unwrap();
    let used = vouch_for(account_ref(ACCOUNT_F), MEMBER, &joined, &device());
    let instance = join(&mut joined, used.clone()).unwrap();
    let unused = vouch_for(account_ref(ACCOUNT_F), MEMBER, &joined, &device());
    let removed = || {
        let mut roster = walked(&chain()[..6]).unwrap();
        join(&mut roster, used.clone()).unwrap();
        let removal = Rotation { kind: REMOVAL, n: 2, m: 3, head_n: HEAD_2, live: 3, instances: vec![instance], claim_secret_hash: Some(CLAIM_SECRET_HASH), ..switch(device_signer()) };
        let mut entry = signed(&next(&roster, Body::Rotation(removal)), &device(), vec![]);
        entry.t = confirmation_tag(&[0x23; 32], &entry.e, &entry.sig).to_vec();
        roster.append(&entry).unwrap();
        roster
    };
    assert_eq!(join(&mut removed(), used.clone()), Err(Refused::Proof));
    assert_eq!(join(&mut removed(), unused), Err(Refused::Proof));
    let mut again = removed();
    let fresh = vouch_for(account_ref(ACCOUNT_F), MEMBER, &again, &device());
    assert!(again.append(&signed(&next(&again, Body::Member(joiner_at(2, MEMBER, fresh))), &key, vec![])).is_ok());

    let mut running = walked(&chain()[..6]).unwrap();
    join(&mut running, used.clone()).unwrap();
    let server_key = SigningKey::from_seed(&[0x46; 32]);
    let replayed = signed(&next(&running, Body::Member(Member { signing_key: public(&server_key), ..joiner(MEMBER, used) })), &server_key, vec![]);
    assert_eq!(running.clone().append(&replayed), Err(Refused::Proof), "a used vouch replayed while its instance runs");
    running.append(&tagged(&running, Rotation { n: 2, m: 3, head_n: HEAD_2, instances: vec![instance], ..switch(device_signer()) }, &device(), [0x23; 32])).unwrap();
    let invite_back = vouch_for(account_ref(ACCOUNT_F), MEMBER, &running, &device());
    let back = signed(&next(&running, Body::Member(Member { signing_key: public(&server_key), ..joiner_at(2, MEMBER, invite_back) })), &server_key, vec![]);
    assert!(running.append(&back).is_ok(), "an invitation back signed while the suspended instance runs");
    assert!(!running.suspended(&account_ref(ACCOUNT_F)) && !running.still_live(6, &account_ref(ACCOUNT_F)));
}

fn known(signed: &Signed) -> (usize, String, String, String) {
    (signed.e.len(), sha256(&signed.e), sha256(&signed.sig), hex(&roster_hash(&signed.e, &signed.sig, &signed.t)))
}

fn known_answer(e_len: usize, e: &str, sig: &str, hash: &str) -> (usize, String, String, String) {
    (e_len, e.to_string(), sig.to_string(), hash.to_string())
}

#[test]
fn an_admin_vouch_after_a_demotion_matches_its_known_answers() {
    let key = SigningKey::from_seed(&[0x17; 32]);
    let f_entry = |roster: &Roster, role: u8, vouch: Vec<u8>| signed(&next(roster, Body::Member(joiner(role, vouch))), &key, vec![]);
    let before = walked(&chain()[..5]).unwrap();
    let as_admin = vouch_for(account_ref(ACCOUNT_F), ADMIN, &before, &device());
    let as_member = vouch_for(account_ref(ACCOUNT_F), MEMBER, &before, &device());
    assert_eq!(
        (as_admin.len(), sha256(&as_admin).as_str(), as_member.len(), sha256(&as_member).as_str()),
        (5526, "e7c31ed7e59fcb6bed6bd3389109a341354297e3b2455084da762b6f5158cc89", 5526, "a091e33790fae6ef6f4a0435026e026f9a013b705df8e65766f2e917a9e310cd")
    );

    let mut demoted = walked(&chain()[..5]).unwrap();
    let demotion = signed(&next(&demoted, Body::Role { signer: device_signer(), member: account_ref(ACCOUNT_C), role: MEMBER }), &device(), vec![]);
    assert_eq!(hex(&demotion.e), "00000016636f756e7465642f76322f726f737465722f726f6c65000000100000000000000000000000000000000100000008000000000000000500000020085ce4ebc4dbd57f28c0efa4c78a56190b3ea0507863b6b35ab3773227d33ad200000020601d9804019ee6025fd62735b38b50d6f9ab9343666639f2752bdcc01bf5b5d000000011010000000000000000000000000000000c000000010100000000");
    assert_eq!(known(&demotion), known_answer(160, "aff8c0bb16cd1e08660679c90668f94cad8807bb29b960313f01cb5c783984bd", "d820ff5c3d933caa0551a415843e35e0b20497f86d25a0a01893a920f0cd829b", "8f14197a95a4050a65660a4b3cd1796c08d06b1e891889dcaa0631793e2991ad"));
    demoted.append(&demotion).unwrap();

    let refused = f_entry(&demoted, ADMIN, as_admin.clone());
    assert_eq!(known(&refused), known_answer(8924, "e56fbbf3491cd844063a39528610dfb953dcbb78d95c850bd7f2fc084c076cda", "e51bead08baeda5000d60e6a8f78c482d7bda4e32709b82724e86f28eb28a7cb", "e3a5ac0eadab0ee423ef283f284be2c3959d2f85750b7be0e9ba720ea87ea214"));
    assert_eq!(demoted.append(&refused), Err(Refused::Role));
    assert_eq!(demoted.append(&f_entry(&demoted, MEMBER, as_admin.clone())), Err(Refused::Role));
    let counted = f_entry(&demoted, MEMBER, as_member);
    let counted_hash = "a81ff80270400b246cf2f28bab1fb8f656200a468b6a55805d47e9e1e94fa96c";
    assert_eq!(known(&counted), known_answer(8924, "c77abb2040eb93ba5e30a15d50bf38e35f9aae332f70db7fb660f53087eb8b7d", "1620217055b5c0467b9b46f3ff9a95d004270cc136eec01a23af6817d1bed0b7", counted_hash));
    assert_eq!(demoted.append(&counted).map(|hash| hex(&hash)), Ok(counted_hash.to_string()));
    let mut not_demoted = walked(&chain()[..5]).unwrap();
    assert!(not_demoted.append(&f_entry(&not_demoted, ADMIN, as_admin)).is_ok());
}

#[test]
fn a_replayed_vouch_matches_its_known_answers() {
    let key = SigningKey::from_seed(&[0x17; 32]);
    let f_entry = |roster: &Roster, vouch: Vec<u8>| signed(&next(roster, Body::Member(joiner(MEMBER, vouch))), &key, vec![]);
    let mut roster = walked(&chain()[..6]).unwrap();
    let used = vouch_for(account_ref(ACCOUNT_F), MEMBER, &roster, &device());
    assert_eq!((used.len(), sha256(&used).as_str()), (5526, "5ac0e2b00420669454ee823e29c050017749992c1023a1dc41da859e144ddb40"));
    let joined = f_entry(&roster, used.clone());
    let instance = "8fb3b670e97d3b1885c8cf549d6576fdae96822e3a46c07ad7e548d73bea13f4";
    assert_eq!(known(&joined), known_answer(8924, "aba3f9461ef7b37551a6d08b0a12286422fab993e4d35abfaf47f00fe341ac6f", "9ff6dc4e081f28356a64c849f42c4fc6cbb1d1965c431a6385f5ee2fe1264d93", instance));
    let joined = roster.append(&joined).unwrap();
    assert_eq!(hex(&joined), instance);
    let unused = vouch_for(account_ref(ACCOUNT_F), MEMBER, &roster, &device());
    assert_eq!(sha256(&unused), "16c98e976b4b42f75b515aab7c3645720e45ee93c96c409268a18192d76c9631");

    let removal = Rotation { kind: REMOVAL, n: 2, m: 3, head_n: HEAD_2, live: 3, instances: vec![joined], claim_secret_hash: Some(CLAIM_SECRET_HASH), ..switch(device_signer()) };
    let mut removal = signed(&next(&roster, Body::Rotation(removal)), &device(), vec![]);
    removal.t = confirmation_tag(&[0x23; 32], &removal.e, &removal.sig).to_vec();
    assert_eq!(hex(&removal.t), "6fac76ac3499532c619cb4f48f67973cb5f20bd969060c3b0c3423a912d6f008");
    assert_eq!(known(&removal), known_answer(435, "d83079cb392d563d2a78a62b7d7a3c78c4cfb0d51a7121331b3d0827ecab1cbc", "9041dca79a060765fa4938e9414b22f9ffe13dcb693544508fa2a0cad4b116cf", "a0583c9efe519531f613fa05b81eeea7998e62dde66cf5dc4b58cff009d94de5"));
    roster.append(&removal).unwrap();

    let replayed = f_entry(&roster, used);
    assert_eq!(known(&replayed), known_answer(8924, "29f9b4c18a83db42d4a082b9388d6be45f73a30afc1a238bd2d1e35c30442b23", "5a0a8374b559aa02c0f1caccbd999e2f638d40cc0033ac708bf67cb36d9c198c", "5403b3cec097ce14a9a86f801a614341fb2fa480570ad53e417e9898fc15ec8b"));
    assert_eq!(roster.append(&replayed), Err(Refused::Proof));
    let unused_entry = f_entry(&roster, unused);
    assert_eq!(roster.append(&unused_entry), Err(Refused::Proof));
    let fresh = vouch_for(account_ref(ACCOUNT_F), MEMBER, &roster, &device());
    assert_eq!(sha256(&fresh), "43d1f189a391b4cb647f24446239104d6d657ad148e692ddcba53d316d9b6592");
    let counted = signed(&next(&roster, Body::Member(joiner_at(2, MEMBER, fresh))), &key, vec![]);
    let counted_hash = "8d427332a09ac7a8e249c6db6608111150472eabb3ffdb0a64f3da363b25abd0";
    assert_eq!(known(&counted), known_answer(8924, "c8e7c30604596cf30946184bb575c7433a0e473d28237f16c7aa91ed793f327f", "1e742e797be50218de555a9eb98d80940f91f20ed9a37c1cc892db0d4328e8c8", counted_hash));
    assert_eq!(roster.append(&counted).map(|hash| hex(&hash)), Ok(counted_hash.to_string()));
}

/// Genesis with c and e both admin, then e's member entry and e's device: e's device signs as an
/// admin beside c's.
fn with_e_admin() -> (Roster, SigningKey) {
    let (e_pik, e_device) = (SigningKey::from_seed(&[0x40; 32]), SigningKey::from_seed(&[0x41; 32]));
    let mut roster = walked(&[genesis_with(vec![(account_ref(ACCOUNT_C), ADMIN), (account_ref(ACCOUNT_E), ADMIN)])]).unwrap();
    let (x25519, kem) = box_key(&BOX_MASTER_KEY, PROJECT_1, 2);
    let e_member = Member { member: account_ref(ACCOUNT_E), signing_key: public(&e_pik), role: ADMIN, index: 2, x25519, kem, fetch: None, c_p: None, sealed: Some(SEALED), vouch: vec![], join_epoch: None };
    roster.append(&signed(&next(&roster, Body::Member(e_member)), &e_pik, vec![])).unwrap();
    let cert = cert_bytes(&Cert { project: PROJECT_1, account: ACCOUNT_E, device_key: public(&e_device), project_identity_key: public(&e_pik), ext: vec![] }).unwrap();
    let cert_sig = e_pik.sign_for_vectors(IDENTITY_CONTEXT, &cert, RND).unwrap().to_bytes();
    roster.append(&signed(&next(&roster, Body::Device { cert, cert_sig }), &e_device, vec![])).unwrap();
    (roster, e_device)
}

#[test]
fn an_admin_vouch_from_a_voucher_member_at_its_head_is_refused_though_admin_at_the_entry() {
    let (mut roster, e_device) = with_e_admin();
    let set_c = |roster: &mut Roster, role: u8| {
        let entry = signed(&next(roster, Body::Role { signer: signer(&public(&e_device)), member: account_ref(ACCOUNT_C), role }), &e_device, vec![]);
        roster.append(&entry).unwrap();
    };
    set_c(&mut roster, MEMBER);
    let as_admin = vouch_for(account_ref(ACCOUNT_F), ADMIN, &roster, &device());
    set_c(&mut roster, ADMIN);
    let entry = signed(&next(&roster, Body::Member(joiner(ADMIN, as_admin))), &SigningKey::from_seed(&[0x17; 32]), vec![]);
    assert_eq!(roster.append(&entry), Err(Refused::Role));
}

#[test]
fn a_voucher_whose_instance_ended_after_the_head_vouches_for_no_one() {
    let f_key = SigningKey::from_seed(&[0x17; 32]);
    let (mut roster, e_device) = with_e_admin();
    let old = vouch_for(account_ref(ACCOUNT_F), MEMBER, &roster, &device());
    let carol = genesis_instance(&roster.hashes[0], &account_ref(ACCOUNT_C));
    let removal = Rotation { kind: REMOVAL, live: 2, instances: vec![carol], claim_secret_hash: Some(CLAIM_SECRET_HASH), boxes: vec![(e_box_key(), BOX_HASH)], ..switch(signer(&public(&e_device))) };
    let mut entry = signed(&next(&roster, Body::Rotation(removal)), &e_device, vec![]);
    entry.t = confirmation_tag(&EPOCH_2_KEY, &entry.e, &entry.sig).to_vec();
    roster.append(&entry).unwrap();
    let back = Member { vouch: vouch_for(account_ref(ACCOUNT_C), MEMBER, &roster, &e_device), ..carol_at(3, &pik(), MEMBER) };
    roster.append(&signed(&next(&roster, Body::Member(back)), &pik(), vec![])).unwrap();
    let join = |roster: &mut Roster, vouch: Vec<u8>| {
        let entry = signed(&next(roster, Body::Member(joiner(MEMBER, vouch))), &f_key, vec![]);
        roster.append(&entry)
    };
    let uncertified = vouch_for(account_ref(ACCOUNT_F), MEMBER, &roster, &device());
    assert_eq!(join(&mut roster, uncertified), Err(Refused::Proof));
    let (cert, cert_sig) = cert_of(&device(), &pik());
    roster.append(&signed(&next(&roster, Body::Device { cert, cert_sig }), &device(), vec![])).unwrap();
    let fresh = vouch_for(account_ref(ACCOUNT_F), MEMBER, &roster, &device());
    assert_eq!(join(&mut roster, old), Err(Refused::Proof));
    assert!(join(&mut roster, fresh).is_ok());
}

fn at_6(rotation: Rotation) -> Signed {
    let roster = walked(&chain()[..6]).unwrap();
    let mut signed = signed(&next(&roster, Body::Rotation(rotation)), &device(), vec![]);
    signed.t = confirmation_tag(&[0x23; 32], &signed.e, &signed.sig).to_vec();
    signed
}

fn after_5(rotation: Rotation) -> Result<[u8; 32], Refused> {
    walked(&chain()[..6]).unwrap().append(&at_6(rotation))
}

#[test]
fn rotation_entries_follow_one_another() {
    let switch_3 = Rotation { n: 2, m: 3, head_n: HEAD_2, ..switch(device_signer()) };
    assert!(after_5(switch_3.clone()).is_ok());
    assert_eq!(after_5(Rotation { head_n: [0x01; 32], ..switch_3.clone() }), Err(Refused::Epoch));
    assert_eq!(after_5(Rotation { n: 1, m: 3, head_n: HEAD_2, ..switch_3.clone() }), Err(Refused::Epoch));
    assert_eq!(after_5(Rotation { n: 3, m: 4, ..switch_3.clone() }), Err(Refused::Epoch));
    assert_eq!(after_5(Rotation { n: 1, m: 2, ..switch_3.clone() }), Err(Refused::Epoch));
    assert_eq!(after_5(Rotation { live: 1, ..switch_3.clone() }), Err(Refused::Live));
    let removal = Rotation { kind: REMOVAL, instances: vec![genesis_instance(&prev(&chain()[..1]), &account_ref(ACCOUNT_E))], claim_secret_hash: Some(CLAIM_SECRET_HASH), ..switch_3.clone() };
    assert_eq!(after_5(Rotation { live: 2, ..removal.clone() }), Err(Refused::Live));
    assert!(after_5(Rotation { live: 3, ..removal }).is_ok());
    let heal = Rotation { kind: SELF_HEAL, gap: Some((1, 1)), notice: Some((2, HEAD_2, 3)), ..switch_3 };
    assert_eq!(after_5(heal.clone()), Err(Refused::Gap));
    assert!(after_5(Rotation { gap: Some((2, 2)), ..heal }).is_ok());
    let first = walked(&chain()[..5]).unwrap();
    let removal_first = Rotation { kind: REMOVAL, live: 1, instances: vec![[0x0f; 32]], claim_secret_hash: Some(CLAIM_SECRET_HASH), ..switch(device_signer()) };
    assert_eq!(first.rotation(2), None);
    let mut first = first;
    let entry = signed(&next(&first, Body::Rotation(removal_first)), &device(), vec![0; 32]);
    assert_eq!(first.append(&entry), Err(Refused::Live));
}

const F_IDENTITY_SEED: [u8; 32] = [0x30; 32];
const F_MASTER_KEY: [u8; 32] = [0x31; 32];

pub(crate) fn f_pik() -> SigningKey {
    SigningKey::from_seed(&project_identity_seed(&F_MASTER_KEY, PROJECT_1))
}

fn f_identity() -> SigningKey {
    SigningKey::from_seed(&F_IDENTITY_SEED)
}

/// The vouch of SPEC §16: c's device invites account f as a member at the genesis head.
fn f_vouch() -> Vouch {
    let genesis = genesis();
    let mut vouch = Vouch {
        signer: device_signer(),
        project: PROJECT_1,
        member: account_ref(ACCOUNT_F),
        invitee_identity_key: public(&f_identity()),
        role: MEMBER,
        head_s: 0,
        head_hash: roster_hash(&genesis.e, &genesis.sig, &genesis.t),
        signature: vec![],
    };
    vouch.signature = device().sign_for_vectors(ROSTER_CONTEXT, &vouch_message(&vouch).unwrap(), RND).unwrap().to_bytes();
    vouch
}

fn f_member() -> Member {
    let (x25519, kem) = box_key(&F_MASTER_KEY, PROJECT_1, 0);
    Member { member: account_ref(ACCOUNT_F), signing_key: public(&f_pik()), role: MEMBER, index: 0, x25519, kem, fetch: None, c_p: None, sealed: None, vouch: vouch_bytes(&f_vouch()).unwrap(), join_epoch: None }
}

#[test]
fn a_vouch_and_the_member_entry_carrying_it_match_their_known_answers() {
    let vouch = vouch_bytes(&f_vouch()).unwrap();
    let message = vouch_message(&f_vouch()).unwrap();
    let mut roster = walked(&[genesis()]).unwrap();
    let entry = signed(&next(&roster, Body::Member(f_member())), &f_pik(), vec![]);
    let got = (message.len(), sha256(&message), vouch.len(), sha256(&vouch), sha256(&f_vouch().signature), entry.e.len(), sha256(&entry.e), sha256(&entry.sig), hex(&roster.append(&entry).unwrap()));
    let want = (2109, "c564f14895b2bf938c2db8a66236afbaf4a8f8b7372953fdf713885bfaf341bb".to_string(), 5526, "7874b4923609df6d6d28f2bd4d05eeef4735f85b20deee9982372aab1f6be717".to_string(), "f3ee855e75eac0157523e068f0e274c2b6345ee0f577b83faca9f86964eeb0b2".to_string(), 8892, "755f013b68844b975d9e4419eb9b2de1c0d2230615730edb7ca6ca9206b508df".to_string(), "6d48bb594ce684ff9db8e89c01d2891981550a81015e5e8536109e98c9371a02".to_string(), "afdb6717c4f2979f904af55ff81ff2f52de437cff099b8711e33f437b3e9573b".to_string());
    assert_eq!(got, want);

    let pcert = crate::v2_shapes::pcert(PROJECT_1, ACCOUNT_F, &public(&f_pik()), &public(&f_identity()), &[]).unwrap();
    let pcert_sig = f_identity().sign_for_vectors(b"project-identity", &pcert, RND).unwrap().to_bytes();
    assert_eq!(vouch_pcert(PROJECT_1, &f_member(), &pcert, &pcert_sig), Ok(()));
    let other = SigningKey::from_seed(&[0x12; 32]);
    let by_other = crate::v2_shapes::pcert(PROJECT_1, ACCOUNT_F, &public(&f_pik()), &public(&other), &[]).unwrap();
    let by_other_sig = other.sign_for_vectors(b"project-identity", &by_other, RND).unwrap().to_bytes();
    assert_eq!(vouch_pcert(PROJECT_1, &f_member(), &by_other, &by_other_sig), Err(Refused::Binding));
    let other_key = crate::v2_shapes::pcert(PROJECT_1, ACCOUNT_F, &public(&pik()), &public(&f_identity()), &[]).unwrap();
    let other_key_sig = f_identity().sign_for_vectors(b"project-identity", &other_key, RND).unwrap().to_bytes();
    assert_eq!(vouch_pcert(PROJECT_1, &f_member(), &other_key, &other_key_sig), Err(Refused::Binding));
    assert_eq!(vouch_pcert(PROJECT_1, &f_member(), &pcert, &by_other_sig), Err(Refused::Signature));
}

fn carol_sealed_part_after_compromise() -> String {
    let identity = SigningKey::from_seed(&[0x1b; 32]);
    let pcert = crate::v2_shapes::pcert(PROJECT_1, ACCOUNT_C, &public(&new_pik()), &public(&identity), &[]).unwrap();
    let pcert_sig = identity.sign_for_vectors(b"project-identity", &pcert, RND).unwrap().to_bytes();
    let sealed = RosterSealed { salt: [0x21; 32], name: "Carol".into(), pcert: Some((pcert, pcert_sig)), rpk: Some((rpk(&NEW_RECOVERY_KEY, ACCOUNT_C, 0), 0)), ext: vec![] };
    write_roster_sealed(&sealed, SealedEntry { project: PROJECT_1, account_member: true, c_p: Some(&c_p_new()) }).unwrap()
}

fn new_device() -> SigningKey {
    SigningKey::from_seed(&device_key_seed(&[0x19; 32], PROJECT_1))
}

/// A compromise commit's entries in one project (SPEC §15.10.5): after the switch to epoch 2,
/// c's revocation, its new device's certificate, its member entry with box key 1, then the
/// rotation to epoch 3 by the new device, boxing key 1, box key 0 being burned by the revocation.
pub(crate) fn compromise_commit() -> Vec<Signed> {
    let mut out = chain();
    let (cert, cert_sig) = cert_of(&new_device(), &new_pik());
    let p = prev(&out);
    out.push(signed(&entry(7, p, Body::Device { cert, cert_sig }), &new_device(), vec![]));
    let (x25519, kem) = box_key(&BOX_MASTER_KEY, PROJECT_1, 1);
    let boxes = vec![(shared::box_key_hash(&x25519, &kem), BOX_HASH)];
    let member = Member { signing_key: public(&new_pik()), index: 1, x25519, kem, c_p: Some(c_p_new()), sealed: Some(sealed_hash(carol_sealed_part_after_compromise().as_bytes())), ..carol_member() };
    let p = prev(&out);
    out.push(signed(&entry(8, p, Body::Member(member)), &new_pik(), vec![]));
    let rotation = Rotation { signer: signer(&public(&new_device())), n: 2, m: 3, head_n: HEAD_2, head_m: [0x2e; 32], v_m: crate::crypto::claim_verifier(&[0x23; 32]), boxes, ..switch(device_signer()) };
    let p = prev(&out);
    let mut rotation = signed(&entry(9, p, Body::Rotation(rotation)), &new_device(), vec![]);
    rotation.t = confirmation_tag(&[0x23; 32], &rotation.e, &rotation.sig).to_vec();
    out.push(rotation);
    out
}

#[test]
fn a_compromise_commit_writes_its_entries_in_order() {
    let entries = compromise_commit();
    let roster = walked(&entries).unwrap();
    let got: Vec<(usize, String, String, String)> = entries[7..].iter().map(|signed| (signed.e.len(), sha256(&signed.e), sha256(&signed.sig), hex(&roster_hash(&signed.e, &signed.sig, &signed.t)))).collect();
    let want: Vec<(usize, String, String, String)> = vec![
        (7527, "2d7edfab921ee1582ed29c05e119f310a556e76aa8812ffe2768f54fffa911cb".to_string(), "d4de6473b4a42400e96a0ba2e41ab11ed168342fceb33e48b6c9d95d7dd82aea".to_string(), "37ce549fa63eaac2dcefebff21a5ec9884e80b3c5580c089a0816cce98f9952c".to_string()),
        (3430, "e68dfc1d3f7bbcbafd781cc41fec1826db86a885efbe5e458cc2e36c61abd1dc".to_string(), "5d28428049a2781bc63434b02e20ca71d84b55c99b4736cae9aa633841d12e1c".to_string(), "37bbea877c70f29474e4eed9d8736fe1bad7ae70f40702c6b082c7cd7e660834".to_string()),
        (371, "df5d43f7e65a73081d0d0aa7f016c753185902405f44c54653b334ac675c6487".to_string(), "560a2c757196e100e28b0b1919fe62f2519d17af17019e287fd7a4702f1e32d3".to_string(), "5555f85c1fd4f29df59eccfad05e7bc6fdda64908c5f9f605df5dd8042de4049".to_string()),
    ];
    assert_eq!(got, want);
    let after = carol_sealed_part_after_compromise();
    assert_eq!((after.len(), hex(&sealed_hash(after.as_bytes()))), (16384, "0d94f29eb666a13f94a2bfb48b4e6be3f03974c54a5d70ae377b35c585560803".to_string()));
    let (x25519, kem) = box_key(&BOX_MASTER_KEY, PROJECT_1, 1);
    let record = box_key_record(PROJECT_1, &account_ref(ACCOUNT_C), 1, &x25519, &kem, &[]).unwrap();
    let record_sig = new_pik().sign_for_vectors(ROSTER_CONTEXT, &record, RND).unwrap().to_bytes();
    assert_eq!((sha256(&record), sha256(&record_sig)), ("776780ab9489949dc9aa3965a75a21ccc92d57f720d5cde1c4163522f255d1ae".to_string(), "35094104975e406b8ad34307812d12758127d45cf8f0df85e761edbeabbfe023".to_string()));
    assert!(record_verifies(&record, &record_sig, &public(&new_pik())));
    assert!(!record_verifies(&record, &record_sig, &public(&pik())));
    assert_eq!(roster.rotation(3).map(|(s, ..)| s), Some(9));

    let mut by_old = walked(&entries[..9]).unwrap();
    let old = Rotation { n: 2, m: 3, head_n: HEAD_2, ..switch(device_signer()) };
    let old = signed(&next(&by_old, Body::Rotation(old)), &device(), vec![0; 32]);
    assert_eq!(by_old.append(&old), Err(Refused::Signer));
    let mut no_cert = walked(&entries[..7]).unwrap();
    let early = Rotation { signer: signer(&public(&new_device())), n: 2, m: 3, head_n: HEAD_2, ..switch(device_signer()) };
    let early = signed(&next(&no_cert, Body::Rotation(early)), &new_device(), vec![0; 32]);
    assert_eq!(no_cert.append(&early), Err(Refused::Signer));
    let (cert, cert_sig) = cert_of(&new_device(), &pik());
    let by_old_identity = signed(&next(&no_cert, Body::Device { cert, cert_sig }), &new_device(), vec![]);
    assert_eq!(no_cert.append(&by_old_identity), Err(Refused::Binding));
}

#[test]
fn a_cannot_open_notice_matches_its_known_answer() {
    let (x25519, kem) = box_key_0();
    let message = cannot_open_message(PROJECT_1, 2, &shared::box_key_hash(&x25519, &kem)).unwrap();
    let signature = device().sign_for_vectors(CANNOT_OPEN_CONTEXT, &message, RND).unwrap().to_bytes();
    assert_eq!((hex(&message), sha256(&signature)), ("00000016636f756e7465642f76322f63616e6e6f742d6f70656e000000100000000000000000000000000000000100000004000000020000002043182b49d218558774865238f33b0c9405882611c9a28229e425aba8b47eeab0".to_string(), "f8d8686fbeaceeeb94b48569517ba8743162fe2a73a019c851eb3caf253394db".to_string()));
    assert!(verifies(&public(&device()), CANNOT_OPEN_CONTEXT, &message, &signature));
    assert!(!verifies(&public(&device()), ROSTER_CONTEXT, &message, &signature));
    assert_eq!(cannot_open_message(PROJECT_1, 1 << 31, &[0; 32]), Err(Malformed::Range));
    assert_eq!(cannot_open_message(Uuid::nil(), 2, &[0; 32]), Err(Malformed::Form));
}

#[test]
fn the_box_keys_and_fetch_match_their_known_answers() {
    let got: Vec<(String, String, String, String)> = (0..2)
        .map(|index| {
            let okm = box_key_okm(&BOX_MASTER_KEY, PROJECT_1, index);
            let (x25519, kem) = box_key(&BOX_MASTER_KEY, PROJECT_1, index);
            (hex(&okm), hex(&x25519), sha256(&kem), hex(&shared::box_key_hash(&x25519, &kem)))
        })
        .collect();
    let want: Vec<(String, String, String, String)> = vec![
        ("bd0cd6db23c89210e84262737f3bd4e1a12c1ab7a18b8a1515aef3def4e42bc9a2d2f3d2c3452f49920f3d7ac66e4fe40df451f98387f3efae64657a25029035baec0ce8c44ff2fb6cf3d4c74a63b6e691ddd7b531230e5c0af680544e1e3e10".to_string(), "6602e3493237d4abb0e48bd0a5377d51757a893f31db3c9942db5959ad424d77".to_string(), "10b577340b51961af61185442667d3046475e0d5dcbae75fc33d999144f633ff".to_string(), "43182b49d218558774865238f33b0c9405882611c9a28229e425aba8b47eeab0".to_string()),
        ("8eeb0a94061d8930dec50292443056b4649b40913dacfb5e8a9a4f287fc0219004312eb5e17e5d8950a72a0171762673bdf3ab8a00425af9d78e612e9bec222e76264c15bdcabe4c86f062b9f048bc4bfbb8f2cda026ff11f43bdd20b6d99c94".to_string(), "9886cc1c9ecad209c277390b9bf89a9d841a1b9f96de6a887e00ec2a8331513f".to_string(), "0bfdbe53e47d307a6a062cbe3a47136623c698a605b324d824b65161c98ef9fb".to_string(), "fb7886ffc7272fb659f2b66f5f9c0a5d598bb81c6de64779370b5c9bf5d845d6".to_string()),
    ];
    assert_eq!(got, want);
    assert_eq!(hex(&fetch(&[0x0b; 32])), "2df363a5446fe98c6b93c5641516f252a058753b73962728b1e8b579a6ca3a34");
}

#[test]
fn a_genesis_is_checked_against_what_the_device_knows() {
    let body = Entry::read(&genesis().e).unwrap().body;
    let (c, e, f) = (account_ref(ACCOUNT_C), account_ref(ACCOUNT_E), account_ref(ACCOUNT_F));
    assert_eq!(check_genesis(&body, c, &[], &[(c, ADMIN), (e, MEMBER)]), Ok(vec![]));
    assert_eq!(check_genesis(&body, e, &[], &[]), Ok(vec![]));
    assert_eq!(check_genesis(&body, c, &[e], &[(c, ADMIN)]), Err(Refused::Fork));
    assert_eq!(check_genesis(&body, f, &[], &[]), Err(Refused::Fork));
    assert_eq!(check_genesis(&body, c, &[], &[(f, MEMBER)]), Err(Refused::Fork));
    assert_eq!(check_genesis(&body, c, &[], &[(e, ADMIN)]), Ok(vec![e]));
    assert_eq!(check_genesis(&Body::Format { signer: [0; 32], min: 2 }, c, &[], &[]), Err(Refused::Binding));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    #[test]
    fn a_compromise_entry_with_any_one_bit_flipped_is_refused(which in 7..10usize, at in any::<usize>(), bit in any::<u8>(), part in 0..3u8) {
        let entries = compromise_commit();
        let mut roster = walked(&entries[..which]).unwrap();
        let mut entry = entries[which].clone();
        match part {
            0 => entry.e = flipped(&entry.e, at, bit),
            1 => entry.sig = flipped(&entry.sig, at, bit),
            _ if !entry.t.is_empty() => entry.t = flipped(&entry.t, at, bit),
            _ => entry.t = vec![bit],
        }
        if which == 9 && part == 2 {
            prop_assert!(!confirms(&[0x23; 32], &entry));
        } else {
            prop_assert!(roster.append(&entry).is_err());
        }
    }
}

fn f_key() -> SigningKey {
    SigningKey::from_seed(&[0x17; 32])
}

fn tagged(roster: &Roster, rotation: Rotation, by: &SigningKey, k_m: [u8; 32]) -> Signed {
    let mut entry = signed(&next(roster, Body::Rotation(rotation)), by, vec![]);
    entry.t = confirmation_tag(&k_m, &entry.e, &entry.sig).to_vec();
    entry
}

/// The chain to s = 5, then f's member entry at 6 under a vouch by c's first device at the head of 5.
fn f_joined() -> (Roster, [u8; 32]) {
    let mut roster = walked(&chain()[..6]).unwrap();
    let vouch = vouch_for(account_ref(ACCOUNT_F), MEMBER, &roster, &device());
    let instance = roster.append(&signed(&next(&roster, Body::Member(joiner(MEMBER, vouch))), &f_key(), vec![])).unwrap();
    (roster, instance)
}

fn leave(roster: &Roster, member: MemberRef, instance: [u8; 32], by: &SigningKey) -> Signed {
    signed(&next(roster, Body::Leave { member, instance }), by, vec![])
}

fn switch_3(instances: Vec<[u8; 32]>) -> Rotation {
    Rotation { n: 2, m: 3, head_n: HEAD_2, instances, ..switch(device_signer()) }
}

fn c_box_key() -> [u8; 32] {
    let (x25519, kem) = box_key_0();
    shared::box_key_hash(&x25519, &kem)
}

fn f_box_key() -> [u8; 32] {
    let (x25519, kem) = box_key(&BOX_MASTER_KEY, PROJECT_1, 1);
    shared::box_key_hash(&x25519, &kem)
}

#[test]
fn a_leave_ends_the_instance_it_names_and_matches_its_known_answers() {
    let (roster, instance) = f_joined();
    let f = account_ref(ACCOUNT_F);
    let (c, e) = (account_ref(ACCOUNT_C), account_ref(ACCOUNT_E));
    let genesis_hash = prev(&chain()[..1]);
    let left = leave(&roster, f, instance, &f_key());
    assert_eq!(roster.leave_entry(&f), Some(Entry::read(&left.e).unwrap()));
    assert_eq!(roster.leave_entry(&e), None, "e wrote no member entry, so no key signs its leave");
    assert_eq!(hex(&left.e), "00000017636f756e7465642f76322f726f737465722f6c656176650000001000000000000000000000000000000001000000080000000000000007000000208fb3b670e97d3b1885c8cf549d6576fdae96822e3a46c07ad7e548d73bea13f4000000110100000000000000000000000000000017000000208fb3b670e97d3b1885c8cf549d6576fdae96822e3a46c07ad7e548d73bea13f400000000");
    assert_eq!(known(&left), known_answer(156, "d0b0eea9a77b024a86b41ee712b343049ffe4b61b52dbe051142f3870b53bb99", "50a1dcf686a073a61238068664e1f8231bd1b75952b3e6d1fc205575b09e6008", "0d2cd2cdb3da077c1869d042eabe2bff85d604d0e9da7d8519df2adf9f9cf492"));
    assert_eq!(Entry::read(&left.e).unwrap().bytes(), Ok(left.e.clone()));

    let refused = [
        (leave(&roster, f, genesis_instance(&genesis_hash, &c), &f_key()), Refused::Binding),
        (leave(&roster, c, instance, &f_key()), Refused::Binding),
        (leave(&roster, f, instance, &pik()), Refused::Signature),
        (leave(&roster, f, instance, &device()), Refused::Signature),
        (leave(&roster, e, genesis_instance(&genesis_hash, &e), &f_key()), Refused::Signer),
        (Signed { t: vec![0; 32], ..left.clone() }, Refused::Trailer),
    ];
    for (entry, expected) in refused {
        assert_eq!(roster.clone().append(&entry), Err(expected));
    }

    let mut roster = roster;
    let used = vouch_for(f, MEMBER, &walked(&chain()[..6]).unwrap(), &device());
    roster.append(&left).unwrap();
    assert!(!roster.live(&f));
    assert_eq!(roster.leave_entry(&f), None);
    assert_eq!(roster.clone().append(&leave(&roster, f, instance, &f_key())), Err(Refused::Binding));
    let replayed = signed(&next(&roster, Body::Member(joiner(MEMBER, used))), &f_key(), vec![]);
    assert_eq!(roster.clone().append(&replayed), Err(Refused::Proof));

    let at_0 = Entry { s: 0, prev: ZERO, ..Entry::read(&left.e).unwrap() };
    assert_eq!(at_0.bytes(), Err(Malformed::Form));
    let short = [field(b"counted/v2/roster/leave"), field(PROJECT_1.as_bytes()), field(&7u64.to_be_bytes()), field(&[0x01; 32]), field(&f), field(&[0x01; 31]), field(&[])].concat();
    assert_eq!(Entry::read(&short), Err(Malformed::Form));
    let mut link = Entry::read(&left.e).unwrap();
    link.body = Body::Leave { member: device_ref(Uuid::from_u128(0xd)), instance };
    assert!(link.bytes().is_ok());
}

#[test]
fn every_verified_end_burns_its_box_keys() {
    let (roster, instance) = f_joined();
    let (c_key, f_key_hash) = (c_box_key(), f_box_key());
    let both = { let mut both = vec![c_key, f_key_hash]; both.sort(); both };
    assert_eq!(roster.coverage(6, &[], |_| None), Some(both));
    assert_eq!(roster.coverage(6, &[instance], |_| None), Some(vec![c_key]));
    assert_eq!(roster.coverage(5, &[], |_| None), Some(vec![c_key]));
    assert_eq!(roster.coverage(7, &[], |_| None), None);
    assert!(!roster.burned(&f_key_hash));

    let mut left = roster.clone();
    left.append(&leave(&roster, account_ref(ACCOUNT_F), instance, &f_key())).unwrap();
    let removal = Rotation { kind: REMOVAL, live: 3, claim_secret_hash: Some(CLAIM_SECRET_HASH), ..switch_3(vec![instance]) };
    let mut removed = roster.clone();
    removed.append(&tagged(&roster, removal, &device(), [0x23; 32])).unwrap();
    let mut listed = roster.clone();
    listed.append(&tagged(&roster, switch_3(vec![instance]), &device(), [0x23; 32])).unwrap();
    for (ended, live) in [(&left, false), (&removed, false), (&listed, true)] {
        assert_eq!(ended.live(&account_ref(ACCOUNT_F)), live);
        assert!(ended.burned(&f_key_hash) && !ended.burned(&c_key));
        assert_eq!(ended.coverage(6, &[], |_| None), Some(vec![c_key]));
    }
    assert!(listed.suspended(&account_ref(ACCOUNT_F)), "a switch's listing only suspends");

    let revoked = walked(&chain()).unwrap();
    assert!(revoked.burned(&c_key));
    assert!(!walked(&chain()[..6]).unwrap().burned(&c_key));
    assert_eq!(revoked.coverage(5, &[], |_| None), Some(vec![]));
}

#[test]
fn a_rotation_entry_suspends_a_live_instance_it_lists_and_takes_a_leave_ended_one_once() {
    let listing = entry(5, [0x01; 32], Body::Rotation(switch_3(vec![[0x0f; 32]])));
    assert!(listing.bytes().is_ok());
    let (roster, instance) = f_joined();
    let (e, f) = (account_ref(ACCOUNT_E), account_ref(ACCOUNT_F));
    let erin = genesis_instance(&prev(&chain()[..1]), &e);

    let mut deleted = roster.clone();
    deleted.append(&tagged(&roster, switch_3(vec![erin]), &device(), [0x23; 32])).unwrap();
    assert!(deleted.live(&e) && deleted.suspended(&e) && deleted.live(&f) && !deleted.suspended(&f));
    assert_eq!(roster.clone().append(&tagged(&roster, switch_3(vec![[0x0f; 32]]), &device(), [0x23; 32])), Err(Refused::Binding));

    let mut left = roster.clone();
    left.append(&leave(&roster, f, instance, &f_key())).unwrap();
    let mut once = left.clone();
    once.append(&tagged(&left, switch_3(vec![instance]), &device(), [0x23; 32])).unwrap();
    assert_eq!(once.latest_ender(&f).map(|(s, _)| s), Some(8));
    let again = Rotation { n: 3, m: 4, head_n: HEAD_2, live: 0, ..switch_3(vec![instance]) };
    assert_eq!(once.clone().append(&tagged(&once, again, &device(), [0x24; 32])), Err(Refused::Binding));

    let mut back = left.clone();
    let fresh = vouch_for(f, MEMBER, &back, &device());
    back.append(&signed(&next(&back, Body::Member(joiner_at(2, MEMBER, fresh))), &f_key(), vec![])).unwrap();
    assert_eq!(back.clone().append(&tagged(&back, switch_3(vec![instance]), &device(), [0x23; 32])), Err(Refused::Binding));

    let removal = Rotation { kind: REMOVAL, live: 3, claim_secret_hash: Some(CLAIM_SECRET_HASH), ..switch_3(vec![instance]) };
    let mut removed = roster.clone();
    removed.append(&tagged(&roster, removal, &device(), [0x23; 32])).unwrap();
    let after = Rotation { n: 3, m: 4, head_n: HEAD_2, live: 3, ..switch_3(vec![instance]) };
    assert_eq!(removed.clone().append(&tagged(&removed, after, &device(), [0x24; 32])), Err(Refused::Binding));
}

fn heal_3(instances: Vec<[u8; 32]>, s: u32) -> Rotation {
    Rotation { kind: SELF_HEAL, gap: Some((2, 2)), notice: Some((2, HEAD_2, 3)), s: Some(s), ..switch_3(instances) }
}

fn switch_4(instances: Vec<[u8; 32]>, s: u32) -> Rotation {
    Rotation { n: 3, m: 4, s: Some(s), ..switch_3(instances) }
}

fn appended(roster: &Roster, rotation: Rotation, k_m: [u8; 32]) -> Result<Roster, Refused> {
    let mut out = roster.clone();
    out.append(&tagged(roster, rotation, &device(), k_m))?;
    Ok(out)
}

#[test]
fn a_self_heals_listing_only_suspends_and_a_leave_waits_through_its_window_for_the_next_closer() {
    let (roster, instance) = f_joined();
    let (e, f) = (account_ref(ACCOUNT_E), account_ref(ACCOUNT_F));
    let erin = genesis_instance(&prev(&chain()[..1]), &e);
    let mut both = vec![instance, erin];
    both.sort();

    let healed = appended(&roster, heal_3(vec![instance], 2), [0x23; 32]).unwrap();
    assert!(healed.live(&f) && healed.suspended(&f), "a self-heal's listing suspends a gone account's instance");
    assert!(healed.latest_ender(&f).is_none() && healed.waiting().is_empty(), "its rows wait for its end");
    let inside = appended(&healed, switch_4(both.clone(), 2), [0x24; 32]).unwrap();
    assert!(inside.suspended(&f) && inside.suspended(&e), "a listing inside the window suspends too, and again changes nothing");
    let closing = appended(&inside, Rotation { n: 4, m: 5, s: Some(5), ..switch_3(both) }, [0x25; 32]).unwrap();
    assert!(closing.suspended(&f) && closing.latest_ender(&f).is_none(), "nor does the entry closing the window");

    let mut back = healed.clone();
    let fresh = vouch_for(f, MEMBER, &back, &device());
    back.append(&signed(&next(&back, Body::Member(joiner_at(2, MEMBER, fresh))), &f_key(), vec![])).unwrap();
    assert!(!back.still_live(6, &f) && !back.suspended(&f), "its account's new instance ends it");
    assert_eq!(appended(&back, switch_4(vec![instance], 4), [0x24; 32]).err(), Some(Refused::Binding), "and no entry lists it after");

    let mut left = roster.clone();
    left.append(&leave(&roster, f, instance, &f_key())).unwrap();
    assert_eq!(appended(&left, heal_3(vec![instance], 2), [0x23; 32]).err(), Some(Refused::Binding), "a self-heal takes no closing listing");
    let left_healed = appended(&left, heal_3(vec![], 2), [0x23; 32]).unwrap();
    assert_eq!(left_healed.waiting(), vec![instance]);
    let healed_again = Rotation { n: 3, m: 4, gap: Some((3, 3)), ..heal_3(vec![instance], 2) };
    assert_eq!(appended(&left_healed, healed_again, [0x24; 32]).err(), Some(Refused::Binding), "nor a second self-heal");
    assert_eq!(appended(&left_healed, switch_4(vec![instance], 2), [0x24; 32]).err(), Some(Refused::Binding), "nor a switch inside its window");
    let inside = appended(&left_healed, switch_4(vec![erin], 2), [0x24; 32]).unwrap();
    let rebuilt_between = Rotation { n: 4, m: 5, s: Some(4), ..switch_3(vec![instance]) };
    let closing = appended(&inside, rebuilt_between, [0x25; 32]).unwrap();
    assert_eq!(closing.latest_ender(&f).map(|(s, _)| s), Some(10), "after a rebuild came between, a switch closes");
    assert!(closing.suspended(&e) && closing.latest_ender(&e).is_none(), "and e, suspended inside the window, waits for her end");
    let closed = appended(&left_healed, switch_4(vec![instance], 4), [0x24; 32]).unwrap();
    assert_eq!(closed.latest_ender(&f).map(|(s, _)| s), Some(9), "the key change that closes the window is the closer");
    let again = Rotation { n: 4, m: 5, s: Some(4), ..switch_3(vec![instance]) };
    assert_eq!(appended(&closed, again, [0x25; 32]).err(), Some(Refused::Binding), "taken once");
    let bridged = appended(&left, heal_3(vec![], 3), [0x23; 32]).unwrap();
    assert_eq!(bridged.latest_ender(&f), None, "a bridge's self-heal rebuilds but writes no tombstone");
    let after_bridge = appended(&bridged, switch_4(vec![instance], 3), [0x24; 32]).unwrap();
    assert_eq!(after_bridge.latest_ender(&f).map(|(s, _)| s), Some(9), "the next switch, outside any window, closes");
}

#[test]
fn a_closing_entry_lists_every_instance_waiting_for_its_closer() {
    let (roster, instance) = f_joined();
    let f = account_ref(ACCOUNT_F);
    let erin = genesis_instance(&prev(&chain()[..1]), &account_ref(ACCOUNT_E));
    let mut left = roster.clone();
    left.append(&leave(&roster, f, instance, &f_key())).unwrap();

    assert_eq!(appended(&left, switch_3(vec![]), [0x23; 32]).err(), Some(Refused::Binding), "a closing switch that leaves the leaver out");
    let removal = Rotation { kind: REMOVAL, live: 3, claim_secret_hash: Some(CLAIM_SECRET_HASH), ..switch_3(vec![erin]) };
    assert_eq!(appended(&left, removal.clone(), [0x23; 32]).err(), Some(Refused::Binding), "a removal too");
    let mut both = vec![erin, instance];
    both.sort();
    assert!(appended(&left, Rotation { instances: both, ..removal }, [0x23; 32]).is_ok());
    assert_eq!(appended(&left, switch_3(vec![instance]), [0x23; 32]).unwrap().latest_ender(&f).map(|(s, _)| s), Some(8));

    let healed = appended(&left, heal_3(vec![], 2), [0x23; 32]).unwrap();
    let inside = appended(&healed, switch_4(vec![], 2), [0x24; 32]).unwrap();
    let closing = Rotation { n: 4, m: 5, s: Some(5), ..switch_3(vec![]) };
    assert_eq!(appended(&inside, closing.clone(), [0x25; 32]).err(), Some(Refused::Binding), "the entry closing the window");
    let closed = appended(&inside, Rotation { instances: vec![instance], ..closing }, [0x25; 32]).unwrap();
    assert_eq!(closed.latest_ender(&f).map(|(s, _)| s), Some(10));

    let mut back = left.clone();
    let fresh = vouch_for(f, MEMBER, &back, &device());
    back.append(&signed(&next(&back, Body::Member(joiner_at(2, MEMBER, fresh))), &f_key(), vec![])).unwrap();
    assert!(appended(&back, switch_3(vec![]), [0x23; 32]).is_ok(), "an instance its account's later one followed never waits");
}

#[test]
fn a_plain_staged_rewrite_signed_as_a_removal_naming_no_live_instance_moves_live_to_m() {
    let (roster, instance) = f_joined();
    let (e, f) = (account_ref(ACCOUNT_E), account_ref(ACCOUNT_F));
    let plain = Rotation { kind: REMOVAL, live: 3, claim_secret_hash: Some(CLAIM_SECRET_HASH), ..switch_3(vec![]) };
    let manifested = Rotation { claim_secret_hash: None, s: Some(3), ..plain.clone() };
    let above = Rotation { n: 3, m: 4, head_n: HEAD_2, live: 3, ..switch_3(vec![]) };

    for rewrite in [plain.clone(), manifested] {
        assert!(entry(5, [0x01; 32], Body::Rotation(rewrite.clone())).bytes().is_ok());
        let rewritten = appended(&roster, rewrite, [0x23; 32]).unwrap();
        assert!(rewritten.live(&e) && rewritten.live(&f) && !rewritten.suspended(&e) && !rewritten.suspended(&f), "ends and suspends nothing");
        assert!(appended(&rewritten, above.clone(), [0x24; 32]).is_ok(), "live moved to 3");
        assert_eq!(appended(&rewritten, Rotation { live: 0, ..above.clone() }, [0x24; 32]).err(), Some(Refused::Live));
    }
    assert_eq!(appended(&roster, Rotation { live: 0, ..plain.clone() }, [0x23; 32]).err(), Some(Refused::Live), "its live is its own m");

    let mut left = roster.clone();
    left.append(&leave(&roster, f, instance, &f_key())).unwrap();
    assert_eq!(appended(&left, plain.clone(), [0x23; 32]).err(), Some(Refused::Binding), "a closing one still lists the waiting instance");
    let closing = appended(&left, Rotation { instances: vec![instance], ..plain }, [0x23; 32]).unwrap();
    assert_eq!(closing.latest_ender(&f).map(|(s, _)| s), Some(8));
    assert!(appended(&closing, above, [0x24; 32]).is_ok());
}

#[test]
fn only_a_leave_ended_instance_waits_for_its_closer() {
    let (roster, instance) = f_joined();
    let erin = genesis_instance(&prev(&chain()[..1]), &account_ref(ACCOUNT_E));
    let removal = Rotation { kind: REMOVAL, n: 3, m: 4, live: 4, s: Some(4), ..switch_3(vec![erin]) };

    let healed = appended(&roster, heal_3(vec![instance], 2), [0x23; 32]).unwrap();
    assert!(healed.waiting().is_empty());
    assert!(appended(&healed, removal.clone(), [0x24; 32]).is_ok(), "an instance a self-heal's listing suspended need not be listed");

    let mut left = roster.clone();
    left.append(&leave(&roster, account_ref(ACCOUNT_F), instance, &f_key())).unwrap();
    let left_healed = appended(&left, heal_3(vec![], 2), [0x23; 32]).unwrap();
    assert_eq!(appended(&left_healed, removal.clone(), [0x24; 32]).err(), Some(Refused::Binding), "a leave-ended one must");
    let mut both = vec![erin, instance];
    both.sort();
    assert!(appended(&left_healed, Rotation { instances: both, ..removal }, [0x24; 32]).is_ok());
}

#[test]
fn a_window_a_switch_opened_takes_no_closing_listing() {
    let (roster, instance) = f_joined();
    let switched = appended(&roster, Rotation { s: Some(2), ..switch_3(vec![]) }, [0x23; 32]).unwrap();
    let mut left = switched.clone();
    left.append(&leave(&switched, account_ref(ACCOUNT_F), instance, &f_key())).unwrap();
    assert_eq!(left.waiting(), vec![instance], "what a committing device lists");
    assert_eq!(appended(&left, switch_4(vec![instance], 2), [0x24; 32]).err(), Some(Refused::Binding), "a switch inside it listing the leaver");
    assert!(appended(&left, switch_4(vec![], 2), [0x24; 32]).is_ok());
}

#[test]
fn a_rotation_entrys_s_above_its_m_and_a_removals_s_other_than_its_m_are_malformed() {
    let switch_e = chain()[5].e.clone();
    assert!(Entry::read(&with_last_field(&switch_e, &[0, 0, 0, 4, 0, 0, 0, 2])).is_ok());
    assert_eq!(Entry::read(&with_last_field(&switch_e, &[0, 0, 0, 4, 0, 0, 0, 3])), Err(Malformed::Range), "the reader, from the entry alone");

    let switch_3 = Rotation { n: 2, m: 3, head_n: HEAD_2, ..switch(device_signer()) };
    let heal = Rotation { kind: SELF_HEAL, gap: Some((2, 2)), notice: Some((2, HEAD_2, 3)), ..switch_3.clone() };
    let repair = Rotation { kind: REPAIR, ..switch_3.clone() };
    for rotation in [switch_3.clone(), heal, repair] {
        assert_eq!(bound(Rotation { s: Some(3), ..rotation.clone() }), Ok(3));
        assert_eq!(bound(Rotation { s: Some(4), ..rotation.clone() }), Err(Malformed::Range), "{rotation:?}");
        assert_eq!(bound(Rotation { s: Some(i32::MAX as u32), ..rotation }), Err(Malformed::Range));
    }
    let removal = Rotation { kind: REMOVAL, live: 3, instances: vec![[0x0f; 32]], ..switch_3 };
    assert_eq!(bound(Rotation { s: Some(3), ..removal.clone() }), Ok(3));
    for s in [0, 2, 4] {
        assert_eq!(bound(Rotation { s: Some(s), ..removal.clone() }), Err(Malformed::Form), "a removal binding {s}");
    }
}

#[test]
fn a_committer_whose_head_ends_a_staged_recipient_draws_a_fresh_key() {
    let (roster, instance) = f_joined();
    let staged = [c_box_key(), f_box_key()];
    assert!(!roster.fresh_key_needed(&staged, &[]));
    assert!(roster.fresh_key_needed(&staged, &[instance]));
    assert!(!roster.fresh_key_needed(&[c_box_key()], &[instance]));
    let mut left = roster.clone();
    left.append(&leave(&roster, account_ref(ACCOUNT_F), instance, &f_key())).unwrap();
    assert!(left.fresh_key_needed(&staged, &[]));
    assert!(!left.fresh_key_needed(&[c_box_key()], &[]));
    let revoked = walked(&chain()).unwrap();
    assert!(revoked.burned(&c_box_key()) && !revoked.fresh_key_needed(&[c_box_key()], &[]));
}

#[test]
fn the_genesis_lists_its_memberships_in_join_order() {
    let (c, e) = (account_ref(ACCOUNT_C), account_ref(ACCOUNT_E));
    let joined_first = genesis_with(vec![(e, MEMBER), (c, ADMIN)]);
    let read = Entry::read(&joined_first.e).unwrap();
    assert_eq!(read.bytes(), Ok(joined_first.e.clone()));
    assert!(walked(&[joined_first]).is_ok());
    let (cert, cert_sig) = cert_of(&device(), &pik());
    let twice = entry(0, ZERO, Body::Genesis { memberships: vec![(c, ADMIN), (e, MEMBER), (c, MEMBER)], omitted: vec![], cert: cert.clone(), cert_sig: cert_sig.clone() });
    assert_eq!(twice.bytes(), Err(Malformed::Form));
    let unordered = entry(0, ZERO, Body::Genesis { memberships: vec![(c, ADMIN)], omitted: vec![account_ref(ACCOUNT_F), e], cert, cert_sig });
    assert_eq!(unordered.bytes(), Err(Malformed::Order));
}

#[test]
fn a_genesis_naming_or_omitting_a_link_only_ref_is_malformed() {
    let (c, link) = (account_ref(ACCOUNT_C), device_ref(Uuid::from_u128(0xd)));
    let (cert, cert_sig) = cert_of(&device(), &pik());
    let named = entry(0, ZERO, Body::Genesis { memberships: vec![(c, ADMIN), (link, MEMBER)], omitted: vec![], cert: cert.clone(), cert_sig: cert_sig.clone() });
    assert_eq!(named.bytes(), Err(Malformed::Form));
    let omitted = entry(0, ZERO, Body::Genesis { memberships: vec![(c, ADMIN)], omitted: vec![link], cert, cert_sig });
    assert_eq!(omitted.bytes(), Err(Malformed::Form));
    let role = Body::Role { signer: device_signer(), member: link, role: MEMBER };
    assert!(entry(4, [0x01; 32], role).bytes().is_ok(), "a role entry still names a link-only device");
}

/// A member entry as a link join with a random tag, naming the epoch the walk numbers at the head,
/// 1 before any rotation entry.
pub(crate) fn by_link(roster: &Roster, member: Member, key: &SigningKey) -> Signed {
    let join_epoch = Some(roster.rotations().last().map_or(1, |(_, rotation, _)| rotation.m));
    signed(&next(roster, Body::Member(Member { join_epoch, ..member })), key, vec![0x0a; 32])
}

pub(crate) fn link_member(device: &SigningKey) -> Member {
    let (x25519, kem) = box_key(&[0x0d; 32], PROJECT_1, 0);
    Member { member: device_ref(Uuid::from_u128(0xd)), signing_key: public(device), role: MEMBER, index: 0, x25519, kem, fetch: Some(fetch(&[0x0b; 32])), c_p: None, sealed: Some(SEALED), vouch: vec![], join_epoch: Some(1) }
}

fn erin_member(key: &SigningKey, role: u8) -> Member {
    let (x25519, kem) = box_key(&BOX_MASTER_KEY, PROJECT_1, 2);
    Member { member: account_ref(ACCOUNT_E), signing_key: public(key), role, index: 2, x25519, kem, fetch: None, c_p: None, sealed: Some(SEALED), vouch: vec![], join_epoch: None }
}

#[test]
fn the_last_admins_end_makes_the_first_started_account_instance_admin() {
    let (c, e, f) = (account_ref(ACCOUNT_C), account_ref(ACCOUNT_E), account_ref(ACCOUNT_F));
    let d = device_ref(Uuid::from_u128(0xd));
    let (d_key, e_pik) = (SigningKey::from_seed(&[0x42; 32]), SigningKey::from_seed(&[0x40; 32]));
    let mut roster = walked(&[genesis()]).unwrap();
    let carol = genesis_instance(&roster.hashes[0], &c);
    let erin = genesis_instance(&roster.hashes[0], &e);
    roster.append(&by_link(&roster, link_member(&d_key), &d_key)).unwrap();
    let vouch = vouch_for(f, MEMBER, &roster, &device());
    let f_instance = roster.append(&signed(&next(&roster, Body::Member(joiner(MEMBER, vouch))), &f_key(), vec![])).unwrap();
    roster.append(&leave(&roster, c, carol, &pik())).unwrap();
    assert_eq!((roster.role(&c), roster.role(&e), roster.role(&d), roster.role(&f)), (None, Some(ADMIN), Some(MEMBER), Some(MEMBER)));
    assert_eq!(roster.clone().append(&signed(&next(&roster, Body::Member(erin_member(&e_pik, MEMBER))), &e_pik, vec![])), Err(Refused::Role));
    roster.append(&signed(&next(&roster, Body::Member(erin_member(&e_pik, ADMIN))), &e_pik, vec![])).unwrap();
    roster.append(&leave(&roster, e, erin, &e_pik)).unwrap();
    assert_eq!((roster.role(&d), roster.role(&f)), (Some(MEMBER), Some(ADMIN)));
    roster.append(&leave(&roster, f, f_instance, &f_key())).unwrap();
    assert_eq!(roster.role(&d), Some(MEMBER));
    assert!(!roster.live(&f));
}

#[test]
fn a_step_down_a_suspension_and_a_re_join_follow_the_succession() {
    let (c, e, f) = (account_ref(ACCOUNT_C), account_ref(ACCOUNT_E), account_ref(ACCOUNT_F));
    let step_down = |roster: &Roster| signed(&next(roster, Body::Role { signer: device_signer(), member: c, role: MEMBER }), &device(), vec![]);
    let mut roster = walked(&[genesis()]).unwrap();
    roster.append(&step_down(&roster)).unwrap();
    assert_eq!((roster.role(&c), roster.role(&e)), (Some(MEMBER), Some(ADMIN)));
    let mut alone = walked(&[genesis_with(vec![(c, ADMIN)])]).unwrap();
    alone.append(&step_down(&alone)).unwrap();
    assert_eq!(alone.role(&c), Some(MEMBER));

    let mut reset = c_and_e();
    let carol = genesis_instance(&reset.hashes[0], &c);
    reset.append(&by_e(&reset, Rotation { boxes: vec![(e_box_key(), BOX_HASH)], instances: vec![carol], ..switch(device_signer()) }, EPOCH_2_KEY)).unwrap();
    assert_eq!((reset.role(&c), reset.role(&e)), (Some(ADMIN), Some(MEMBER)), "a suspension keeps the role and makes no heir");
    assert!(reset.suspended(&c));

    let e_pik = e_pik();
    let mut rejoined = walked(&[genesis()]).unwrap();
    let vouch = vouch_for(f, MEMBER, &rejoined, &device());
    rejoined.append(&signed(&next(&rejoined, Body::Member(joiner(MEMBER, vouch))), &f_key(), vec![])).unwrap();
    let carol = genesis_instance(&rejoined.hashes[0], &c);
    rejoined.append(&leave(&rejoined, c, carol, &pik())).unwrap();
    let (x25519, kem) = box_key(&BOX_MASTER_KEY, PROJECT_1, 3);
    let back = Member { role: MEMBER, index: 3, x25519, kem, ..carol_member() };
    rejoined.append(&by_link(&rejoined, back, &pik())).unwrap();
    rejoined.append(&signed(&next(&rejoined, Body::Member(erin_member(&e_pik, ADMIN))), &e_pik, vec![])).unwrap();
    let erin = genesis_instance(&rejoined.hashes[0], &e);
    rejoined.append(&leave(&rejoined, e, erin, &e_pik)).unwrap();
    assert_eq!((rejoined.role(&f), rejoined.role(&c)), (Some(ADMIN), Some(MEMBER)));
}

#[test]
fn a_leave_is_signed_by_the_instances_current_key() {
    let c = account_ref(ACCOUNT_C);
    let mut revoked = walked(&compromise_commit()).unwrap();
    let carol = genesis_instance(&revoked.hashes[0], &c);
    assert_eq!(revoked.clone().append(&leave(&revoked, c, carol, &pik())), Err(Refused::Signature));
    assert_eq!(revoked.leave_entry(&c), Some(next(&revoked, Body::Leave { member: c, instance: carol })));
    revoked.append(&leave(&revoked, c, carol, &new_pik())).unwrap();
    assert!(!revoked.live(&c));

    let d_key = SigningKey::from_seed(&[0x42; 32]);
    let d = device_ref(Uuid::from_u128(0xd));
    let mut roster = walked(&[genesis()]).unwrap();
    let d_instance = roster.append(&by_link(&roster, link_member(&d_key), &d_key)).unwrap();
    let (x25519, kem) = box_key(&[0x0d; 32], PROJECT_1, 0);
    let d_box_key = shared::box_key_hash(&x25519, &kem);
    assert_eq!(roster.clone().append(&leave(&roster, d, d_instance, &f_key())), Err(Refused::Signature));
    roster.append(&leave(&roster, d, d_instance, &d_key)).unwrap();
    assert!(!roster.live(&d) && roster.burned(&d_box_key));
}

#[test]
fn a_replaced_box_key_is_burned_and_left_out_of_coverage() {
    let (mut roster, _) = f_joined();
    let old = f_box_key();
    let (x25519, kem) = box_key(&BOX_MASTER_KEY, PROJECT_1, 2);
    let new = shared::box_key_hash(&x25519, &kem);
    let replacing = Member { index: 2, x25519, kem, vouch: vec![], ..joiner(MEMBER, vec![]) };
    roster.append(&signed(&next(&roster, Body::Member(replacing)), &f_key(), vec![])).unwrap();
    assert!(roster.burned(&old) && !roster.burned(&new));
    let expected = { let mut keys = vec![c_box_key(), new]; keys.sort(); keys };
    assert_eq!(roster.coverage(7, &[], |_| None), Some(expected));
}

#[test]
fn a_certificate_counts_only_in_the_instance_it_was_written_in() {
    let (e, f) = (account_ref(ACCOUNT_E), account_ref(ACCOUNT_F));
    let (e_pik, e_device, reset_pik) = (SigningKey::from_seed(&[0x40; 32]), SigningKey::from_seed(&[0x41; 32]), SigningKey::from_seed(&[0x43; 32]));
    let e_cert = |pik: &SigningKey| {
        let cert = cert_bytes(&Cert { project: PROJECT_1, account: ACCOUNT_E, device_key: public(&e_device), project_identity_key: public(pik), ext: vec![] }).unwrap();
        let cert_sig = pik.sign_for_vectors(IDENTITY_CONTEXT, &cert, RND).unwrap().to_bytes();
        (cert, cert_sig)
    };
    let e_signer = signer(&public(&e_device));
    let f_by_e = |roster: &Roster| signed(&next(roster, Body::Member(joiner(MEMBER, vouch_for(f, MEMBER, roster, &e_device)))), &f_key(), vec![]);
    let (payload, ids) = ([0x20; 256], [Field::Id(Uuid::from_u128(0xa))]);
    let expense = crate::v2_sig::Blob { project: PROJECT_1, slot: "expense", ids: &ids, rev: Some(1), payload: &payload };
    let version_by_e = |roster: &Roster| {
        let unsigned = crate::v2_sig::SigPlain { kind: crate::v2_sig::Kind::Row, author: e, signer: e_signer, seq: 1, parent: ZERO, roster_head: roster.head().unwrap().1, ext: vec![], signature: vec![] };
        let version = crate::v2_sig::sign(&expense, unsigned, &e_device).unwrap();
        crate::v2_sig::verify(&expense, &crate::v2_sig::sig_plain_bytes(&version).unwrap(), roster, None, None).map(|checked| checked.standing)
    };
    let mut roster = walked(&[genesis()]).unwrap();
    roster.append(&signed(&next(&roster, Body::Member(erin_member(&e_pik, MEMBER))), &e_pik, vec![])).unwrap();
    let (cert, cert_sig) = e_cert(&e_pik);
    roster.append(&signed(&next(&roster, Body::Device { cert, cert_sig }), &e_device, vec![])).unwrap();
    assert!(roster.clone().append(&f_by_e(&roster)).is_ok());
    let (before_reset, _) = roster.head().unwrap();
    let erin = genesis_instance(&roster.hashes[0], &e);
    roster.append(&tagged(&roster, Rotation { boxes: vec![], instances: vec![erin], ..switch(device_signer()) }, &device(), EPOCH_2_KEY)).unwrap();
    let vouch = vouch_for(e, MEMBER, &roster, &device());
    roster.append(&signed(&next(&roster, Body::Member(Member { vouch, index: 3, x25519: member_key(3).0, kem: member_key(3).1, ..erin_member(&reset_pik, MEMBER) })), &reset_pik, vec![])).unwrap();
    let (cert, cert_sig) = e_cert(&e_pik);
    assert_eq!(roster.clone().append(&signed(&next(&roster, Body::Device { cert, cert_sig }), &e_device, vec![])), Err(Refused::Binding));
    let (s, _) = roster.head().unwrap();
    assert!(!roster.still_live(before_reset, &e) && roster.still_live(s, &e));
    assert_eq!(roster.signer_at(s, &e_signer), None);
    assert_eq!(version_by_e(&roster), Err(crate::v2_sig::Refused::Signer));
    assert_eq!(roster.clone().append(&f_by_e(&roster)), Err(Refused::Proof));
    let switch_by_e = Rotation { n: 2, m: 3, head_n: HEAD_2, ..switch(e_signer) };
    assert_eq!(roster.clone().append(&tagged(&roster, switch_by_e, &e_device, [0x23; 32])), Err(Refused::Signer));

    let (cert, cert_sig) = e_cert(&reset_pik);
    roster.append(&signed(&next(&roster, Body::Device { cert, cert_sig }), &e_device, vec![])).unwrap();
    assert!(roster.signer_at(s + 1, &e_signer).is_some());
    assert_eq!(version_by_e(&roster), Ok(crate::v2_sig::Standing::Verified));
    assert!(roster.append(&f_by_e(&roster)).is_ok());
}

#[test]
fn still_live_holds_only_for_the_instance_live_at_its_position() {
    let (e, f, d) = (account_ref(ACCOUNT_E), account_ref(ACCOUNT_F), device_ref(Uuid::from_u128(0xd)));
    let d_key = SigningKey::from_seed(&[0x42; 32]);
    let (mut roster, f_instance) = f_joined();
    assert!(!roster.still_live(5, &f) && roster.still_live(6, &f) && roster.still_live(0, &e));
    assert!(!roster.still_live(7, &f));
    let d_instance = roster.append(&by_link(&roster, link_member(&d_key), &d_key)).unwrap();
    assert!(!roster.still_live(6, &d) && roster.still_live(7, &d));
    roster.append(&leave(&roster, f, f_instance, &f_key())).unwrap();
    let back = signed(&next(&roster, Body::Member(joiner_at(2, MEMBER, vouch_for(f, MEMBER, &roster, &device())))), &f_key(), vec![]);
    roster.append(&back).unwrap();
    assert!(!roster.still_live(6, &f) && roster.still_live(9, &f));
    roster.append(&leave(&roster, d, d_instance, &d_key)).unwrap();
    assert!(!roster.still_live(7, &d) && !roster.still_live(10, &d));
}

#[test]
fn the_sole_members_re_join_commit_carries_its_device_entry() {
    let c = account_ref(ACCOUNT_C);
    let mut roster = walked(&[genesis_with(vec![(c, ADMIN)])]).unwrap();
    roster.append(&signed(&next(&roster, Body::Member(carol_member())), &pik(), vec![])).unwrap();
    let (cert, cert_sig) = cert_of(&device(), &pik());
    assert_eq!(roster.device_entry(&cert, &cert_sig), None);
    let carol = genesis_instance(&roster.hashes[0], &c);
    roster.append(&leave(&roster, c, carol, &pik())).unwrap();
    assert_eq!(roster.device_entry(&cert, &cert_sig), None);
    let (x25519, kem) = box_key(&BOX_MASTER_KEY, PROJECT_1, 3);
    roster.append(&by_link(&roster, Member { role: MEMBER, index: 3, x25519, kem, ..carol_member() }, &pik())).unwrap();
    assert_eq!(roster.clone().append(&tagged(&roster, switch(device_signer()), &device(), EPOCH_2_KEY)), Err(Refused::Signer));
    let (other, other_sig) = cert_of(&device(), &new_pik());
    assert_eq!(roster.device_entry(&other, &other_sig), None);
    let device_entry = roster.device_entry(&cert, &cert_sig).unwrap();
    assert_eq!(device_entry, next(&roster, Body::Device { cert: cert.clone(), cert_sig: cert_sig.clone() }));
    roster.append(&signed(&device_entry, &device(), vec![])).unwrap();
    assert_eq!(roster.device_entry(&cert, &cert_sig), None);
    roster.append(&tagged(&roster, boxed(&[member_key(3).2], switch(device_signer())), &device(), EPOCH_2_KEY)).unwrap();
}

fn e_pik() -> SigningKey {
    SigningKey::from_seed(&[0x40; 32])
}

fn e_device() -> SigningKey {
    SigningKey::from_seed(&[0x41; 32])
}

fn e_box_key() -> [u8; 32] {
    let (x25519, kem) = box_key(&BOX_MASTER_KEY, PROJECT_1, 2);
    shared::box_key_hash(&x25519, &kem)
}

/// The genesis, c's member entry, e's member entry and e's device: c admin and e member, each
/// with a key and a device that signs.
fn c_and_e() -> Roster {
    let mut roster = walked(&[genesis()]).unwrap();
    roster.append(&signed(&next(&roster, Body::Member(carol_member())), &pik(), vec![])).unwrap();
    roster.append(&signed(&next(&roster, Body::Member(erin_member(&e_pik(), MEMBER))), &e_pik(), vec![])).unwrap();
    let cert = cert_bytes(&Cert { project: PROJECT_1, account: ACCOUNT_E, device_key: public(&e_device()), project_identity_key: public(&e_pik()), ext: vec![] }).unwrap();
    let cert_sig = e_pik().sign_for_vectors(IDENTITY_CONTEXT, &cert, RND).unwrap().to_bytes();
    roster.append(&signed(&next(&roster, Body::Device { cert, cert_sig }), &e_device(), vec![])).unwrap();
    roster
}

fn by_e(roster: &Roster, rotation: Rotation, k_m: [u8; 32]) -> Signed {
    tagged(roster, Rotation { signer: signer(&public(&e_device())), ..rotation }, &e_device(), k_m)
}

fn carol_at(index: u32, key: &SigningKey, role: u8) -> Member {
    let (x25519, kem) = box_key(&BOX_MASTER_KEY, PROJECT_1, index);
    Member { signing_key: public(key), role, index, x25519, kem, ..carol_member() }
}

#[test]
fn after_a_reset_the_sole_members_commit_re_enters_then_certifies_then_switches() {
    let c = account_ref(ACCOUNT_C);
    let mut roster = walked(&[genesis_with(vec![(c, ADMIN)])]).unwrap();
    roster.append(&signed(&next(&roster, Body::Member(carol_member())), &pik(), vec![])).unwrap();
    let carol = genesis_instance(&roster.hashes[0], &c);
    roster.append(&by_link(&roster, carol_at(3, &new_pik(), MEMBER), &new_pik())).unwrap();
    assert!(roster.live(&c) && !roster.still_live(1, &c) && roster.burned(&c_box_key()), "its join tag ends the running instance");
    assert_eq!(roster.role(&c), Some(MEMBER), "under a new key it regains nothing and is never heir");
    assert!(roster.latest_ender(&c).is_none() && roster.waiting().is_empty());
    assert_eq!(roster.clone().append(&tagged(&roster, switch(device_signer()), &device(), EPOCH_2_KEY)), Err(Refused::Signer));
    let (cert, cert_sig) = cert_of(&device(), &new_pik());
    roster.append(&signed(&roster.device_entry(&cert, &cert_sig).unwrap(), &device(), vec![])).unwrap();
    let (.., c_new) = member_key(3);
    let closing = boxed(&[c_new], Rotation { instances: vec![carol], ..switch(device_signer()) });
    assert_eq!(roster.clone().append(&tagged(&roster, closing, &device(), EPOCH_2_KEY)), Err(Refused::Binding), "the switch closes no row of the earlier instance");
    roster.append(&tagged(&roster, boxed(&[c_new], switch(device_signer())), &device(), EPOCH_2_KEY)).unwrap();
}

#[test]
fn a_non_removal_listing_suspends_its_instance_until_its_own_member_entry_lifts_it() {
    let (c, e) = (account_ref(ACCOUNT_C), account_ref(ACCOUNT_E));
    let roster = c_and_e();
    let carol = genesis_instance(&roster.hashes[0], &c);
    let mut suspended = roster.clone();
    suspended.append(&by_e(&roster, Rotation { boxes: vec![(e_box_key(), BOX_HASH)], instances: vec![carol], ..switch(device_signer()) }, EPOCH_2_KEY)).unwrap();
    assert!(suspended.live(&c) && suspended.suspended(&c) && suspended.still_live(1, &c));
    assert_eq!((suspended.role(&c), suspended.role(&e)), (Some(ADMIN), Some(MEMBER)), "her role kept, no heir made");
    assert!(suspended.burned(&c_box_key()) && !suspended.burned(&e_box_key()));
    assert_eq!(suspended.coverage(4, &[], |_| None), Some(vec![e_box_key()]));
    assert!(suspended.waiting().is_empty());
    suspended.append(&by_e(&suspended, boxing(&[e_box_key()], vec![carol]), [0x23; 32])).unwrap();
    assert!(suspended.suspended(&c) && suspended.role(&c) == Some(ADMIN), "a second listing changes nothing");

    let (x25519, kem) = box_key(&BOX_MASTER_KEY, PROJECT_1, 3);
    let lifted = shared::box_key_hash(&x25519, &kem);
    suspended.append(&signed(&next(&suspended, Body::Member(carol_at(3, &pik(), ADMIN))), &pik(), vec![])).unwrap();
    assert!(!suspended.suspended(&c) && suspended.still_live(1, &c), "repaired in place");
    assert!(suspended.burned(&c_box_key()) && !suspended.burned(&lifted));
    let (s, _) = suspended.head().unwrap();
    let mut boxed = vec![e_box_key(), lifted];
    boxed.sort();
    assert_eq!(suspended.coverage(s, &[], |_| None), Some(boxed), "a rescue box reaches her new key");
}

#[test]
fn a_removal_ends_only_the_instances_its_admin_picks() {
    let (e, f) = (account_ref(ACCOUNT_E), account_ref(ACCOUNT_F));
    let mut roster = c_and_e();
    let erin = genesis_instance(&roster.hashes[0], &e);
    let f_instance = roster.append(&signed(&next(&roster, Body::Member(joiner(MEMBER, vouch_for(f, MEMBER, &roster, &device())))), &f_key(), vec![])).unwrap();
    roster.append(&by_e(&roster, Rotation { instances: vec![f_instance], ..switch(device_signer()) }, EPOCH_2_KEY)).unwrap();
    assert!(roster.suspended(&f));
    let removal = Rotation { kind: REMOVAL, live: 3, claim_secret_hash: Some(CLAIM_SECRET_HASH), ..switch_3(vec![erin]) };
    roster.append(&tagged(&roster, removal, &device(), [0x23; 32])).unwrap();
    assert!(!roster.live(&e) && roster.suspended(&f), "f, not picked, stays suspended");
    let removal = Rotation { kind: REMOVAL, n: 3, m: 4, live: 4, claim_secret_hash: Some(CLAIM_SECRET_HASH), ..switch_3(vec![f_instance]) };
    roster.append(&tagged(&roster, removal, &device(), [0x24; 32])).unwrap();
    assert!(!roster.live(&f) && roster.waiting().is_empty());
    assert_eq!(roster.latest_ender(&f).map(|(s, _)| s), Some(7));
}

#[test]
fn a_re_entry_by_vouch_ends_its_accounts_running_instance_and_neither_it_nor_its_voucher_is_heir() {
    let (c, e, f, d) = (account_ref(ACCOUNT_C), account_ref(ACCOUNT_E), account_ref(ACCOUNT_F), device_ref(Uuid::from_u128(0xd)));
    let d_key = SigningKey::from_seed(&[0x42; 32]);
    let mut roster = c_and_e();
    roster.append(&signed(&next(&roster, Body::Member(joiner(MEMBER, vouch_for(f, MEMBER, &roster, &device())))), &f_key(), vec![])).unwrap();
    roster.append(&by_link(&roster, link_member(&d_key), &d_key)).unwrap();
    let again = by_link(&roster, link_member(&d_key), &d_key);
    assert_eq!(roster.clone().append(&again), Err(Refused::Binding), "a link-only device starts one only where none of its own is live");

    let vouch = vouch_for(c, MEMBER, &roster, &e_device());
    roster.append(&signed(&next(&roster, Body::Member(Member { vouch, c_p: None, ..carol_at(3, &new_pik(), MEMBER) })), &new_pik(), vec![])).unwrap();
    let (s, _) = roster.head().unwrap();
    assert!(roster.live(&c) && !roster.still_live(1, &c) && roster.still_live(s, &c));
    assert!(roster.burned(&c_box_key()));
    assert_eq!(roster.signer_at(s, &device_signer()), None, "the earlier instance's certificate counts no more");
    assert_eq!((roster.role(&c), roster.role(&e), roster.role(&f), roster.role(&d)), (Some(MEMBER), Some(MEMBER), Some(ADMIN), Some(MEMBER)));
    assert!(roster.latest_ender(&c).is_none() && roster.waiting().is_empty());
}

#[test]
fn the_last_admins_account_regains_it_under_the_same_project_identity_key() {
    let (c, d) = (account_ref(ACCOUNT_C), device_ref(Uuid::from_u128(0xd)));
    let d_key = SigningKey::from_seed(&[0x42; 32]);
    let mut roster = walked(&[genesis_with(vec![(c, ADMIN)])]).unwrap();
    roster.append(&signed(&next(&roster, Body::Member(carol_member())), &pik(), vec![])).unwrap();
    roster.append(&by_link(&roster, link_member(&d_key), &d_key)).unwrap();
    roster.append(&leave(&roster, c, genesis_instance(&roster.hashes[0], &c), &pik())).unwrap();
    assert_eq!(roster.role(&d), Some(MEMBER), "no admin left");
    let back = |roster: &Roster, key: &SigningKey| by_link(roster, carol_at(3, key, MEMBER), key);
    let mut reset = roster.clone();
    reset.append(&back(&reset, &new_pik())).unwrap();
    assert_eq!(reset.role(&c), Some(MEMBER), "not under a new key");
    roster.append(&back(&roster, &pik())).unwrap();
    assert_eq!((roster.role(&c), roster.role(&d)), (Some(ADMIN), Some(MEMBER)));
    let continuing = |roster: &Roster, role: u8| signed(&next(roster, Body::Member(carol_at(4, &pik(), role))), &pik(), vec![]);
    assert_eq!(roster.clone().append(&continuing(&roster, MEMBER)), Err(Refused::Role), "its next member entry carries role 2");
    roster.append(&continuing(&roster, ADMIN)).unwrap();
}

fn suspend_c(roster: &mut Roster) -> [u8; 32] {
    let carol = genesis_instance(&roster.hashes[0], &account_ref(ACCOUNT_C));
    roster.append(&by_e(roster, Rotation { boxes: vec![(e_box_key(), BOX_HASH)], instances: vec![carol], ..switch(device_signer()) }, EPOCH_2_KEY)).unwrap();
    carol
}

#[test]
fn a_suspended_admins_same_key_re_entry_still_counts_the_open_case_of_37_104() {
    let (c, e) = (account_ref(ACCOUNT_C), account_ref(ACCOUNT_E));
    let mut suspended = c_and_e();
    suspend_c(&mut suspended);
    suspended.append(&by_link(&suspended, carol_at(3, &pik(), MEMBER), &pik())).unwrap();
    assert!(!suspended.still_live(1, &c) && !suspended.suspended(&c));
    assert_eq!((suspended.role(&c), suspended.role(&e)), (Some(ADMIN), Some(MEMBER)), "kept as today until the owner decides backlog 37.104");
}

#[test]
fn a_suspended_instance_signs_only_its_own_leave_and_its_lift() {
    let (c, e, f) = (account_ref(ACCOUNT_C), account_ref(ACCOUNT_E), account_ref(ACCOUNT_F));
    let mut roster = c_and_e();
    let erin = genesis_instance(&roster.hashes[0], &e);
    let vouched_before = vouch_for(f, MEMBER, &roster, &device());
    let carol = suspend_c(&mut roster);
    assert!(roster.suspended(&c));
    let by_c = |roster: &Roster, body: Body, key: &SigningKey| signed(&next(roster, body), key, vec![]);
    let (cert, cert_sig) = cert_of(&second_device(), &pik());
    let removal = Rotation { kind: REMOVAL, live: 3, boxes: vec![], claim_secret_hash: Some(CLAIM_SECRET_HASH), ..switch_3(vec![erin]) };
    let refused = [
        (by_c(&roster, Body::Role { signer: device_signer(), member: e, role: ADMIN }, &device()), Refused::Signer, "a role entry"),
        (by_c(&roster, Body::Format { signer: device_signer(), min: 2 }, &device()), Refused::Signer, "a format entry"),
        (by_c(&roster, Body::Device { cert, cert_sig }, &second_device()), Refused::Signer, "a device entry"),
        (tagged(&roster, boxing(&[e_box_key()], vec![]), &device(), [0x23; 32]), Refused::Signer, "a switch"),
        (tagged(&roster, removal, &device(), [0x23; 32]), Refused::Signer, "a removal"),
        (by_c(&roster, Body::Member(joiner(MEMBER, vouch_for(f, MEMBER, &roster, &device()))), &f_key()), Refused::Proof, "a vouch signed while suspended"),
        (by_c(&roster, Body::Member(joiner(MEMBER, vouched_before)), &f_key()), Refused::Proof, "a vouch counted while its voucher is suspended"),
    ];
    for (entry, expected, why) in refused {
        assert_eq!(roster.clone().append(&entry), Err(expected), "{why}");
    }
    let mut left = roster.clone();
    left.append(&leave(&roster, c, carol, &pik())).unwrap();
    assert!(!left.live(&c), "its own leave counts");
    roster.append(&signed(&next(&roster, Body::Member(carol_at(3, &pik(), ADMIN))), &pik(), vec![])).unwrap();
    assert!(!roster.suspended(&c), "so does its lift");
    roster.append(&by_c(&roster, Body::Role { signer: device_signer(), member: e, role: ADMIN }, &device())).unwrap();
}

#[test]
fn a_key_changed_re_entry_ends_a_running_instance_by_vouch_only_outside_r4s_sole_case_and_the_last_admin_key() {
    let (c, e, f, d) = (account_ref(ACCOUNT_C), account_ref(ACCOUNT_E), account_ref(ACCOUNT_F), device_ref(Uuid::from_u128(0xd)));
    let (forged, forged_e, d_key) = (SigningKey::from_seed(&[0x44; 32]), SigningKey::from_seed(&[0x45; 32]), SigningKey::from_seed(&[0x42; 32]));
    let roster = c_and_e();
    assert_eq!(roster.clone().append(&by_link(&roster, carol_at(3, &forged, MEMBER), &forged)), Err(Refused::Proof), "beside e's live instance");
    let (x25519, kem, _) = member_key(4);
    assert_eq!(roster.clone().append(&by_link(&roster, Member { index: 4, x25519, kem, ..erin_member(&forged_e, MEMBER) }, &forged_e)), Err(Refused::Proof), "e never held admin");
    let mut suspended = roster.clone();
    suspend_c(&mut suspended);
    assert_eq!(suspended.clone().append(&by_link(&suspended, carol_at(3, &forged, MEMBER), &forged)), Err(Refused::Proof), "suspended or not");

    let forged_end = |roster: &mut Roster| {
        let vouch = vouch_for(c, MEMBER, roster, &e_device());
        roster.append(&signed(&next(roster, Body::Member(Member { vouch, c_p: None, ..carol_at(3, &forged, MEMBER) })), &forged, vec![])).unwrap();
    };
    let mut vouched = roster.clone();
    forged_end(&mut vouched);
    assert!(!vouched.still_live(1, &c));
    assert_eq!((vouched.role(&c), vouched.role(&e)), (Some(MEMBER), Some(MEMBER)), "by vouch, neither the new instance nor its voucher heir");
    vouched.append(&by_link(&vouched, carol_at(5, &pik(), MEMBER), &pik())).unwrap();
    assert_eq!((vouched.role(&c), vouched.role(&e)), (Some(ADMIN), Some(MEMBER)), "her own key returns by link, regaining the role where no account instance is admin");

    let mut with_f = roster.clone();
    with_f.append(&signed(&next(&with_f, Body::Member(joiner(MEMBER, vouch_for(f, MEMBER, &with_f, &device())))), &f_key(), vec![])).unwrap();
    forged_end(&mut with_f);
    assert_eq!((with_f.role(&c), with_f.role(&e), with_f.role(&f)), (Some(MEMBER), Some(MEMBER), Some(ADMIN)));
    with_f.append(&by_link(&with_f, carol_at(5, &pik(), MEMBER), &pik())).unwrap();
    assert_eq!((with_f.role(&c), with_f.role(&f)), (Some(MEMBER), Some(ADMIN)), "and stays member beside an admin");

    let mut alone = walked(&[genesis_with(vec![(c, ADMIN)])]).unwrap();
    alone.append(&signed(&next(&alone, Body::Member(carol_member())), &pik(), vec![])).unwrap();
    alone.append(&by_link(&alone, link_member(&d_key), &d_key)).unwrap();
    alone.append(&by_link(&alone, carol_at(3, &new_pik(), MEMBER), &new_pik())).unwrap();
    assert!(!alone.still_live(1, &c) && alone.live(&d), "R4's sole case, a link-only instance being no account");
}

#[test]
fn a_removed_admins_same_key_re_entry_regains_nothing() {
    let c = account_ref(ACCOUNT_C);
    let mut roster = walked(&[genesis_with(vec![(c, ADMIN)])]).unwrap();
    roster.append(&signed(&next(&roster, Body::Member(carol_member())), &pik(), vec![])).unwrap();
    let carol = genesis_instance(&roster.hashes[0], &c);
    let removal = Rotation { kind: REMOVAL, live: 2, boxes: vec![], instances: vec![carol], claim_secret_hash: Some(CLAIM_SECRET_HASH), ..switch(device_signer()) };
    roster.append(&tagged(&roster, removal, &device(), EPOCH_2_KEY)).unwrap();
    assert!(!roster.live(&c));
    roster.append(&by_link(&roster, carol_at(3, &pik(), MEMBER), &pik())).unwrap();
    assert_eq!(roster.role(&c), Some(MEMBER), "a removal's end never counts for the regain");
}

#[test]
fn a_join_tag_counts_only_under_the_key_of_the_epoch_it_names() {
    let c = account_ref(ACCOUNT_C);
    let (k_1, d_key, forged_key) = ([0x08; 32], SigningKey::from_seed(&[0x42; 32]), SigningKey::from_seed(&[0x44; 32]));
    let keys = |m: u32| [(1, k_1), (2, EPOCH_2_KEY)].into_iter().find(|(epoch, _)| *epoch == m).map(|(_, key)| key);
    let with_tag = |entry: &Entry, by: &SigningKey, k_e: Option<[u8; 32]>| {
        let mut out = signed(entry, by, vec![]);
        out.t = k_e.map_or([0x5a; 32], |k_e| join_tag(&k_e, &out.e, &out.sig)).to_vec();
        out
    };

    let roster = c_and_e();
    let d_join = next(&roster, Body::Member(link_member(&d_key)));
    for (k_e, anchored) in [(Some(k_1), Ok(())), (None, Err(Refused::Tag)), (Some(EPOCH_2_KEY), Err(Refused::Tag))] {
        let mut joined = roster.clone();
        joined.append(&with_tag(&d_join, &d_key, k_e)).unwrap();
        joined.append(&by_e(&joined, switch(device_signer()), EPOCH_2_KEY)).unwrap();
        assert_eq!(joined.anchored_in(keys, 2), anchored, "before the first key change, the epoch it names");
    }

    let mut switched = roster.clone();
    switched.append(&by_e(&roster, switch(device_signer()), EPOCH_2_KEY)).unwrap();
    let re_entry = next(&switched, Body::Member(Member { join_epoch: Some(2), ..carol_at(3, &forged_key, MEMBER) }));
    assert_eq!(switched.append(&with_tag(&re_entry, &forged_key, Some(EPOCH_2_KEY))), Err(Refused::Proof), "a holder of K_2 no longer ends the admin by link beside e (backlog 37.96 (i))");

    let alone = c_alone_switched();
    let re_entry = next(&alone, Body::Member(Member { join_epoch: Some(2), ..carol_at(3, &forged_key, MEMBER) }));
    let mut forged = alone.clone();
    forged.append(&with_tag(&re_entry, &forged_key, None)).unwrap();
    assert!(!forged.still_live(1, &c));
    assert_eq!(forged.anchored_in(keys, 2), Err(Refused::Tag), "in R4's sole case a server's random tag is refused by a holder of K_2");
    let mut honest = alone.clone();
    honest.append(&with_tag(&re_entry, &forged_key, Some(EPOCH_2_KEY))).unwrap();
    assert_eq!(honest.anchored_in(keys, 2), Ok(()));
}

#[test]
fn a_join_below_the_first_rotation_entry_stays_honest_once_a_removal_raises_live() {
    let k_1 = [0x08; 32];
    let keys = |m: u32| [(1, k_1), (2, EPOCH_2_KEY)].into_iter().find(|(epoch, _)| *epoch == m).map(|(_, key)| key);
    let d_key = SigningKey::from_seed(&[0x42; 32]);
    let mut roster = c_and_e();
    let mut join = signed(&next(&roster, Body::Member(link_member(&d_key))), &d_key, vec![]);
    join.t = join_tag(&k_1, &join.e, &join.sig).to_vec();
    roster.append(&join).unwrap();
    let erin = genesis_instance(&roster.hashes[0], &account_ref(ACCOUNT_E));
    let removal = Rotation { kind: REMOVAL, live: 2, boxes: vec![], instances: vec![erin], claim_secret_hash: Some(CLAIM_SECRET_HASH), ..switch(device_signer()) };
    roster.append(&tagged(&roster, removal, &device(), EPOCH_2_KEY)).unwrap();
    assert_eq!(roster.anchored_in(keys, 2), Ok(()), "numbered as the removal's n, never bounded by the live it raised (backlog 37.128)");
    let (s, _) = roster.head().unwrap();
    let (x25519, kem) = box_key(&[0x0d; 32], PROJECT_1, 0);
    assert!(roster.coverage(s, &[], keys).unwrap().contains(&shared::box_key_hash(&x25519, &kem)), "the box side takes the anchored chain's number, no bound of its own");

    let keys = |m: u32| [(1, k_1), (2, EPOCH_2_KEY), (3, [0x23; 32])].into_iter().find(|(epoch, _)| *epoch == m).map(|(_, key)| key);
    let mut roster = c_and_e();
    roster.append(&join).unwrap();
    roster.append(&by_e(&roster, switch(device_signer()), EPOCH_2_KEY)).unwrap();
    let removal = Rotation { kind: REMOVAL, n: 2, m: 3, head_n: HEAD_2, live: 3, boxes: vec![], instances: vec![erin], claim_secret_hash: Some(CLAIM_SECRET_HASH), ..switch(device_signer()) };
    roster.append(&tagged(&roster, removal, &device(), [0x23; 32])).unwrap();
    assert_eq!(roster.anchored_in(keys, 3), Ok(()), "a switch, then a removal: the join below the switch naming its n");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(16))]

    #[test]
    fn over_switches_removals_and_link_joins_only_the_walks_number_anchors(ops in proptest::collection::vec(0..3u8, 1..9usize), forged in any::<proptest::sample::Index>(), up in any::<bool>()) {
        let key = |e: u32| -> [u8; 32] { [0x60 + e as u8; 32] };
        let joiners: Vec<SigningKey> = (0..ops.len()).map(|i| SigningKey::from_seed(&[0x70 + i as u8; 32])).collect();
        let joins = ops.iter().filter(|op| **op == 0).count();
        let history = |forge: Option<usize>| -> Result<(), Refused> {
            let (mut roster, mut c, mut live, mut joined, mut count) = (c_and_e(), 1u32, 0u32, vec![], 0);
            let mut erin = Some(genesis_instance(&roster.hashes[0], &account_ref(ACCOUNT_E)));
            for (i, op) in ops.iter().enumerate() {
                let head_n = if c == 1 { ZERO } else { [0x80 + c as u8; 32] };
                let rotation = Rotation { n: c, m: c + 1, head_n, head_m: [0x81 + c as u8; 32], live, boxes: vec![], ..switch(device_signer()) };
                match op {
                    0 => {
                        let e = if forge == Some(count) { if up { c + 1 } else { c - 1 } } else { c };
                        count += 1;
                        let (x25519, kem) = box_key(&[0x30 + i as u8; 32], PROJECT_1, 0);
                        let member = Member { member: device_ref(Uuid::from_u128(0x100 + i as u128)), x25519, kem, join_epoch: Some(e), ..link_member(&joiners[i]) };
                        let mut entry = signed(&next(&roster, Body::Member(member)), &joiners[i], vec![]);
                        entry.t = join_tag(&key(e), &entry.e, &entry.sig).to_vec();
                        joined.push(roster.append(&entry)?);
                    }
                    _ => {
                        let removed = if *op == 2 { joined.pop().or_else(|| erin.take()) } else { None };
                        let rotation = match removed {
                            Some(instance) => {
                                live = c + 1;
                                Rotation { kind: REMOVAL, live, instances: vec![instance], claim_secret_hash: Some(CLAIM_SECRET_HASH), ..rotation }
                            }
                            None => rotation,
                        };
                        roster.append(&tagged(&roster, rotation, &device(), key(c + 1)))?;
                    }
                }
                if *op != 0 {
                    c += 1;
                }
            }
            roster.anchored_in(|e| Some(key(e)), c)
        };
        prop_assert_eq!(history(None), Ok(()));
        if joins > 0 {
            prop_assert_eq!(history(Some(forged.index(joins))), Err(Refused::Epoch));
        }
    }
}

/// c alone, her member entry, then her switch from epoch 1 to 2.
fn c_alone_switched() -> Roster {
    let mut roster = walked(&[genesis_with(vec![(account_ref(ACCOUNT_C), ADMIN)])]).unwrap();
    roster.append(&signed(&next(&roster, Body::Member(carol_member())), &pik(), vec![])).unwrap();
    roster.append(&tagged(&roster, switch(device_signer()), &device(), EPOCH_2_KEY)).unwrap();
    roster
}

#[test]
fn a_walk_given_the_key_of_the_epoch_refuses_a_forged_join_tag_inside_append() {
    let c = account_ref(ACCOUNT_C);
    let forged_key = SigningKey::from_seed(&[0x44; 32]);
    let keys = |m: u32| (m == 2).then_some(EPOCH_2_KEY);
    let mut roster = c_alone_switched();
    let re_entry = next(&roster, Body::Member(Member { join_epoch: Some(2), ..carol_at(3, &forged_key, MEMBER) }));
    let forged = signed(&re_entry, &forged_key, vec![0x5a; 32]);
    assert_eq!(roster.clone().append_with(&forged, keys), Err(Refused::Tag));
    assert!(roster.clone().append_with(&forged, |_| None).is_ok(), "without the key the walk takes it, anchoring left to its caller");
    let mut honest = signed(&re_entry, &forged_key, vec![]);
    honest.t = join_tag(&EPOCH_2_KEY, &honest.e, &honest.sig).to_vec();
    roster.append_with(&honest, keys).unwrap();
    assert!(!roster.still_live(1, &c));
}

#[test]
fn an_invite_back_of_a_reset_suspended_admin_by_the_only_other_member_leaves_no_admin() {
    let (c, e) = (account_ref(ACCOUNT_C), account_ref(ACCOUNT_E));
    let mut roster = c_and_e();
    let carol = genesis_instance(&roster.hashes[0], &c);
    roster.append(&by_e(&roster, Rotation { boxes: vec![(e_box_key(), BOX_HASH)], instances: vec![carol], ..switch(device_signer()) }, EPOCH_2_KEY)).unwrap();
    let vouch = vouch_for(c, MEMBER, &roster, &e_device());
    roster.append(&signed(&next(&roster, Body::Member(Member { vouch, c_p: None, ..carol_at(3, &new_pik(), MEMBER) })), &new_pik(), vec![])).unwrap();
    assert_eq!((roster.role(&c), roster.role(&e)), (Some(MEMBER), Some(MEMBER)), "the open case of backlog 37.100: neither the new c nor its voucher e is heir");
    roster.append(&by_e(&roster, boxing(&[e_box_key(), member_key(3).2], vec![]), [0x23; 32])).unwrap();
    assert_eq!((roster.role(&c), roster.role(&e)), (Some(MEMBER), Some(MEMBER)), "and no later entry makes one");
}

#[test]
fn a_last_admin_that_stepped_down_regains_nothing_while_her_instance_runs() {
    let c = account_ref(ACCOUNT_C);
    let mut roster = walked(&[genesis_with(vec![(c, ADMIN)])]).unwrap();
    roster.append(&signed(&next(&roster, Body::Member(carol_member())), &pik(), vec![])).unwrap();
    roster.append(&signed(&next(&roster, Body::Role { signer: device_signer(), member: c, role: MEMBER }), &device(), vec![])).unwrap();
    assert_eq!(roster.role(&c), Some(MEMBER));
    roster.append(&by_link(&roster, carol_at(3, &pik(), MEMBER), &pik())).unwrap();
    assert_eq!(roster.role(&c), Some(MEMBER), "SPEC 15.8.3 names the account's ended one");
}

fn boxed(keys: &[[u8; 32]], rotation: Rotation) -> Rotation {
    let mut boxes: Vec<([u8; 32], [u8; 32])> = keys.iter().map(|key| (*key, BOX_HASH)).collect();
    boxes.sort();
    Rotation { boxes, ..rotation }
}

fn boxing(keys: &[[u8; 32]], instances: Vec<[u8; 32]>) -> Rotation {
    boxed(keys, switch_3(instances))
}

fn member_key(index: u32) -> ([u8; 32], Vec<u8>, [u8; 32]) {
    let (x25519, kem) = box_key(&BOX_MASTER_KEY, PROJECT_1, index);
    let hash = shared::box_key_hash(&x25519, &kem);
    (x25519, kem, hash)
}

#[test]
fn a_rotation_entrys_boxes_are_sound_at_its_signing_head_and_a_key_left_without_one_is_reported() {
    let f = account_ref(ACCOUNT_F);
    let (roster, instance) = f_joined();
    let (c_key, f_key_hash) = (c_box_key(), f_box_key());
    let mut left = roster.clone();
    left.append(&leave(&roster, f, instance, &f_key())).unwrap();
    let (x25519, kem, new) = member_key(2);
    let mut replaced = roster.clone();
    replaced.append(&signed(&next(&roster, Body::Member(Member { index: 2, x25519, kem, ..joiner(MEMBER, vec![]) })), &f_key(), vec![])).unwrap();
    let removal = Rotation { kind: REMOVAL, live: 3, claim_secret_hash: Some(CLAIM_SECRET_HASH), ..boxing(&[c_key, f_key_hash], vec![instance]) };
    let refused = [
        (&roster, boxing(&[c_key, f_key_hash, [0x0f; 32]], vec![]), "a hash no entry registered"),
        (&roster, boxing(&[c_key, f_key_hash], vec![instance]), "a key of an instance its own list suspends"),
        (&roster, removal, "a key of an instance its own list ends"),
        (&left, boxing(&[c_key, f_key_hash], vec![instance]), "a leaver's burned key"),
        (&replaced, boxing(&[c_key, f_key_hash, new], vec![]), "a key its member replaced"),
    ];
    for (at, rotation, why) in refused {
        assert_eq!(at.clone().append(&tagged(at, rotation, &device(), [0x23; 32])), Err(Refused::Binding), "{why}");
    }
    let twice = Rotation { boxes: vec![(c_key, BOX_HASH), (c_key, BOX_HASH)], ..switch_3(vec![]) };
    assert_eq!(next(&roster, Body::Rotation(twice)).bytes(), Err(Malformed::Order), "a hash named twice never reads");
    let mut revoked = walked(&compromise_commit()[..9]).unwrap();
    let stale = Rotation { signer: signer(&public(&new_device())), n: 2, m: 3, head_n: HEAD_2, ..switch(device_signer()) };
    assert_eq!(revoked.clone().append(&tagged(&revoked, stale, &new_device(), [0x23; 32])), Err(Refused::Binding), "a key the compromise revocation burned");
    let (.., c_new) = member_key(1);
    let fresh = Rotation { signer: signer(&public(&new_device())), n: 2, m: 3, head_n: HEAD_2, ..boxing(&[c_new], vec![]) };
    revoked.append(&tagged(&revoked, fresh, &new_device(), [0x23; 32])).unwrap();
    assert_eq!(revoked.unboxed(3, |_| None), None);

    let mut listing = roster.clone();
    listing.append(&tagged(&roster, boxing(&[c_key], vec![instance]), &device(), [0x23; 32])).unwrap();
    assert_eq!(listing.unboxed(3, |_| None), None, "the key of an instance its own list suspends is owed no box");
    let mut whole = roster.clone();
    whole.append(&tagged(&roster, boxing(&[f_key_hash, c_key], vec![]), &device(), [0x23; 32])).unwrap();
    assert_eq!((whole.unboxed(2, |_| None), whole.unboxed(3, |_| None)), (None, None));
    let mut short = roster.clone();
    short.append(&tagged(&roster, boxing(&[c_key], vec![]), &device(), [0x23; 32])).unwrap();
    let shown = Some((SignerKey::Device { account: ACCOUNT_C, key: public(&device()) }, vec![f_key_hash]));
    assert_eq!(short.unboxed(3, |_| None), shown, "accepted, its signer shown and the key rescued");
    assert!(!short.burned(&f_key_hash));
    short.append(&leave(&short, f, instance, &f_key())).unwrap();
    assert_eq!(short.unboxed(3, |_| None), shown, "read at its signing head");
    assert!(short.burned(&f_key_hash), "so no rescue goes to it any more");
}

#[test]
fn a_box_key_is_registered_once() {
    let (c, e, f) = (account_ref(ACCOUNT_C), account_ref(ACCOUNT_E), account_ref(ACCOUNT_F));
    let (roster, instance) = f_joined();
    let entry_of = |at: &Roster, member: Member, by: &SigningKey| signed(&next(at, Body::Member(member)), by, vec![]);
    let (c_x25519, c_kem) = box_key_0();
    let e_copying = Member { x25519: c_x25519, kem: c_kem, index: 0, ..erin_member(&e_pik(), ADMIN) };
    assert_eq!(roster.clone().append(&entry_of(&roster, e_copying, &e_pik())), Err(Refused::Binding), "another live instance's key");
    roster.clone().append(&entry_of(&roster, carol_member(), &pik())).unwrap();
    assert_eq!((roster.next_index(&c), roster.next_index(&e), roster.next_index(&f)), (Some(1), Some(0), Some(2)));

    let f_at = |index: u32, vouch: Vec<u8>| joiner_at(index, MEMBER, vouch);
    let mut left = roster.clone();
    left.append(&leave(&roster, f, instance, &f_key())).unwrap();
    let vouch = vouch_for(f, MEMBER, &left, &device());
    assert_eq!(left.clone().append(&entry_of(&left, f_at(1, vouch.clone()), &f_key())), Err(Refused::Binding), "a return under its burned key");
    assert_eq!(left.clone().append(&entry_of(&left, f_at(0, vouch.clone()), &f_key())), Err(Refused::Binding), "a new instance under another's key");
    assert_eq!(left.next_index(&f), Some(2), "across its ended instance");
    left.append(&entry_of(&left, f_at(2, vouch), &f_key())).unwrap();

    let mut replaced = roster.clone();
    replaced.append(&entry_of(&roster, f_at(2, vec![]), &f_key())).unwrap();
    assert_eq!(replaced.clone().append(&entry_of(&replaced, f_at(1, vec![]), &f_key())), Err(Refused::Binding), "its own replaced key");
    replaced.append(&entry_of(&replaced, f_at(2, vec![]), &f_key())).unwrap();

    let mut suspended = roster.clone();
    suspended.append(&tagged(&roster, switch_3(vec![instance]), &device(), [0x23; 32])).unwrap();
    assert_eq!(suspended.clone().append(&entry_of(&suspended, f_at(1, vec![]), &f_key())), Err(Refused::Binding), "a lift under its burned key");
    suspended.append(&entry_of(&suspended, f_at(2, vec![]), &f_key())).unwrap();
    assert!(!suspended.suspended(&f));

    let revoked = walked(&chain()).unwrap();
    let restating = Member { signing_key: public(&new_pik()), c_p: Some(c_p_new()), ..carol_member() };
    assert_eq!(revoked.clone().append(&entry_of(&revoked, restating, &new_pik())), Err(Refused::Binding), "a key the revocation burned");
    assert_eq!(walked(&compromise_commit()).unwrap().next_index(&c), Some(2));

    let mut highest = roster.clone();
    highest.append(&entry_of(&roster, Member { index: i32::MAX as u32, ..f_at(2, vec![]) }, &f_key())).unwrap();
    assert_eq!(highest.next_index(&f), None, "no index above the highest a member entry can name");
}

#[test]
fn coverage_and_rescues_reach_a_join_tag_instance_only_once_its_tag_is_checked() {
    let k_1 = [0x08; 32];
    let keys = |m: u32| [(1, k_1), (2, EPOCH_2_KEY)].into_iter().find(|(epoch, _)| *epoch == m).map(|(_, key)| key);
    let d_key = SigningKey::from_seed(&[0x42; 32]);
    let (x25519, kem) = box_key(&[0x0d; 32], PROJECT_1, 0);
    let d_box_key = shared::box_key_hash(&x25519, &kem);
    let tagged_join = |roster: &Roster, k_e: Option<[u8; 32]>| {
        let join_epoch = Some(roster.rotations().last().map_or(1, |(_, rotation, _)| rotation.m));
        let mut out = signed(&next(roster, Body::Member(Member { join_epoch, ..link_member(&d_key) })), &d_key, vec![]);
        out.t = k_e.map_or([0x5a; 32], |k_e| join_tag(&k_e, &out.e, &out.sig)).to_vec();
        out
    };
    let mut both = vec![c_box_key(), e_box_key()];
    both.sort();
    let with_d = { let mut keys = vec![c_box_key(), d_box_key, e_box_key()]; keys.sort(); keys };

    let roster = c_and_e();
    for k_e in [None, Some(k_1)] {
        let mut joined = roster.clone();
        joined.append(&tagged_join(&joined, k_e)).unwrap();
        let (s, _) = joined.head().unwrap();
        let expected = if k_e.is_some() { with_d.clone() } else { both.clone() };
        assert_eq!(joined.coverage(s, &[], keys), Some(expected.clone()), "checked under K_1, the epoch it names (backlog 37.99 (d))");
        joined.append(&by_e(&joined, switch(device_signer()), EPOCH_2_KEY)).unwrap();
        assert_eq!(joined.anchored_in(keys, 2), if k_e.is_some() { Ok(()) } else { Err(Refused::Tag) }, "a holder of K_1 refuses the random tag's chain");
        assert_eq!(joined.coverage(s, &[], keys), Some(expected), "and still once the first key change follows");
        assert_eq!(joined.coverage(s, &[], |_| None), Some(with_d.clone()), "by a device without that key, attested by the key change from 1 (backlog 37.133 (a))");
        let rescued = joined.unboxed(2, keys).map(|(_, keys)| keys);
        assert_eq!(rescued, k_e.map(|_| { let mut keys = vec![d_box_key, e_box_key()]; keys.sort(); keys }).or(Some(vec![e_box_key()])));
    }

    let mut switched = roster.clone();
    switched.append(&by_e(&roster, switch(device_signer()), EPOCH_2_KEY)).unwrap();
    for (k_e, covered) in [(Some(EPOCH_2_KEY), true), (Some(k_1), false), (None, false)] {
        let mut joined = switched.clone();
        joined.append(&tagged_join(&joined, k_e)).unwrap();
        let (s, _) = joined.head().unwrap();
        assert_eq!(joined.coverage(s, &[], keys).unwrap().contains(&d_box_key), covered);
    }
}

#[test]
fn coverage_and_rescues_reach_a_join_tag_instance_the_first_rotation_entry_above_it_attests_from_its_epoch_outside_its_gap() {
    let k_1 = [0x08; 32];
    let only_2 = |m: u32| (m == 2).then_some(EPOCH_2_KEY);
    let (k_3, only_3) = ([0x0c; 32], |m: u32| (m == 3).then_some([0x0c; 32]));
    let d_key = SigningKey::from_seed(&[0x42; 32]);
    let (x25519, kem) = box_key(&[0x0d; 32], PROJECT_1, 0);
    let d_box_key = shared::box_key_hash(&x25519, &kem);
    let join_at_1 = |roster: &mut Roster| {
        let mut join = signed(&next(roster, Body::Member(Member { join_epoch: Some(1), ..link_member(&d_key) })), &d_key, vec![]);
        join.t = join_tag(&k_1, &join.e, &join.sig).to_vec();
        roster.append(&join).unwrap();
        roster.head().unwrap().0
    };
    let then = |roster: &Roster, rotation: Rotation, k_m: [u8; 32]| {
        let mut out = roster.clone();
        out.append(&by_e(roster, rotation, k_m)).unwrap();
        out
    };
    let mut joined = c_and_e();
    let s = join_at_1(&mut joined);
    assert!(!joined.coverage(s, &[], only_2).unwrap().contains(&d_box_key), "no entry above it attests it yet");

    for kind in [SWITCH, REPAIR] {
        let moved = then(&joined, Rotation { kind, ..switch(device_signer()) }, EPOCH_2_KEY);
        assert!(moved.coverage(s, &[], only_2).unwrap().contains(&d_box_key), "the key change from 1 attests a join at 1, kind {kind}");
        assert!(moved.unboxed(2, only_2).is_some_and(|(_, keys)| keys.contains(&d_box_key)), "and a rescue reaches it");
    }

    let (mut removed, e_device) = with_e_admin();
    let at_join = join_at_1(&mut removed);
    let carol = genesis_instance(&removed.hashes[0], &account_ref(ACCOUNT_C));
    let removal = Rotation { kind: REMOVAL, live: 2, instances: vec![carol], claim_secret_hash: Some(CLAIM_SECRET_HASH), boxes: vec![(e_box_key(), BOX_HASH)], ..switch(signer(&public(&e_device))) };
    let before = removed.clone();
    removed.append(&tagged(&before, removal, &e_device, EPOCH_2_KEY)).unwrap();
    assert!(removed.coverage(at_join, &[], only_2).unwrap().contains(&d_box_key), "a removal from 1 to 2 attests it too, its own live no bound");
    assert!(removed.unboxed(2, only_2).is_some_and(|(_, keys)| keys.contains(&d_box_key)), "and a rescue reaches it after the removal");

    let switched = then(&joined, switch(device_signer()), EPOCH_2_KEY);
    let heal_over_1_and_2 = Rotation { kind: SELF_HEAL, gap: Some((1, 2)), notice: Some((2, HEAD_2, 3)), ..switch_3(vec![]) };
    let healed_above = then(&switched, heal_over_1_and_2, k_3);
    assert!(healed_above.coverage(s, &[], only_3).unwrap().contains(&d_box_key), "attested by the switch from 1, a later self-heal over 1 changes nothing");

    let heal = Rotation { kind: SELF_HEAL, gap: Some((1, 1)), notice: Some((1, ZERO, 3)), s: Some(1), ..switch(device_signer()) };
    let healed = then(&joined, heal, EPOCH_2_KEY);
    assert!(!healed.coverage(s, &[], only_2).unwrap().contains(&d_box_key), "a self-heal whose gap run holds 1 attests nothing there");
    assert!(healed.unboxed(2, only_2).is_none_or(|(_, keys)| !keys.contains(&d_box_key)));
    let in_window = then(&healed, Rotation { s: Some(1), ..switch_3(vec![]) }, k_3);
    assert!(in_window.anchors(1, 1), "the switch from 2 is inside the window after the self-heal");
    assert!(!in_window.coverage(s, &[], only_3).unwrap().contains(&d_box_key), "and attests nothing at 1, the first entry above the join being the self-heal");
}

#[test]
fn a_servers_forged_join_under_a_self_heal_over_its_epoch_is_attested_by_no_later_switch_of_the_healer() {
    let d_key = SigningKey::from_seed(&[0x42; 32]);
    let (x25519, kem) = box_key(&[0x0d; 32], PROJECT_1, 0);
    let d_box_key = shared::box_key_hash(&x25519, &kem);
    let (k_3, only_3) = ([0x0c; 32], |m: u32| (m == 3).then_some([0x0c; 32]));
    let mut roster = c_and_e();
    let forged = signed(&next(&roster, Body::Member(Member { join_epoch: Some(1), ..link_member(&d_key) })), &d_key, vec![0x5a; 32]);
    roster.append(&forged).unwrap();
    let (s, _) = roster.head().unwrap();
    let heal = Rotation { kind: SELF_HEAL, gap: Some((1, 1)), notice: Some((1, ZERO, 3)), ..switch(device_signer()) };
    let before = roster.clone();
    roster.append(&by_e(&before, heal, EPOCH_2_KEY)).unwrap();
    let before = roster.clone();
    roster.append(&by_e(&before, switch_3(vec![]), k_3)).unwrap();
    assert!(!roster.coverage(s, &[], only_3).unwrap().contains(&d_box_key), "the healer never held K_1, so its switch from 2 checked nothing at 1");
    assert!(roster.unboxed(3, only_3).is_none_or(|(_, keys)| !keys.contains(&d_box_key)));
}

#[test]
fn a_join_tag_instance_before_any_rotation_entry_is_covered_once_the_key_of_its_named_epoch_checks_it() {
    let k_1 = [0x08; 32];
    let keys = |m: u32| (m == 1).then_some(k_1);
    let d_key = SigningKey::from_seed(&[0x42; 32]);
    let (x25519, kem) = box_key(&[0x0d; 32], PROJECT_1, 0);
    let d_box_key = shared::box_key_hash(&x25519, &kem);
    let roster = c_and_e();
    for (k_e, checked) in [(Some(k_1), true), (None, false)] {
        let mut joined = roster.clone();
        let mut join = signed(&next(&joined, Body::Member(link_member(&d_key))), &d_key, vec![]);
        join.t = k_e.map_or([0x5a; 32], |k_e| join_tag(&k_e, &join.e, &join.sig)).to_vec();
        joined.append(&join).unwrap();
        let (s, _) = joined.head().unwrap();
        assert_eq!(joined.coverage(s, &[], keys).unwrap().contains(&d_box_key), checked, "an honest joiner's registered key is covered, a random tag's never");
        assert_eq!(joined.anchored_in(keys, 1).is_ok(), checked);
    }

    let c = account_ref(ACCOUNT_C);
    let mut alone = walked(&[genesis_with(vec![(c, ADMIN)])]).unwrap();
    alone.append(&signed(&next(&alone, Body::Member(carol_member())), &pik(), vec![])).unwrap();
    let mut re_entry = signed(&next(&alone, Body::Member(Member { join_epoch: Some(1), ..carol_at(3, &new_pik(), MEMBER) })), &new_pik(), vec![]);
    re_entry.t = join_tag(&k_1, &re_entry.e, &re_entry.sig).to_vec();
    alone.append(&re_entry).unwrap();
    let (s, _) = alone.head().unwrap();
    assert_eq!(alone.coverage(s, &[], keys), Some(vec![member_key(3).2]), "R4's own new key is covered by its own switch");
}

#[test]
fn a_join_tag_is_carried_exactly_when_the_trailer_vouch_and_join_epoch_agree() {
    let vouched = Member { join_epoch: Some(1), ..f_member() };
    assert_eq!(entry(1, [0x01; 32], Body::Member(vouched)).bytes(), Err(Malformed::Form), "a vouched entry naming an epoch, from the entry alone");
    let c_entry = chain()[1].e.clone();
    let three = [&c_entry[..3422], &[0, 0, 0, 3, 0, 0, 1], &c_entry[3426..]].concat();
    assert_eq!(Entry::read(&three), Err(Malformed::Form));
    let high = [&c_entry[..3422], &[0, 0, 0, 4, 0x80, 0, 0, 0], &c_entry[3426..]].concat();
    assert_eq!(Entry::read(&high), Err(Malformed::Range));

    let roster = c_and_e();
    let d_key = SigningKey::from_seed(&[0x42; 32]);
    let d_join = |join_epoch: Option<u32>, t: Vec<u8>| signed(&next(&roster, Body::Member(Member { join_epoch, ..link_member(&d_key) })), &d_key, t);
    let f_vouched = joiner(MEMBER, vouch_for(account_ref(ACCOUNT_F), MEMBER, &roster, &device()));
    let malformed = Err(Refused::Malformed(Malformed::Form));
    assert_eq!(roster.clone().append(&d_join(None, vec![0x0a; 32])), malformed, "a link join with an empty join epoch");
    assert_eq!(roster.clone().append(&d_join(Some(1), vec![])), malformed, "a join epoch with no join tag");
    assert_eq!(roster.clone().append(&signed(&next(&roster, Body::Member(f_vouched)), &f_key(), vec![0x0a; 32])), malformed, "a vouched entry with a 32-byte trailer");
    let continuing = Member { join_epoch: Some(1), ..carol_at(3, &pik(), ADMIN) };
    assert_eq!(roster.clone().append(&signed(&next(&roster, Body::Member(continuing)), &pik(), vec![])), malformed, "a continuing entry naming an epoch");
    assert!(roster.clone().append(&d_join(Some(1), vec![0x0a; 32])).is_ok());
}

#[test]
fn a_join_tag_names_its_epoch_and_is_checked_under_its_key() {
    let (k_1, k_3) = ([0x08; 32], [0x0c; 32]);
    let keys = |m: u32| [(1, k_1), (2, EPOCH_2_KEY), (3, k_3)].into_iter().find(|(epoch, _)| *epoch == m).map(|(_, key)| key);
    let d_key = SigningKey::from_seed(&[0x42; 32]);
    let join = |roster: &Roster, e: u32, k_e: Option<[u8; 32]>| {
        let mut out = signed(&next(roster, Body::Member(Member { join_epoch: Some(e), ..link_member(&d_key) })), &d_key, vec![]);
        out.t = k_e.map_or([0x5a; 32], |k_e| join_tag(&k_e, &out.e, &out.sig)).to_vec();
        out
    };
    let roster = c_and_e();

    let mut switched = roster.clone();
    switched.append(&by_e(&roster, switch(device_signer()), EPOCH_2_KEY)).unwrap();
    assert_eq!(switched.clone().append(&join(&switched, 1, Some(k_1))), Err(Refused::Epoch), "above the first rotation entry, the walk's number");
    assert_eq!(switched.clone().append_with(&join(&switched, 2, Some(k_1)), keys), Err(Refused::Tag));
    assert!(switched.clone().append_with(&join(&switched, 2, Some(EPOCH_2_KEY)), keys).is_ok());

    let below = |e: u32, k_e: Option<[u8; 32]>| {
        let mut joined = roster.clone();
        joined.append(&join(&joined, e, k_e)).unwrap();
        joined.append(&by_e(&joined, switch(device_signer()), EPOCH_2_KEY)).unwrap();
        joined
    };
    assert_eq!(below(1, Some(k_1)).anchored_in(keys, 2), Ok(()), "below it, its n");
    assert_eq!(below(0, None).anchored_in(keys, 2), Err(Refused::Epoch), "below that entry's n, though the device lacks its key");
    assert_eq!(below(2, Some(EPOCH_2_KEY)).anchored_in(keys, 2), Err(Refused::Epoch), "above that entry's n");
    assert_eq!(below(1, Some(EPOCH_2_KEY)).anchored_in(keys, 2), Err(Refused::Tag), "under the named epoch's key");
    assert_eq!(below(1, None).anchored_in(|m| (m == 2).then_some(EPOCH_2_KEY), 2), Ok(()), "an epoch whose key the device lacks checks nothing");

    let unswitched = |e: u32, k_e: Option<[u8; 32]>| {
        let mut joined = roster.clone();
        joined.append(&join(&joined, e, k_e)).unwrap();
        joined
    };
    assert_eq!(unswitched(3, Some(k_3)).anchored_in(keys, 3), Ok(()), "with no rotation entry, c");
    assert_eq!(unswitched(2, Some(EPOCH_2_KEY)).anchored_in(keys, 3), Err(Refused::Epoch), "below c");
    assert_eq!(unswitched(3, Some(k_3)).anchored_in(keys, 2), Err(Refused::Epoch), "above c");
    let k_c_alone = |m: u32| (m == 3).then_some(k_3);
    assert_eq!(unswitched(2, None).anchored_in(k_c_alone, 3), Err(Refused::Epoch), "rotated under v1, a keyring holding K_c alone: e = c - 1 with a random tag");
    assert_eq!(unswitched(3, None).anchored_in(k_c_alone, 3), Err(Refused::Tag));
    assert_eq!(unswitched(3, Some(k_3)).anchored_in(k_c_alone, 3), Ok(()));
}
