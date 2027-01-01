use super::*;
use crate::v2_shapes::{pcert, project_identity_seed};
use proptest::prelude::*;
use shared::composite_sig::SigningKey;

const PROJECT_1: Uuid = Uuid::from_u128(1);
const PROJECT_2: Uuid = Uuid::from_u128(2);
const ACCOUNT_C: Uuid = Uuid::from_u128(0xc);
const ACCOUNT_E: Uuid = Uuid::from_u128(0xe);
const MASTER_KEY: [u8; 32] = [0x07; 32];
const IDENTITY_SEED: [u8; 32] = [0x12; 32];
const DEVICE_SEED: [u8; 32] = [0x14; 32];
const RND: [u8; 32] = [0x13; 32];

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

fn identity_key() -> SigningKey {
    SigningKey::from_seed(&IDENTITY_SEED)
}

fn project_identity_key() -> SigningKey {
    SigningKey::from_seed(&project_identity_seed(&MASTER_KEY, PROJECT_1))
}

fn device_key() -> SigningKey {
    SigningKey::from_seed(&device_key_seed(&DEVICE_SEED, PROJECT_1))
}

fn carol_cert() -> Cert {
    Cert {
        project: PROJECT_1,
        account: ACCOUNT_C,
        device_key: device_key().verifying_key().to_bytes(),
        project_identity_key: project_identity_key().verifying_key().to_bytes(),
        ext: vec![],
    }
}

fn signed_cert(cert: &Cert, by: &SigningKey) -> (Vec<u8>, Vec<u8>) {
    let bytes = cert_bytes(cert).unwrap();
    let signature = by.sign_for_vectors(IDENTITY_CONTEXT, &bytes, RND).unwrap().to_bytes();
    (bytes, signature)
}

fn carol_x25519() -> Vec<u8> {
    curve25519_dalek::montgomery::MontgomeryPoint::mul_base_clamped([0x09; 32]).to_bytes().to_vec()
}

fn carol_kem() -> Vec<u8> {
    crate::hybrid::kem_public_key(&[0x07; 64])
}

fn carol_format() -> AccountFormat {
    AccountFormat { account: ACCOUNT_C, min: 2, ext: vec![] }
}

const WRAP_JSON: &str = r#"{"use":"identity","account":"00000000-0000-0000-0000-00000000000c","key":"EhISEhISEhISEhISEhISEhISEhISEhISEhISEhISEhI"}"#;
const FRIEND_DIGEST_C: &str = "12200587a0a22a27ce51ded89b18bac7d3c186a8902d9d7ec232f95f469d5da0";
const FRIEND_DIGEST_F: &str = "9e69e41b5c1a4acb185d240640e161f9931798585240d8ad65d82eb0e6e15414";
const FRIEND_QR: &str = "COUNTED-FC1:CIQALB5AUIVCPTSR33MJWGF2Y7J4DBVISAWZ27WCGL4V6RU5LWQJ42PEDNOBUSWLDBOSIBSA4FQ7TEYXTBMFEQGYVVS5QLVQ43QVIFA";
const IDENTITY_AAD: &str = "00000017636f756e7465642f76322f6964656e746974792d6b6579000000100000000000000000000000000000000c";

