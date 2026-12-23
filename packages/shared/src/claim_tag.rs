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
/// claim; `restaged`, an admin's key-change commit.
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

/// The tag of participant row `row`; none for a row id that is not a positive `SERIAL`.
pub fn tag_of(secret: &[u8; SECRET_LENGTH], project_id: Uuid, row: i32) -> Option<Bytes32> {
    let row = u32::try_from(row).ok().filter(|r| *r > 0)?;
    Some(Bytes32(claim_tag(secret, project_id, row)))
}

/// The accounts a removal of participant `row` takes out (participant-tag.md §2.6, R2.F2): until
/// S6, every one whose own tag is `tag` or whose `user_id` is `row`, both written only by the
/// account itself; never one holding a tag another account wrote.
pub fn removed_accounts(members: &[crate::RotationMember], row: i32, tag: Option<Bytes32>) -> Vec<Uuid> {
    let own = |m: &crate::RotationMember| tag.is_some() && m.claim_tag == tag && m.claim_tag_by == Some(ClaimTagBy::Own);
    members.iter().filter(|m| own(m) || m.user_id == Some(row)).map(|m| m.account_id).collect()
}

/// A key change's staging of the claim tags (§2.2): for each member who stays and holds an own or
/// restaged tag that maps to a participant under `old`, the tag read and that participant's under
/// `new`. A converted tag (review of S4, F7), one that maps to no participant and a leaver's are
/// not staged; the commit clears every tagged row it was not staged for, and stores the rotater's
/// own entry as its own write.
pub fn restaged(
    old: &[u8; SECRET_LENGTH],
    new: &[u8; SECRET_LENGTH],
    project_id: Uuid,
    rows: &[i32],
    members: &[crate::RotationMember],
    leaving: &[Uuid],
) -> Vec<crate::RestagedClaimTag> {
    members
        .iter()
        .filter(|m| !leaving.contains(&m.account_id) && matches!(m.claim_tag_by, Some(ClaimTagBy::Own | ClaimTagBy::Restaged)))
        .filter_map(|m| {
            let read = m.claim_tag?;
            let row = rows.iter().copied().find(|r| tag_of(old, project_id, *r) == Some(read))?;
            Some(crate::RestagedClaimTag { account_id: m.account_id, read, staged: tag_of(new, project_id, row)? })
        })
        .collect()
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

    fn member(account: u128, user_id: Option<i32>, claim: Option<(Bytes32, ClaimTagBy)>) -> crate::RotationMember {
        crate::RotationMember {
            account_id: Uuid::from_u128(account),
            user_id,
            public_key: None,
            kem_public_key: None,
            member_key: None,
            claim_tag: claim.map(|c| c.0),
            claim_tag_by: claim.map(|c| c.1),
        }
    }

    fn t(secret: &[u8; 32], row: i32) -> Bytes32 {
        tag_of(secret, PROJECT, row).unwrap()
    }

    /// R2.F2: a member-written tag on C's row naming H's participant does not make "remove H" remove
    /// C; only an own tag resolves, else, until S6, the `user_id` the account wrote itself.
    #[test]
    fn a_removal_resolves_its_account_only_through_an_own_tag() {
        let (c, h) = (10, 11);
        let (u_c, u_h) = (3, 4);
        let named = Some(t(&SECRET, u_h));
        let converted_on_c = member(c, Some(u_c), Some((t(&SECRET, u_h), ClaimTagBy::Converted)));
        let restaged_on_c = member(c, Some(u_c), Some((t(&SECRET, u_h), ClaimTagBy::Restaged)));
        let legacy_h = member(h, Some(u_h), None);
        let own_h = member(h, Some(u_h), Some((t(&SECRET, u_h), ClaimTagBy::Own)));
        let tag_only_h = member(h, None, Some((t(&SECRET, u_h), ClaimTagBy::Own)));

        assert_eq!(removed_accounts(&[converted_on_c.clone(), legacy_h.clone()], u_h, named), vec![Uuid::from_u128(h)]);
        assert_eq!(removed_accounts(&[restaged_on_c.clone(), legacy_h], u_h, named), vec![Uuid::from_u128(h)]);
        assert_eq!(removed_accounts(std::slice::from_ref(&converted_on_c), u_h, named), Vec::<Uuid>::new(), "a tag another account wrote resolves nobody");
        assert_eq!(removed_accounts(&[restaged_on_c], u_h, named), Vec::<Uuid>::new());
        assert_eq!(removed_accounts(&[converted_on_c.clone(), own_h], u_h, named), vec![Uuid::from_u128(h)]);
        assert_eq!(removed_accounts(&[converted_on_c, tag_only_h], u_h, named), vec![Uuid::from_u128(h)]);
        assert_eq!(removed_accounts(&[member(h, Some(u_h), None)], u_h, None), vec![Uuid::from_u128(h)], "no usable secret: by user_id");
    }

    /// Until S6 a removal takes out every account that claims the participant by its own tag or by
    /// the `user_id` it wrote: Y, whose tag a `userId`-only write cleared, and Y2, whose own tag
    /// names H over another `user_id`, both leave.
    #[test]
    fn a_removal_takes_out_every_account_claiming_the_participant_by_own_tag_or_user_id() {
        let (u_h, u_p2) = (4, 5);
        let y = member(20, Some(u_h), None);
        let y2 = member(21, Some(u_p2), Some((t(&SECRET, u_h), ClaimTagBy::Own)));
        let mut leaving = removed_accounts(&[y2.clone(), y.clone()], u_h, Some(t(&SECRET, u_h)));
        leaving.sort();
        assert_eq!(leaving, vec![y.account_id, y2.account_id]);
    }

    /// §2.2: each member who stays and holds an own or restaged tag that maps to a participant
    /// under the old secret is staged that participant's tag under the new one; a converted tag
    /// (review of S4, F7), a tag that maps to none and a leaver are not, and the commit clears them.
    #[test]
    fn a_removal_stages_the_new_tag_of_every_mappable_claim_it_may_restage() {
        let new = [0x2e; 32];
        let members = [
            member(1, Some(1), Some((t(&SECRET, 1), ClaimTagBy::Own))),
            member(2, Some(2), Some((t(&SECRET, 2), ClaimTagBy::Restaged))),
            member(3, Some(3), Some((t(&SECRET, 3), ClaimTagBy::Converted))),
            member(4, Some(4), Some((Bytes32([9; 32]), ClaimTagBy::Own))),
            member(5, Some(5), Some((t(&SECRET, 5), ClaimTagBy::Own))),
            member(6, Some(6), None),
        ];
        let rows = [1, 2, 3, 4, 5];
        let staged = restaged(&SECRET, &new, PROJECT, &rows, &members, &[Uuid::from_u128(5)]);
        let expected = |account: u128, row: i32| crate::RestagedClaimTag { account_id: Uuid::from_u128(account), read: t(&SECRET, row), staged: t(&new, row) };
        assert_eq!(staged, vec![expected(1, 1), expected(2, 2)]);
    }

    #[test]
    fn every_secret_is_drawn_afresh() {
        assert_ne!(new_secret(), new_secret());
    }
}
