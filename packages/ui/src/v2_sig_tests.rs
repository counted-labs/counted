use super::*;
use crate::v2_identity::{cert_bytes, device_key_seed, Cert, IDENTITY_CONTEXT};
use crate::v2_pair::{seal_with, Pick, Under};
use crate::v2_roster::tests::{
    chain, device, device_signer, genesis, joiner, joiner_at, next, pik, prev, public, second_device, signed, switch, vouch_for, walked, ACCOUNT_C, ACCOUNT_E, ACCOUNT_F,
    CLAIM_SECRET_HASH, HEAD_2, PROJECT_1, RND,
};
use crate::v2_roster::{account_ref, confirmation_tag, roster_hash, Body, Roster, Rotation, Signed, MEMBER, REMOVAL, SELF_HEAL};
use crate::v2_shapes::{after_tombstone, Refused as ShapesRefused, TOMBSTONE_JSON};
use proptest::prelude::*;
use sha2::{Digest, Sha256};
use shared::composite_sig::SigningKey;

const EXPENSE_ID: Uuid = Uuid::from_u128(0xa);
const EPOCH_1_KEY: [u8; 32] = [0x08; 32];
const EXPENSE_JSON: &str = r#"{"money":{"amount":1250,"expenseType":"expense","payers":[{"pid":"00000000-0000-0000-0000-00000000000b","amount":1250}],"debtors":[{"pid":"00000000-0000-0000-0000-00000000000b","amount":1250}]},"name":"Dinner","date":"2026-12-08","author":"00000000-0000-0000-0000-00000000000b","at":1796688000}"#;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

fn payload() -> Vec<u8> {
    shared::pad_json(EXPENSE_JSON.to_string()).into_bytes()
}

const IDS: [Field<'static>; 1] = [Field::Id(EXPENSE_ID)];

fn blob(payload: &[u8], rev: u64) -> Blob<'_> {
    Blob { project: PROJECT_1, slot: "expense", ids: &IDS, rev: Some(rev), payload }
}

fn genesis_head() -> [u8; 32] {
    prev(&[genesis()])
}

fn unsigned(kind: Kind, parent: [u8; 32], roster_head: [u8; 32], by: &SigningKey) -> SigPlain {
    SigPlain { kind, author: account_ref(ACCOUNT_C), signer: signer(&by.verifying_key().to_bytes()), seq: 1, parent, roster_head, ext: vec![], signature: vec![] }
}

fn signed_row(blob: &Blob, plain: SigPlain, by: &SigningKey, context: &[u8]) -> SigPlain {
    let signature = by.sign_for_vectors(context, &message(blob, &plain).unwrap(), RND).unwrap().to_bytes();
    SigPlain { signature, ..plain }
}

fn row_1() -> SigPlain {
    let payload = payload();
    signed_row(&blob(&payload, 1), unsigned(Kind::Row, [0; 32], genesis_head(), &device()), &device(), ROW_CONTEXT)
}

fn genesis_roster() -> Roster {
    walked(&[genesis()]).unwrap()
}

static ROW_1: std::sync::LazyLock<(Vec<u8>, Roster)> = std::sync::LazyLock::new(|| (sig_plain_bytes(&row_1()).unwrap(), genesis_roster()));

fn checked(blob: &Blob, plain: &SigPlain, roster: &Roster) -> Result<Checked, Refused> {
    verify(blob, &sig_plain_bytes(plain).unwrap(), roster, None, None)
}

#[test]
fn the_signature_pair_matches_its_known_answers() {
    let payload = payload();
    let blob_1 = blob(&payload, 1);
    let plain = row_1();
    let m = message(&blob_1, &plain).unwrap();
    let at = m.len() - 4 - 17 - 4 - 32 - 4 - 8 - 4 - 32 - 4 - 32 - 4;
    assert_eq!((m.len(), hex(&m[..at - 512]).as_str()), (742, "0000000e636f756e7465642f76322f726f77000000100000000000000000000000000000000100000007657870656e7365000000100000000000000000000000000000000a00000008000000000000000100000200"));
    assert_eq!((&m[at - 512..at], hex(&m[at..]).as_str()), (&payload[..], "00000011010000000000000000000000000000000c00000020601d9804019ee6025fd62735b38b50d6f9ab9343666639f2752bdcc01bf5b5d000000008000000000000000100000020000000000000000000000000000000000000000000000000000000000000000000000020cef9698fa1b4526f1eb21e4301748dd1e9c62572376aeab98d6e01da94bb960100000000"));
    let hash = version_hash(&m);
    assert_eq!(hex(&hash), "bf81c82804e23e9b50fd5ac81c2bd0db9fb6401ea43c4da86ad3f078738239ef");
    let bytes = sig_plain_bytes(&plain).unwrap();
    assert_eq!((bytes.len(), sha256(&bytes).as_str(), sha256(&plain.signature).as_str()), (3523, "0910767c40f5825f73ba953893439ab710d03e037d25fe7094be75207afd4a35", "9c2b021c2f33b898f79e2530124776260422a5804eb1b65d610cd34103387f60"));
    let checked_1 = checked(&blob_1, &plain, &genesis_roster()).unwrap();
    assert_eq!((checked_1.version_hash, checked_1.standing, &checked_1.plain), (hash, Standing::Verified, &plain));

    let ids = sig_ids(&blob_1);
    let slot = Slot { name: "sig", ids: &ids, rev: blob_1.rev };
    let pair = seal_with(&slot, Under::Project { project: PROJECT_1, epoch: 1, key: &EPOCH_1_KEY }, &bytes, [0x05; 24]).unwrap();
    assert_eq!((pair.ct.len(), sha256(pair.ct.as_bytes()).as_str()), (4771, "fcfdec95de0c059e36d1ae3dee8d9f86af5a616c8a00baec3855c2b97ff19edd"));
    let pick = |epoch: u32| if epoch == 1 { Pick::Key(EPOCH_1_KEY) } else { Pick::Unreadable };
    let keys = Keys::Project { project: PROJECT_1, pick: &pick };
    assert_eq!(open(&blob_1, &keys, &pair, &genesis_roster(), None, None), Ok(checked_1));
    let blob_2 = blob(&payload, 2);
    assert_eq!(open(&blob_2, &keys, &pair, &genesis_roster(), None, None), Err(Refused::Pair(crate::v2_pair::Refused::Aead)));

    let plain_2 = signed_row(&blob_2, SigPlain { seq: 2, ..unsigned(Kind::Row, hash, genesis_head(), &device()) }, &device(), ROW_CONTEXT);
    let checked_2 = checked(&blob_2, &plain_2, &genesis_roster()).unwrap();
    assert_eq!((hex(&checked_2.version_hash).as_str(), sha256(&plain_2.signature).as_str()), ("9a41073909dea1b4905f3b7f7fb5998122972701d40362ee3f68b3a9d1c13922", "ad64f43b146873e403327c46c3629d0ec752f0ffd1269347b8c4569bb08fc00e"));
    assert_eq!(checked_2.plain.parent, hash);

    let converted = signed_row(&blob_1, unsigned(Kind::Convert, [0; 32], genesis_head(), &device()), &device(), CONVERT_CONTEXT);
    let checked_3 = checked(&blob_1, &converted, &genesis_roster()).unwrap();
    assert_eq!((hex(&checked_3.version_hash).as_str(), checked_3.standing), ("0a509cc6cc46a6dfb057984cbc1b59da8605608d1f0af06bb67b18f0d8c01e99", Standing::Verified));
    assert_eq!(&message(&blob_1, &converted).unwrap()[..22], &[&18u32.to_be_bytes()[..], b"counted/v2/convert"].concat()[..]);
}

