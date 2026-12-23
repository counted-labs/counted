//! The keys of SPEC §15.8.2's manifest secret: S of an epoch's key, `k_entry`, `k_claim` and
//! `k_addr` under it, the claim tag and a membership row's `addr` with its opening `k`; while a
//! provisional set's type 2 stands they follow its s (backlog 0.228 (d)), and the first rebuild by a
//! holder of that s's key restages them. Reference code for the §16 vectors; nothing in the app
//! calls it yet.

use crate::v2_identity::field;
use crate::v2_manifest::{Manifest, Provisional, Refused};
use hkdf::Hkdf;
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};
use uuid::Uuid;

const SECRET_INFO: &[u8] = b"counted/v2/manifest-secret";
const ENTRY_INFO: &[u8] = b"counted/v2/manifest-entry";
const CLAIM_INFO: &[u8] = b"counted/v2/claim-tag";
const TAG_LABEL: &[u8] = b"counted/claim-tag";
const ADDRESS_LABEL: &[u8] = b"counted/v2/membership-address";
const COMMIT_LABEL: &[u8] = b"counted/v2/membership-commit";

fn expand(key: &[u8; 32], info: &[u8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    Hkdf::<Sha256>::new(None, key).expand(info, &mut out).expect("32 bytes is a valid HKDF-SHA256 length");
    out
}

fn mac(key: &[u8; 32], parts: &[&[u8]]) -> [u8; 32] {
    let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(key).expect("HMAC takes any key length");
    parts.iter().for_each(|part| mac.update(&field(part)));
    mac.finalize().into_bytes().into()
}

/// S = HKDF-SHA256 of K_s under `counted/v2/manifest-secret`.
pub fn manifest_secret(k_s: &[u8; 32]) -> [u8; 32] {
    expand(k_s, SECRET_INFO)
}

/// `k_entry` = HKDF-SHA256 of S under `counted/v2/manifest-entry`, which MACs each entry's version
/// hash.
pub fn k_entry(secret: &[u8; 32]) -> [u8; 32] {
    expand(secret, ENTRY_INFO)
}

/// The manifest secret S the claims' tags and the membership rows' addresses are under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Claims {
    pub secret: [u8; 32],
}

impl Claims {
    pub fn tag(&self, project: Uuid, participant: Uuid) -> [u8; 32] {
        mac(&expand(&self.secret, CLAIM_INFO), &[TAG_LABEL, project.as_bytes(), participant.as_bytes()])
    }

    /// `k`, sent with a creation or a re-addressing, never stored.
    pub fn opening(&self, project: Uuid, participant: Uuid, account: Uuid) -> [u8; 32] {
        mac(&expand(&self.secret, ADDRESS_LABEL), &[ADDRESS_LABEL, project.as_bytes(), participant.as_bytes(), account.as_bytes()])
    }

    pub fn addr(&self, project: Uuid, participant: Uuid, account: Uuid) -> [u8; 32] {
        let parts: [&[u8]; 5] = [COMMIT_LABEL, project.as_bytes(), &self.tag(project, participant), account.as_bytes(), &self.opening(project, participant, account)];
        Sha256::digest(parts.map(field).concat()).into()
    }
}

/// SPEC §15.8.2 "Claims under the flag": the claims' secret, from the key of type 2's s while the
/// manifest carries one, else of its own s; `None` when the device lacks that key, which then holds
/// its membership-slot writes and claims back. `manifest` is one the device accepted (15.2.1 step
/// 1), which takes its K_e: without it, `None`, its type 2 being the server's word. `key` gives K_e
/// by epoch.
pub fn claims(manifest: &Manifest, key: impl Fn(u32) -> Option<[u8; 32]>) -> Result<Option<Claims>, Refused> {
    if key(manifest.epoch).is_none() {
        return Ok(None);
    }
    let types = Provisional::read(&manifest.ext, manifest.epoch, manifest.s)?;
    Ok(key(types.claims_at.unwrap_or(manifest.s)).map(|k_s| Claims { secret: manifest_secret(&k_s) }))
}

/// A claim as the server serves it: its tag and the claimant's account.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Claim {
    pub tag: [u8; 32],
    pub account: Uuid,
}

/// A claim a rebuild maps: the tag `read` and the new `tag`, its rows' address `from` and the new
/// `addr` with its opening `k`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Restaged {
    pub participant: Uuid,
    pub account: Uuid,
    pub read: [u8; 32],
    pub tag: [u8; 32],
    pub from: [u8; 32],
    pub addr: [u8; 32],
    pub k: [u8; 32],
}

/// The restaging of a rebuild whose writer holds the claims' key `from` (SPEC §15.8.2, 15.2.1,
/// participant-tag.md §2.2): each served claim whose tag maps under `from` to one of `participants`
/// swapped to its tag and address under `to`, then the claims that map to none. `participants` is
/// every participant entity id the list holds but those the writer opened as tombstoned or found in
/// the removed set; a row it cannot open counts as staying. The request then writes no type 2.
pub fn restage(project: Uuid, from: &Claims, to: &Claims, participants: &[Uuid], served: &[Claim]) -> (Vec<Restaged>, Vec<Claim>) {
    let participant = |claim: &Claim| participants.iter().copied().find(|participant| from.tag(project, *participant) == claim.tag);
    let restaged = served
        .iter()
        .filter_map(|claim| participant(claim).map(|participant| (participant, claim)))
        .map(|(participant, claim)| Restaged {
            participant,
            account: claim.account,
            read: claim.tag,
            tag: to.tag(project, participant),
            from: from.addr(project, participant, claim.account),
            addr: to.addr(project, participant, claim.account),
            k: to.opening(project, participant, claim.account),
        })
        .collect();
    let unmapped = served.iter().filter(|claim| participant(claim).is_none()).copied().collect();
    (restaged, unmapped)
}

#[cfg(test)]
#[path = "v2_claims_tests.rs"]
mod tests;
