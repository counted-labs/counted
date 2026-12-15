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
    }
}

pub(crate) fn device_signer() -> [u8; 32] {
    signer(&public(&device()))
}

fn switch(signer: [u8; 32]) -> Rotation {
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
        c_p_next: c_p(1),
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
        ("member", 3426, "83fe70c224f1a68e2e5a0b4a1093e4393260a471be5b6601d8fc8db02efa7ee9", "fe745cc8ee77d7d27a0c653b21aee629a6691e5f7c680d9a5c58f588532dbc65", "e2eb7aaa3c81f753d1214741cd4470da3f74c7170c9b694af26e7d0807b32752"),
        ("format", 142, "01f880d010d134abfc8f39c6a64120c8497c780eb4571127a88f83c3b270c1be", "c70c97149afe64828588f2425a0559606e103d8a10ea05704fc913a25c6a34e5", "443ecc60e8f322786c3d43dd217718ea6b2b34164d527fca54101c5718fb1713"),
        ("device", 7527, "12b5e27b2ceea65ca41a45e5e914cc8f4c47fd29ad07dd8c87ee1b2a0f1f3dd5", "f1faf7c604a5b7dd63e7bb5cc9b2d61017e67daabe4e8ee1fb2fc1cb271366bf", "0a7c9becf3b880c1f16010bd7617bd5124c74b5c22601e81f144c0119a7cf265"),
        ("role", 160, "d141a34bb3d61252403241556a6af522cbc006d9df6e5fbe45a629b8c51e1f0c", "8df4306df4e03d1c07bf0bcfb3c64874b24a19f10fcb26eab4a4ed4c395fd88a", "69e5a196b3740575de33511dd8d4ff3c78764b2e5b05826bbffcc8e71bad9989"),
        ("rotation", 371, "79691d35e21123b6e37aa0a1b5a93db38f642b1cbe35292dca1712e8cee7fa1f", "b558c9480843c0189682ab3daaa0a4c3f8c7868378229354569e380fc80b324c", "217e68c2e0c886fbbf84631aa5b00593bf542db11a17462a7d97231959e6eab7"),
        ("revoke", 4224, "d6e64bb817229840ec850ee50e8bdead42c775e05ccd60fae89ca3a82b09c228", "9fda74bde8cb2fbaba3047bd5ea4bb56de70f3b9b5b799123d92a15fe2e16850", "41fabe13d5971bf93f0d6d3d813814937a4cf18ec0456b4a5f1e2c813b64d499"),
    ];
    let got: Vec<(&str, usize, String, String, String)> = chain
        .iter()
        .zip(expected.iter())
        .map(|(signed, (kind, ..))| (*kind, signed.e.len(), sha256(&signed.e), sha256(&signed.sig), hex(&roster_hash(&signed.e, &signed.sig, &signed.t))))
        .collect();
    let expected: Vec<(&str, usize, String, String, String)> =
        expected.iter().map(|(kind, len, e, sig, hash)| (*kind, *len, e.to_string(), sig.to_string(), hash.to_string())).collect();
    assert_eq!(got, expected);
    assert_eq!(hex(&chain[2].e), "00000018636f756e7465642f76322f726f737465722f666f726d6174000000100000000000000000000000000000000100000008000000000000000200000020e2eb7aaa3c81f753d1214741cd4470da3f74c7170c9b694af26e7d0807b3275200000020601d9804019ee6025fd62735b38b50d6f9ab9343666639f2752bdcc01bf5b5d000000002000200000000");
    assert_eq!(hex(&chain[5].t), "4388a28b425c12d672f9ba11f4f8a46dbd8b680f0dc0b13b5bbead554d4da28e");
    assert_eq!(hex(&chain[4].e), "00000016636f756e7465642f76322f726f737465722f726f6c650000001000000000000000000000000000000001000000080000000000000004000000200a7c9becf3b880c1f16010bd7617bd5124c74b5c22601e81f144c0119a7cf26500000020601d9804019ee6025fd62735b38b50d6f9ab9343666639f2752bdcc01bf5b5d000000011010000000000000000000000000000000e000000010200000000");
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
    assert_eq!((pair.ct.len(), sha256(pair.ct.as_bytes()).as_str()), (21919, "857ea80e06e262e85b7178b373c278dff744d117c7de9f065a50187cdf087864"));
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
    assert_eq!(Entry::read(&unordered), malformed(Malformed::Order));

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
    assert_eq!(entry(5, [0x01; 32], Body::Rotation(empty_removal)).bytes(), Err(Malformed::Form));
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
    let joiner = Member { member: account_ref(ACCOUNT_F), signing_key: public(&stranger), role: MEMBER, index: 1, x25519, kem, fetch: None, c_p: None, sealed: Some(SEALED), vouch: vec![] };
    let no_proof = signed(&next(&roster, Body::Member(joiner.clone())), &stranger, vec![]);
    assert_eq!(roster.append(&no_proof), Err(Refused::Proof));
    let link_join = signed(&next(&roster, Body::Member(joiner)), &stranger, vec![0x0a; 32]);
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
    let unbound = Member { member: account_ref(ACCOUNT_E), signing_key: public(&erin), role: MEMBER, c_p: None, ..carol_member() };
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
    assert_eq!(hex(&join_tag(&[0x08; 32], &chain[1].e, &chain[1].sig)), "b4ddb45dfeead43dbb885aeab0d14c59fa46c515f51acd2d722a9ba556021f2d");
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