#[test]
fn signature_pairs_refused() {
    let payload = payload();
    let blob_1 = blob(&payload, 1);
    let roster = genesis_roster();
    let hash = checked(&blob_1, &row_1(), &roster).unwrap().version_hash;

    let converted = signed_row(&blob_1, unsigned(Kind::Convert, hash, genesis_head(), &device()), &device(), CONVERT_CONTEXT);
    assert_eq!(checked(&blob_1, &converted, &roster), Err(Refused::Parent));
    let under_convert = signed_row(&blob_1, unsigned(Kind::Row, [0; 32], genesis_head(), &device()), &device(), CONVERT_CONTEXT);
    assert_eq!(checked(&blob_1, &under_convert, &roster), Err(Refused::Signature));
    let under_row = signed_row(&blob_1, unsigned(Kind::Convert, [0; 32], genesis_head(), &device()), &device(), ROW_CONTEXT);
    assert_eq!(checked(&blob_1, &under_row, &roster), Err(Refused::Signature));

    let chain = chain();
    let roster = walked(&chain[..4]).unwrap();
    let not_yet = signed_row(&blob_1, unsigned(Kind::Row, [0; 32], genesis_head(), &second_device()), &second_device(), ROW_CONTEXT);
    assert_eq!(checked(&blob_1, &not_yet, &roster), Err(Refused::Signer));
    let certified = signed_row(&blob_1, unsigned(Kind::Row, [0; 32], prev(&chain[..4]), &second_device()), &second_device(), ROW_CONTEXT);
    assert_eq!(checked(&blob_1, &certified, &roster).map(|checked| checked.standing), Ok(Standing::Verified));
    let unknown_head = signed_row(&blob_1, unsigned(Kind::Row, [0; 32], [0x1f; 32], &device()), &device(), ROW_CONTEXT);
    assert_eq!(checked(&blob_1, &unknown_head, &roster), Err(Refused::Head));
    let other_author = SigPlain { author: account_ref(Uuid::from_u128(0xe)), ..unsigned(Kind::Row, [0; 32], genesis_head(), &device()) };
    let other_author = signed_row(&blob_1, other_author, &device(), ROW_CONTEXT);
    assert_eq!(checked(&blob_1, &other_author, &roster), Err(Refused::Signer));
    let by_identity = signed_row(&blob_1, unsigned(Kind::Row, [0; 32], genesis_head(), &pik()), &pik(), ROW_CONTEXT);
    assert_eq!(checked(&blob_1, &by_identity, &roster), Err(Refused::Signer));

    let converted = signed_row(&blob_1, unsigned(Kind::Convert, [0; 32], prev(&chain[..3]), &device()), &device(), CONVERT_CONTEXT);
    assert_eq!(checked(&blob_1, &converted, &roster).map(|checked| checked.standing), Ok(Standing::Unverified));
    let before_format = signed_row(&blob_1, unsigned(Kind::Convert, [0; 32], prev(&chain[..2]), &device()), &device(), CONVERT_CONTEXT);
    assert_eq!(checked(&blob_1, &before_format, &roster).map(|checked| checked.standing), Ok(Standing::Unverified));
    let before_any_format = walked(&chain[..2]).unwrap();
    assert_eq!(checked(&blob_1, &before_format, &before_any_format).map(|checked| checked.standing), Ok(Standing::Verified));

    let mut roster = walked(&chain[..4]).unwrap();
    roster.append(&signed(&next(&roster, Body::Format { signer: signer(&device().verifying_key().to_bytes()), min: 3 }), &device(), vec![])).unwrap();
    let head = roster.head().unwrap().1;
    let after_3 = signed_row(&blob_1, unsigned(Kind::Row, [0; 32], head, &device()), &device(), ROW_CONTEXT);
    assert_eq!(checked(&blob_1, &after_3, &roster), Err(Refused::Format));

    let roster = walked(&chain).unwrap();
    assert_eq!(checked(&blob_1, &row_1(), &roster).map(|checked| checked.standing), Ok(Standing::Unverified));
    let after_revocation = signed_row(&blob_1, unsigned(Kind::Row, [0; 32], prev(&chain), &device()), &device(), ROW_CONTEXT);
    assert_eq!(checked(&blob_1, &after_revocation, &roster), Err(Refused::Signer));

    let history = Blob { project: PROJECT_1, slot: "history", ids: &IDS, rev: Some(1), payload: &payload };
    assert_eq!(message(&history, &row_1()), Err(Refused::Slot));
    let sig = Blob { slot: "sig", ..blob(&payload, 1) };
    assert_eq!(message(&sig, &row_1()), Err(Refused::Slot));
    let no_rev = Blob { rev: None, ..blob(&payload, 1) };
    assert_eq!(message(&no_rev, &row_1()), Err(Refused::Slot));
    let rev_0 = blob(&payload, 0);
    assert_eq!(message(&rev_0, &row_1()), Err(Refused::Slot));
    let addr = [0u8; 32];
    let forms: [(&str, &[Field]); 4] = [
        ("expense", &[Field::Bytes(&addr)]),
        ("claim-label", &[Field::Id(ALICE), Field::Bytes(&addr)]),
        ("claim-label", &[Field::Bytes(&[0; 16]), Field::Id(ACCOUNT_F)]),
        ("claim-label", &[Field::Bytes(&[0; 33]), Field::Id(ACCOUNT_F)]),
    ];
    for (slot, ids) in forms {
        let addressed = Blob { project: PROJECT_1, slot, ids, rev: Some(1), payload: &payload };
        assert_eq!(message(&addressed, &row_1()), Err(Refused::Slot), "{slot} {}", ids.len());
    }

    let bytes = sig_plain_bytes(&row_1()).unwrap();
    assert_eq!(read_sig_plain(&[&bytes[..], &[0]].concat()), Err(Malformed::Form));
    let mut kind_3 = bytes.clone();
    kind_3[0] = 3;
    assert_eq!(read_sig_plain(&kind_3), Err(Malformed::Range));
    assert_eq!(read_sig_plain(&bytes[..bytes.len() - 1]), Err(Malformed::Truncated));
}

#[test]
fn a_kind_2_counts_only_over_a_row_that_was_v1_as_far_as_the_device_knows() {
    let payload = payload();
    let blob_2 = blob(&payload, 2);
    let roster = genesis_roster();
    let converted = sig_plain_bytes(&signed_row(&blob_2, unsigned(Kind::Convert, [0; 32], genesis_head(), &device()), &device(), CONVERT_CONTEXT)).unwrap();
    for (pinned_rev, listed) in [(None, None), (None, Some((1, 1))), (Some(2), None), (None, Some((2, 2))), (Some(2), Some((2, 2)))] {
        assert!(verify(&blob_2, &converted, &roster, pinned_rev, listed).is_ok(), "{pinned_rev:?} {listed:?}");
    }
    for (pinned_rev, listed) in [(Some(1), None), (None, Some((1, 2))), (None, Some((1, 3))), (Some(1), Some((1, 1)))] {
        assert_eq!(verify(&blob_2, &converted, &roster, pinned_rev, listed), Err(Refused::NotV1), "{pinned_rev:?} {listed:?}");
    }
    let blob_1 = blob(&payload, 1);
    let written = sig_plain_bytes(&row_1()).unwrap();
    assert!(verify(&blob_1, &written, &roster, Some(1), Some((1, 2))).is_ok());
}

