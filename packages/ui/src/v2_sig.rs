//! The signature pair of SPEC §15.4.1: `sig_plain`, the signed message M and the version hash of
//! a signed v2 version, and the reader's checks against the verified roster. Reference code for
//! the §16 vectors; nothing in the app calls it yet.

use crate::v2_identity::{field, signer, verifies, Fields};
use crate::v2_json::{ext_bytes, read_ext_bytes, ExtEntry, Malformed};
pub use crate::v2_manifest::version_hash;
use crate::v2_pair::{open_slot, push_ids_and_rev, seal_slot, Field, Keys, Opened, Slot, Under};
use crate::v2_roster::{account_ref, member_ref_of, MemberRef, Roster, SignerKey};
use shared::composite_sig::{SigningKey, SIGNATURE_LENGTH};
use shared::EncryptedPair;
use uuid::Uuid;

pub const ROW_CONTEXT: &[u8] = b"row";
pub const CONVERT_CONTEXT: &[u8] = b"convert";

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Kind {
    Row,
    Convert,
}

/// The signed blob, as its AAD names it, and its plaintext exactly as sealed.
pub struct Blob<'a> {
    pub project: Uuid,
    pub slot: &'a str,
    pub ids: &'a [Field<'a>],
    pub rev: Option<u64>,
    pub payload: &'a [u8],
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct SigPlain {
    pub kind: Kind,
    pub author: MemberRef,
    pub signer: [u8; 32],
    pub seq: u64,
    pub parent: [u8; 32],
    pub roster_head: [u8; 32],
    pub ext: Vec<ExtEntry>,
    pub signature: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Refused {
    Malformed(Malformed),
    Pair(crate::v2_pair::Refused),
    /// A slot 15.4.1 does not sign, or ids or a `rev` its AAD does not take.
    Slot,
    Signature,
    /// `roster_head` names no entry of the reader's verified roster.
    Head,
    /// The signer's key does not count at `roster_head`, or does not speak for `author`.
    Signer,
    /// A kind 2 whose `parent` is not zero.
    Parent,
    /// A counting format entry at or before `roster_head` has a `min` above 2.
    Format,
}

impl From<Malformed> for Refused {
    fn from(malformed: Malformed) -> Self {
        Refused::Malformed(malformed)
    }
}

/// `Unverified`: counts only through the manifest anchor (SPEC §15.4.1), as a version whose
/// signer a later revocation revoked or replaced, or a kind 2 read by a device whose verified roster
/// holds a counting `format {2}`, whatever head the version names (backlog 37.51 (b)).
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Standing {
    Verified,
    Unverified,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Checked {
    pub plain: SigPlain,
    pub version_hash: [u8; 32],
    pub standing: Standing,
}

/// The slots 15.4.1 signs, with how many ids their AAD takes and whether it takes a `rev`.
const SIGNED_SLOTS: [(&str, usize, bool); 9] = [
    ("project", 0, true),
    ("participant", 1, true),
    ("expense", 1, true),
    ("rule", 1, true),
    ("history", 1, false),
    ("claim-label", 2, true),
    ("payment-copy", 2, true),
    ("badge-copy", 2, true),
    ("member-key", 1, true),
];
const MAX_REV: u64 = i64::MAX as u64;
const ZERO: [u8; 32] = [0; 32];

fn context(kind: Kind) -> &'static [u8] {
    match kind {
        Kind::Row => ROW_CONTEXT,
        Kind::Convert => CONVERT_CONTEXT,
    }
}

pub fn message(blob: &Blob, plain: &SigPlain) -> Result<Vec<u8>, Refused> {
    let fits = SIGNED_SLOTS.iter().any(|(slot, ids, rev)| {
        *slot == blob.slot
            && *ids == blob.ids.len()
            && blob.ids.iter().all(|id| matches!(id, Field::Id(id) if !id.is_nil()))
            && *rev == blob.rev.is_some()
            && blob.rev.is_none_or(|rev| (1..=MAX_REV).contains(&rev))
    });
    if !fits || blob.project.is_nil() || plain.seq > MAX_REV {
        return Err(Refused::Slot);
    }
    let label: &[u8] = match plain.kind {
        Kind::Row => b"counted/v2/row",
        Kind::Convert => b"counted/v2/convert",
    };
    let mut ids_and_rev = Vec::new();
    push_ids_and_rev(&mut ids_and_rev, &Slot { name: blob.slot, ids: blob.ids, rev: blob.rev });
    Ok([
        field(label),
        field(blob.project.as_bytes()),
        field(blob.slot.as_bytes()),
        ids_and_rev,
        field(blob.payload),
        field(&plain.author),
        field(&plain.signer),
        field(&plain.seq.to_be_bytes()),
        field(&plain.parent),
        field(&plain.roster_head),
        field(&ext_bytes(&plain.ext)?),
    ]
    .concat())
}

pub fn sig_plain_bytes(plain: &SigPlain) -> Result<Vec<u8>, Malformed> {
    let kind = match plain.kind {
        Kind::Row => 1,
        Kind::Convert => 2,
    };
    let bytes = [
        vec![kind],
        field(&plain.author),
        field(&plain.signer),
        field(&plain.seq.to_be_bytes()),
        field(&plain.parent),
        field(&plain.roster_head),
        field(&ext_bytes(&plain.ext)?),
        field(&plain.signature),
    ]
    .concat();
    if read_sig_plain(&bytes)? != *plain {
        return Err(Malformed::NotCanonical);
    }
    Ok(bytes)
}

pub fn read_sig_plain(bytes: &[u8]) -> Result<SigPlain, Malformed> {
    let (kind, rest) = bytes.split_first().ok_or(Malformed::Truncated)?;
    let kind = match kind {
        1 => Kind::Row,
        2 => Kind::Convert,
        _ => return Err(Malformed::Range),
    };
    let mut fields = Fields::new(rest);
    let author = member_ref_of(fields.sized(17)?)?;
    let signer = fields.array()?;
    let seq = u64::from_be_bytes(fields.array()?);
    let parent = fields.array()?;
    let roster_head = fields.array()?;
    let ext = read_ext_bytes(fields.any()?)?;
    let signature = fields.sized(SIGNATURE_LENGTH)?.to_vec();
    fields.end()?;
    if seq > MAX_REV {
        return Err(Malformed::Range);
    }
    shared::composite_sig::Signature::from_bytes(&signature).ok_or(Malformed::Form)?;
    Ok(SigPlain { kind, author, signer, seq, parent, roster_head, ext, signature })
}

/// The ids of the `sig` slot's AAD: the signed blob's slot, then its ids.
pub fn sig_ids<'a>(blob: &'a Blob) -> Vec<Field<'a>> {
    [Field::Bytes(blob.slot.as_bytes())].into_iter().chain(blob.ids.iter().copied()).collect()
}