fn vouch_for(member: MemberRef, role: u8, at: &Roster, by: &SigningKey) -> Vec<u8> {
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

fn joiner(role: u8, vouch: Vec<u8>) -> Member {
    let (x25519, kem) = box_key(&BOX_MASTER_KEY, PROJECT_1, 1);
    let key = SigningKey::from_seed(&[0x17; 32]);
    Member { member: account_ref(ACCOUNT_F), signing_key: public(&key), role, index: 1, x25519, kem, fetch: None, c_p: None, sealed: Some(SEALED), vouch }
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
    assert_eq!(roster.append(&with_tag), Err(Refused::Trailer));
    let link_admin = signed(&next(&roster, Body::Member(joiner(ADMIN, vec![]))), &key, vec![0x0a; 32]);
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
    let removal = Rotation { kind: REMOVAL, n: 2, m: 3, head_n: HEAD_2, live: 3, instances: vec![carol], claim_secret_hash: Some(CLAIM_SECRET_HASH), ..switch(device_signer()) };
    removed.append(&at_6(removal)).unwrap();
    assert_eq!(join(&mut removed, early), Err(Refused::Proof));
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
    Member { member: account_ref(ACCOUNT_F), signing_key: public(&f_pik()), role: MEMBER, index: 0, x25519, kem, fetch: None, c_p: None, sealed: None, vouch: vouch_bytes(&f_vouch()).unwrap() }
}

#[test]
fn a_vouch_and_the_member_entry_carrying_it_match_their_known_answers() {
    let vouch = vouch_bytes(&f_vouch()).unwrap();
    let message = vouch_message(&f_vouch()).unwrap();
    let mut roster = walked(&[genesis()]).unwrap();
    let entry = signed(&next(&roster, Body::Member(f_member())), &f_pik(), vec![]);
    let got = (message.len(), sha256(&message), vouch.len(), sha256(&vouch), sha256(&f_vouch().signature), entry.e.len(), sha256(&entry.e), sha256(&entry.sig), hex(&roster.append(&entry).unwrap()));
    let want = (2109, "c564f14895b2bf938c2db8a66236afbaf4a8f8b7372953fdf713885bfaf341bb".to_string(), 5526, "7874b4923609df6d6d28f2bd4d05eeef4735f85b20deee9982372aab1f6be717".to_string(), "f3ee855e75eac0157523e068f0e274c2b6345ee0f577b83faca9f86964eeb0b2".to_string(), 8888, "bb4f84615e86e636d3318f14f446aa7a64d71bbb861d437c01596fd7d99662aa".to_string(), "006d43cce866aa85f73e2e7c434e60f60e562787b3e4af4f46eed5a2554f285d".to_string(), "1e14cfc464466b8298688b795f970fa01f7aee3bfd5abc7ed1c67071ccac67ea".to_string());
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

fn new_device() -> SigningKey {
    SigningKey::from_seed(&device_key_seed(&[0x19; 32], PROJECT_1))
}

/// A compromise commit's entries in one project (SPEC §15.10.5): after the switch to epoch 2,
/// c's revocation, its new device's certificate, its member entry with box key 1, then the
/// rotation to epoch 3 by the new device.
pub(crate) fn compromise_commit() -> Vec<Signed> {
    let mut out = chain();
    let (cert, cert_sig) = cert_of(&new_device(), &new_pik());
    let p = prev(&out);
    out.push(signed(&entry(7, p, Body::Device { cert, cert_sig }), &new_device(), vec![]));
    let (x25519, kem) = box_key(&BOX_MASTER_KEY, PROJECT_1, 1);
    let member = Member { signing_key: public(&new_pik()), index: 1, x25519, kem, c_p: Some(c_p(1)), sealed: None, ..carol_member() };
    let p = prev(&out);
    out.push(signed(&entry(8, p, Body::Member(member)), &new_pik(), vec![]));
    let rotation = Rotation { signer: signer(&public(&new_device())), n: 2, m: 3, head_n: HEAD_2, head_m: [0x2e; 32], v_m: crate::crypto::claim_verifier(&[0x23; 32]), ..switch(device_signer()) };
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
        (7527, "0704c5912e009dbc0480841a8a0a40493279380e28dd92bbc0bd5e0a780bbf89".to_string(), "a8c6e405302164ab64aa73257273359b5150b81ad21789912e308f2fd698191c".to_string(), "d58f6c2c877927e740f77f1698b00910db6a3ffc28381481996a655186e32f70".to_string()),
        (3394, "73770a41077c1a3ee2a47fc7fec4c17dcf8eff5f2569ddaff1310820197e4f7e".to_string(), "b9139d8e9da7137e55b4857b14b4472f29dc9c9fb59020842687facb370e4046".to_string(), "28f548013bfdb4f2fde0136814d04a2e7228e9f4494b94df64082f6ba4f85f3f".to_string()),
        (371, "1f22185cd5b8bb8e1cb87d1f455440370a2ef5f2300ac2d6118831cc61d3ff23".to_string(), "98d24be57af1efa90028ffeb4215ccd4cffb0b4fedd64a484c8cdd742ea5f1b7".to_string(), "1a25d1137efeba24f653caa511d5c168868dffdb3f1c22b7da91744440f02683".to_string()),
    ];
    assert_eq!(got, want);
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

