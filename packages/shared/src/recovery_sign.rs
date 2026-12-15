//! The recovery signing key (SPEC 15.8.4): `rsk_g` derived from the recovery key, its public half
//! `rpk_g`, the per-project commitment `c_P`, and the authority check of a `revoke` trailer.

use hkdf::Hkdf;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::composite_sig::{Signature, SigningKey, VerifyingKey, PUBLIC_KEY_LENGTH, SEED_LENGTH, SIGNATURE_LENGTH};

const SIGN_INFO: &[u8] = b"counted/v2/recovery-sign";
const COMMIT_LABEL: &[u8] = b"counted/v2/rpk-commit";
const ROSTER_CONTEXT: &[u8] = b"roster";

fn field(x: &[u8]) -> Vec<u8> {
    let length = u32::try_from(x.len()).expect("a field fits in u32");
    [&length.to_be_bytes()[..], x].concat()
}

pub fn rsk_seed(recovery_key: &[u8; 32], account: Uuid, generation: u32) -> [u8; SEED_LENGTH] {
    let info = [field(SIGN_INFO), field(&generation.to_be_bytes())].concat();
    let mut seed = [0u8; SEED_LENGTH];
    Hkdf::<Sha256>::new(Some(account.as_bytes()), recovery_key).expand(&info, &mut seed).expect("32 bytes is a valid HKDF-SHA256 length");
    seed
}

pub fn rsk(recovery_key: &[u8; 32], account: Uuid, generation: u32) -> SigningKey {
    SigningKey::from_seed(&rsk_seed(recovery_key, account, generation))
}

pub fn rpk(recovery_key: &[u8; 32], account: Uuid, generation: u32) -> Vec<u8> {
    rsk(recovery_key, account, generation).verifying_key().to_bytes()
}

pub fn commitment(project: Uuid, rpk: &[u8]) -> [u8; 32] {
    Sha256::digest([field(COMMIT_LABEL), field(project.as_bytes()), field(rpk)].concat()).into()
}

/// A revocation's trailer: `field(rpk_g) || field(rsig)`.
pub fn trailer(rpk: &[u8], rsig: &Signature) -> Vec<u8> {
    [field(rpk), field(&rsig.to_bytes())].concat()
}

fn take_field(bytes: &[u8], length: usize) -> Option<(&[u8], &[u8])> {
    let (prefix, rest) = bytes.split_at_checked(4)?;
    if u32::from_be_bytes(prefix.try_into().ok()?) as usize != length {
        return None;
    }
    rest.split_at_checked(length)
}

fn parse_trailer(trailer: &[u8]) -> Option<(&[u8], Signature)> {
    let (rpk, rest) = take_field(trailer, PUBLIC_KEY_LENGTH)?;
    let (rsig, rest) = take_field(rest, SIGNATURE_LENGTH)?;
    rest.is_empty().then_some(())?;
    Some((rpk, Signature::from_bytes(rsig)?))
}

