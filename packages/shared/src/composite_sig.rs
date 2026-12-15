//! Composite ML-DSA-65 + Ed25519 signatures: RFC 10073, `id-MLDSA65-Ed25519-SHA512`, with the
//! Counted domain in its context (SPEC 15.11). A signature holds only if both halves verify.

use ed25519_dalek::Signer;
use hkdf::Hkdf;
use ml_dsa::{EncodedSignature, EncodedVerifyingKey, MlDsa65, B32};
use sha2::{Digest, Sha256, Sha512};

pub const SEED_LENGTH: usize = 32;
const ML_DSA_PUBLIC_KEY_LENGTH: usize = 1952;
const ML_DSA_SIGNATURE_LENGTH: usize = 3309;
pub const PUBLIC_KEY_LENGTH: usize = ML_DSA_PUBLIC_KEY_LENGTH + 32;
pub const SIGNATURE_LENGTH: usize = ML_DSA_SIGNATURE_LENGTH + 64;

const PREFIX: &[u8] = b"CompositeAlgorithmSignatures2025";
const LABEL: &[u8] = b"COMPSIG-MLDSA65-Ed25519-SHA512";
const DOMAIN: &[u8] = b"counted/";
pub const MAX_CONTEXT_LENGTH: usize = 255 - DOMAIN.len();

const ML_DSA_SEED_INFO: &[u8] = b"counted/composite-sig/v1/ml-dsa-65";
const ED25519_SEED_INFO: &[u8] = b"counted/composite-sig/v1/ed25519";

pub fn generate_seed() -> [u8; SEED_LENGTH] {
    let mut seed = [0u8; SEED_LENGTH];
    getrandom::getrandom(&mut seed).expect("no CSPRNG available");
    seed
}