#[test]
fn a_kind_2_over_a_v2_row_matches_its_known_answers() {
    let payload = payload();
    let blob_2 = blob(&payload, 2);
    let roster = genesis_roster();
    let plain = signed_row(&blob_2, unsigned(Kind::Convert, [0; 32], genesis_head(), &device()), &device(), CONVERT_CONTEXT);
    let bytes = sig_plain_bytes(&plain).unwrap();
    let m = message(&blob_2, &plain).unwrap();
    let at = m.len() - 145;
    assert_eq!((m.len(), hex(&m[..at - 512]).as_str(), &m[at - 512..at], hex(&m[at..]).as_str()), (746, "00000012636f756e7465642f76322f636f6e76657274000000100000000000000000000000000000000100000007657870656e7365000000100000000000000000000000000000000a00000008000000000000000200000200", &payload[..], "00000011010000000000000000000000000000000c00000020601d9804019ee6025fd62735b38b50d6f9ab9343666639f2752bdcc01bf5b5d000000008000000000000000100000020000000000000000000000000000000000000000000000000000000000000000000000020cef9698fa1b4526f1eb21e4301748dd1e9c62572376aeab98d6e01da94bb960100000000"));
    assert_eq!((hex(&version_hash(&m)).as_str(), sha256(&plain.signature).as_str(), bytes.len(), sha256(&bytes).as_str()), ("57a2f72b26fc8fa6bba7d8ff6f8392120d93489618f7250fe47172b0d94e0b2c", "43b0432f18403c1572106f96a77470adf0095080ed1d99b7d4835ce6a9d444b5", 3523, "3b46f2260ffbffc5209b06d3fe64a4ab7ab183eb3f437ab788f9e8537324da02"));
    for (pinned_rev, listed) in [(Some(2), Some((2, 2))), (None, None), (None, Some((1, 1)))] {
        let accepted = verify(&blob_2, &bytes, &roster, pinned_rev, listed).map(|checked| (checked.version_hash, checked.standing));
        assert_eq!(accepted, Ok((version_hash(&m), Standing::Verified)), "{pinned_rev:?} {listed:?}");
    }
    for (pinned_rev, listed) in [(Some(1), None), (None, Some((1, 2)))] {
        assert_eq!(verify(&blob_2, &bytes, &roster, pinned_rev, listed), Err(Refused::NotV1), "{pinned_rev:?} {listed:?}");
    }
}

const ALICE: Uuid = Uuid::from_u128(0xb);
const F_LABEL: [Field<'static>; 2] = [Field::Id(ALICE), Field::Id(ACCOUNT_F)];
const F_VERSION_1: [u8; 32] = [0xa1; 32];
const MANIFEST_SECRET: [u8; 32] = [0x25; 32];
pub(crate) const FORMED: Option<(&[u8; 32], Uuid)> = Some((&MANIFEST_SECRET, ALICE));
pub(crate) const K_3: [u8; 32] = [0x23; 32];

pub(crate) fn addr_of(account: Uuid) -> [u8; 32] {
    membership_addr(&MANIFEST_SECRET, PROJECT_1, ALICE, account)
}

pub(crate) fn addressed(addr: &[u8; 32], account: Uuid) -> [Field<'_>; 2] {
    [Field::Bytes(addr), Field::Id(account)]
}

#[test]
fn the_membership_address_matches_its_known_answers() {
    assert_eq!(hex(&addr_of(ACCOUNT_F)), "22b95e4dbe4653435fe5b2f845eaeccc4cdf223fccf1f0dfbadb9e4ccaae100e");
    assert_eq!(hex(&addr_of(ACCOUNT_E)), "30dc715e7969a7c1433e9703442a9e7bb439a930da1a2b5dd5e2abcd4baa3e12");
    assert_eq!(hex(&membership_addr(&[0x26; 32], PROJECT_1, ALICE, ACCOUNT_F)), "03644034f240ee7937fbc0557d8449b7d9c1a12b530899993a763411ba04a0cc");
}

pub(crate) fn f_key() -> SigningKey {
    SigningKey::from_seed(&[0x17; 32])
}

fn f_device() -> SigningKey {
    SigningKey::from_seed(&device_key_seed(&[0x33; 32], PROJECT_1))
}

pub(crate) fn padded(json: &str) -> Vec<u8> {
    shared::pad_json(json.to_string()).into_bytes()
}

fn label<'a>(ids: &'a [Field<'a>], payload: &'a [u8], rev: u64) -> Blob<'a> {
    Blob { project: PROJECT_1, slot: "claim-label", ids, rev: Some(rev), payload }
}

fn version(blob: &Blob, author: Uuid, by: &SigningKey, seq: u64, parent: [u8; 32], roster_head: [u8; 32]) -> SigPlain {
    let plain = SigPlain { kind: Kind::Row, author: account_ref(author), signer: signer(&by.verifying_key().to_bytes()), seq, parent, roster_head, ext: vec![], signature: vec![] };
    signed_row(blob, plain, by, ROW_CONTEXT)
}

fn known_version(blob: &Blob, plain: &SigPlain) -> (String, String) {
    (hex(&version_hash(&message(blob, plain).unwrap())), sha256(&plain.signature))
}

/// f's `device` entry at the head, its certificate under f's project identity key.
fn f_certified(roster: &Roster) -> Signed {
    let cert = cert_bytes(&Cert { project: PROJECT_1, account: ACCOUNT_F, device_key: public(&f_device()), project_identity_key: public(&f_key()), ext: vec![] }).unwrap();
    let cert_sig = f_key().sign_for_vectors(IDENTITY_CONTEXT, &cert, RND).unwrap().to_bytes();
    signed(&next(roster, Body::Device { cert, cert_sig }), &f_device(), vec![])
}

/// The chain of "A vouch replayed after a removal" to s = 7: f's member entry at 6 under the used
/// vouch, then c's device's removal of f's instance at 7; with `back`, f's member entry at 8 under a
/// fresh vouch and f's device entry at 9.
pub(crate) fn f_removed(back: bool) -> (Vec<Signed>, Roster) {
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
    let removal = Rotation { kind: REMOVAL, n: 2, m: 3, head_n: HEAD_2, live: 3, instances: vec![instance], claim_secret_hash: Some(CLAIM_SECRET_HASH), ..switch(device_signer()) };
    let mut removal = signed(&next(&roster, Body::Rotation(removal)), &device(), vec![]);
    removal.t = confirmation_tag(&K_3, &removal.e, &removal.sig).to_vec();
    push(&mut roster, removal);
    assert_eq!(hex(&instance), "8fb3b670e97d3b1885c8cf549d6576fdae96822e3a46c07ad7e548d73bea13f4");
    assert_eq!(hex(&roster.head().unwrap().1), "a0583c9efe519531f613fa05b81eeea7998e62dde66cf5dc4b58cff009d94de5");
    if back {
        let fresh = vouch_for(account_ref(ACCOUNT_F), MEMBER, &roster, &device());
        let rejoined = signed(&next(&roster, Body::Member(joiner_at(2, MEMBER, fresh))), &f_key(), vec![]);
        push(&mut roster, rejoined);
        let f_device_entry = f_certified(&roster);
        push(&mut roster, f_device_entry);
    }
    (out, roster)
}

