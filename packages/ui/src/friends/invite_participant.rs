//! The participant an invitation preselects (SPEC 15.2, 15.2.1, backlog 0.186 (g), 25.64): its
//! entity id E, sealed in the box for the invitee and, for the sender's own devices, in the
//! `invite-copy` slot under the sender's master key, bound to the project and the invitee
//! (backlog 25.69 (b)). A new invitation carries no clear claim tag.

use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use shared::claim_tag::Bytes32;
use shared::{EncryptedPair, SentInvitation, User, V2_MARKER};
use uuid::Uuid;

use crate::entity_ids::bound_eid;
use crate::v2_pair::{open_slot, seal_with, Field, Keys, Opened, Slot, Under};

const SLOT: &str = "invite-copy";
const NONCE_LENGTH: usize = 24;

#[derive(Serialize, Deserialize)]
struct Copy {
    participant: String,
}

fn copy_ids(project: Uuid, to: Uuid) -> [Field<'static>; 2] {
    [Field::Id(project), Field::Id(to)]
}

/// The copy as the column stores it: the nonce, then the v2 body (commitment and ciphertext).
pub fn seal_copy(master: &[u8; 32], project: Uuid, to: Uuid, participant: Uuid) -> Option<Vec<u8>> {
    let mut nonce = [0u8; NONCE_LENGTH];
    getrandom::getrandom(&mut nonce).ok()?;
    seal_copy_with(master, project, to, participant, nonce)
}

fn seal_copy_with(master: &[u8; 32], project: Uuid, to: Uuid, participant: Uuid, nonce: [u8; NONCE_LENGTH]) -> Option<Vec<u8>> {
    let plaintext = serde_json::to_vec(&Copy { participant: participant.hyphenated().to_string() }).ok()?;
    let ids = copy_ids(project, to);
    let pair = seal_with(&Slot { name: SLOT, ids: &ids, rev: None }, Under::Other(master), &plaintext, nonce).ok()?;
    let nonce = STANDARD.decode(pair.iv.strip_prefix(V2_MARKER)?).ok()?;
    let body = STANDARD.decode(pair.ct.strip_prefix(V2_MARKER)?).ok()?;
    Some([nonce, body].concat())
}

/// E, only from a copy sealed under this master key for this project and invitee.
pub fn open_copy(master: &[u8; 32], project: Uuid, to: Uuid, stored: &[u8]) -> Option<Uuid> {
    if stored.len() < NONCE_LENGTH {
        return None;
    }
    let (nonce, body) = stored.split_at(NONCE_LENGTH);
    let pair = EncryptedPair { ct: format!("{V2_MARKER}{}", STANDARD.encode(body)), iv: format!("{V2_MARKER}{}", STANDARD.encode(nonce)) };
    let ids = copy_ids(project, to);
    let Ok(Opened::V2(plaintext)) = open_slot(&Slot { name: SLOT, ids: &ids, rev: None }, &Keys::Other(master), true, &pair) else {
        return None;
    };
    let copy: Copy = serde_json::from_slice(&plaintext).ok()?;
    shared::entity::entity_id(&copy.participant)
}

/// The served row bound to E, never a row id beside it (SPEC 15.9.2 R6): none when no row is.
fn bound_row(key: &[u8; 32], users: &[User], participant: Uuid) -> Option<i32> {
    users.iter().find(|u| bound_eid(key, u) == Some(participant)).map(|u| u.id)
}

/// What an accepted invitation tells the picker.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Preselection {
    /// E, from the box.
    pub participant: Option<Uuid>,
    /// The server's word, from a sender before 25.64, until S6 drops it.
    pub user_id: Option<i32>,
    /// The clear tag of a sender before 25.64.
    pub claim_tag: Option<Bytes32>,
}

/// The participant the invitee's picker preselects: E's row when the box names E, else the row the
/// clear fields of an older sender name, else none.
pub fn invited_row(pre: &Preselection, key: &[u8; 32], users: &[User], tag_of: impl Fn(i32) -> Option<Bytes32>) -> Option<i32> {
    if let Some(participant) = pre.participant {
        return bound_row(key, users, participant);
    }
    pre.user_id.or_else(|| {
        let tag = pre.claim_tag?;
        users.iter().map(|u| u.id).find(|row| tag_of(*row) == Some(tag))
    })
}

