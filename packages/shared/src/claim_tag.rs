//! The claim tag of backlog 25.18 (docs/plans/participant-tag.md §2.1, §2.5; SPEC 15.2.1): an
//! opaque per-project value the device derives for a participant under the secret sealed in the
//! project payload, and the hash that pins that secret.

use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};
use uuid::Uuid;

pub const SECRET_LENGTH: usize = 32;

const TAG_LABEL: &[u8] = b"counted/claim-tag";
const SECRET_LABEL: &[u8] = b"counted/claim-tag-secret";

fn field(x: &[u8]) -> Vec<u8> {
    let length = u32::try_from(x.len()).expect("a field fits in u32");
    [&length.to_be_bytes()[..], x].concat()
}

/// `HMAC-SHA256(secret, field("counted/claim-tag") || field(project id) || field(u32_be(row)))`,
/// `row` being the participant's server row id (D1 (a)).
pub fn claim_tag(secret: &[u8; SECRET_LENGTH], project_id: Uuid, row: u32) -> [u8; 32] {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret).expect("HMAC takes a key of any length");
    mac.update(&[field(TAG_LABEL), field(project_id.as_bytes()), field(&row.to_be_bytes())].concat());
    mac.finalize().into_bytes().into()
}

/// `SHA-256(field("counted/claim-tag-secret") || field(secret))`.
pub fn claim_secret_hash(secret: &[u8; SECRET_LENGTH]) -> [u8; 32] {
    Sha256::digest([field(SECRET_LABEL), field(secret)].concat()).into()
}

pub fn new_secret() -> [u8; SECRET_LENGTH] {
    let mut secret = [0u8; SECRET_LENGTH];
    getrandom::getrandom(&mut secret).expect("no CSPRNG available");
    secret
}

/// A claim tag or a secret hash on the wire: canonical `b64` of exactly 32 bytes (SPEC 15.2.1), any
/// other string refused at deserialisation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Bytes32(pub [u8; 32]);

impl serde::Serialize for Bytes32 {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use base64::Engine as _;
        serializer.serialize_str(&base64::engine::general_purpose::STANDARD.encode(self.0))
    }
}

impl<'de> serde::Deserialize<'de> for Bytes32 {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use base64::Engine as _;
        let text = String::deserialize(deserializer)?;
        let bytes = base64::engine::general_purpose::STANDARD.decode(&text).map_err(serde::de::Error::custom)?;
        let bytes: [u8; 32] = bytes.try_into().map_err(|_| serde::de::Error::custom("not 32 bytes"))?;
        if base64::engine::general_purpose::STANDARD.encode(bytes) != text {
            return Err(serde::de::Error::custom("not canonical b64"));
        }
        Ok(Bytes32(bytes))
    }
}

impl Bytes32 {
    pub fn from_column(bytes: Option<Vec<u8>>) -> Option<Self> {
        bytes.and_then(|b| b.try_into().ok()).map(Bytes32)
    }
}

/// Who wrote a claim tag (docs/plans/participant-tag.md §2.6, backlog 25.29, 25.39), set by the
/// server from the session: `own`, the account itself; `converted`, a member converting a legacy
/// claim; `restaged`, an admin's removal commit.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ClaimTagBy {
    Own,
    Converted,
    Restaged,
}

impl ClaimTagBy {
    pub fn as_str(self) -> &'static str {
        match self {
            ClaimTagBy::Own => "own",
            ClaimTagBy::Converted => "converted",
            ClaimTagBy::Restaged => "restaged",
        }
    }

    pub fn from_column(state: Option<&str>) -> Option<Self> {
        match state? {
            "own" => Some(ClaimTagBy::Own),
            "converted" => Some(ClaimTagBy::Converted),
            "restaged" => Some(ClaimTagBy::Restaged),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROJECT: Uuid = Uuid::from_u128(1);
    const SECRET: [u8; 32] = [0x1c; 32];

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    /// SPEC 16, "Claim tag", cross-checked with Node.js `crypto` (createHmac, createHash).
    #[test]
    fn the_claim_tag_and_the_secret_hash_match_their_known_answers() {
        assert_eq!(hex(&claim_tag(&SECRET, PROJECT, 1)), "45f058ffce751264e918e029f2e8f4c0abd466f5e75b9fffd727ff1f1b0df997");
        assert_eq!(hex(&claim_tag(&SECRET, PROJECT, 2)), "39deb1446722bd4c701c05433eb3e22229d6f1e44e3304c67be22af7ed0431e4");
        assert_eq!(hex(&claim_secret_hash(&SECRET)), "b75451dc7d0e2ca7722b4687e11e49fac8f6516c1216f3ef91f56e0d07cbe80f");
    }

    #[test]
    fn the_tag_moves_with_the_project_the_participant_and_the_secret() {
        let tag = claim_tag(&SECRET, PROJECT, 1);
        assert_ne!(claim_tag(&SECRET, Uuid::from_u128(2), 1), tag);
        assert_ne!(claim_tag(&SECRET, PROJECT, 2), tag);
        assert_ne!(claim_tag(&[0x1d; 32], PROJECT, 1), tag);
        assert_ne!(claim_secret_hash(&[0x1d; 32]), claim_secret_hash(&SECRET));
    }

    #[test]
    fn a_wire_tag_is_canonical_b64_of_32_bytes() {
        let tag = Bytes32([0xfb; 32]);
        let json = serde_json::to_string(&tag).unwrap();
        assert_eq!(json, "\"+/v7+/v7+/v7+/v7+/v7+/v7+/v7+/v7+/v7+/v7+/s=\"");
        assert_eq!(serde_json::from_str::<Bytes32>(&json).unwrap(), tag);
        for refused in ["\"+/v7+/v7+/v7+/v7+/v7+/v7+/v7+/v7+/v7+/v7+/s\"", "\"-_v7-_v7-_v7-_v7-_v7-_v7-_v7-_v7-_v7-_v7-_s=\"", "\"+/v7+/v7+/v7+/v7+/v7+/v7+/v7+/v7+/v7+/v7+/t=\"", "\"AAAA\"", "[1,2]"] {
            assert!(serde_json::from_str::<Bytes32>(refused).is_err(), "{refused}");
        }
    }

    #[test]
    fn every_secret_is_drawn_afresh() {
        assert_ne!(new_secret(), new_secret());
    }
}