#[test]
fn a_third_party_tombstone_counts_only_against_the_entry_that_ended_the_instance() {
    let tombstone = padded(TOMBSTONE_JSON);
    let (f_addr, e_addr) = (addr_of(ACCOUNT_F), addr_of(ACCOUNT_E));
    let (f_row, e_row) = (addressed(&f_addr, ACCOUNT_F), addressed(&e_addr, ACCOUNT_E));
    let at_2 = label(&f_row, &tombstone, 2);
    let (entries, roster) = f_removed(false);
    let (head_5, head_6, head_7) = (prev(&entries[..6]), prev(&entries[..7]), prev(&entries));
    let counts = |plain: &SigPlain, blob: &Blob, deleted: bool, roster: &Roster| {
        let checked = checked(blob, plain, roster)?;
        membership_writer(blob, &checked.plain, deleted, roster, FORMED)
    };

    let third_party = version(&at_2, ACCOUNT_C, &device(), 1, ZERO, head_6);
    let m = message(&at_2, &third_party).unwrap();
    let at = m.len() - 145;
    assert_eq!((m.len(), hex(&m[..at - 256]).as_str(), &m[at - 256..at], hex(&m[at..]).as_str()), (526, "0000000e636f756e7465642f76322f726f7700000010000000000000000000000000000000010000000b636c61696d2d6c6162656c0000002022b95e4dbe4653435fe5b2f845eaeccc4cdf223fccf1f0dfbadb9e4ccaae100e000000100000000000000000000000000000001700000008000000000000000200000100", &tombstone[..], "00000011010000000000000000000000000000000c00000020601d9804019ee6025fd62735b38b50d6f9ab9343666639f2752bdcc01bf5b5d0000000080000000000000001000000200000000000000000000000000000000000000000000000000000000000000000000000208fb3b670e97d3b1885c8cf549d6576fdae96822e3a46c07ad7e548d73bea13f400000000"));
    let bytes = sig_plain_bytes(&third_party).unwrap();
    assert_eq!((hex(&version_hash(&m)).as_str(), sha256(&third_party.signature).as_str(), bytes.len(), sha256(&bytes).as_str()), ("5f424b504d09844da72f70964f7d79b463569bab1422a591b72ddf0ef2d14373", "f8e1b16156144ed0d26d005e61d331db0e82f752e9b92d4459a05c5f5a4ecf41", 3523, "782d2c6f388e51c6e4c924ad505840f35dcc7dd43625c88891749c34b9e3957a"));
    assert_eq!(counts(&third_party, &at_2, true, &roster), Ok(()));
    assert_eq!(roster.latest_ender(&account_ref(ACCOUNT_F)).map(|(s, _)| s), Some(7));

    let named_after = version(&at_2, ACCOUNT_C, &device(), 1, ZERO, head_7);
    let named_before = version(&at_2, ACCOUNT_C, &device(), 1, ZERO, head_5);
    let by_second = version(&at_2, ACCOUNT_C, &second_device(), 1, ZERO, head_6);
    let alice = padded(r#""Alice""#);
    let live_at_2 = label(&F_LABEL, &alice, 2);
    let live = version(&live_at_2, ACCOUNT_C, &device(), 1, F_VERSION_1, head_6);
    let e_at_2 = label(&e_row, &tombstone, 2);
    let of_e = version(&e_at_2, ACCOUNT_C, &device(), 1, ZERO, head_6);
    let refused = [(&named_after, &at_2, true), (&named_before, &at_2, true), (&by_second, &at_2, true), (&live, &live_at_2, false), (&of_e, &e_at_2, true)];
    let known: Vec<_> = refused.iter().map(|(plain, blob, _)| known_version(blob, plain)).collect();
    let expected = vec![
        ("d8ada423a7a25d00b3491b38d6894edc9288e833cb0cdbb6995dda4b3a8116eb".to_string(), "86baa64edc762a690933b6555f41d4de7e9440ff564f2ca6a8b74aa73782eb15".to_string()),
        ("8989f0cdb912a380de534d84a763cc5f30482de414bf795b0a23badb6bf0363e".to_string(), "4636ea5be5049d642c6ab11b3e1939807dae495818014ecb94d939005bcb6da4".to_string()),
        ("2f424e1e24dbf3c8686ffabb64f35b56256a85acc52ce20cf37418dd93aecfca".to_string(), "cb1c3958f77bd7f8e4e49d04caad9cb4ba544487a33d29b3396c48214c06c356".to_string()),
        ("b092495d4c3acadb9eac3ea43b84bd4d53a19754ae3cf3aa237b4476d7e505a8".to_string(), "201e4c223bb2bf1f111c8b9e4b09a86e86dcfb01dc5d57863caabbae851f9b8c".to_string()),
        ("df2a625ad22dddf4d0d9890faee01f2247575ba9b99cc8d11c0658f187d1e624".to_string(), "f2b25a31c86775c0ace7bda13b4e785fb87cea35f51f5d3d69091d3e89ccda2e".to_string()),
    ];
    assert_eq!(known, expected);
    for (plain, blob, deleted) in refused {
        assert!(checked(blob, plain, &roster).is_ok());
        assert_eq!(counts(plain, blob, deleted, &roster), Err(Refused::Writer));
    }
    let f_label = label(&F_LABEL, &tombstone, 2);
    let by_participant = version(&f_label, ACCOUNT_C, &device(), 1, F_VERSION_1, head_6);
    assert_eq!(known_version(&f_label, &by_participant).0, "9b48096dc84434879acf7c2722cba0e654a63d2fa61f63ae1449cd8b2460e7d3");
    assert_eq!(counts(&by_participant, &f_label, true, &roster), Err(Refused::Writer), "the form before 0.234 (c) counts no more");
    let live_by_addr = label(&f_row, &alice, 2);
    let live_at_addr = version(&live_by_addr, ACCOUNT_C, &device(), 1, ZERO, head_6);
    assert_eq!(counts(&live_at_addr, &live_by_addr, false, &roster), Err(Refused::Writer), "a live version at f's addr");
    let expense = Blob { slot: "expense", ids: &IDS, ..at_2 };
    assert_eq!(membership_writer(&expense, &third_party, true, &roster, FORMED), Err(Refused::Slot));
}

#[test]
fn a_closing_tombstone_counts_only_at_an_addr_that_maps_to_its_row() {
    let tombstone = padded(TOMBSTONE_JSON);
    let (entries, roster) = f_removed(false);
    let head_6 = prev(&entries[..7]);
    let f_addr = addr_of(ACCOUNT_F);
    let other_secret = membership_addr(&[0x26; 32], PROJECT_1, ALICE, ACCOUNT_F);
    let verdict = |addr: &[u8; 32], formed: Option<(&[u8; 32], Uuid)>| {
        let ids = addressed(addr, ACCOUNT_F);
        let blob = label(&ids, &tombstone, 2);
        let plain = version(&blob, ACCOUNT_C, &device(), 1, ZERO, head_6);
        membership_writer(&blob, &checked(&blob, &plain, &roster).unwrap().plain, true, &roster, formed)
    };
    assert_eq!(verdict(&f_addr, FORMED), Ok(()));
    assert_eq!(verdict(&addr_of(ACCOUNT_E), FORMED), Err(Refused::Address), "e's row listed as f's");
    assert_eq!(verdict(&other_secret, FORMED), Err(Refused::Address), "f's row under another secret");
    assert_eq!(verdict(&f_addr, Some((&MANIFEST_SECRET, Uuid::from_u128(0xd)))), Err(Refused::Address), "another participant");
    assert_eq!(verdict(&f_addr, Some((&[0x26; 32], ALICE))), Err(Refused::Address), "another secret");
    assert_eq!(verdict(&f_addr, None), Err(Refused::Unmapped), "no secret to map it with");
    assert_eq!(verdict(&addr_of(ACCOUNT_E), None), Err(Refused::Unmapped), "a forged one reads the same without the secret");
    let f_row = addressed(&f_addr, ACCOUNT_F);
    let closed = label(&f_row, &tombstone, 2);
    let converted = signed_row(&closed, unsigned(Kind::Convert, ZERO, head_6, &device()), &device(), CONVERT_CONTEXT);
    let read = checked(&closed, &converted, &roster).unwrap();
    assert_eq!(membership_writer(&closed, &read.plain, true, &roster, FORMED), Err(Refused::Writer), "a kind 2 in the address form");

    let (entries, back) = f_removed(true);
    let ids = addressed(&f_addr, ACCOUNT_F);
    let blob = label(&ids, &tombstone, 3);
    let own = version(&blob, ACCOUNT_F, &f_device(), 1, ZERO, prev(&entries));
    assert_eq!(membership_writer(&blob, &checked(&blob, &own, &back).unwrap().plain, true, &back, FORMED), Err(Refused::Slot), "an own version names E");

    let key = device();
    let closer = Closer { project: PROJECT_1, author: account_ref(ACCOUNT_C), seq: 1, closing_prev: head_6, key: &key, epoch: 3, k_m: &K_3 };
    let listed = |addr: [u8; 32]| ListedRow { slot: "claim-label", addr, account: ACCOUNT_F, stored_rev: 1 };
    assert_eq!(close(&closer, &listed(addr_of(ACCOUNT_E)), Some(ACCOUNT_E)).err(), Some(Refused::Address), "a row the closer maps to e is skipped");
    assert!(close(&closer, &listed(addr_of(ACCOUNT_E)), None).is_ok(), "one it cannot compute is written");
    assert!(close(&closer, &listed(f_addr), Some(ACCOUNT_F)).is_ok());
}

#[test]
fn a_closing_tombstone_reads_rejoined_whatever_its_mapping() {
    let tombstone = padded(TOMBSTONE_JSON);
    let (entries, back) = f_removed(true);
    let head_6 = prev(&entries[..7]);
    let (f_addr, e_addr) = (addr_of(ACCOUNT_F), addr_of(ACCOUNT_E));
    for (addr, formed) in [(f_addr, FORMED), (e_addr, FORMED), (f_addr, Some((&[0x26; 32], ALICE))), (f_addr, None), (e_addr, None)] {
        let ids = addressed(&addr, ACCOUNT_F);
        let blob = label(&ids, &tombstone, 2);
        let plain = version(&blob, ACCOUNT_C, &device(), 1, ZERO, head_6);
        assert_eq!(membership_writer(&blob, &checked(&blob, &plain, &back).unwrap().plain, true, &back, formed), Err(Refused::Rejoined));
    }
}

#[test]
fn a_closer_writes_its_tombstone_unread() {
    let (entries, roster) = f_removed(false);
    let closing_prev = prev(&entries[..7]);
    let f_addr = addr_of(ACCOUNT_F);
    let ids = addressed(&f_addr, ACCOUNT_F);
    let pick = |epoch: u32| if epoch == 3 { Pick::Key(K_3) } else { Pick::Unreadable };
    let keys = Keys::Project { project: PROJECT_1, pick: &pick };
    let (first, second) = (device(), second_device());
    let closer = Closer { project: PROJECT_1, author: account_ref(ACCOUNT_C), seq: 1, closing_prev, key: &first, epoch: 3, k_m: &K_3 };
    let (_, back) = f_removed(true);
    let at_4 = Slot { name: "claim-label", ids: &F_LABEL, rev: Some(4) };
    let gap_row = seal_with(&at_4, Under::Project { project: PROJECT_1, epoch: 2, key: &[0x22; 32] }, &padded(r#""Alice""#), [0x05; 24]).unwrap();
    assert!(open_slot(&at_4, &keys, true, &gap_row).is_err(), "the listed row's epoch is a gap in the closer's keyring");
    let read = |closer: &Closer, slot: &str, roster: &Roster| {
        let (pair, sig) = close(closer, &ListedRow { slot, addr: f_addr, account: ACCOUNT_F, stored_rev: 4 }, Some(ACCOUNT_F))?;
        let Opened::V2(payload) = open_slot(&Slot { name: slot, ids: &ids, rev: Some(5) }, &keys, true, &pair).map_err(Refused::Pair)? else {
            return Err(Refused::Slot);
        };
        assert_eq!(payload, padded(TOMBSTONE_JSON));
        let blob = Blob { project: PROJECT_1, slot, ids: &ids, rev: Some(5), payload: &payload };
        let checked = open(&blob, &keys, &sig, roster, None, None)?;
        assert_eq!((checked.plain.kind, checked.plain.parent, checked.plain.roster_head, checked.plain.author, checked.plain.seq), (Kind::Row, ZERO, closing_prev, account_ref(ACCOUNT_C), 1));
        membership_writer(&blob, &checked.plain, true, roster, FORMED)
    };
    for slot in MEMBERSHIP_SLOTS {
        assert_eq!(read(&closer, slot, &roster), Ok(()), "{slot}");
        assert_eq!(read(&closer, slot, &back), Err(Refused::Rejoined), "{slot} after f re-joined");
        assert_eq!(read(&Closer { key: &second, ..closer }, slot, &roster), Err(Refused::Writer), "{slot} by a signer that did not close f");
    }
    assert_eq!(close(&closer, &ListedRow { slot: "expense", addr: f_addr, account: ACCOUNT_F, stored_rev: 4 }, None).err(), Some(Refused::Slot));
    assert_eq!(close(&closer, &ListedRow { slot: "claim-label", addr: f_addr, account: ACCOUNT_F, stored_rev: i64::MAX as u64 }, None).err(), Some(Refused::Slot));
}

#[test]
fn a_self_healers_tombstone_counts_for_nothing_and_its_closers_does() {
    let tombstone = padded(TOMBSTONE_JSON);
    let f_addr = addr_of(ACCOUNT_F);
    let f_row = addressed(&f_addr, ACCOUNT_F);
    let at_2 = label(&f_row, &tombstone, 2);
    let mut entries = chain()[..6].to_vec();
    let mut roster = walked(&entries).unwrap();
    let used = vouch_for(account_ref(ACCOUNT_F), MEMBER, &roster, &device());
    let joined = signed(&next(&roster, Body::Member(joiner(MEMBER, used))), &f_key(), vec![]);
    let instance = roster_hash(&joined.e, &joined.sig, &joined.t);
    let heal = Rotation { kind: SELF_HEAL, n: 2, m: 3, head_n: HEAD_2, gap: Some((2, 2)), notice: Some((2, HEAD_2, 3)), s: Some(2), ..switch(device_signer()) };
    let closer = Rotation { n: 3, m: 4, head_n: HEAD_2, instances: vec![instance], s: Some(4), ..switch(device_signer()) };
    roster.append(&joined).unwrap();
    entries.push(joined);
    let left = signed(&next(&roster, Body::Leave { member: account_ref(ACCOUNT_F), instance }), &f_key(), vec![]);
    roster.append(&left).unwrap();
    entries.push(left);
    let counts = |head: [u8; 32], roster: &Roster| {
        let plain = version(&at_2, ACCOUNT_C, &device(), 1, ZERO, head);
        membership_writer(&at_2, &checked(&at_2, &plain, roster)?.plain, true, roster, FORMED)
    };
    for (rotation, k_m) in [(heal, K_3), (closer, [0x24; 32])] {
        let mut entry = signed(&next(&roster, Body::Rotation(rotation)), &device(), vec![]);
        entry.t = confirmation_tag(&k_m, &entry.e, &entry.sig).to_vec();
        roster.append(&entry).unwrap();
        entries.push(entry);
        if entries.len() == 9 {
            assert_eq!(counts(prev(&entries[..8]), &roster), Err(Refused::Writer), "the self-heal closes none of f's rows");
        }
    }
    assert_eq!(counts(prev(&entries[..8]), &roster), Err(Refused::Writer), "nor once its closer landed");
    assert_eq!(counts(prev(&entries[..9]), &roster), Ok(()), "the closer's tombstone counts against it");
}

#[test]
fn a_rejoined_account_takes_its_rows_back_under_its_own_signature() {
    let tombstone = padded(TOMBSTONE_JSON);
    let alice = padded(r#""Alice""#);
    let f_addr = addr_of(ACCOUNT_F);
    let f_row = addressed(&f_addr, ACCOUNT_F);
    let at_2 = label(&f_row, &tombstone, 2);
    let (removed, before) = f_removed(false);
    let third_party = version(&at_2, ACCOUNT_C, &device(), 1, ZERO, prev(&removed[..7]));
    let counted = checked(&at_2, &third_party, &before).unwrap();
    assert_eq!(membership_writer(&at_2, &counted.plain, true, &before, FORMED), Ok(()));

    let (entries, roster) = f_removed(true);
    let known: Vec<_> = entries[8..].iter().map(|signed| (signed.e.len(), sha256(&signed.e), sha256(&signed.sig), hex(&roster_hash(&signed.e, &signed.sig, &signed.t)))).collect();
    let expected = vec![
        (8924, "c8e7c30604596cf30946184bb575c7433a0e473d28237f16c7aa91ed793f327f".to_string(), "1e742e797be50218de555a9eb98d80940f91f20ed9a37c1cc892db0d4328e8c8".to_string(), "8d427332a09ac7a8e249c6db6608111150472eabb3ffdb0a64f3da363b25abd0".to_string()),
        (7527, "9889b1e8e7cce496b53e1c5b3ccee11a7285da1eb40d1789d441644ea4341b34".to_string(), "683e2a78ae7ae1a98b12685279bb48b00a90d8b23addcd984d2d27ae2390a70c".to_string(), "888f4fe38df8ad5f6d76d88d052d9929c12ed0261755d472fc660f34ec36eac3".to_string()),
    ];
    assert_eq!(known, expected);
    for rejoined in [&walked(&entries[..9]).unwrap(), &roster] {
        let checked = checked(&at_2, &third_party, rejoined).unwrap();
        assert_eq!(membership_writer(&at_2, &checked.plain, true, rejoined, FORMED), Err(Refused::Rejoined));
    }

    let head_9 = prev(&entries);
    let ended = label(&F_LABEL, &tombstone, 3);
    let own_tombstone = version(&ended, ACCOUNT_F, &f_device(), 1, counted.version_hash, head_9);
    let written = label(&F_LABEL, &alice, 3);
    let written_back = version(&written, ACCOUNT_F, &f_device(), 1, counted.version_hash, head_9);
    let tombstone_hash = version_hash(&message(&ended, &own_tombstone).unwrap());
    let after = label(&F_LABEL, &alice, 4);
    let over_own = version(&after, ACCOUNT_F, &f_device(), 2, tombstone_hash, head_9);
    let known: Vec<_> = [(&ended, &own_tombstone), (&written, &written_back), (&after, &over_own)].iter().map(|(blob, plain)| known_version(blob, plain)).collect();
    let expected = vec![
        ("bf13dbb18350a956890013a668a2ee1e8e65a64ac40d6f8ac0deb41f96a1762f".to_string(), "877e84b3a1a68494d2d5ba9db75f08ef748bf5c1e5f03302ef69f5286e02827c".to_string()),
        ("a2f67cfa6ff6075ec4bab109b6ce33c1530ad27522c2c8c9192af0a1bccfdccc".to_string(), "cf5ac29b9ee09e19b1e8c36acf73a173fef5e591160d149d10a05301b12e7a72".to_string()),
        ("fda0b6847e68939b9c9e9c341e22b451425f3d6bec49a6d84ee6abab00efbf1c".to_string(), "b672d223023c4321a3a9d5c1186aab2e6f045294021b6aa8fdf8606e9be26b98".to_string()),
    ];
    assert_eq!(known, expected);
    for (blob, plain, deleted) in [(&ended, &own_tombstone, true), (&written, &written_back, false), (&after, &over_own, false)] {
        let checked = checked(blob, plain, &roster).unwrap();
        assert_eq!((checked.standing, membership_writer(blob, &checked.plain, deleted, &roster, None)), (Standing::Verified, Ok(())));
    }
    assert_eq!(after_tombstone("claim-label", 3, &tombstone_hash, 4, Some(&tombstone_hash)), Ok(()));
    assert_eq!(after_tombstone("expense", 3, &tombstone_hash, 4, Some(&tombstone_hash)), Err(ShapesRefused::AfterTombstone));
}

/// `f_removed(true)`, then the removal of f's second instance at 10 by c's second device; with
/// `back`, f's member entry at 11 under a fresh vouch by c's first device.
fn f_removed_twice(back: bool) -> (Vec<Signed>, Roster) {
    let (mut out, mut roster) = f_removed(true);
    let instance = roster_hash(&out[8].e, &out[8].sig, &out[8].t);
    let removal = Rotation { kind: REMOVAL, n: 3, m: 4, head_n: HEAD_2, live: 4, instances: vec![instance], claim_secret_hash: Some(CLAIM_SECRET_HASH), ..switch(signer(&public(&second_device()))) };
    let mut removal = signed(&next(&roster, Body::Rotation(removal)), &second_device(), vec![]);
    removal.t = confirmation_tag(&[0x24; 32], &removal.e, &removal.sig).to_vec();
    roster.append(&removal).unwrap();
    out.push(removal);
    if back {
        let fresh = vouch_for(account_ref(ACCOUNT_F), MEMBER, &roster, &device());
        let rejoined = signed(&next(&roster, Body::Member(joiner_at(3, MEMBER, fresh))), &f_key(), vec![]);
        roster.append(&rejoined).unwrap();
        out.push(rejoined);
    }
    (out, roster)
}

/// `f_removed_twice(true)`, then f's device certifying itself again at 12, its first sync of the
/// instance 11 starts.
fn f_recertified() -> (Vec<Signed>, Roster) {
    let (mut out, mut roster) = f_removed_twice(true);
    let entry = f_certified(&roster);
    roster.append(&entry).unwrap();
    out.push(entry);
    (out, roster)
}

/// f's label written back at `rev` 3 in "Tombstones of the membership slots", over c's tombstone.
fn written_back(entries: &[Signed], alice: &[u8]) -> SigPlain {
    let tombstone = padded(TOMBSTONE_JSON);
    let f_addr = addr_of(ACCOUNT_F);
    let f_row = addressed(&f_addr, ACCOUNT_F);
    let at_2 = label(&f_row, &tombstone, 2);
    let third_party = version(&at_2, ACCOUNT_C, &device(), 1, ZERO, prev(&entries[..7]));
    version(&label(&F_LABEL, alice, 3), ACCOUNT_F, &f_device(), 1, version_hash(&message(&at_2, &third_party).unwrap()), prev(&entries[..10]))
}

#[test]
fn an_older_enders_tombstone_counts_nothing_after_a_later_end() {
    let tombstone = padded(TOMBSTONE_JSON);
    let f_addr = addr_of(ACCOUNT_F);
    let f_row = addressed(&f_addr, ACCOUNT_F);
    let at_4 = label(&f_row, &tombstone, 4);
    let (entries, roster) = f_removed_twice(false);
    let (head_6, head_9) = (prev(&entries[..7]), prev(&entries[..10]));
    let older = version(&at_4, ACCOUNT_C, &device(), 2, ZERO, head_6);
    let later = version(&at_4, ACCOUNT_C, &second_device(), 1, ZERO, head_9);
    assert_eq!(roster.latest_ender(&account_ref(ACCOUNT_F)).map(|(s, _)| s), Some(10));
    let known: Vec<_> = [&older, &later].iter().map(|plain| known_version(&at_4, plain)).collect();
    let expected = vec![
        ("60249d636801e415c9adb196675e9f83e97062ac2aa79e943bbf1ad3469373ff".to_string(), "8776748a2e92350f0b17a6bbbca1356258ef7b34e50a6c7e9335a1aec09a5686".to_string()),
        ("113fb7f8a93c0e682202ed74e8acf638c6fb026c3edf0f41cd85aaa80375348f".to_string(), "31d38b0493fcdd3f93722ff83322eb291f121a0d1099f57f19041ed09af17e44".to_string()),
    ];
    assert_eq!(known, expected);
    let older_at_9 = version(&at_4, ACCOUNT_C, &device(), 2, ZERO, head_9);
    let later_at_6 = version(&at_4, ACCOUNT_C, &second_device(), 1, ZERO, head_6);
    for (plain, expected) in [(&later, Ok(())), (&older, Err(Refused::Writer)), (&older_at_9, Err(Refused::Writer)), (&later_at_6, Err(Refused::Writer))] {
        let checked = checked(&at_4, plain, &roster).unwrap();
        assert_eq!(membership_writer(&at_4, &checked.plain, true, &roster, FORMED), expected);
    }

    let (entries, back) = f_removed_twice(true);
    let known: Vec<_> = entries[10..].iter().map(|signed| (signed.e.len(), sha256(&signed.e), sha256(&signed.sig), hex(&roster_hash(&signed.e, &signed.sig, &signed.t)))).collect();
    let expected = vec![
        (435, "61d34c5d41d508ae90630922f6724532a043400f6d35596fed18664658af0215".to_string(), "58a904ea46aee1dab4cc30dfa37758aa95113df919e5a62685fd46ca1e7db78a".to_string(), "ca3c91986f6eabf2dcf7f37030cb18b94c4a1499fa97d274bc40d8a9feace98a".to_string()),
        (8924, "324abc618ec14c1a3ff6797bbb7d1becbaba569b9895b04a2a524b4fbba20a39".to_string(), "5a82a2ba267e607ba80554448479c5ceccbab063db9f459eb4d5f60b0a5ed8f3".to_string(), "76d23adbd860191a9f1d03b5767ba52baf36aa2cb862f2027e417ef852c24d3a".to_string()),
    ];
    assert_eq!(known, expected);
    for (plain, expected) in [(&later, Err(Refused::Rejoined)), (&older, Err(Refused::Writer))] {
        let checked = checked(&at_4, plain, &back).unwrap();
        assert_eq!(membership_writer(&at_4, &checked.plain, true, &back, FORMED), expected);
    }
}

#[test]
fn an_ended_accounts_own_label_reads_as_ended() {
    let tombstone = padded(TOMBSTONE_JSON);
    let alice = padded(r#""Alice""#);
    let (entries, roster) = f_removed_twice(false);
    let (at_3, ended_3) = (label(&F_LABEL, &alice, 3), label(&F_LABEL, &tombstone, 3));
    let own_label = written_back(&entries, &alice);
    let own_tombstone = version(&ended_3, ACCOUNT_F, &f_device(), 1, own_label.parent, own_label.roster_head);
    let label_hash = version_hash(&message(&at_3, &own_label).unwrap());
    for (blob, plain, deleted, expected) in [(&at_3, &own_label, false, Err(Refused::Ended)), (&ended_3, &own_tombstone, true, Ok(()))] {
        let checked = checked(blob, plain, &roster).unwrap();
        assert_eq!((checked.standing, membership_writer(blob, &checked.plain, deleted, &roster, None)), (Standing::Verified, expected));
    }
    let at_4 = label(&F_LABEL, &alice, 4);
    let after_end = version(&at_4, ACCOUNT_F, &f_device(), 2, label_hash, prev(&entries));
    assert_eq!(checked(&at_4, &after_end, &roster), Err(Refused::Signer));

    let (entries, back) = f_removed_twice(true);
    let after_rejoin = version(&at_4, ACCOUNT_F, &f_device(), 2, label_hash, prev(&entries));
    let known: Vec<_> = [&after_end, &after_rejoin].iter().map(|plain| known_version(&at_4, plain)).collect();
    let expected = vec![
        ("584a3f7525775d945372b8050e9c4c18132d7c5a7ec1fde43f3c08b5ce6521b4".to_string(), "68aeac2ebdb8dd2ee50bc8987084d63ec48eca89c27aff1e84e378f1a014161e".to_string()),
        ("a823a7fae10536e6136761e5b0252855cf623c57c0ae3fbde849088381bd18f7".to_string(), "484a88922aeece08e76a07bb689e0a5c72f857eb481fcd0b7d09e10ca8cfd4d4".to_string()),
    ];
    assert_eq!(known, expected);
    let checked_3 = checked(&at_3, &own_label, &back).unwrap();
    assert_eq!((checked_3.standing, membership_writer(&at_3, &checked_3.plain, false, &back, None)), (Standing::Verified, Err(Refused::Ended)));
    assert_eq!(checked(&at_4, &after_rejoin, &back), Err(Refused::Signer));

    let (entries, recertified) = f_recertified();
    let after_device = version(&at_4, ACCOUNT_F, &f_device(), 2, label_hash, prev(&entries));
    assert_eq!(known_version(&at_4, &after_device), ("e05450382855b933487714e4f32b1160b61f93a7316804914a14dfcc076d2f66".to_string(), "d428b409da7c2797f64643e5795f0b60f6396cc91b67731b5f1422a86af61d7d".to_string()));
    for (blob, plain, expected) in [(&at_3, &own_label, Err(Refused::Ended)), (&at_4, &after_device, Ok(()))] {
        let checked = checked(blob, plain, &recertified).unwrap();
        assert_eq!((checked.standing, membership_writer(blob, &checked.plain, false, &recertified, None)), (Standing::Verified, expected));
    }
}

#[test]
fn an_ended_accounts_device_certificate_counts_nothing() {
    let payload = payload();
    let expense = blob(&payload, 1);
    let (entries, roster) = f_removed_twice(true);
    let f_signer = signer(&public(&f_device()));
    let by_f = |s: usize| version(&expense, ACCOUNT_F, &f_device(), 3, [0; 32], prev(&entries[..=s]));
    let known: Vec<_> = [9, 10].iter().map(|s| known_version(&expense, &by_f(*s))).collect();
    let expected = vec![
        ("0d60214fec7908eddb1a93ae2dbcbd31100a3acb9cdb1ed3a02151ea0d172ee1".to_string(), "7e32d9fac6bffbec8dafb9b7915e8a84b6a716e4358ac6921efc4c131ccd014b".to_string()),
        ("beb30e5048386bc5f7ea819387fa72a33e03e63ef1464fdaceabab47a8f11cfd".to_string(), "afa7a882cadd7534224956cd31a966fbdda20c0aab7f3722bc0f36300e1e71ea".to_string()),
    ];
    assert_eq!(known, expected);
    assert_eq!(checked(&expense, &by_f(9), &roster).map(|checked| checked.standing), Ok(Standing::Verified));
    assert_eq!(checked(&expense, &by_f(10), &roster), Err(Refused::Signer));
    assert_eq!(checked(&expense, &by_f(11), &roster), Err(Refused::Signer));
    let counts: Vec<bool> = (8..=11).map(|s| roster.signer_at(s, &f_signer).is_some()).collect();
    assert_eq!(counts, vec![false, true, false, false]);

    let (entries, recertified) = f_recertified();
    let known: Vec<_> = entries[12..].iter().map(|signed| (signed.e.len(), sha256(&signed.e), sha256(&signed.sig), hex(&roster_hash(&signed.e, &signed.sig, &signed.t)))).collect();
    assert_eq!(known, vec![(7527, "89dd8516936cacd7be36d82dd63994d528f0ad447d493f111b1c0198d7cedc3b".to_string(), "dc72d1026a9f583aeec08860cdbb3c2911dabf763ede072a761b587fcf8f082b".to_string(), "afa5c120abc848dff1c491ccdf90bafd5eb7d4af823e8e60926a16748aa65a2c".to_string())]);
    let by_f_at_12 = version(&expense, ACCOUNT_F, &f_device(), 3, [0; 32], prev(&entries));
    assert_eq!(known_version(&expense, &by_f_at_12), ("1b122e2122b54710236afb9212d4a9e88f0f217b3f7de69c824cabe2e9e1742a".to_string(), "451bb990fac347a2189e997b210897d95fb8f18c1ad193f899d4aef6706a4190".to_string()));
    assert_eq!(checked(&expense, &by_f_at_12, &recertified).map(|checked| checked.standing), Ok(Standing::Verified));
    assert_eq!(checked(&expense, &by_f(11), &recertified), Err(Refused::Signer));
    let counts: Vec<bool> = (8..=12).map(|s| recertified.signer_at(s, &f_signer).is_some()).collect();
    assert_eq!(counts, vec![false, true, false, false, true]);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn a_signed_row_with_any_one_bit_flipped_is_refused(at in any::<usize>(), bit in any::<u8>(), in_payload in any::<bool>()) {
        let (bytes, roster) = &*ROW_1;
        let mut payload = payload();
        let mut bytes = bytes.clone();
        let target = if in_payload { &mut payload } else { &mut bytes };
        let at = at % target.len();
        target[at] ^= 1 << (bit % 8);
        prop_assert!(verify(&blob(&payload, 1), &bytes, roster, None, None).is_err());
    }
}

type Ended = ([(Vec<Signed>, Roster); 4], [[u8; 32]; 2]);

static ENDED: std::sync::LazyLock<Ended> =
    std::sync::LazyLock::new(|| ([f_removed(false), f_removed(true), f_removed_twice(false), f_removed_twice(true)], [device_signer(), signer(&public(&second_device()))]));

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn a_carried_tombstone_is_the_fault_only_for_a_holder_of_its_secret(
        at in 0..4usize, by in 0..2usize, at_ender in any::<bool>(), s in any::<usize>(),
        formed in (0..2usize, 0..2usize, 0..2usize), forged in proptest::option::of(any::<[u8; 32]>()),
        held in proptest::option::of((0..2usize, 0..2usize)),
    ) {
        let (ended, signers) = &*ENDED;
        let (entries, roster) = &ended[at];
        let (secrets, participants, accounts) = ([MANIFEST_SECRET, [0x26; 32]], [ALICE, Uuid::from_u128(0xd)], [ACCOUNT_F, ACCOUNT_E]);
        let ender = roster.latest_ender(&account_ref(ACCOUNT_F)).unwrap().0 as usize;
        let s = if at_ender { ender - 1 } else { s % entries.len() };
        let addr = forged.unwrap_or_else(|| membership_addr(&secrets[formed.0], PROJECT_1, participants[formed.1], accounts[formed.2]));
        let ids = addressed(&addr, ACCOUNT_F);
        let tombstone = padded(TOMBSTONE_JSON);
        let blob = label(&ids, &tombstone, 2);
        let plain = SigPlain { kind: Kind::Row, author: account_ref(ACCOUNT_C), signer: signers[by], seq: 1, parent: ZERO, roster_head: prev(&entries[..=s]), ext: vec![], signature: vec![] };
        let read = |formed: Option<(&[u8; 32], Uuid)>| membership_writer(&blob, &plain, true, roster, formed);
        let holder = held.map(|(secret, participant)| (&secrets[secret], participants[participant]));
        let (unheld, by_holder) = (read(None), read(holder));
        let once_it_arrives = forged.is_none().then(|| read(Some((&secrets[formed.0], participants[formed.1]))));

        prop_assert!(matches!(unheld, Err(Refused::Writer | Refused::Rejoined | Refused::Unmapped)), "without S neither counted nor the fault: {unheld:?}");
        if roster.live(&account_ref(ACCOUNT_F)) {
            prop_assert_ne!(unheld, Err(Refused::Unmapped));
        }
        if unheld == Err(Refused::Unmapped) {
            let maps = holder.is_some_and(|(secret, participant)| membership_addr(secret, PROJECT_1, participant, ACCOUNT_F) == addr);
            let expected = match holder {
                None => Err(Refused::Unmapped),
                Some(_) if maps => Ok(()),
                Some(_) => Err(Refused::Address),
            };
            prop_assert_eq!(by_holder, expected);
            if let Some(again) = once_it_arrives {
                prop_assert_eq!(again, if accounts[formed.2] == ACCOUNT_F { Ok(()) } else { Err(Refused::Address) });
            }
        } else {
            prop_assert_eq!(by_holder, unheld, "Writer and Rejoined whatever the mapping");
            prop_assert!(once_it_arrives.is_none_or(|again| again == unheld));
        }
    }
}

/// The chain to s = 5, f's member entry at 6 under the used vouch, f's device at 7, f's `leave` at
/// 8, then c's first device's switch at 9 from epoch 2 to 3 listing f's leave-ended instance.
fn f_left() -> (Vec<Signed>, Roster) {
    let (mut out, _) = f_removed(false);
    out.truncate(7);
    let instance = roster_hash(&out[6].e, &out[6].sig, &out[6].t);
    let mut roster = walked(&out).unwrap();
    let f_device_entry = f_certified(&roster);
    roster.append(&f_device_entry).unwrap();
    let left = signed(&next(&roster, Body::Leave { member: account_ref(ACCOUNT_F), instance }), &f_key(), vec![]);
    roster.append(&left).unwrap();
    let listing = Rotation { n: 2, m: 3, head_n: HEAD_2, instances: vec![instance], ..switch(device_signer()) };
    let mut listing = signed(&next(&roster, Body::Rotation(listing)), &device(), vec![]);
    listing.t = confirmation_tag(&K_3, &listing.e, &listing.sig).to_vec();
    roster.append(&listing).unwrap();
    out.extend([f_device_entry, left, listing]);
    (out, roster)
}

#[test]
fn a_leavers_rows_read_from_its_leave_entry() {
    let tombstone = padded(TOMBSTONE_JSON);
    let alice = padded(r#""Alice""#);
    let (entries, roster) = f_left();
    let known: Vec<_> = entries[7..].iter().map(|signed| (signed.e.len(), sha256(&signed.e), sha256(&signed.sig), hex(&roster_hash(&signed.e, &signed.sig, &signed.t)))).collect();
    let expected = vec![
        (7527, "c1be678d823f6bca5c5c12be2c2b1859cf9b91fb57f9545288d9ebd95afc4259".to_string(), "8e82966d5526a9621fb9abf69acf56697ccfc0960085b4fbd0706fd5eee78fa5".to_string(), "df9f79bd9efa5a50ac36bd2697db29b0c5cac79bf713708f0748c8ab4ff525be".to_string()),
        (156, "28c928b4e8c8be26158a3fbacd147f966123a68a20a148eb72cfe34eae1fee5b".to_string(), "2c2108af1d6ae5053ddf5ee8d2d9bad69cb33e5955eadbfbec0a645a0aa12e36".to_string(), "7816ca5a65ee37087fc47984137890647521443cef417f5b224591065a7353e2".to_string()),
        (403, "3bd3a3e27f5a1b9e2f53ad4f294d9d276da527fbd84c0c4a30f2de693683e66b".to_string(), "6b850a25aeb9e8651c175d6bf95b6faa8a576f6cda0be91fc6f64ea89db2b119".to_string(), "5c3930b580fb00e3b1f64c1a8cf96be4660409b9e9f73b4dc19c128dfc1c4082".to_string()),
    ];
    assert_eq!(known, expected);
    assert_eq!(roster.latest_ender(&account_ref(ACCOUNT_F)).map(|(s, _)| s), Some(9));
    let (head_7, head_8) = (prev(&entries[..8]), prev(&entries[..9]));
    let (at_2, ended_2) = (label(&F_LABEL, &alice, 2), label(&F_LABEL, &tombstone, 2));
    let f_addr = addr_of(ACCOUNT_F);
    let f_row = addressed(&f_addr, ACCOUNT_F);
    let closed_2 = label(&f_row, &tombstone, 2);
    let own_label = version(&at_2, ACCOUNT_F, &f_device(), 1, F_VERSION_1, head_7);
    let own_tombstone = version(&ended_2, ACCOUNT_F, &f_device(), 1, F_VERSION_1, head_7);
    let third_party = version(&closed_2, ACCOUNT_C, &device(), 1, ZERO, head_8);
    let at_the_leave = version(&closed_2, ACCOUNT_C, &device(), 1, ZERO, head_7);
    let known: Vec<_> = [(&at_2, &own_label), (&closed_2, &third_party)].iter().map(|(blob, plain)| known_version(blob, plain)).collect();
    let expected = vec![
        ("603ab0ebb3ac10ec16b6f88e4742726f28f982f6f5d237da04a199f89f3dbcd9".to_string(), "1655918e9a70f831c01c9ee15b69649a6cfde3d99ab4026e71a1a8e7ba9adc07".to_string()),
        ("953f5ec7a37153842ba947c54b8fab10075060f4dc797f38ee766da9e23ab266".to_string(), "fc6bc72c19df8bfca6b652e7894a4d30004274849256bc0f0a1f20e99d7d5e56".to_string()),
    ];
    assert_eq!(known, expected);
    for (blob, plain, deleted, expected) in [(&at_2, &own_label, false, Err(Refused::Ended)), (&ended_2, &own_tombstone, true, Ok(())), (&closed_2, &third_party, true, Ok(())), (&closed_2, &at_the_leave, true, Err(Refused::Writer))] {
        let checked = checked(blob, plain, &roster).unwrap();
        assert_eq!((checked.standing, membership_writer(blob, &checked.plain, deleted, &roster, FORMED)), (Standing::Verified, expected));
    }
    let after_leave = version(&at_2, ACCOUNT_F, &f_device(), 1, F_VERSION_1, head_8);
    assert_eq!(checked(&at_2, &after_leave, &roster), Err(Refused::Signer));
}