/// The participant one of this account's pending invitations marks "Invited": E's row when the copy
/// opens, else the row the server names beside it.
pub fn sent_row(sent: &SentInvitation, master: Option<&[u8; 32]>, project: Uuid, key: &[u8; 32], users: &[User]) -> Option<i32> {
    let opened = match (master, sent.sender_copy.as_deref()) {
        (Some(master), Some(copy)) => open_copy(master, project, sent.to_account_id, copy),
        _ => None,
    };
    match opened {
        Some(participant) => bound_row(key, users, participant),
        None => Some(sent.user_id),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_fixtures::{make_user, TEST_KEY};
    use crate::entity_ids::new_participant;

    const MASTER: [u8; 32] = [7; 32];
    const PROJECT: Uuid = Uuid::from_u128(1);
    const INVITEE: Uuid = Uuid::from_u128(0xc);
    const PARTICIPANT: Uuid = Uuid::from_u128(0xb);
    const NONCE: [u8; 24] = [5; 24];

    fn bound(row: i32, name: &str) -> (User, Uuid) {
        let created = new_participant(&TEST_KEY, PROJECT, name.into()).unwrap();
        (User { id: row, payload: created.payload, eid: created.eid, ..Default::default() }, created.eid.unwrap())
    }

    #[test]
    fn the_copy_matches_its_known_answer() {
        let stored = seal_copy_with(&MASTER, PROJECT, INVITEE, PARTICIPANT, NONCE).unwrap();
        assert_eq!(
            STANDARD.encode(&stored),
            "BQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUFTLIF1721Rui5N47w8aizdFdaIFT1oH0ht3NRGJjWYIKKmAWMbwOgTLIOx32TuYLqHdVpRdRoDUaLfLaQfq2WV2kj2i0ktObmBbzMnnzH/7TuBaHznXDco2hayIo6/dvs0H0WNOhP"
        );
        assert_eq!(open_copy(&MASTER, PROJECT, INVITEE, &stored), Some(PARTICIPANT));
    }

    /// Backlog 25.69 (b): the copy opens only under the project and invitee it was sealed for, and
    /// only under this account's master key.
    #[test]
    fn the_copy_opens_only_for_its_project_and_invitee() {
        let stored = seal_copy(&MASTER, PROJECT, INVITEE, PARTICIPANT).unwrap();
        assert_eq!(open_copy(&MASTER, PROJECT, INVITEE, &stored), Some(PARTICIPANT));
        let other = Uuid::from_u128(0x99);
        assert_eq!(open_copy(&MASTER, other, INVITEE, &stored), None, "another project");
        assert_eq!(open_copy(&MASTER, PROJECT, other, &stored), None, "another invitee");
        assert_eq!(open_copy(&[8; 32], PROJECT, INVITEE, &stored), None, "another master key");
        let mut flipped = stored.clone();
        *flipped.last_mut().unwrap() ^= 1;
        assert_eq!(open_copy(&MASTER, PROJECT, INVITEE, &flipped), None);
        assert_eq!(open_copy(&MASTER, PROJECT, INVITEE, &stored[..23]), None);
        assert!(shared::INVITE_COPY_LENGTHS.contains(&stored.len()), "{}", stored.len());
    }

    #[test]
    fn a_copy_naming_no_entity_id_opens_as_none() {
        for plaintext in [r#"{"participant":"00000000-0000-0000-0000-000000000000"}"#, r#"{"participant":"0000000000000000000000000000000b"}"#, "{}"] {
            let ids = copy_ids(PROJECT, INVITEE);
            let pair = seal_with(&Slot { name: SLOT, ids: &ids, rev: None }, Under::Other(&MASTER), plaintext.as_bytes(), NONCE).unwrap();
            let stored = [STANDARD.decode(&pair.iv[3..]).unwrap(), STANDARD.decode(&pair.ct[3..]).unwrap()].concat();
            assert_eq!(open_copy(&MASTER, PROJECT, INVITEE, &stored), None, "{plaintext}");
        }
    }

    /// Backlog 25.64: the invitee preselects E's row from the box alone, with no clear tag and no
    /// `user_id`; E wins over the server's `user_id`, and E naming no bound row preselects nothing.
    #[test]
    fn the_invitee_preselects_from_a_sealed_participant() {
        let (ana, ana_eid) = bound(3, "Ana");
        let (bob, _) = bound(4, "Bob");
        let users = vec![ana.clone(), bob];
        let no_tags = |_: i32| None;
        let sealed = Preselection { participant: Some(ana_eid), ..Default::default() };
        assert_eq!(invited_row(&sealed, &TEST_KEY, &users, no_tags), Some(3));
        assert_eq!(invited_row(&Preselection { user_id: Some(4), ..sealed }, &TEST_KEY, &users, no_tags), Some(3), "E over the served row id");
        let unbound = vec![User { eid: Some(Uuid::new_v4()), ..ana }];
        assert_eq!(invited_row(&Preselection { user_id: Some(3), ..sealed }, &TEST_KEY, &unbound, no_tags), None, "R6: no fallback to a row id");
    }

    #[test]
    fn an_older_senders_invitation_preselects_from_its_clear_fields() {
        let users = vec![make_user(&TEST_KEY, 3, "Ana"), make_user(&TEST_KEY, 4, "Bob")];
        let tag = Bytes32([9; 32]);
        let tag_of = |row: i32| (row == 4).then_some(tag);
        assert_eq!(invited_row(&Preselection { user_id: Some(3), claim_tag: Some(tag), ..Default::default() }, &TEST_KEY, &users, tag_of), Some(3));
        assert_eq!(invited_row(&Preselection { claim_tag: Some(tag), ..Default::default() }, &TEST_KEY, &users, tag_of), Some(4));
        assert_eq!(invited_row(&Preselection { claim_tag: Some(Bytes32([1; 32])), ..Default::default() }, &TEST_KEY, &users, tag_of), None);
        assert_eq!(invited_row(&Preselection::default(), &TEST_KEY, &users, tag_of), None, "nothing sealed: the picker");
    }

    #[test]
    fn the_sender_marks_the_row_its_copy_names() {
        let (ana, ana_eid) = bound(3, "Ana");
        let (bob, _) = bound(4, "Bob");
        let users = vec![ana, bob];
        let copy = seal_copy(&MASTER, PROJECT, INVITEE, ana_eid).unwrap();
        let sent = SentInvitation { to_account_id: INVITEE, user_id: 4, claim_tag: None, sender_copy: Some(copy) };
        assert_eq!(sent_row(&sent, Some(&MASTER), PROJECT, &TEST_KEY, &users), Some(3));
        assert_eq!(sent_row(&sent, None, PROJECT, &TEST_KEY, &users), Some(4), "no master key on this device");
        let legacy = SentInvitation { sender_copy: None, ..sent };
        assert_eq!(sent_row(&legacy, Some(&MASTER), PROJECT, &TEST_KEY, &users), Some(4));
    }

    /// Backlog 25.69 (b): no invitation id in the AAD, so the invitee is what keeps a copy beside
    /// the friend it was sealed for.
    #[test]
    fn a_copy_sealed_for_one_invitee_does_not_open_beside_another_of_the_same_project() {
        let (ana, ana_eid) = bound(3, "Ana");
        let (bob, _) = bound(4, "Bob");
        let users = vec![ana, bob];
        let copy = seal_copy(&MASTER, PROJECT, INVITEE, ana_eid).unwrap();
        let sent = SentInvitation { to_account_id: INVITEE, user_id: 4, claim_tag: None, sender_copy: Some(copy) };
        assert_eq!(sent_row(&sent, Some(&MASTER), PROJECT, &TEST_KEY, &users), Some(3), "beside its invitee");
        let beside_another = SentInvitation { to_account_id: Uuid::from_u128(0xd), ..sent };
        assert_eq!(sent_row(&beside_another, Some(&MASTER), PROJECT, &TEST_KEY, &users), Some(4), "beside another invitee: the served row, never Ana");
    }
}
