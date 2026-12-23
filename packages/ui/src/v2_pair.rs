//! The format v2 sealed pair: SPEC §15.1, with the AAD of §15.2, and the escrow wrap and link of
//! §15.3. Reference code for the §16 vectors; nothing in the app calls it yet.

use base64::{engine::general_purpose::STANDARD, Engine as _};
use crate::crypto::{key_from_fragment, key_to_fragment};
use chacha20poly1305::{
    aead::{Aead, KeyInit, Payload},
    XChaCha20Poly1305,
};
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use sha2::{Digest, Sha256};
use shared::{EncryptedPair, V2_MARKER};
use subtle::ConstantTimeEq;
use uuid::Uuid;

const COMMIT_LABEL: &[u8] = b"counted/v2/commit";
const LABEL_PREFIX: &str = "counted/v2/";
const MAX_EPOCH: u32 = i32::MAX as u32;
const MAX_REV: u64 = i64::MAX as u64;
const EPOCH_LEN: usize = 4;
const COMMIT_LEN: usize = 32;
const TAG_LEN: usize = 16;

const PROJECT_KEY_SLOTS: [&str; 13] = [
    "project",
    "participant",
    "expense",
    "rule",
    "history",
    "claim-label",
    "payment-copy",
    "badge-copy",
    "member-key",
    "sig",
    "roster-sealed",
    "keyring",
    "keyring-fill",
];

const OTHER_KEY_SLOTS: [&str; 14] = [
    "escrow",
    "account-sk",
    "account-kem",
    "identity-key",
    "display-name",
    "preferences",
    "payment-methods",
    "friend-label",
    "friend-pins",
    "invite-copy",
    "recovery-record",
    "device-list",
    "amk",
    "amk-recovery",
];

const V2_ONLY_SLOTS: [&str; 8] = ["sig", "roster-sealed", "keyring", "keyring-fill", "identity-key", "invite-copy", "recovery-record", "device-list"];

/// One id of a slot's AAD, after the prefix (SPEC §15.2).
#[derive(Clone, Copy)]
pub enum Field<'a> {
    Id(Uuid),
    U32(u32),
    Bytes(&'a [u8]),
}

/// The slot a pair belongs to: its name in the table of SPEC §15.2, its ids in table order, and its
/// `rev` when the table gives it one.
pub struct Slot<'a> {
    pub name: &'a str,
    pub ids: &'a [Field<'a>],
    pub rev: Option<u64>,
}