fn expand(seed: &[u8; SEED_LENGTH], info: &[u8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    Hkdf::<Sha256>::new(None, seed).expand(info, &mut out).expect("32 bytes is a valid HKDF-SHA256 length");
    out
}

fn counted_context(context: &[u8]) -> Option<Vec<u8>> {
    (!context.is_empty() && context.len() <= MAX_CONTEXT_LENGTH).then(|| [DOMAIN, context].concat())
}

fn message_representative(ctx: &[u8], message: &[u8]) -> Option<Vec<u8>> {
    let ctx_length = u8::try_from(ctx.len()).ok()?;
    Some([PREFIX, LABEL, &[ctx_length], ctx, Sha512::digest(message).as_slice()].concat())
}

pub struct SigningKey {
    ml_dsa: ml_dsa::SigningKey<MlDsa65>,
    ed25519: ed25519_dalek::SigningKey,
}

impl SigningKey {
    pub fn from_seed(seed: &[u8; SEED_LENGTH]) -> Self {
        Self::from_components(&expand(seed, ML_DSA_SEED_INFO), &expand(seed, ED25519_SEED_INFO))
    }

    fn from_components(ml_dsa_seed: &[u8; 32], ed25519_secret: &[u8; 32]) -> Self {
        Self {
            ml_dsa: ml_dsa::SigningKey::from_seed(&B32::from(*ml_dsa_seed)),
            ed25519: ed25519_dalek::SigningKey::from_bytes(ed25519_secret),
        }
    }

    pub fn verifying_key(&self) -> VerifyingKey {
        let ml_dsa: &ml_dsa::VerifyingKey<MlDsa65> = self.ml_dsa.as_ref();
        VerifyingKey { ml_dsa: ml_dsa.clone(), ed25519: self.ed25519.verifying_key() }
    }

    /// Hedged: the ML-DSA half draws 32 fresh random bytes, FIPS 204's default variant.
    pub fn sign(&self, context: &[u8], message: &[u8]) -> Option<Signature> {
        let mut rnd = [0u8; 32];
        getrandom::getrandom(&mut rnd).expect("no CSPRNG available");
        self.sign_with(&counted_context(context)?, message, rnd)
    }

    /// [`Self::sign`] with the ML-DSA `rnd` given, for the SPEC §16 vectors only.
    #[cfg(feature = "vectors")]
    pub fn sign_for_vectors(&self, context: &[u8], message: &[u8], rnd: [u8; 32]) -> Option<Signature> {
        self.sign_with(&counted_context(context)?, message, rnd)
    }

    fn sign_with(&self, ctx: &[u8], message: &[u8], rnd: [u8; 32]) -> Option<Signature> {
        let representative = message_representative(ctx, message)?;
        let label_length = [LABEL.len() as u8];
        // FIPS 204 ML-DSA.Sign (Algorithm 2) with ctx = Label, its rnd passed in: 0 (pure), |ctx|, ctx, message.
        let ml_dsa = self.ml_dsa.expanded_key().sign_internal(&[&[0], &label_length, LABEL, &representative], &B32::from(rnd));
        Some(Signature { ml_dsa, ed25519: self.ed25519.sign(&representative) })
    }
}

#[derive(Clone)]
pub struct VerifyingKey {
    ml_dsa: ml_dsa::VerifyingKey<MlDsa65>,
    ed25519: ed25519_dalek::VerifyingKey,
}

impl VerifyingKey {
    /// `mldsaPK || tradPK`, exactly [`PUBLIC_KEY_LENGTH`] bytes; a weak (small-order) Ed25519 key is
    /// refused here as well as by every verification.
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() != PUBLIC_KEY_LENGTH {
            return None;
        }
        let (ml_dsa, ed25519) = bytes.split_at(ML_DSA_PUBLIC_KEY_LENGTH);
        let ed25519 = ed25519_dalek::VerifyingKey::from_bytes(ed25519.try_into().ok()?).ok()?;
        if ed25519.is_weak() {
            return None;
        }
        let ml_dsa = ml_dsa::VerifyingKey::decode(&EncodedVerifyingKey::<MlDsa65>::try_from(ml_dsa).ok()?);
        Some(Self { ml_dsa, ed25519 })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        [self.ml_dsa.encode().as_slice(), self.ed25519.as_bytes()].concat()
    }

    pub fn verify(&self, context: &[u8], message: &[u8], signature: &Signature) -> bool {
        counted_context(context).is_some_and(|ctx| self.verify_with(&ctx, message, signature))
    }

    fn verify_with(&self, ctx: &[u8], message: &[u8], signature: &Signature) -> bool {
        let Some(representative) = message_representative(ctx, message) else { return false };
        let ml_dsa = self.ml_dsa.verify_with_context(&representative, LABEL, &signature.ml_dsa);
        let ed25519 = self.ed25519.verify_strict(&representative, &signature.ed25519).is_ok();
        ml_dsa && ed25519
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Signature {
    ml_dsa: ml_dsa::Signature<MlDsa65>,
    ed25519: ed25519_dalek::Signature,
}

impl Signature {
    /// `mldsaSig || tradSig`, exactly [`SIGNATURE_LENGTH`] bytes.
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() != SIGNATURE_LENGTH {
            return None;
        }
        let (ml_dsa, ed25519) = bytes.split_at(ML_DSA_SIGNATURE_LENGTH);
        let ml_dsa = ml_dsa::Signature::decode(&EncodedSignature::<MlDsa65>::try_from(ml_dsa).ok()?)?;
        Some(Self { ml_dsa, ed25519: ed25519_dalek::Signature::from_bytes(ed25519.try_into().ok()?) })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        [self.ml_dsa.encode().as_slice(), &self.ed25519.to_bytes()].concat()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::engine::general_purpose::STANDARD as B64;
    use base64::Engine;
    use proptest::prelude::*;

    fn b64(bytes: impl AsRef<[u8]>) -> String {
        B64.encode(bytes)
    }

    fn digest(bytes: impl AsRef<[u8]>) -> String {
        b64(Sha256::digest(bytes))
    }

    fn signed(seed: u8, context: &[u8], message: &[u8]) -> (VerifyingKey, Vec<u8>) {
        let key = SigningKey::from_seed(&[seed; 32]);
        (key.verifying_key(), key.sign(context, message).unwrap().to_bytes())
    }

    fn holds(key: &VerifyingKey, context: &[u8], message: &[u8], signature: &[u8]) -> bool {
        Signature::from_bytes(signature).is_some_and(|signature| key.verify(context, message, &signature))
    }

    #[test]
    fn a_signature_holds_for_its_key_context_and_message_only() {
        let (key, signature) = signed(1, b"row", b"message");
        assert!(holds(&key, b"row", b"message", &signature));
        assert!(!holds(&key, b"roster", b"message", &signature), "another context");
        assert!(!holds(&key, b"row", b"messagf", &signature), "another message");
        let (other, _) = signed(2, b"row", b"message");
        assert!(!holds(&other, b"row", b"message", &signature), "another key");
    }

    #[test]
    fn signing_is_hedged_on_the_ml_dsa_half_only() {
        let key = SigningKey::from_seed(&[1; 32]);
        let (a, b) = (key.sign(b"row", b"m").unwrap(), key.sign(b"row", b"m").unwrap());
        assert_ne!(a.ml_dsa, b.ml_dsa);
        assert_eq!(a.ed25519, b.ed25519);
        assert!(key.verifying_key().verify(b"row", b"m", &a) && key.verifying_key().verify(b"row", b"m", &b));
    }

    #[test]
    fn a_bit_flipped_in_either_half_is_refused() {
        let (key, signature) = signed(1, b"row", b"message");
        for position in [0, 1000, ML_DSA_SIGNATURE_LENGTH - 1, ML_DSA_SIGNATURE_LENGTH, ML_DSA_SIGNATURE_LENGTH + 31, SIGNATURE_LENGTH - 1] {
            for bit in [0, 7] {
                let mut tampered = signature.clone();
                tampered[position] ^= 1 << bit;
                assert!(!holds(&key, b"row", b"message", &tampered), "byte {position}, bit {bit}");
            }
        }
    }

    #[test]
    fn a_bit_flipped_in_either_half_of_the_public_key_is_refused() {
        let (key, signature) = signed(1, b"row", b"message");
        let bytes = key.to_bytes();
        for position in [0, 40, ML_DSA_PUBLIC_KEY_LENGTH - 1, ML_DSA_PUBLIC_KEY_LENGTH, PUBLIC_KEY_LENGTH - 2] {
            let mut tampered = bytes.clone();
            tampered[position] ^= 1;
            if let Some(tampered) = VerifyingKey::from_bytes(&tampered) {
                assert!(!holds(&tampered, b"row", b"message", &signature), "byte {position}");
            }
        }
    }

    #[test]
    fn halves_from_two_signatures_do_not_combine() {
        let key = SigningKey::from_seed(&[1; 32]);
        let verifying = key.verifying_key();
        let a = key.sign(b"row", b"first").unwrap();
        let b = key.sign(b"row", b"second").unwrap();
        let mixed = Signature { ml_dsa: a.ml_dsa.clone(), ed25519: b.ed25519 };
        assert!(!verifying.verify(b"row", b"first", &mixed));
        assert!(!verifying.verify(b"row", b"second", &mixed));
        let mixed = Signature { ml_dsa: b.ml_dsa, ed25519: a.ed25519 };
        assert!(!verifying.verify(b"row", b"first", &mixed));
        assert!(!verifying.verify(b"row", b"second", &mixed));
    }

    #[test]
    fn one_valid_half_is_not_enough() {
        let key = SigningKey::from_seed(&[1; 32]);
        let other = SigningKey::from_seed(&[2; 32]);
        let verifying = key.verifying_key();
        let good = key.sign(b"row", b"m").unwrap();
        let forged = other.sign(b"row", b"m").unwrap();
        assert!(!verifying.verify(b"row", b"m", &Signature { ml_dsa: good.ml_dsa.clone(), ed25519: forged.ed25519 }), "Ed25519 half forged");
        assert!(!verifying.verify(b"row", b"m", &Signature { ml_dsa: forged.ml_dsa, ed25519: good.ed25519 }), "ML-DSA half forged");
    }

    #[test]
    fn a_public_key_with_one_half_substituted_is_refused() {
        let (key, signature) = signed(1, b"row", b"m");
        let (other, _) = signed(2, b"row", b"m");
        let (mine, theirs) = (key.to_bytes(), other.to_bytes());
        let ml_dsa_swapped = [&theirs[..ML_DSA_PUBLIC_KEY_LENGTH], &mine[ML_DSA_PUBLIC_KEY_LENGTH..]].concat();
        let ed25519_swapped = [&mine[..ML_DSA_PUBLIC_KEY_LENGTH], &theirs[ML_DSA_PUBLIC_KEY_LENGTH..]].concat();
        assert!(!holds(&VerifyingKey::from_bytes(&ml_dsa_swapped).unwrap(), b"row", b"m", &signature));
        assert!(!holds(&VerifyingKey::from_bytes(&ed25519_swapped).unwrap(), b"row", b"m", &signature));
    }

    #[test]
    fn the_halves_in_the_other_order_do_not_parse() {
        let (_, signature) = signed(1, b"row", b"m");
        let swapped = [&signature[ML_DSA_SIGNATURE_LENGTH..], &signature[..ML_DSA_SIGNATURE_LENGTH]].concat();
        assert!(Signature::from_bytes(&swapped).is_none());
    }

    #[test]
    fn every_other_length_is_refused() {
        let (key, signature) = signed(1, b"row", b"m");
        let public = key.to_bytes();
        for length in [0, 1, 64, ML_DSA_SIGNATURE_LENGTH, SIGNATURE_LENGTH - 1] {
            assert!(Signature::from_bytes(&signature[..length]).is_none(), "signature truncated to {length}");
        }
        assert!(Signature::from_bytes(&[signature.as_slice(), &[0]].concat()).is_none(), "signature extended");
        for length in [0, 32, ML_DSA_PUBLIC_KEY_LENGTH, PUBLIC_KEY_LENGTH - 1] {
            assert!(VerifyingKey::from_bytes(&public[..length]).is_none(), "key truncated to {length}");
        }
        assert!(VerifyingKey::from_bytes(&[public.as_slice(), &[0]].concat()).is_none(), "key extended");
    }

    #[test]
    fn the_context_is_bounded_and_never_empty() {
        let key = SigningKey::from_seed(&[1; 32]);
        let longest = vec![b'x'; MAX_CONTEXT_LENGTH];
        let signature = key.sign(&longest, b"m").unwrap();
        assert!(key.verifying_key().verify(&longest, b"m", &signature));
        assert!(key.sign(&[longest.as_slice(), b"x"].concat(), b"m").is_none());
        assert!(!key.verifying_key().verify(&[longest.as_slice(), b"x"].concat(), b"m", &signature));
        assert!(key.sign(b"", b"m").is_none());
        assert!(!key.verifying_key().verify(b"", b"m", &signature));
    }

    #[test]
    fn the_counted_domain_is_in_the_context() {
        let key = SigningKey::from_seed(&[1; 32]);
        let signature = key.sign(b"row", b"m").unwrap();
        let verifying = key.verifying_key();
        assert!(verifying.verify_with(b"counted/row", b"m", &signature));
        assert!(!verifying.verify_with(b"row", b"m", &signature));
        let bare = key.sign_with(b"row", b"m", [0; 32]).unwrap();
        assert!(!verifying.verify(b"row", b"m", &bare));
    }

    #[test]
    fn a_weak_ed25519_key_is_refused() {
        let (key, _) = signed(1, b"row", b"m");
        let mut identity = [0u8; 32];
        identity[0] = 1;
        let weak = [&key.to_bytes()[..ML_DSA_PUBLIC_KEY_LENGTH], &identity].concat();
        assert!(VerifyingKey::from_bytes(&weak).is_none());
    }

    #[test]
    fn a_non_canonical_ed25519_scalar_is_refused() {
        const L: [u8; 32] = [
            0xed, 0xd3, 0xf5, 0x5c, 0x1a, 0x63, 0x12, 0x58, 0xd6, 0x9c, 0xf7, 0xa2, 0xde, 0xf9, 0xde, 0x14,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10,
        ];
        let (key, signature) = signed(1, b"row", b"m");
        let mut tampered = signature.clone();
        let s = &mut tampered[SIGNATURE_LENGTH - 32..];
        let mut carry = 0u16;
        for (byte, l) in s.iter_mut().zip(L) {
            let sum = *byte as u16 + l as u16 + carry;
            *byte = sum as u8;
            carry = sum >> 8;
        }
        assert!(holds(&key, b"row", b"m", &signature));
        assert!(!holds(&key, b"row", b"m", &tampered));
    }

    #[test]
    fn the_ml_dsa_half_is_fips_204_ml_dsa_sign_with_the_label_as_its_context() {
        let key = SigningKey::from_seed(&[7; 32]);
        let ctx = counted_context(b"kat").unwrap();
        let deterministic = key.sign_with(&ctx, b"kat message", [0; 32]).unwrap();
        let representative = message_representative(&ctx, b"kat message").unwrap();
        assert_eq!(deterministic.ml_dsa, key.ml_dsa.expanded_key().sign_deterministic(&representative, LABEL).unwrap());
    }

    /// Known answer (SPEC 16): a fixed seed, context, message and ML-DSA randomness give fixed keys and
    /// a fixed signature. A change to the seed expansion, the message representative or either half
    /// changes one of these.
    #[test]
    fn the_construction_matches_its_known_answer() {
        let seed = [7u8; 32];
        assert_eq!(b64(expand(&seed, ML_DSA_SEED_INFO)), "wHsPhLTLsBLZcTD2KQwyBwBQStvWTDHMJKFGLagc0FY=");
        assert_eq!(b64(expand(&seed, ED25519_SEED_INFO)), "ZJUtqhRObJbxv7ZyTdAvFcZrm/xNkLcxKTEjoyXRCNs=");
        let key = SigningKey::from_seed(&seed);
        let public = key.verifying_key().to_bytes();
        assert_eq!(b64(&public[ML_DSA_PUBLIC_KEY_LENGTH..]), "clbARLhVO4nOQ4P/rI06blaDHWs7TWzo8J+vT0axqPw=");
        assert_eq!(digest(&public), "tj3bT/XBSQrG6CbmMYstM2gbczUYhiqYsV+84ORKEfM=");
        let ctx = counted_context(b"kat").unwrap();
        assert_eq!(digest(message_representative(&ctx, b"kat message").unwrap()), "2xd5WKbzEhljrMaageNokTejzfBxkMTCmJxHPyq6w0w=");
        let signature = key.sign_with(&ctx, b"kat message", [5; 32]).unwrap().to_bytes();
        assert_eq!(b64(&signature[ML_DSA_SIGNATURE_LENGTH..]), "neUsHs1RO4yWsPSjaiWw/QLahDOXjONtK16UIZBylvWqxjUBT8sjtHngG97ntLSXehy3p5jOgfyWNf7N5AkhAg==");
        assert_eq!(digest(&signature), "RPW2IxVg/KwwrBz8W6AnyMOndjd3jzVDea6PDStXqs8=");
        assert!(holds(&key.verifying_key(), b"kat", b"kat message", &signature));
    }

    struct Rfc {
        m: Vec<u8>,
        ctx: Vec<u8>,
        pk: Vec<u8>,
        sk: Vec<u8>,
        s: Vec<u8>,
        s_with_context: Vec<u8>,
    }

    fn rfc(test: &str) -> Rfc {
        let json: serde_json::Value = serde_json::from_str(include_str!("composite_sig/rfc10073.json")).unwrap();
        let field = |value: &serde_json::Value, name: &str| B64.decode(value[name].as_str().unwrap()).unwrap();
        let case = &json[test];
        Rfc {
            m: field(&json, "m"),
            ctx: field(&json, "ctx"),
            pk: field(case, "pk"),
            sk: field(case, "sk"),
            s: field(case, "s"),
            s_with_context: field(case, "sWithContext"),
        }
    }

    /// RFC 10073 Appendix E, `id-MLDSA65-Ed25519-SHA512`: its signatures verify here with the raw
    /// RFC context (no Counted domain), each under its own context only.
    #[test]
    fn the_rfc_10073_signatures_verify() {
        let v = rfc("composite");
        let key = VerifyingKey::from_bytes(&v.pk).unwrap();
        assert_eq!(key.to_bytes(), v.pk);
        let (s, s_with_context) = (Signature::from_bytes(&v.s).unwrap(), Signature::from_bytes(&v.s_with_context).unwrap());
        assert_eq!((s.to_bytes(), s_with_context.to_bytes()), (v.s.clone(), v.s_with_context.clone()));
        assert!(key.verify_with(b"", &v.m, &s));
        assert!(key.verify_with(&v.ctx, &v.m, &s_with_context));
        assert!(!key.verify_with(&v.ctx, &v.m, &s));
        assert!(!key.verify_with(b"", &v.m, &s_with_context));
        assert!(!key.verify_with(b"", b"The quick brown fox jumps over the lazy dog!", &s));
    }

    /// RFC 10073 Appendix E: its private key `mldsaSeed || tradSK` gives its public key, and what it
    /// signs here verifies under that public key.
    #[test]
    fn the_rfc_10073_private_key_gives_its_public_key_and_signs() {
        let v = rfc("composite");
        let key = SigningKey::from_components(v.sk[..32].try_into().unwrap(), v.sk[32..].try_into().unwrap());
        assert_eq!(key.verifying_key().to_bytes(), v.pk);
        let signature = key.sign_with(&v.ctx, &v.m, [9; 32]).unwrap();
        assert!(VerifyingKey::from_bytes(&v.pk).unwrap().verify_with(&v.ctx, &v.m, &signature));
    }

    /// RFC 10073 Appendix E, `id-ML-DSA-65` alone: the crate expands its seed to its public key and
    /// verifies both its signatures.
    #[test]
    fn the_rfc_10073_ml_dsa_65_vector_holds() {
        let v = rfc("mldsa");
        let key = ml_dsa::SigningKey::<MlDsa65>::from_seed(&B32::try_from(v.sk.as_slice()).unwrap());
        let verifying: &ml_dsa::VerifyingKey<MlDsa65> = key.as_ref();
        assert_eq!(verifying.encode().as_slice(), v.pk.as_slice());
        let s = ml_dsa::Signature::<MlDsa65>::try_from(v.s.as_slice()).unwrap();
        let s_with_context = ml_dsa::Signature::<MlDsa65>::try_from(v.s_with_context.as_slice()).unwrap();
        assert!(verifying.verify_with_context(&v.m, b"", &s));
        assert!(verifying.verify_with_context(&v.m, &v.ctx, &s_with_context));
        assert!(!verifying.verify_with_context(&v.m, &v.ctx, &s));
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]

        #[test]
        fn any_signature_round_trips_and_any_flipped_bit_is_refused(
            seed in any::<[u8; 32]>(),
            context in proptest::collection::vec(any::<u8>(), 1..=MAX_CONTEXT_LENGTH),
            message in proptest::collection::vec(any::<u8>(), 0..512),
            flip in 0..SIGNATURE_LENGTH * 8,
        ) {
            let key = SigningKey::from_seed(&seed);
            let public = key.verifying_key().to_bytes();
            let verifying = VerifyingKey::from_bytes(&public).unwrap();
            prop_assert_eq!(verifying.to_bytes(), public);
            let bytes = key.sign(&context, &message).unwrap().to_bytes();
            prop_assert_eq!(bytes.len(), SIGNATURE_LENGTH);
            prop_assert!(holds(&verifying, &context, &message, &bytes));
            let mut tampered = bytes;
            tampered[flip / 8] ^= 1 << (flip % 8);
            prop_assert!(!holds(&verifying, &context, &message, &tampered));
        }
    }
}