#[test]
fn the_identity_key_matches_its_known_answers() {
    let served = identity_key().verifying_key().to_bytes();
    assert_eq!(sha256(&served), "a228faec535214a1d9365f2b0c5a6e6e2dc894a08a1ad9803a9242f1b6523907");
    assert_eq!(identity_wrap_plaintext(ACCOUNT_C, &IDENTITY_SEED).unwrap(), WRAP_JSON);
    let slot = Slot { name: "identity-key", ids: &[Field::Id(ACCOUNT_C)], rev: None };
    assert_eq!(hex(&crate::v2_pair::aad(&slot, None)), IDENTITY_AAD);
    let pair = seal_identity_wrap(&MASTER_KEY, ACCOUNT_C, &IDENTITY_SEED).unwrap();
    assert_eq!(open_identity_wrap(&MASTER_KEY, ACCOUNT_C, &served, &pair), Ok(IDENTITY_SEED));

    let pik = project_identity_key().verifying_key().to_bytes();
    assert_eq!(sha256(&pik), "c788b1802297f5c87ed495649e813d157a8f2240a03d62c7e9c743b720edc1e3");
    let pcert = pcert(PROJECT_1, ACCOUNT_C, &pik, &served, &[]).unwrap();
    let pcert_sig = identity_key().sign_for_vectors(PROJECT_IDENTITY_CONTEXT, &pcert, RND).unwrap().to_bytes();
    assert_eq!(sha256(&pcert_sig), "5ea89a24f64be76309aa01535784d5e7ae4f53d1a21f9c498465504638f53d88");
    let read = verify_pcert(&pcert, &pcert_sig, PROJECT_1, ACCOUNT_C, &pik, &identity_key().verifying_key()).unwrap();
    assert_eq!((read.project_identity_key, read.account_identity_key), (pik.clone(), served.clone()));

    assert_eq!(hex(&device_key_seed(&DEVICE_SEED, PROJECT_1)), "9d0feb28adbdb3e7db973818698df33696847c6d6a58b91ab770c86dd9404b73");
    assert_eq!(sha256(&device_key().verifying_key().to_bytes()), "acbb7d6a509278f21ac33e44ef1c76926559560e5d303f160a5b326be246a29f");
    let cert = carol_cert();
    let (bytes, cert_sig) = signed_cert(&cert, &project_identity_key());
    assert_eq!((bytes.len(), hex(&bytes[..84]).as_str()), (4046, "00000016636f756e7465642f76322f6465766963652d636572740000001000000000000000000000000000000001000000100000000000000000000000000000000c000007c038d99ab63697121c481693719e83"));
    assert_eq!(sha256(&bytes), "3e9005d0fd254b3322176a0ccbbe0762e14732266b0071f2cf4294ed49d47673");
    assert_eq!(sha256(&cert_sig), "0ea163c71b3ea8a083545f3259fe656cb58d357a222b3fcd5479f8eeeb7b5d75");
    assert_eq!(hex(&cert_hash(&bytes)), "1ecf1eb187dcfaddde33fd163f0cc26faa69d2dd4d4487d43089ea9cf86fd0a6");
    assert_eq!(hex(&signer(&cert.device_key)), "601d9804019ee6025fd62735b38b50d6f9ab9343666639f2752bdcc01bf5b5d0");
    assert_eq!(read_cert(&bytes), Ok(cert.clone()));
    assert_eq!(verify_cert(&bytes, &cert_sig, PROJECT_1, ACCOUNT_C, &pik), Ok(cert));

    let stmt = keys_stmt(ACCOUNT_C, &carol_x25519(), &carol_kem(), &[]).unwrap();
    assert_eq!((stmt.len(), sha256(&stmt).as_str()), (1275, "aded8a9ea4d89007e7c5bbae147eb006ee0d3be7544914e840b0ab3b969a074e"));
    let keys_sig = identity_key().sign_for_vectors(ACCOUNT_KEYS_CONTEXT, &stmt, RND).unwrap().to_bytes();
    assert_eq!(sha256(&keys_sig), "ebcd5349a7895e9c37e3c0cafec8d684dbf0b12f981ada143612f0a93802297d");
    assert!(account_keys_verify(ACCOUNT_C, &carol_x25519(), &carol_kem(), &[], &keys_sig, &identity_key().verifying_key()));
    assert!(shared::account_keys::keys_sig_verifies(ACCOUNT_C, &carol_x25519(), &carol_kem(), &served, &keys_sig), "the server's check");
    assert_eq!(friend_code(&served), "CIQAL-B5AUI-VCPTS-R33MJ-WGF2Y4");
}