/// Whether a `revoke` entry `entry` (its clear signed bytes `E`) carries the authority of the
/// recovery signing key its roster binds: the `rpk_g` its trailer reveals must open the roster's
/// `c_P` and, on a device, equal the sealed `rpk` it verified in that roster, and `rsig` must hold
/// over `E` under it. Only roster values are taken; the account's own copy of `rpk` is never one.
pub fn revocation_authorised(project: Uuid, roster_commitment: &[u8; 32], roster_rpk: Option<&[u8]>, entry: &[u8], trailer: &[u8]) -> bool {
    let Some((rpk, rsig)) = parse_trailer(trailer) else { return false };
    if &commitment(project, rpk) != roster_commitment || roster_rpk.is_some_and(|sealed| sealed != rpk) {
        return false;
    }
    VerifyingKey::from_bytes(rpk).is_some_and(|key| key.verify(ROSTER_CONTEXT, entry, &rsig))
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::engine::general_purpose::STANDARD as B64;
    use base64::Engine;

    const ACCOUNT_C: Uuid = Uuid::from_u128(0xc);
    const PROJECT_1: Uuid = Uuid::from_u128(1);
    const RECOVERY_KEY: [u8; 32] = [0x1a; 32];

    fn digest(bytes: impl AsRef<[u8]>) -> String {
        B64.encode(Sha256::digest(bytes))
    }

    #[test]
    fn the_seed_is_the_spec_hkdf_over_the_recovery_key() {
        let mut info = field(b"counted/v2/recovery-sign");
        info.extend(field(&2u32.to_be_bytes()));
        let mut expected = [0u8; 32];
        Hkdf::<Sha256>::new(Some(ACCOUNT_C.as_bytes()), &RECOVERY_KEY).expand(&info, &mut expected).unwrap();
        assert_eq!(rsk_seed(&RECOVERY_KEY, ACCOUNT_C, 2), expected);
        assert_eq!(rpk(&RECOVERY_KEY, ACCOUNT_C, 2), SigningKey::from_seed(&expected).verifying_key().to_bytes());
    }

    #[test]
    fn each_generation_account_and_key_gives_another_rpk() {
        let base = rpk(&RECOVERY_KEY, ACCOUNT_C, 0);
        assert_eq!(base.len(), PUBLIC_KEY_LENGTH);
        assert_eq!(base, rpk(&RECOVERY_KEY, ACCOUNT_C, 0), "deterministic");
        assert!(base != rpk(&RECOVERY_KEY, ACCOUNT_C, 1), "generation");
        assert!(base != rpk(&RECOVERY_KEY, Uuid::from_u128(0xd), 0), "account");
        assert!(base != rpk(&[0x1b; 32], ACCOUNT_C, 0), "recovery key");
    }

    #[test]
    fn the_commitment_is_the_spec_hash_and_differs_per_project() {
        let rpk_0 = rpk(&RECOVERY_KEY, ACCOUNT_C, 0);
        let expected: [u8; 32] = Sha256::digest([field(b"counted/v2/rpk-commit"), field(PROJECT_1.as_bytes()), field(&rpk_0)].concat()).into();
        assert_eq!(commitment(PROJECT_1, &rpk_0), expected);
        assert_ne!(commitment(PROJECT_1, &rpk_0), commitment(Uuid::from_u128(2), &rpk_0));
    }

    /// SPEC 16, "Vouch, join tag and recovery signing key": the values come from this code.
    #[test]
    fn rpk_and_c_p_match_their_known_answers() {
        let (rpk_0, rpk_1) = (rpk(&RECOVERY_KEY, ACCOUNT_C, 0), rpk(&RECOVERY_KEY, ACCOUNT_C, 1));
        assert_eq!(digest(&rpk_0), "xuPzJZq+s8p70UdLiZTvUgeR7uvnqusDOMnmyrv43I4=");
        assert_eq!(digest(&rpk_1), "PFoR/5gYClU5UglRA4K5p4B4WjsgR0ea2Zmri1OUaa8=");
        assert_eq!(B64.encode(commitment(PROJECT_1, &rpk_0)), "QA1CsJesAp2bquNWyz1ls7JF9bcxbnQKBngWgIqJiio=");
        assert_eq!(B64.encode(commitment(PROJECT_1, &rpk_1)), "3mn/t0H8R0eYBIfIsIxJO/uKfBL1f1KznZTgU9AVOYs=");
    }

    fn revocation(entry: &[u8], signer: u32, revealed: u32) -> Vec<u8> {
        let rsig = rsk(&RECOVERY_KEY, ACCOUNT_C, signer).sign(b"roster", entry).unwrap();
        trailer(&rpk(&RECOVERY_KEY, ACCOUNT_C, revealed), &rsig)
    }

    #[test]
    fn a_revocation_holds_under_the_roster_commitment_and_its_sealed_rpk() {
        let entry = b"E of a revoke";
        let rpk_0 = rpk(&RECOVERY_KEY, ACCOUNT_C, 0);
        let c_p = commitment(PROJECT_1, &rpk_0);
        let t = revocation(entry, 0, 0);
        assert!(revocation_authorised(PROJECT_1, &c_p, None, entry, &t), "the server's check");
        assert!(revocation_authorised(PROJECT_1, &c_p, Some(&rpk_0), entry, &t), "a device's check");
    }

    #[test]
    fn a_revocation_whose_key_fails_the_roster_is_refused() {
        let entry = b"E of a revoke";
        let rpk_0 = rpk(&RECOVERY_KEY, ACCOUNT_C, 0);
        let c_p = commitment(PROJECT_1, &rpk_0);
        assert!(!revocation_authorised(PROJECT_1, &c_p, None, entry, &revocation(entry, 1, 1)), "a key the roster does not bind");
        assert!(!revocation_authorised(Uuid::from_u128(2), &c_p, None, entry, &revocation(entry, 0, 0)), "another project's c_P");
        assert!(!revocation_authorised(PROJECT_1, &c_p, None, entry, &revocation(entry, 1, 0)), "signed by another generation");
        assert!(!revocation_authorised(PROJECT_1, &c_p, None, b"another E", &revocation(entry, 0, 0)), "another entry");
        let other_sealed = rpk(&RECOVERY_KEY, ACCOUNT_C, 1);
        assert!(!revocation_authorised(PROJECT_1, &c_p, Some(&other_sealed), entry, &revocation(entry, 0, 0)), "a sealed rpk that differs");
    }

    /// SPEC 15.8.4: a device never verifies a revocation with the account's own copy of `rpk`. A
    /// revocation signed by the key that copy holds, in a roster that binds another, is refused.
    #[test]
    fn the_account_copy_of_rpk_authorises_nothing() {
        let entry = b"E of a revoke";
        let held = rpk(&[0x2b; 32], ACCOUNT_C, 0);
        let rsig = rsk(&[0x2b; 32], ACCOUNT_C, 0).sign(b"roster", entry).unwrap();
        let roster_c_p = commitment(PROJECT_1, &rpk(&RECOVERY_KEY, ACCOUNT_C, 0));
        assert!(!revocation_authorised(PROJECT_1, &roster_c_p, None, entry, &trailer(&held, &rsig)));
        assert!(!revocation_authorised(PROJECT_1, &roster_c_p, Some(&rpk(&RECOVERY_KEY, ACCOUNT_C, 0)), entry, &trailer(&held, &rsig)));
    }

    #[test]
    fn a_malformed_trailer_is_refused() {
        let entry = b"E of a revoke";
        let rpk_0 = rpk(&RECOVERY_KEY, ACCOUNT_C, 0);
        let c_p = commitment(PROJECT_1, &rpk_0);
        let good = revocation(entry, 0, 0);
        let mut longer = good.clone();
        longer.push(0);
        assert!(!revocation_authorised(PROJECT_1, &c_p, None, entry, &longer), "bytes after the last field");
        assert!(!revocation_authorised(PROJECT_1, &c_p, None, entry, &good[..good.len() - 1]), "a field cut short");
        assert!(!revocation_authorised(PROJECT_1, &c_p, None, entry, &[]), "empty");
        let rsig = rsk(&RECOVERY_KEY, ACCOUNT_C, 0).sign(b"roster", entry).unwrap();
        let swapped = [field(&rsig.to_bytes()), field(&rpk_0)].concat();
        assert!(!revocation_authorised(PROJECT_1, &c_p, None, entry, &swapped), "fields swapped");
    }

    #[test]
    fn rsig_is_under_the_roster_context() {
        let entry = b"E of a revoke";
        let rpk_0 = rpk(&RECOVERY_KEY, ACCOUNT_C, 0);
        let c_p = commitment(PROJECT_1, &rpk_0);
        let rsig = rsk(&RECOVERY_KEY, ACCOUNT_C, 0).sign(b"row", entry).unwrap();
        assert!(!revocation_authorised(PROJECT_1, &c_p, None, entry, &trailer(&rpk_0, &rsig)));
    }
}