/// Signs `plain` over the blob with the device key, hedged.
pub fn sign(blob: &Blob, plain: SigPlain, key: &SigningKey) -> Result<SigPlain, Refused> {
    let signature = key.sign(context(plain.kind), &message(blob, &plain)?).ok_or(Refused::Signature)?.to_bytes();
    Ok(SigPlain { signer: signer(&key.verifying_key().to_bytes()), signature, ..plain })
}

pub fn seal(blob: &Blob, epoch: u32, key: &[u8; 32], plain: &SigPlain) -> Result<EncryptedPair, Refused> {
    let ids = sig_ids(blob);
    let slot = Slot { name: "sig", ids: &ids, rev: blob.rev };
    seal_slot(&slot, Under::Project { project: blob.project, epoch, key }, &sig_plain_bytes(plain)?).map_err(Refused::Pair)
}

/// The reader of SPEC §15.4.1 after the pair opened: `sig_plain` parses, the signature verifies
/// under a key that counts at `roster_head` and speaks for `author`, a kind 2 has a zero parent,
/// and no counting format entry at or before `roster_head` is above format 2. A kind 2 counts
/// only through the manifest anchor once the reader's verified roster holds a counting
/// `format {2}`, whatever head it names (backlog 37.51 (b)).
pub fn verify(blob: &Blob, sig_plain: &[u8], roster: &Roster) -> Result<Checked, Refused> {
    let plain = read_sig_plain(sig_plain)?;
    let message = message(blob, &plain)?;
    let head = roster.position(&plain.roster_head).ok_or(Refused::Head)?;
    let (speaks_for, key) = match roster.signer_at(head, &plain.signer).ok_or(Refused::Signer)? {
        SignerKey::Device { account, key } => (account_ref(account), key),
        SignerKey::LinkOnly { member, key } => (member, key),
    };
    if speaks_for != plain.author {
        return Err(Refused::Signer);
    }
    if !verifies(&key, context(plain.kind), &message, &plain.signature) {
        return Err(Refused::Signature);
    }
    if plain.kind == Kind::Convert && plain.parent != ZERO {
        return Err(Refused::Parent);
    }
    let min = roster.min_at(head);
    if min > 2 {
        return Err(Refused::Format);
    }
    let reader_min = roster.head().map_or(1, |(s, _)| roster.min_at(s));
    let standing = match roster.revoked(&plain.signer) || (plain.kind == Kind::Convert && reader_min >= 2) {
        true => Standing::Unverified,
        false => Standing::Verified,
    };
    Ok(Checked { version_hash: version_hash(&message), standing, plain })
}

pub fn open(blob: &Blob, keys: &Keys, pair: &EncryptedPair, roster: &Roster) -> Result<Checked, Refused> {
    let ids = sig_ids(blob);
    let slot = Slot { name: "sig", ids: &ids, rev: blob.rev };
    match open_slot(&slot, keys, true, pair).map_err(Refused::Pair)? {
        Opened::V2(plaintext) => verify(blob, &plaintext, roster),
        _ => Err(Refused::Pair(crate::v2_pair::Refused::Epoch)),
    }
}

#[cfg(test)]
#[path = "v2_sig_tests.rs"]
mod tests;