#[test]
fn the_identity_wrap_has_the_lengths_the_server_takes() {
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    let wrap = seal_identity_wrap(&MASTER_KEY, ACCOUNT_C, &IDENTITY_SEED).unwrap();
    let length = |half: &str| STANDARD.decode(half.strip_prefix(shared::V2_MARKER).unwrap()).unwrap().len();
    assert_eq!((length(&wrap.ct), length(&wrap.iv)), (shared::account_keys::IDENTITY_WRAP_BODY_LENGTH, shared::NONCE_LENGTH));
}

#[test]
fn the_account_format_entry_matches_its_known_answer() {
    let bytes = account_format_bytes(&carol_format()).unwrap();
    assert_eq!(hex(&bytes), "00000019636f756e7465642f76322f6163636f756e742d666f726d6174000000100000000000000000000000000000000c00000002000200000000");
    let signature = identity_key().sign_for_vectors(FORMAT_CONTEXT, &bytes, RND).unwrap().to_bytes();
    assert_eq!(sha256(&signature), "c400904b44bf7df8238d07f8c14691d70a2ce007019ff97a4a1418f4e59421d8");
    let identity = identity_key().verifying_key();
    assert_eq!(read_account_format(&bytes), Ok(carol_format()));
    assert_eq!(check_account_format(&bytes, &signature, ACCOUNT_C, &identity, None), Ok(2));
    assert_eq!(check_account_format(&bytes, &signature, ACCOUNT_C, &identity, Some(2)), Ok(2));
    assert_eq!(check_account_format(&bytes, &signature, ACCOUNT_C, &identity, Some(3)), Err(Refused::Below));
    assert_eq!(check_account_format(&bytes, &signature, ACCOUNT_E, &identity, None), Err(Refused::Binding));
    let other = SigningKey::from_seed(&[0x18; 32]).verifying_key();
    assert_eq!(check_account_format(&bytes, &signature, ACCOUNT_C, &other, None), Err(Refused::Signature));
    let under_identity = identity_key().sign_for_vectors(IDENTITY_CONTEXT, &bytes, RND).unwrap().to_bytes();
    assert_eq!(check_account_format(&bytes, &under_identity, ACCOUNT_C, &identity, None), Err(Refused::Signature));
    let zero = AccountFormat { min: 0, ..carol_format() };
    assert_eq!(account_format_bytes(&zero), Err(Malformed::Range));
    let mut min_0 = bytes.clone();
    min_0[bytes.len() - 6..bytes.len() - 4].copy_from_slice(&[0, 0]);
    assert_eq!(read_account_format(&min_0), Err(Malformed::Range));
    let trailing = [&bytes[..], &[0]].concat();
    assert_eq!(read_account_format(&trailing), Err(Malformed::Form));
}

fn wrap_with(json: &str) -> Result<[u8; 32], Refused> {
    read_identity_wrap(json.as_bytes(), ACCOUNT_C, &identity_key().verifying_key().to_bytes())
}

