//! Format v2 revision pins (SPEC §15.4, "What a device keeps") and the manifest key `k_manifest`
//! (§15.8.2). Reference code for the §16 vectors; nothing in the app calls it yet.

use hkdf::Hkdf;
use sha2::Sha256;

const MANIFEST_INFO: &[u8] = b"counted/v2/manifest";
const MAX_REV: u64 = i64::MAX as u64;

/// A version of a slot with `rev`: its `rev` and its version hash (SPEC §15.4.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Version {
    pub rev: u64,
    pub hash: [u8; 32],
}

/// `Pin`: the served version is the device's new pin, first seen or at a higher `rev`. `Same`: the
/// version already pinned.
#[derive(Debug, PartialEq, Eq)]
pub enum Served {
    Pin,
    Same,
}

/// `Range`: a `rev` outside 1 to 2^63 - 1. `Rollback` and `Fork` leave the served version
/// unreadable; on a fork the device keeps the version it pinned if it has it, and shows the fork.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    Range,
    Rollback,
    Fork,
}

pub fn check_rev(pinned: Option<Version>, served: Version) -> Result<Served, Refused> {
    if served.rev == 0 || served.rev > MAX_REV {
        return Err(Refused::Range);
    }
    match pinned {
        None => Ok(Served::Pin),
        Some(pinned) if served.rev > pinned.rev => Ok(Served::Pin),
        Some(pinned) if served.rev < pinned.rev => Err(Refused::Rollback),
        Some(pinned) if served.hash == pinned.hash => Ok(Served::Same),
        Some(_) => Err(Refused::Fork),
    }
}

/// A slot without `rev` pins its version hash per ids, and another hash there is a fork.
pub fn check_once(pinned: Option<[u8; 32]>, served: [u8; 32]) -> Result<Served, Refused> {
    match pinned {
        None => Ok(Served::Pin),
        Some(pinned) if pinned == served => Ok(Served::Same),
        Some(_) => Err(Refused::Fork),
    }
}

pub fn k_manifest(epoch_key: &[u8; 32]) -> [u8; 32] {
    let mut key = [0u8; 32];
    Hkdf::<Sha256>::new(None, epoch_key).expand(MANIFEST_INFO, &mut key).expect("32 bytes is a valid HKDF-SHA256 length");
    key
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPOCH_1_KEY: [u8; 32] = [8; 32];
    const EPOCH_2_KEY: [u8; 32] = [9; 32];
    const PINNED_HASH: [u8; 32] = [0xa2; 32];
    const OTHER_HASH: [u8; 32] = [0xb2; 32];
    const PINNED_AT_2: Version = Version { rev: 2, hash: PINNED_HASH };

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn a_device_pinned_at_rev_2_refuses_rev_1_and_another_version_at_rev_2() {
        assert_eq!(check_rev(Some(PINNED_AT_2), Version { rev: 1, hash: PINNED_HASH }), Err(Refused::Rollback));
        assert_eq!(check_rev(Some(PINNED_AT_2), Version { rev: 1, hash: OTHER_HASH }), Err(Refused::Rollback));
        assert_eq!(check_rev(Some(PINNED_AT_2), Version { rev: 2, hash: OTHER_HASH }), Err(Refused::Fork));
        assert_eq!(check_rev(Some(PINNED_AT_2), PINNED_AT_2), Ok(Served::Same));
    }

    #[test]
    fn a_device_takes_any_higher_rev_up_to_the_ceiling() {
        for rev in [3, 2 + (1 << 16), 2 + (1 << 16) + 1, MAX_REV] {
            assert_eq!(check_rev(Some(PINNED_AT_2), Version { rev, hash: OTHER_HASH }), Ok(Served::Pin), "{rev}");
        }
        assert_eq!(check_rev(None, Version { rev: 1, hash: PINNED_HASH }), Ok(Served::Pin));
        assert_eq!(check_rev(None, Version { rev: MAX_REV, hash: PINNED_HASH }), Ok(Served::Pin));
        for rev in [0, 1 << 63, u64::MAX] {
            assert_eq!(check_rev(None, Version { rev, hash: PINNED_HASH }), Err(Refused::Range), "{rev}");
            assert_eq!(check_rev(Some(PINNED_AT_2), Version { rev, hash: PINNED_HASH }), Err(Refused::Range), "{rev}");
        }
        let at_ceiling = Version { rev: MAX_REV, hash: PINNED_HASH };
        assert_eq!(check_rev(Some(at_ceiling), at_ceiling), Ok(Served::Same));
        assert_eq!(check_rev(Some(at_ceiling), Version { rev: MAX_REV, hash: OTHER_HASH }), Err(Refused::Fork));
        assert_eq!(check_rev(Some(at_ceiling), Version { rev: MAX_REV - 1, hash: PINNED_HASH }), Err(Refused::Rollback));
    }

    #[test]
    fn a_slot_without_rev_pins_one_version_hash() {
        assert_eq!(check_once(None, PINNED_HASH), Ok(Served::Pin));
        assert_eq!(check_once(Some(PINNED_HASH), PINNED_HASH), Ok(Served::Same));
        assert_eq!(check_once(Some(PINNED_HASH), OTHER_HASH), Err(Refused::Fork));
    }

    #[test]
    fn k_manifest_matches_its_known_answer() {
        assert_eq!(hex(&k_manifest(&EPOCH_2_KEY)), "378ad18c448621211f5abf2da858aaf823315307aee60d8df3fcfac295094bb1");
        assert_ne!(k_manifest(&EPOCH_2_KEY), EPOCH_2_KEY);
        assert_ne!(k_manifest(&EPOCH_2_KEY), k_manifest(&EPOCH_1_KEY));
    }
}
