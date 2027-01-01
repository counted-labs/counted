//! The account identity key's server side (SPEC 9.2, 15.8.1): `keys_stmt`, which the server checks
//! `keys_sig` over before it stores it, and the length of the `identity-key` wrap it stores.

use uuid::Uuid;

use crate::composite_sig::{Signature, VerifyingKey};

pub const ACCOUNT_KEYS_CONTEXT: &[u8] = b"account-keys";

/// A v2 pair's body under the master key: the 32-byte commitment, then the wrap plaintext of SPEC
/// 15.8.1 (`use`, `account`, `key`, unpadded, 119 bytes) and its 16-byte tag.
pub const IDENTITY_WRAP_BODY_LENGTH: usize = 32 + 119 + 16;

fn field(bytes: &[u8]) -> Vec<u8> {
    let length = u32::try_from(bytes.len()).expect("a field fits in u32");
    [&length.to_be_bytes()[..], bytes].concat()
}

/// `keys_stmt` of SPEC 9.2, `ext` in its binary form (15.5.2).
pub fn keys_stmt(account: Uuid, x25519: &[u8], kem: &[u8], ext: &[u8]) -> Vec<u8> {
    [field(b"counted/v2/account-keys"), field(account.as_bytes()), field(x25519), field(kem), field(ext)].concat()
}

/// Whether `keys_sig` verifies under `identity_public_key` over the account's two encryption keys,
/// with an empty `ext`: no request or response carries one.
pub fn keys_sig_verifies(account: Uuid, x25519: &[u8], kem: &[u8], identity_public_key: &[u8], keys_sig: &[u8]) -> bool {
    if account.is_nil() || x25519.len() != 32 || kem.len() != crate::KEM_PUBLIC_KEY_LENGTH {
        return false;
    }
    let (Some(key), Some(signature)) = (VerifyingKey::from_bytes(identity_public_key), Signature::from_bytes(keys_sig)) else {
        return false;
    };
    key.verify(ACCOUNT_KEYS_CONTEXT, &keys_stmt(account, x25519, kem, &[]), &signature)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::composite_sig::SigningKey;

    const ACCOUNT: Uuid = Uuid::from_u128(0xc);

    fn signed(key: &SigningKey, account: Uuid, x25519: &[u8], kem: &[u8]) -> Vec<u8> {
        key.sign(ACCOUNT_KEYS_CONTEXT, &keys_stmt(account, x25519, kem, &[])).unwrap().to_bytes()
    }

    #[test]
    fn keys_sig_verifies_only_over_the_keys_and_account_it_signs() {
        let key = SigningKey::from_seed(&[0x12; 32]);
        let public = key.verifying_key().to_bytes();
        let (x25519, kem) = ([9u8; 32], vec![7u8; crate::KEM_PUBLIC_KEY_LENGTH]);
        let sig = signed(&key, ACCOUNT, &x25519, &kem);
        assert!(keys_sig_verifies(ACCOUNT, &x25519, &kem, &public, &sig));

        let mut other_kem = kem.clone();
        other_kem[0] ^= 1;
        assert!(!keys_sig_verifies(ACCOUNT, &x25519, &other_kem, &public, &sig), "another ML-KEM key");
        assert!(!keys_sig_verifies(ACCOUNT, &[8u8; 32], &kem, &public, &sig), "another X25519 key");
        assert!(!keys_sig_verifies(Uuid::from_u128(0xe), &x25519, &kem, &public, &sig), "another account");
        assert!(!keys_sig_verifies(Uuid::nil(), &x25519, &kem, &public, &sig), "the nil account");
        assert!(!keys_sig_verifies(ACCOUNT, &x25519[..31], &kem, &public, &sig), "a short X25519 key");
        let other = SigningKey::from_seed(&[0x30; 32]).verifying_key().to_bytes();
        assert!(!keys_sig_verifies(ACCOUNT, &x25519, &kem, &other, &sig), "another identity key");
        assert!(!keys_sig_verifies(ACCOUNT, &x25519, &kem, &public[1..], &sig), "a cut identity key");
        assert!(!keys_sig_verifies(ACCOUNT, &x25519, &kem, &public, &sig[1..]), "a cut signature");
        let format = key.sign(b"format", &keys_stmt(ACCOUNT, &x25519, &kem, &[])).unwrap().to_bytes();
        assert!(!keys_sig_verifies(ACCOUNT, &x25519, &kem, &public, &format), "another context");
        let with_ext = key.sign(ACCOUNT_KEYS_CONTEXT, &keys_stmt(ACCOUNT, &x25519, &kem, &[0, 1, 0, 0, 0, 0, 0])).unwrap().to_bytes();
        assert!(!keys_sig_verifies(ACCOUNT, &x25519, &kem, &public, &with_ext), "an ext the wire does not carry");
    }
}