/// The key a writer seals under.
#[derive(Clone, Copy)]
pub enum Under<'a> {
    Project { project: Uuid, epoch: u32, key: &'a [u8; 32] },
    Other(&'a [u8; 32]),
}

/// What SPEC §15.10.3 picks for an epoch.
pub enum Pick {
    Key([u8; 32]),
    Follow,
    Unreadable,
}

/// What a reader holds.
pub enum Keys<'a> {
    Project { project: Uuid, pick: &'a dyn Fn(u32) -> Pick },
    Other(&'a [u8; 32]),
}

/// `V1`: no marker on either half, to read as SPEC §5.1 says. `V2` holds the plaintext, which
/// still has to pass the slot's reader (step 8).
#[derive(Debug, PartialEq, Eq)]
pub enum Opened {
    V2(Vec<u8>),
    V1,
    Follow(u32),
}

/// The reader step of SPEC §15.1 that refused the pair; `Slot` is a slot, id, `rev` or key that
/// the table of §15.2 or the notation does not allow, `Plaintext` step 8, the slot's reader.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Refused {
    Slot,
    Marker,
    Base64,
    Nonce,
    Body,
    Epoch,
    Commit,
    Aead,
    Plaintext,
}

pub(crate) fn push_field(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
    out.extend_from_slice(bytes);
}

pub fn aad(slot: &Slot, prefix: Option<(Uuid, u32)>) -> Vec<u8> {
    let mut out = Vec::new();
    push_field(&mut out, format!("{LABEL_PREFIX}{}", slot.name).as_bytes());
    if let Some((project, epoch)) = prefix {
        push_field(&mut out, project.as_bytes());
        push_field(&mut out, &epoch.to_be_bytes());
    }
    push_ids_and_rev(&mut out, slot);
    out
}

pub(crate) fn push_ids_and_rev(out: &mut Vec<u8>, slot: &Slot) {
    for id in slot.ids {
        match id {
            Field::Id(id) => push_field(out, id.as_bytes()),
            Field::U32(n) => push_field(out, &n.to_be_bytes()),
            Field::Bytes(bytes) => push_field(out, bytes),
        }
    }
    if let Some(rev) = slot.rev {
        push_field(out, &rev.to_be_bytes());
    }
}

pub fn commitment(key: &[u8; 32], nonce: &[u8; 24]) -> [u8; 32] {
    Sha256::new().chain_update(COMMIT_LABEL).chain_update(key).chain_update(nonce).finalize().into()
}

fn checked(slot: &Slot, project: Option<Uuid>) -> Result<(), Refused> {
    let table: &[&str] = if project.is_some() { &PROJECT_KEY_SLOTS } else { &OTHER_KEY_SLOTS };
    let nil_id = slot.ids.iter().any(|id| matches!(id, Field::Id(id) if id.is_nil()));
    if !table.contains(&slot.name) || nil_id || project.is_some_and(|p| p.is_nil()) || slot.rev.is_some_and(|rev| rev == 0 || rev > MAX_REV) {
        return Err(Refused::Slot);
    }
    Ok(())
}

pub fn seal_slot(slot: &Slot, under: Under, plaintext: &[u8]) -> Result<EncryptedPair, Refused> {
    let mut nonce = [0u8; 24];
    getrandom::getrandom(&mut nonce).expect("no CSPRNG available");
    seal_with(slot, under, plaintext, nonce)
}

pub(crate) fn seal_with(slot: &Slot, under: Under, plaintext: &[u8], nonce: [u8; 24]) -> Result<EncryptedPair, Refused> {
    let (key, prefix) = match under {
        Under::Project { project, epoch, key } => (key, Some((project, epoch))),
        Under::Other(key) => (key, None),
    };
    checked(slot, prefix.map(|(project, _)| project))?;
    let mut body = Vec::new();
    if let Some((_, epoch)) = prefix {
        if epoch > MAX_EPOCH {
            return Err(Refused::Epoch);
        }
        body.extend_from_slice(&epoch.to_be_bytes());
    }
    body.extend_from_slice(&commitment(key, &nonce));
    let c = XChaCha20Poly1305::new(key.into())
        .encrypt(&nonce.into(), Payload { msg: plaintext, aad: &aad(slot, prefix) })
        .map_err(|_| Refused::Aead)?;
    body.extend_from_slice(&c);
    Ok(EncryptedPair { ct: format!("{V2_MARKER}{}", STANDARD.encode(body)), iv: format!("{V2_MARKER}{}", STANDARD.encode(nonce)) })
}

/// The reader of SPEC §15.1, steps 1 to 7. `pinned_v2`: the device pinned a format entry at 2 for
/// the project or account the slot belongs to (for `amk-recovery`, its own slot pin).
pub fn open_slot(slot: &Slot, keys: &Keys, pinned_v2: bool, pair: &EncryptedPair) -> Result<Opened, Refused> {
    let (ct, iv) = match (pair.ct.strip_prefix(V2_MARKER), pair.iv.strip_prefix(V2_MARKER)) {
        (Some(ct), Some(iv)) => (ct, iv),
        (None, None) if pinned_v2 || V2_ONLY_SLOTS.contains(&slot.name) => return Err(Refused::Marker),
        (None, None) => return Ok(Opened::V1),
        _ => return Err(Refused::Marker),
    };
    if !PROJECT_KEY_SLOTS.contains(&slot.name) && !OTHER_KEY_SLOTS.contains(&slot.name) {
        return Err(Refused::Marker);
    }
    checked(slot, match keys {
        Keys::Project { project, .. } => Some(*project),
        Keys::Other(_) => None,
    })?;

    let body = STANDARD.decode(ct).map_err(|_| Refused::Base64)?;
    let nonce = STANDARD.decode(iv).map_err(|_| Refused::Base64)?;
    let nonce: [u8; 24] = nonce.try_into().map_err(|_| Refused::Nonce)?;

    let (key, prefix, rest) = match keys {
        Keys::Project { project, pick } => {
            if body.len() < EPOCH_LEN + COMMIT_LEN + TAG_LEN {
                return Err(Refused::Body);
            }
            let (epoch, rest) = body.split_at(EPOCH_LEN);
            let epoch = u32::from_be_bytes(epoch.try_into().expect("four bytes"));
            if epoch > MAX_EPOCH {
                return Err(Refused::Epoch);
            }
            let key = match pick(epoch) {
                Pick::Key(key) => key,
                Pick::Follow => return Ok(Opened::Follow(epoch)),
                Pick::Unreadable => return Err(Refused::Epoch),
            };
            (key, Some((*project, epoch)), rest)
        }
        Keys::Other(key) => {
            if body.len() < COMMIT_LEN + TAG_LEN {
                return Err(Refused::Body);
            }
            (**key, None, body.as_slice())
        }
    };

    let (commit, c) = rest.split_at(COMMIT_LEN);
    if !bool::from(commitment(&key, &nonce).ct_eq(commit)) {
        return Err(Refused::Commit);
    }
    XChaCha20Poly1305::new(&key.into())
        .decrypt(&nonce.into(), Payload { msg: c, aad: &aad(slot, prefix) })
        .map(Opened::V2)
        .map_err(|_| Refused::Aead)
}

/// A key a device is offered to adopt (SPEC §15.3), with the project's `min` (§15.5.1).
#[derive(Debug, PartialEq, Eq)]
pub struct Candidate {
    pub key: [u8; 32],
    pub min: u16,
}

#[derive(Deserialize)]
struct EscrowWrap {
    #[serde(rename = "use")]
    use_: String,
    #[serde(default)]
    project: Option<Uuid>,
    #[serde(default, deserialize_with = "present")]
    account: Option<Value>,
    #[serde(default, deserialize_with = "present")]
    epoch: Option<Value>,
    key: String,
    #[serde(default, deserialize_with = "present")]
    min: Option<Value>,
}

fn present<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Value>, D::Error> {
    Value::deserialize(deserializer).map(Some)
}

fn escrow_slot_ids(project: Uuid, epoch: u32) -> [Field<'static>; 2] {
    [Field::Id(project), Field::U32(epoch)]
}

/// The escrow wrap from the F2a floor, with `"min"` after `key` from the F2b floor (SPEC §15.3).
pub fn escrow_plaintext(project: Uuid, epoch: u32, key: &[u8; 32], min: Option<u16>) -> String {
    let min = min.map(|min| format!(r#","min":{min}"#)).unwrap_or_default();
    format!(r#"{{"use":"escrow","project":"{project}","epoch":{epoch},"key":"{}"{min}}}"#, key_to_fragment(key))
}

pub fn seal_escrow(account_key: &[u8; 32], project: Uuid, epoch: u32, key: &[u8; 32], min: Option<u16>) -> Result<EncryptedPair, Refused> {
    let mut nonce = [0u8; 24];
    getrandom::getrandom(&mut nonce).expect("no CSPRNG available");
    seal_escrow_with(account_key, project, epoch, key, min, nonce)
}

fn seal_escrow_with(account_key: &[u8; 32], project: Uuid, epoch: u32, key: &[u8; 32], min: Option<u16>, nonce: [u8; 24]) -> Result<EncryptedPair, Refused> {
    if epoch > MAX_EPOCH || min == Some(0) {
        return Err(Refused::Slot);
    }
    let ids = escrow_slot_ids(project, epoch);
    seal_with(&Slot { name: "escrow", ids: &ids, rev: None }, Under::Other(account_key), escrow_plaintext(project, epoch, key, min).as_bytes(), nonce)
}

/// A v2 escrow pair for the project and key epoch the reader expects; a v1 wrap is read by
/// [`crate::crypto::open_wrap`].
pub fn open_escrow(account_key: &[u8; 32], project: Uuid, epoch: u32, pair: &EncryptedPair) -> Result<Candidate, Refused> {
    if epoch > MAX_EPOCH {
        return Err(Refused::Slot);
    }
    let ids = escrow_slot_ids(project, epoch);
    match open_slot(&Slot { name: "escrow", ids: &ids, rev: None }, &Keys::Other(account_key), true, pair)? {
        Opened::V2(plaintext) => read_escrow(&plaintext, project, epoch).ok_or(Refused::Plaintext),
        Opened::V1 | Opened::Follow(_) => Err(Refused::Marker),
    }
}

fn read_escrow(plaintext: &[u8], project: Uuid, epoch: u32) -> Option<Candidate> {
    let wrap: EscrowWrap = serde_json::from_slice(plaintext).ok()?;
    let epoch_matches = wrap.epoch.as_ref().and_then(Value::as_u64) == Some(u64::from(epoch));
    if wrap.use_ != "escrow" || wrap.project != Some(project) || wrap.account.is_some() || !epoch_matches {
        return None;
    }
    let min = match wrap.min {
        None => 1,
        Some(min) => u16::try_from(min.as_u64()?).ok().filter(|&min| min >= 1)?,
    };
    Some(Candidate { key: key_from_fragment(&wrap.key).ok()?, min })
}

/// The text after a link's `#`: the key in `b64url`, then from the F2b floor `.` and `min` in
/// plain decimal (SPEC §15.3, §15.5.1).
pub fn link_candidate(fragment: &str) -> Option<Candidate> {
    let (key, min) = match fragment.split_once('.') {
        None => (fragment, 1),
        Some((key, min)) => (key, plain_min(min)?),
    };
    Some(Candidate { key: key_from_fragment(key).ok()?, min })
}

fn plain_min(text: &str) -> Option<u16> {
    let plain = !text.is_empty() && !text.starts_with('0') && text.bytes().all(|b| b.is_ascii_digit());
    plain.then(|| text.parse().ok()).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROJECT: Uuid = Uuid::from_u128(1);
    const ALICE: Uuid = Uuid::from_u128(0xb);
    const NONCE: [u8; 24] = [5; 24];
    const EPOCH_1_KEY: [u8; 32] = [8; 32];
    const ACCOUNT_KEY: [u8; 32] = [7; 32];
    const ALICE_IDS: [Field<'static>; 1] = [Field::Id(ALICE)];
    const EXPENSE: Uuid = Uuid::from_u128(0xa);
    const ACCOUNT_C: Uuid = Uuid::from_u128(0xc);
    const RULE: Uuid = Uuid::from_u128(0x10);
    const HISTORY_ENTRY: Uuid = Uuid::from_u128(0x11);
    const FRIEND_REQUEST: Uuid = Uuid::from_u128(0x12);
    const ROSTER_HASH: [u8; 32] = [0x1f; 32];
    const EXPENSE_IDS: [Field<'static>; 1] = [Field::Id(EXPENSE)];
    const EPOCH_2_KEY: [u8; 32] = [9; 32];

    fn participant() -> Slot<'static> {
        Slot { name: "participant", ids: &ALICE_IDS, rev: Some(1) }
    }

    fn display_name() -> Slot<'static> {
        Slot { name: "display-name", ids: &[], rev: None }
    }

    fn at_epoch_1(epoch: u32) -> Pick {
        match epoch {
            1 => Pick::Key(EPOCH_1_KEY),
            e if e > 1 => Pick::Follow,
            _ => Pick::Unreadable,
        }
    }

    fn project_keys() -> Keys<'static> {
        Keys::Project { project: PROJECT, pick: &at_epoch_1 }
    }

    fn alice_plaintext() -> String {
        shared::pad_json(r#"{"name":"Alice"}"#.to_string())
    }

    fn name_plaintext() -> String {
        shared::pad_json(r#""Alice""#.to_string())
    }

    fn alice_pair() -> EncryptedPair {
        seal_with(&participant(), Under::Project { project: PROJECT, epoch: 1, key: &EPOCH_1_KEY }, alice_plaintext().as_bytes(), NONCE).unwrap()
    }

    fn name_pair() -> EncryptedPair {
        seal_with(&display_name(), Under::Other(&ACCOUNT_KEY), name_plaintext().as_bytes(), NONCE).unwrap()
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn body_of(pair: &EncryptedPair) -> Vec<u8> {
        STANDARD.decode(&pair.ct[V2_MARKER.len()..]).unwrap()
    }

    fn with_body(pair: &EncryptedPair, body: &[u8]) -> EncryptedPair {
        EncryptedPair { ct: format!("{V2_MARKER}{}", STANDARD.encode(body)), iv: pair.iv.clone() }
    }

    #[test]
    fn the_pair_matches_its_known_answer() {
        assert_eq!(
            hex(&aad(&participant(), Some((PROJECT, 1)))),
            "00000016636f756e7465642f76322f7061727469636970616e7400000010000000000000000000000000000000010000000400000001000000100000000000000000000000000000000b000000080000000000000001"
        );
        assert_eq!(STANDARD.encode(commitment(&EPOCH_1_KEY, &NONCE)), "JXpOP0XC8Yl10X+azKurTul+fRnxsLu7N5Pxjt+FtY0=");
        let pair = alice_pair();
        assert_eq!(pair.ct, "v2:AAAAASV6Tj9FwvGJddF/msyrq07pfn0Z8bC7uzeT8Y7fhbWNvtJioknoixwpHGxC6kjN0B3yAB9adzY7eRwFxzkCPPXBTm10eL4yYVPuwWtX1H7xhvezKHqQ1dOLXwLTboizZ3eI3z5H22gbT7ogMXsw2S1kP1BICB0LEDNrz9Lm+J5WWW/PbTNqs0Cq4SknLZGY4bVj2itU7NEEBp7v6lGBDvF+ukZXJ1RbCvupLqCWeJ2Xvc2tAhT8d1TeYp6VfC7j4ZdH1maeTn6OFw5tHpQf5uB1m7ueEzlmDxlRXuO9tyVtdOXPomdnwH4Lfm+km2UtjF6jj25m1yUOaSfMiAMGzGdwm4Q1Ldn/wwYw2EPKkrzbtSa+ubSx2Nowb1q6dO7krF/tbzGR9jPw7Ck6u4y7qlk=");
        assert_eq!(pair.iv, "v2:BQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUF");
        assert_eq!(open_slot(&participant(), &project_keys(), true, &pair), Ok(Opened::V2(alice_plaintext().into_bytes())));

        assert_eq!(hex(&aad(&display_name(), None)), "00000017636f756e7465642f76322f646973706c61792d6e616d65");
        assert_eq!(STANDARD.encode(commitment(&ACCOUNT_KEY, &NONCE)), "TLIF1721Rui5N47w8aizdFdaIFT1oH0ht3NRGJjWYII=");
        let pair = name_pair();
        assert_eq!(pair.ct, "v2:TLIF1721Rui5N47w8aizdFdaIFT1oH0ht3NRGJjWYILT+xmEfhLrD/tehjPHu5joDcV5VcR4HVaGbKaAbqCGR3kz1z00pPbrFazcjmzX76T+FbGxny3JZLw9zapkZ+tsaHph9bHUd3Hf16sW388FrMP7IcFZHJvIQLl++52cD25/Cr/JcHLFw4/V9xxfFyxe8U5M5/DM+W6NjZvIX/G510h9HxXKzeCjqTLRSxwGFKGUWK4A+Bjh5ueXEguJ8g+XzVC3ElE8MoCV2NMScVcwn2iNgKf9IWgcasJdI6wytWYtPnR0X4KnCmJxeFK5l5qW5UDCmA4eUoxooISbVe392irfSHySQVAhzbELlBlMr0nbIcv+DyuUvIH6uEVq/LbCrTqrikY82a6a7XnZRTlAmQ==");
        assert_eq!(pair.iv, "v2:BQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUF");
        assert_eq!(open_slot(&display_name(), &Keys::Other(&ACCOUNT_KEY), true, &pair), Ok(Opened::V2(name_plaintext().into_bytes())));
    }

    type SlotVector = (&'static str, Option<(Uuid, u32)>, Vec<Field<'static>>, Option<u64>, &'static str);

    #[test]
    fn every_aad_matches_its_known_answer() {
        let p1 = Some((PROJECT, 1));
        let vectors: Vec<SlotVector> = vec![
            ("project", p1, vec![], Some(1), "00000012636f756e7465642f76322f70726f6a65637400000010000000000000000000000000000000010000000400000001000000080000000000000001"),
            ("participant", p1, vec![Field::Id(ALICE)], Some(1), "00000016636f756e7465642f76322f7061727469636970616e7400000010000000000000000000000000000000010000000400000001000000100000000000000000000000000000000b000000080000000000000001"),
            ("expense", p1, vec![Field::Id(EXPENSE)], Some(1), "00000012636f756e7465642f76322f657870656e736500000010000000000000000000000000000000010000000400000001000000100000000000000000000000000000000a000000080000000000000001"),
            ("rule", p1, vec![Field::Id(RULE)], Some(1), "0000000f636f756e7465642f76322f72756c65000000100000000000000000000000000000000100000004000000010000001000000000000000000000000000000010000000080000000000000001"),
            ("history", p1, vec![Field::Id(HISTORY_ENTRY)], None, "00000012636f756e7465642f76322f686973746f7279000000100000000000000000000000000000000100000004000000010000001000000000000000000000000000000011"),
            ("claim-label", p1, vec![Field::Id(ALICE), Field::Id(ACCOUNT_C)], Some(1), "00000016636f756e7465642f76322f636c61696d2d6c6162656c00000010000000000000000000000000000000010000000400000001000000100000000000000000000000000000000b000000100000000000000000000000000000000c000000080000000000000001"),
            ("payment-copy", p1, vec![Field::Id(ALICE), Field::Id(ACCOUNT_C)], Some(1), "00000017636f756e7465642f76322f7061796d656e742d636f707900000010000000000000000000000000000000010000000400000001000000100000000000000000000000000000000b000000100000000000000000000000000000000c000000080000000000000001"),
            ("badge-copy", p1, vec![Field::Id(ALICE), Field::Id(ACCOUNT_C)], Some(1), "00000015636f756e7465642f76322f62616467652d636f707900000010000000000000000000000000000000010000000400000001000000100000000000000000000000000000000b000000100000000000000000000000000000000c000000080000000000000001"),
            ("member-key", p1, vec![Field::Id(ACCOUNT_C)], Some(1), "00000015636f756e7465642f76322f6d656d6265722d6b657900000010000000000000000000000000000000010000000400000001000000100000000000000000000000000000000c000000080000000000000001"),
            ("sig", p1, vec![Field::Bytes(b"expense"), Field::Id(EXPENSE)], Some(1), "0000000e636f756e7465642f76322f7369670000001000000000000000000000000000000001000000040000000100000007657870656e7365000000100000000000000000000000000000000a000000080000000000000001"),
            ("roster-sealed", p1, vec![Field::Bytes(&ROSTER_HASH)], None, "00000018636f756e7465642f76322f726f737465722d7365616c656400000010000000000000000000000000000000010000000400000001000000201f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f"),
            ("keyring", Some((PROJECT, 2)), vec![Field::U32(0), Field::Bytes(b""), Field::U32(0)], None, "00000012636f756e7465642f76322f6b657972696e67000000100000000000000000000000000000000100000004000000020000000400000000000000000000000400000000"),
            ("keyring-fill", Some((PROJECT, 4)), vec![Field::U32(2)], None, "00000017636f756e7465642f76322f6b657972696e672d66696c6c000000100000000000000000000000000000000100000004000000040000000400000002"),
            ("escrow", None, vec![Field::Id(PROJECT), Field::U32(2)], None, "00000011636f756e7465642f76322f657363726f7700000010000000000000000000000000000000010000000400000002"),
            ("account-sk", None, vec![Field::Id(ACCOUNT_C)], None, "00000015636f756e7465642f76322f6163636f756e742d736b000000100000000000000000000000000000000c"),
            ("account-kem", None, vec![Field::Id(ACCOUNT_C)], None, "00000016636f756e7465642f76322f6163636f756e742d6b656d000000100000000000000000000000000000000c"),
            ("identity-key", None, vec![Field::Id(ACCOUNT_C)], None, "00000017636f756e7465642f76322f6964656e746974792d6b6579000000100000000000000000000000000000000c"),
            ("display-name", None, vec![], None, "00000017636f756e7465642f76322f646973706c61792d6e616d65"),
            ("preferences", None, vec![], Some(1), "00000016636f756e7465642f76322f707265666572656e636573000000080000000000000001"),
            ("payment-methods", None, vec![], Some(1), "0000001a636f756e7465642f76322f7061796d656e742d6d6574686f6473000000080000000000000001"),
            ("friend-label", None, vec![Field::Id(FRIEND_REQUEST)], None, "00000017636f756e7465642f76322f667269656e642d6c6162656c0000001000000000000000000000000000000012"),
            ("friend-pins", None, vec![], Some(1), "00000016636f756e7465642f76322f667269656e642d70696e73000000080000000000000001"),
            ("invite-copy", None, vec![Field::Id(PROJECT), Field::Id(ACCOUNT_C)], None, "00000016636f756e7465642f76322f696e766974652d636f70790000001000000000000000000000000000000001000000100000000000000000000000000000000c"),
            ("recovery-record", None, vec![], Some(1), "0000001a636f756e7465642f76322f7265636f766572792d7265636f7264000000080000000000000001"),
            ("device-list", None, vec![], Some(1), "00000016636f756e7465642f76322f6465766963652d6c697374000000080000000000000001"),
            ("amk", None, vec![Field::Id(ACCOUNT_C), Field::U32(1)], None, "0000000e636f756e7465642f76322f616d6b000000100000000000000000000000000000000c0000000400000001"),
            ("amk-recovery", None, vec![Field::Id(ACCOUNT_C)], None, "00000017636f756e7465642f76322f616d6b2d7265636f76657279000000100000000000000000000000000000000c"),
        ];
        let mut names: Vec<&str> = vectors.iter().map(|v| v.0).collect();
        let mut table: Vec<&str> = PROJECT_KEY_SLOTS.iter().chain(&OTHER_KEY_SLOTS).copied().collect();
        names.sort_unstable();
        table.sort_unstable();
        assert_eq!(names, table);
        for (name, prefix, ids, rev, expected) in vectors {
            assert_eq!(prefix.is_some(), PROJECT_KEY_SLOTS.contains(&name), "{name}");
            assert_eq!(hex(&aad(&Slot { name, ids: &ids, rev }, prefix)), expected, "{name}");
        }
    }

    fn expense() -> Slot<'static> {
        Slot { name: "expense", ids: &EXPENSE_IDS, rev: Some(1) }
    }

    fn expense_plaintext() -> String {
        shared::pad_json(EXPENSE_PLAINTEXT.to_string())
    }

    fn expense_sealed_under(aad: &[u8]) -> EncryptedPair {
        let mut body = 1u32.to_be_bytes().to_vec();
        body.extend_from_slice(&commitment(&EPOCH_1_KEY, &NONCE));
        let c = XChaCha20Poly1305::new(&EPOCH_1_KEY.into()).encrypt(&NONCE.into(), Payload { msg: expense_plaintext().as_bytes(), aad }).unwrap();
        body.extend_from_slice(&c);
        EncryptedPair { ct: format!("{V2_MARKER}{}", STANDARD.encode(body)), iv: format!("{V2_MARKER}{}", STANDARD.encode(NONCE)) }
    }

    #[test]
    fn the_expense_is_refused_under_each_changed_aad_field() {
        let pair = seal_with(&expense(), Under::Project { project: PROJECT, epoch: 1, key: &EPOCH_1_KEY }, expense_plaintext().as_bytes(), NONCE).unwrap();
        assert_eq!(pair.ct, "v2:AAAAASV6Tj9FwvGJddF/msyrq07pfn0Z8bC7uzeT8Y7fhbWNvtJhrEro0AQxJiJK5EKaw0nwGg5IYiY3e1ldl3xMb7C1Fz0xeqQwJAu+hCUEkXz9hKfycT/ChtGRJFnRPsH3ZW2Kzy5Xy3gLX6otIWsgySB0L0BYBQ0bACNm38L26I5GSX/ffSMosUyooGRoeN/M469yyD5EsawIBNqqqAXOXKJ8oD0MJQQSTvmzLLCGaI2Hrd29DwTsZ0TTco6FbCPz8YdX23aOXm6eBx59DoQPpOJ5mfrTXGwoWxtLT/Gop3gQKenN7CYqhXwRfAvt1Sto3lyvjSong2AMcyXemBEQwXZilpQtL9X9glNkkAyYkKbZpTauqaShyMo9f0qqZOP0vIcpDz8YVU0G2/CSV9RJDwu7vUKP34vCxsXUoL8uG/aXjR0y/HtSfMvwjb4xaJtzX9zOAYdjEYEniwfLVtFfPjP38UdkKx4wS8rjTBeBZJzg/OtWCAeLreiYVis/JAu4eDqncTSCfY4urgbIMdRvWg0+GXS+Mg1uDvaRJhMRfL3z2Ooy2sz2DEYHAmjrgs0sAzxVuhBsLtd6mZxIIV/i84heEQ9sISdkZALsIUNWeVVFd0S48hNjCDdVw7hv1+ypYnH3GaH/44hJHSiVsLA387noQ89Oh6r0vmj+5wlHJIfkjNq274qoq9lrzyU6F5I6rTR78U+oXw4AGKdNIt0ue9ued9QLV4tie6HeEnI5SKH7");
        assert_eq!(pair, expense_sealed_under(&aad(&expense(), Some((PROJECT, 1)))));
        let open = |pair: &EncryptedPair| open_slot(&expense(), &project_keys(), true, pair);
        assert_eq!(open(&pair), Ok(Opened::V2(expense_plaintext().into_bytes())));

        let changed = [
            aad(&Slot { name: "participant", ..expense() }, Some((PROJECT, 1))),
            aad(&Slot { ids: &ALICE_IDS, ..expense() }, Some((PROJECT, 1))),
            aad(&expense(), Some((Uuid::from_u128(2), 1))),
            aad(&expense(), Some((PROJECT, 2))),
            aad(&Slot { rev: Some(2), ..expense() }, Some((PROJECT, 1))),
        ];
        for aad in changed {
            assert_eq!(open(&expense_sealed_under(&aad)), Err(Refused::Aead), "{}", hex(&aad));
        }
    }

    fn escrow_at(epoch: u32) -> [Field<'static>; 2] {
        escrow_slot_ids(PROJECT, epoch)
    }

    fn escrow_sealed(epoch: u32, plaintext: &str) -> EncryptedPair {
        seal_with(&Slot { name: "escrow", ids: &escrow_at(epoch), rev: None }, Under::Other(&ACCOUNT_KEY), plaintext.as_bytes(), NONCE).unwrap()
    }

    const ESCROW_PLAINTEXT: &str = r#"{"use":"escrow","project":"00000000-0000-0000-0000-000000000001","epoch":2,"key":"CQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQk","min":2}"#;

    #[test]
    fn the_escrow_wrap_matches_its_known_answer() {
        assert_eq!(escrow_plaintext(PROJECT, 2, &EPOCH_2_KEY, Some(2)), ESCROW_PLAINTEXT);
        assert_eq!(hex(&aad(&Slot { name: "escrow", ids: &escrow_at(2), rev: None }, None)), "00000011636f756e7465642f76322f657363726f7700000010000000000000000000000000000000010000000400000002");
        let pair = seal_escrow_with(&ACCOUNT_KEY, PROJECT, 2, &EPOCH_2_KEY, Some(2), NONCE).unwrap();
        assert_eq!(pair.ct, "v2:TLIF1721Rui5N47w8aizdFdaIFT1oH0ht3NRGJjWYIKKmACeeFXzDb4NxWGI7JrkD5UrGo49XgKEdqSQfrCWV2kjxzAktOb7GLzMnnza/7TuBbyhjz3ZdKwt3bp0d/puZHgkpf6XP3PFxacUlIpcrtn5QrASdvi5C9Mditb2bB80YNy4OximssS/lG0UfU8vuiQvlrummh/G5/i5FPO11QU0URfQ373Ylr7V62MogpRhDXpY6FsI");
        assert_eq!(pair.iv, "v2:BQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUF");
        assert_eq!(open_escrow(&ACCOUNT_KEY, PROJECT, 2, &pair), Ok(Candidate { key: EPOCH_2_KEY, min: 2 }));

        let unpinned = seal_escrow(&ACCOUNT_KEY, PROJECT, 2, &EPOCH_2_KEY, None).unwrap();
        assert_eq!(open_escrow(&ACCOUNT_KEY, PROJECT, 2, &unpinned), Ok(Candidate { key: EPOCH_2_KEY, min: 1 }));
        assert_eq!(seal_escrow(&ACCOUNT_KEY, PROJECT, 2, &EPOCH_2_KEY, Some(0)), Err(Refused::Slot));
    }

    #[test]
    fn escrow_wraps_refused() {
        let key = "CQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQk";
        let refused_at_2 = [
            format!(r#"{{"use":"escrow","project":"00000000-0000-0000-0000-000000000001","epoch":-1,"key":"{key}","min":2}}"#),
            format!(r#"{{"use":"escrow","project":"00000000-0000-0000-0000-000000000001","account":"00000000-0000-0000-0000-00000000000c","epoch":2,"key":"{key}","min":2}}"#),
            format!(r#"{{"use":"escrow","project":"00000000-0000-0000-0000-000000000001","account":null,"epoch":2,"key":"{key}","min":2}}"#),
            format!(r#"{{"use":"escrow","project":"00000000-0000-0000-0000-000000000001","key":"{key}","min":2}}"#),
            format!(r#"{{"use":"escrow","project":"00000000-0000-0000-0000-000000000001","epoch":2,"key":"{key}","min":0}}"#),
            format!(r#"{{"use":"escrow","project":"00000000-0000-0000-0000-000000000001","epoch":2,"key":"{key}","min":null}}"#),
        ];
        for plaintext in refused_at_2 {
            assert_eq!(open_escrow(&ACCOUNT_KEY, PROJECT, 2, &escrow_sealed(2, &plaintext)), Err(Refused::Plaintext), "{plaintext}");
        }

        let pair = seal_escrow_with(&ACCOUNT_KEY, PROJECT, 2, &EPOCH_2_KEY, Some(2), NONCE).unwrap();
        assert_eq!(open_escrow(&ACCOUNT_KEY, PROJECT, 1, &pair), Err(Refused::Aead));
        assert_eq!(open_escrow(&ACCOUNT_KEY, PROJECT, 1, &escrow_sealed(1, ESCROW_PLAINTEXT)), Err(Refused::Plaintext));
    }

    #[test]
    fn a_link_takes_min_in_plain_decimal_only() {
        let fragment = key_to_fragment(&EPOCH_2_KEY);
        assert_eq!(fragment, "CQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQk");
        assert_eq!(link_candidate(&fragment), Some(Candidate { key: EPOCH_2_KEY, min: 1 }));
        assert_eq!(link_candidate(&format!("{fragment}.2")), Some(Candidate { key: EPOCH_2_KEY, min: 2 }));
        for suffix in [".02", ".0", ".", ".+2", ".2.", ".65536"] {
            assert_eq!(link_candidate(&format!("{fragment}{suffix}")), None, "{suffix}");
        }
    }

    const EXPENSE_PLAINTEXT: &str = r#"{"money":{"amount":1250,"expenseType":"expense","payers":[{"pid":"00000000-0000-0000-0000-00000000000b","amount":1250}],"debtors":[{"pid":"00000000-0000-0000-0000-00000000000b","amount":1250}]},"name":"Dinner","date":"2026-12-08","author":"00000000-0000-0000-0000-00000000000b","at":1796688000}"#;

    #[test]
    fn a_v2_ct_is_51_characters_longer_than_v1_under_a_project_key_and_47_otherwise() {
        let v1 = |plaintext: &str| STANDARD.encode(vec![0u8; plaintext.len() + TAG_LEN]).len();
        assert_eq!(alice_pair().ct.len() - v1(&alice_plaintext()), 51);
        assert_eq!(name_pair().ct.len() - v1(&name_plaintext()), 47);
    }

    #[test]
    fn a_v1_reader_refuses_the_pair_at_the_base64_decode() {
        for (key, pair) in [(EPOCH_1_KEY, alice_pair()), (ACCOUNT_KEY, name_pair())] {
            let refused = crate::crypto::decrypt_bytes(&key, &pair).unwrap_err();
            assert!(refused.starts_with("ct base64"), "{refused}");
        }
    }

    #[test]
    fn pairs_refused_each_at_its_step() {
        let alice = alice_pair();
        let name = name_pair();
        let open_alice = |pair: &EncryptedPair| open_slot(&participant(), &project_keys(), false, pair);
        let open_name = |pair: &EncryptedPair| open_slot(&display_name(), &Keys::Other(&ACCOUNT_KEY), false, pair);

        let ct_only = EncryptedPair { ct: alice.ct.clone(), iv: alice.iv[V2_MARKER.len()..].to_string() };
        assert_eq!(open_alice(&ct_only), Err(Refused::Marker));
        let iv_only = EncryptedPair { ct: alice.ct[V2_MARKER.len()..].to_string(), iv: alice.iv.clone() };
        assert_eq!(open_alice(&iv_only), Err(Refused::Marker));

        assert!(alice.ct.ends_with('=') && !alice.ct.ends_with("=="));
        let unpadded = EncryptedPair { ct: alice.ct.trim_end_matches('=').to_string(), iv: alice.iv.clone() };
        assert_eq!(open_alice(&unpadded), Err(Refused::Base64));
        let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut ct = alice.ct.clone().into_bytes();
        let last = ct.len() - 2;
        let index = alphabet.iter().position(|&c| c == ct[last]).unwrap();
        assert_eq!(index & 0b11, 0);
        ct[last] = alphabet[index | 1];
        let unused_bits = EncryptedPair { ct: String::from_utf8(ct).unwrap(), iv: alice.iv.clone() };
        assert_eq!(open_alice(&unused_bits), Err(Refused::Base64));

        let short_nonce = EncryptedPair { ct: alice.ct.clone(), iv: format!("{V2_MARKER}{}", STANDARD.encode([5u8; 23])) };
        assert_eq!(open_alice(&short_nonce), Err(Refused::Nonce));

        assert_eq!(open_alice(&with_body(&alice, &body_of(&alice)[..51])), Err(Refused::Body));
        assert_eq!(open_name(&with_body(&name, &body_of(&name)[..47])), Err(Refused::Body));

        let mut body = body_of(&alice);
        body[0] |= 0x80;
        assert_eq!(open_alice(&with_body(&alice, &body)), Err(Refused::Epoch));

        let mut body = body_of(&alice);
        body[EPOCH_LEN] ^= 1;
        assert_eq!(open_alice(&with_body(&alice, &body)), Err(Refused::Commit));
        let mut body = body_of(&alice);
        *body.last_mut().unwrap() ^= 1;
        assert_eq!(open_alice(&with_body(&alice, &body)), Err(Refused::Aead));

        let v1 = crate::crypto::encrypt_bytes(&EPOCH_1_KEY, alice_plaintext().as_bytes()).unwrap();
        let signed = [Field::Bytes(b"participant"), Field::Id(ALICE)];
        let sig = Slot { name: "sig", ids: &signed, rev: Some(1) };
        assert_eq!(open_slot(&sig, &project_keys(), false, &v1), Err(Refused::Marker));
        assert_eq!(open_slot(&participant(), &project_keys(), true, &v1), Err(Refused::Marker));
        assert_eq!(open_alice(&v1), Ok(Opened::V1));
    }

    #[test]
    fn an_epoch_above_the_devices_is_a_key_to_follow() {
        let pair = seal_with(&participant(), Under::Project { project: PROJECT, epoch: 2, key: &[9; 32] }, b"{}", NONCE).unwrap();
        assert_eq!(open_slot(&participant(), &project_keys(), false, &pair), Ok(Opened::Follow(2)));
        let pair = seal_with(&participant(), Under::Project { project: PROJECT, epoch: 0, key: &[7; 32] }, b"{}", NONCE).unwrap();
        assert_eq!(open_slot(&participant(), &project_keys(), false, &pair), Err(Refused::Epoch));
    }

    #[test]
    fn a_pair_opens_only_in_its_own_slot_and_project() {
        let pair = seal_slot(&participant(), Under::Project { project: PROJECT, epoch: 1, key: &EPOCH_1_KEY }, b"{}").unwrap();
        assert_eq!(open_slot(&participant(), &project_keys(), false, &pair), Ok(Opened::V2(b"{}".to_vec())));
        let elsewhere = Keys::Project { project: Uuid::from_u128(2), pick: &at_epoch_1 };
        assert_eq!(open_slot(&participant(), &elsewhere, false, &pair), Err(Refused::Aead));
        let expense = Slot { name: "expense", ids: &ALICE_IDS, rev: Some(1) };
        assert_eq!(open_slot(&expense, &project_keys(), false, &pair), Err(Refused::Aead));
        let rev_2 = Slot { rev: Some(2), ..participant() };
        assert_eq!(open_slot(&rev_2, &project_keys(), false, &pair), Err(Refused::Aead));
    }

    #[test]
    fn a_slot_the_table_does_not_allow_is_neither_sealed_nor_opened() {
        let under = Under::Project { project: PROJECT, epoch: 1, key: &EPOCH_1_KEY };
        assert_eq!(seal_slot(&display_name(), under, b"{}"), Err(Refused::Slot));
        assert_eq!(seal_slot(&participant(), Under::Other(&ACCOUNT_KEY), b"{}"), Err(Refused::Slot));
        let nil = [Field::Id(Uuid::nil())];
        assert_eq!(seal_slot(&Slot { name: "participant", ids: &nil, rev: Some(1) }, under, b"{}"), Err(Refused::Slot));
        assert_eq!(seal_slot(&Slot { rev: Some(1 << 63), ..participant() }, under, b"{}"), Err(Refused::Slot));
        assert_eq!(seal_slot(&Slot { rev: Some(0), ..participant() }, under, b"{}"), Err(Refused::Slot));
        assert_eq!(open_slot(&Slot { rev: Some(0), ..participant() }, &project_keys(), false, &alice_pair()), Err(Refused::Slot));
        assert_eq!(seal_slot(&participant(), Under::Project { project: PROJECT, epoch: 1 << 31, key: &EPOCH_1_KEY }, b"{}"), Err(Refused::Epoch));

        let reserved = Slot { name: "amk-opaque", ids: &[], rev: None };
        assert_eq!(open_slot(&reserved, &Keys::Other(&ACCOUNT_KEY), false, &name_pair()), Err(Refused::Marker));
    }
}
