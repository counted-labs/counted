use super::*;
use crate::v2_pair::{seal_with, Pick, Under};
use crate::v2_roster::tests::{chain, device, genesis, next, pik, prev, second_device, signed, walked, ACCOUNT_C, PROJECT_1, RND};
use crate::v2_roster::{account_ref, Body, Roster};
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
    verify(blob, &sig_plain_bytes(plain).unwrap(), roster)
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
    assert_eq!(open(&blob_1, &keys, &pair, &genesis_roster()), Ok(checked_1));
    let blob_2 = blob(&payload, 2);
    assert_eq!(open(&blob_2, &keys, &pair, &genesis_roster()), Err(Refused::Pair(crate::v2_pair::Refused::Aead)));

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

    let bytes = sig_plain_bytes(&row_1()).unwrap();
    assert_eq!(read_sig_plain(&[&bytes[..], &[0]].concat()), Err(Malformed::Form));
    let mut kind_3 = bytes.clone();
    kind_3[0] = 3;
    assert_eq!(read_sig_plain(&kind_3), Err(Malformed::Range));
    assert_eq!(read_sig_plain(&bytes[..bytes.len() - 1]), Err(Malformed::Truncated));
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
        prop_assert!(verify(&blob(&payload, 1), &bytes, roster).is_err());
    }
}