#[test]
fn identity_wraps_refused() {
    let served = identity_key().verifying_key().to_bytes();
    assert_eq!(wrap_with(WRAP_JSON), Ok(IDENTITY_SEED));
    let key = r#""key":"EhISEhISEhISEhISEhISEhISEhISEhISEhISEhISEhI""#;
    let account = r#""account":"00000000-0000-0000-0000-00000000000c""#;
    let refused = [
        format!(r#"{{"use":"identity",{key},{account}}}"#),
        format!(r#"{{"use":"identity",{account},{key},"project":"00000000-0000-0000-0000-000000000001"}}"#),
        format!(r#"{{"use":"identity",{account},{key},"epoch":0}}"#),
        format!(r#"{{"use":"identity",{account},{key},{key}}}"#),
        format!(r#"{{"use":"identity","account":"00000000-0000-0000-0000-00000000000C",{key}}}"#),
        format!(r#"{{"use":"identity","account":null,{key}}}"#),
        format!(r#"{{"use":"account-sk",{account},{key}}}"#),
        format!(r#"{{"use":"identity",{account},"key":"EhISEhISEhISEhISEhISEhISEhISEhISEhISEhISEhJ"}}"#),
        format!(r#"{{"use":"identity",{account},"key":"EhISEhISEhISEhISEhISEhISEhISEhISEhISEhISEg"}}"#),
        format!(r#"{{ "use":"identity",{account},{key}}}"#),
    ];
    for json in &refused {
        assert!(matches!(wrap_with(json), Err(Refused::Malformed(_))), "{json}");
    }
    assert_eq!(read_identity_wrap(WRAP_JSON.as_bytes(), ACCOUNT_E, &served), Err(Refused::Binding));
    let other = SigningKey::from_seed(&[0x18; 32]).verifying_key().to_bytes();
    assert_eq!(read_identity_wrap(WRAP_JSON.as_bytes(), ACCOUNT_C, &other), Err(Refused::Binding));

    let pair = seal_identity_wrap(&MASTER_KEY, ACCOUNT_C, &IDENTITY_SEED).unwrap();
    assert_eq!(open_identity_wrap(&[0x08; 32], ACCOUNT_C, &served, &pair), Err(Refused::Pair(crate::v2_pair::Refused::Commit)));
    assert_eq!(open_identity_wrap(&MASTER_KEY, ACCOUNT_E, &served, &pair), Err(Refused::Pair(crate::v2_pair::Refused::Aead)));
    let v1 = crate::crypto::encrypt_bytes(&MASTER_KEY, WRAP_JSON.as_bytes()).unwrap();
    assert_eq!(open_identity_wrap(&MASTER_KEY, ACCOUNT_C, &served, &v1), Err(Refused::Pair(crate::v2_pair::Refused::Marker)));
}

#[test]
fn certificates_refused() {
    let pik = project_identity_key().verifying_key().to_bytes();
    let cert = carol_cert();
    let (bytes, cert_sig) = signed_cert(&cert, &project_identity_key());
    assert_eq!(verify_cert(&bytes, &cert_sig, PROJECT_2, ACCOUNT_C, &pik), Err(Refused::Binding));
    assert_eq!(verify_cert(&bytes, &cert_sig, PROJECT_1, ACCOUNT_E, &pik), Err(Refused::Binding));
    let other_pik = SigningKey::from_seed(&[0x18; 32]);
    assert_eq!(verify_cert(&bytes, &cert_sig, PROJECT_1, ACCOUNT_C, &other_pik.verifying_key().to_bytes()), Err(Refused::Binding));
    let (_, by_other) = signed_cert(&cert, &other_pik);
    assert_eq!(verify_cert(&bytes, &by_other, PROJECT_1, ACCOUNT_C, &pik), Err(Refused::Signature));
    let under_pcert_context = project_identity_key().sign_for_vectors(PROJECT_IDENTITY_CONTEXT, &bytes, RND).unwrap().to_bytes();
    assert_eq!(verify_cert(&bytes, &under_pcert_context, PROJECT_1, ACCOUNT_C, &pik), Err(Refused::Signature));
    assert_eq!(verify_cert(&bytes, &cert_sig[1..], PROJECT_1, ACCOUNT_C, &pik), Err(Refused::Signature));
    let trailing = [&bytes[..], &[0]].concat();
    assert_eq!(read_cert(&trailing), Err(Malformed::Form));
    let truncated = &bytes[..bytes.len() - 1];
    assert_eq!(read_cert(truncated), Err(Malformed::Truncated));
    let mut label = bytes.clone();
    label[4] = b'C';
    assert_eq!(read_cert(&label), Err(Malformed::Form));
    let mut weak = cert.clone();
    weak.device_key[1952..].copy_from_slice(&[0; 32]);
    assert_eq!(cert_bytes(&weak), Err(Malformed::Form));
    let mut weak = bytes.clone();
    weak[2022..2054].copy_from_slice(&[0; 32]);
    assert_eq!(read_cert(&weak), Err(Malformed::Form));
    let nil = Cert { account: Uuid::nil(), ..cert.clone() };
    assert_eq!(cert_bytes(&nil), Err(Malformed::Form));

    let served = identity_key().verifying_key();
    let pcert = pcert(PROJECT_1, ACCOUNT_C, &pik, &served.to_bytes(), &[]).unwrap();
    let pcert_sig = identity_key().sign_for_vectors(PROJECT_IDENTITY_CONTEXT, &pcert, RND).unwrap().to_bytes();
    assert_eq!(verify_pcert(&pcert, &pcert_sig, PROJECT_2, ACCOUNT_C, &pik, &served), Err(Refused::Binding));
    assert_eq!(verify_pcert(&pcert, &pcert_sig, PROJECT_1, ACCOUNT_C, &other_pik.verifying_key().to_bytes(), &served), Err(Refused::Binding));
    assert_eq!(verify_pcert(&pcert, &pcert_sig, PROJECT_1, ACCOUNT_C, &pik, &other_pik.verifying_key()), Err(Refused::Binding));
    let under_identity = identity_key().sign_for_vectors(IDENTITY_CONTEXT, &pcert, RND).unwrap().to_bytes();
    assert_eq!(verify_pcert(&pcert, &under_identity, PROJECT_1, ACCOUNT_C, &pik, &served), Err(Refused::Signature));

    let stmt = keys_stmt(ACCOUNT_C, &carol_x25519(), &carol_kem(), &[]).unwrap();
    let keys_sig = identity_key().sign_for_vectors(ACCOUNT_KEYS_CONTEXT, &stmt, RND).unwrap().to_bytes();
    let other_kem = crate::hybrid::kem_public_key(&[0x08; 64]);
    assert!(!account_keys_verify(ACCOUNT_C, &carol_x25519(), &other_kem, &[], &keys_sig, &served));
    assert!(!account_keys_verify(ACCOUNT_E, &carol_x25519(), &carol_kem(), &[], &keys_sig, &served));
    assert!(!account_keys_verify(ACCOUNT_C, &carol_x25519(), &carol_kem(), &[], &keys_sig, &other_pik.verifying_key()));
    assert!(!account_keys_verify(ACCOUNT_C, &carol_x25519()[1..], &carol_kem(), &[], &keys_sig, &served));
}

#[test]
fn a_friend_code_is_26_base32_characters_of_its_128_bits_in_groups_of_five() {
    let code = friend_code(&identity_key().verifying_key().to_bytes());
    let groups: Vec<&str> = code.split('-').collect();
    assert_eq!(groups.iter().map(|group| group.len()).collect::<Vec<_>>(), [5, 5, 5, 5, 6]);
    let bare = groups.concat();
    assert_eq!(bare.len(), FRIEND_CODE_LENGTH);
    assert!(bare.bytes().all(|c| c.is_ascii_uppercase() || (b'2'..=b'7').contains(&c)));
    let digest = Sha256::digest([field(b"counted/v2/friend-code"), field(&identity_key().verifying_key().to_bytes())].concat());
    let last = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567".iter().position(|&c| c == bare.as_bytes()[25]).unwrap();
    assert_eq!(last & 0b11, 0);
    assert_eq!(last >> 2, usize::from(digest[15] & 0b111));
    assert_ne!(code, friend_code(&SigningKey::from_seed(&[0x18; 32]).verifying_key().to_bytes()));
}

#[test]
fn the_friend_qr_carries_both_full_digests_sorted() {
    let carol = identity_key().verifying_key().to_bytes();
    let f = SigningKey::from_seed(&[0x30; 32]).verifying_key().to_bytes();
    assert_eq!(hex(&friend_digest(&carol)), FRIEND_DIGEST_C);
    assert_eq!(hex(&friend_digest(&f)), FRIEND_DIGEST_F);
    let qr = friend_qr(&carol, &f);
    assert_eq!(qr, FRIEND_QR);
    assert_eq!(qr.len(), FRIEND_QR_LENGTH);
    assert_eq!(friend_qr(&f, &carol), qr);
    assert_eq!(friend_code(&f), "TZU6I-G24DJ-FMWGC-5EQDE-BYLB7E");
    assert_eq!(read_friend_qr(&qr), Ok([friend_digest(&carol), friend_digest(&f)]));
    assert_ne!(friend_qr(&carol, &SigningKey::from_seed(&[0x18; 32]).verifying_key().to_bytes()), qr);
    let own = friend_qr(&carol, &carol);
    assert_eq!(own.len(), qr.len());
    assert_eq!(read_friend_qr(&own), Ok([friend_digest(&carol); 2]));
}

#[test]
fn a_friend_qr_is_all_in_the_qr_alphanumeric_set() {
    const QR_ALPHANUMERIC: &str = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";
    let carol = identity_key().verifying_key().to_bytes();
    for seed in 0..32u8 {
        let qr = friend_qr(&carol, &SigningKey::from_seed(&[seed; 32]).verifying_key().to_bytes());
        assert_eq!(qr.len(), FRIEND_QR_LENGTH);
        assert!(qr.chars().all(|c| QR_ALPHANUMERIC.contains(c)), "{qr}");
    }
}

#[test]
fn friend_qrs_refused() {
    let carol = identity_key().verifying_key().to_bytes();
    let f = SigningKey::from_seed(&[0x30; 32]).verifying_key().to_bytes();
    let (prefix, payload) = FRIEND_QR.split_at(FRIEND_QR_PREFIX.len());
    let with_last = |last: char| format!("{}{last}", &FRIEND_QR[..FRIEND_QR_LENGTH - 1]);
    let with_at = |at: usize, c: char| format!("{}{c}{}", &FRIEND_QR[..at], &FRIEND_QR[at + 1..]);
    assert!(FRIEND_QR.ends_with('A'));
    assert_eq!(read_friend_qr(&with_last('B')), Err(Malformed::Padding));
    assert_eq!(read_friend_qr(&with_last('H')), Err(Malformed::Padding));
    assert!(read_friend_qr(&with_last('I')).is_ok());
    let swapped = format!("{FRIEND_QR_PREFIX}{}", base32(&[friend_digest(&f), friend_digest(&carol)].concat()));
    assert_eq!(read_friend_qr(&swapped), Err(Malformed::Order));
    for text in [
        FRIEND_QR.to_ascii_lowercase(),
        format!("{}{payload}", prefix.to_ascii_lowercase()),
        format!("{prefix}{}", payload.to_ascii_lowercase()),
        with_at(20, 'c'),
        with_at(20, '0'),
        with_at(20, '1'),
        with_at(20, '8'),
        FRIEND_QR[..FRIEND_QR_LENGTH - 1].to_string(),
        format!("{FRIEND_QR}A"),
        format!("{FRIEND_QR}====="),
        format!(" {FRIEND_QR}"),
        format!("{FRIEND_QR}\n"),
        format!("COUNTED-FC2:{payload}"),
        format!("COUNTED-FC1{payload}"),
        payload.to_string(),
        String::new(),
        "counted-fc1:EiAFh6CiKifOUd7Ymxi6x9PBhqiQLZ1-wjL5X0adXaCeaeQbXBpKyxhdJAZA4WH5kxeYWFJA2K1l2C6w5uFUFA".to_string(),
    ] {
        assert_eq!(read_friend_qr(&text), Err(Malformed::Form), "{text:?}");
    }
}

fn flipped(bytes: &[u8], at: usize, bit: u8) -> Vec<u8> {
    let mut bytes = bytes.to_vec();
    let at = at % bytes.len();
    bytes[at] ^= 1 << (bit % 8);
    bytes
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn a_friend_qr_reads_back_any_sorted_pair_of_digests(a in any::<[u8; 32]>(), b in any::<[u8; 32]>()) {
        let mut both = [a, b];
        both.sort();
        let qr = format!("{FRIEND_QR_PREFIX}{}", base32(&both.concat()));
        prop_assert_eq!(qr.len(), FRIEND_QR_LENGTH);
        prop_assert_eq!(read_friend_qr(&qr), Ok(both));
    }

    #[test]
    fn a_certificate_with_any_one_bit_flipped_is_refused(at in any::<usize>(), bit in any::<u8>(), in_signature in any::<bool>()) {
        let pik = project_identity_key().verifying_key().to_bytes();
        let (bytes, cert_sig) = signed_cert(&carol_cert(), &project_identity_key());
        let (bytes, cert_sig) = match in_signature {
            true => (bytes, flipped(&cert_sig, at, bit)),
            false => (flipped(&bytes, at, bit), cert_sig),
        };
        prop_assert!(verify_cert(&bytes, &cert_sig, PROJECT_1, ACCOUNT_C, &pik).is_err());
    }

    #[test]
    fn an_account_structure_with_any_one_bit_flipped_is_refused(at in any::<usize>(), bit in any::<u8>(), which in 0..3u8) {
        let identity = identity_key().verifying_key();
        match which {
            0 => {
                let bytes = account_format_bytes(&carol_format()).unwrap();
                let signature = identity_key().sign_for_vectors(FORMAT_CONTEXT, &bytes, RND).unwrap().to_bytes();
                prop_assert!(check_account_format(&flipped(&bytes, at, bit), &signature, ACCOUNT_C, &identity, None).is_err());
                prop_assert!(check_account_format(&bytes, &flipped(&signature, at, bit), ACCOUNT_C, &identity, None).is_err());
            }
            1 => {
                let pik = project_identity_key().verifying_key().to_bytes();
                let pcert = pcert(PROJECT_1, ACCOUNT_C, &pik, &identity.to_bytes(), &[]).unwrap();
                let signature = identity_key().sign_for_vectors(PROJECT_IDENTITY_CONTEXT, &pcert, RND).unwrap().to_bytes();
                prop_assert!(verify_pcert(&flipped(&pcert, at, bit), &signature, PROJECT_1, ACCOUNT_C, &pik, &identity).is_err());
                prop_assert!(verify_pcert(&pcert, &flipped(&signature, at, bit), PROJECT_1, ACCOUNT_C, &pik, &identity).is_err());
            }
            _ => {
                let (x25519, kem) = (carol_x25519(), carol_kem());
                let stmt = keys_stmt(ACCOUNT_C, &x25519, &kem, &[]).unwrap();
                let signature = identity_key().sign_for_vectors(ACCOUNT_KEYS_CONTEXT, &stmt, RND).unwrap().to_bytes();
                let keys = [x25519, kem].concat();
                let keys = flipped(&keys, at, bit);
                prop_assert!(!account_keys_verify(ACCOUNT_C, &keys[..32], &keys[32..], &[], &signature, &identity));
                prop_assert!(!account_keys_verify(ACCOUNT_C, &carol_x25519(), &carol_kem(), &[], &flipped(&signature, at, bit), &identity));
            }
        }
    }

    #[test]
    fn an_identity_wrap_with_any_one_byte_changed_is_refused(at in any::<usize>(), byte in any::<u8>()) {
        let mut bytes = WRAP_JSON.as_bytes().to_vec();
        let at = at % bytes.len();
        prop_assume!(bytes[at] != byte);
        bytes[at] = byte;
        let served = identity_key().verifying_key().to_bytes();
        prop_assert!(read_identity_wrap(&bytes, ACCOUNT_C, &served).is_err());
    }
}
