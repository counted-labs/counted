//! The registered name on a friend request and between friends, sealed to the one person it is for
//! (docs/plans/friend-names.md §3).

use base64::{engine::general_purpose::STANDARD as B64, engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use hkdf::Hkdf;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use shared::{Friend, FriendName, HybridBox, RequestKey, RequestName, SealedRequestName, NAME_PLAINTEXT_LENGTH};
use uuid::Uuid;

use super::friends_service::OwnKeys;
use crate::hybrid::{self, KEM_SEED_LENGTH};

const KEY_LABEL: &[u8] = b"counted-request-key-v1";
const REQUEST_CONTEXT: &[u8] = b"counted-request-name-v1";
const FRIEND_CONTEXT: &[u8] = b"counted-friend-name-v1";
const REQUEST_USE: &str = "request-name";
const FRIEND_USE: &str = "friend-name";

#[derive(Serialize, Deserialize)]
struct NameText {
    #[serde(rename = "use")]
    use_: String,
    name: String,
}

/// Every name has one plaintext length: cut on a character so that its JSON form fits, then padded.
fn plaintext(use_: &str, name: &str) -> Option<Vec<u8>> {
    let mut name = name.trim().to_string();
    if name.is_empty() {
        return None;
    }
    loop {
        let mut bytes = serde_json::to_vec(&NameText { use_: use_.into(), name: name.clone() }).ok()?;
        if bytes.len() <= NAME_PLAINTEXT_LENGTH {
            bytes.resize(NAME_PLAINTEXT_LENGTH, b' ');
            return Some(bytes);
        }
        name.pop()?;
    }
}

fn read(use_: &str, bytes: &[u8]) -> Option<String> {
    let text: NameText = serde_json::from_slice(bytes).ok()?;
    (text.use_ == use_).then_some(text.name)
}

fn context(label: &[u8], ids: &[Uuid]) -> Vec<u8> {
    ids.iter().fold(label.to_vec(), |mut out, id| {
        out.extend_from_slice(id.as_bytes());
        out
    })
}

/// Both secrets of the single-use key `key_id`: derived, so every device of the account opens what
/// is sealed to it and none stores it.
fn request_secret(own: &OwnKeys, account: Uuid, key_id: Uuid) -> ([u8; 32], [u8; KEM_SEED_LENGTH]) {
    let ikm = [own.x25519.as_slice(), own.kem_seed.as_slice()].concat();
    let mut out = [0u8; 32 + KEM_SEED_LENGTH];
    Hkdf::<Sha256>::new(Some(account.as_bytes()), &ikm)
        .expand(&context(KEY_LABEL, &[key_id]), &mut out)
        .expect("96 bytes is a valid HKDF-SHA256 length");
    let (x25519, kem) = out.split_at(32);
    (x25519.try_into().expect("32 bytes"), kem.try_into().expect("64 bytes"))
}

pub fn request_key(own: &OwnKeys, account: Uuid, key_id: Uuid) -> RequestKey {
    let (x25519, kem_seed) = request_secret(own, account, key_id);
    RequestKey { key_id, x25519: B64.encode(crate::crypto::public_key_of(&x25519)), kem: B64.encode(hybrid::kem_public_key(&kem_seed)) }
}

pub fn seal_request_name(name: &str, request: Uuid, key: &RequestKey) -> Option<SealedRequestName> {
    let (x25519, kem) = (B64.decode(&key.x25519).ok()?, B64.decode(&key.kem).ok()?);
    let sealed = hybrid::seal(&x25519, &kem, &context(REQUEST_CONTEXT, &[request, key.key_id]), &plaintext(REQUEST_USE, name)?)?;
    Some(SealedRequestName { request_id: request, key_id: key.key_id, sealed: B64.encode(sealed.pack()) })
}

pub fn open_request_name(own: &OwnKeys, account: Uuid, request: Uuid, name: &RequestName) -> Option<String> {
    let (x25519, kem_seed) = request_secret(own, account, name.key_id);
    let sealed = HybridBox::unpack(&B64.decode(&name.sealed).ok()?)?;
    read(REQUEST_USE, &hybrid::open(&x25519, &kem_seed, &context(REQUEST_CONTEXT, &[request, name.key_id]), &sealed)?)
}

/// `friend` carries the keys this device pinned, or none while they are held.
pub fn seal_friend_name(own: &OwnKeys, me: Uuid, friend: &Friend, name: &str) -> Option<FriendName> {
    let (x25519, kem) = (friend.public_key.as_deref()?, friend.kem_public_key.as_deref()?);
    let context = context(FRIEND_CONTEXT, &[friend.id, me, friend.account_id]);
    let sealed = hybrid::seal_auth(&own.x25519, x25519, kem, &context, &plaintext(FRIEND_USE, name)?)?;
    Some(FriendName {
        id: friend.id,
        sealed: B64.encode(sealed.pack()),
        own_keys: B64.encode(shared::box_key_hash(&own.x25519_public, &own.kem_public)),
        friend_keys: B64.encode(shared::box_key_hash(x25519, kem)),
    })
}

/// `pinned`: the X25519 key this device pinned for the friend, base64url, never the served one, so
/// a friend whose code changed keeps the name sealed before.
pub fn open_friend_name(own: &OwnKeys, me: Uuid, friend: &Friend, pinned: &str) -> Option<String> {
    let from = URL_SAFE_NO_PAD.decode(pinned).ok()?;
    let sealed = HybridBox::unpack(&B64.decode(friend.name.as_ref()?).ok()?)?;
    let context = context(FRIEND_CONTEXT, &[friend.id, friend.account_id, me]);
    read(FRIEND_USE, &hybrid::open_auth(&own.x25519, &own.kem_seed, &from, &context, &sealed)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    pub fn own(tag: u8) -> OwnKeys {
        let (x25519, kem_seed) = ([tag; 32], [tag; KEM_SEED_LENGTH]);
        OwnKeys { x25519, kem_seed, x25519_public: crate::crypto::public_key_of(&x25519), kem_public: hybrid::kem_public_key(&kem_seed) }
    }

    fn friend_of(keys: &OwnKeys, id: Uuid, account_id: Uuid) -> Friend {
        Friend { id, account_id, public_key: Some(keys.x25519_public.clone()), kem_public_key: Some(keys.kem_public.clone()), ..Default::default() }
    }

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    #[test]
    fn a_request_name_opens_on_every_device_of_its_reader_and_for_its_request_alone() {
        let (reader, account, request) = (own(1), id(1), id(2));
        let key = request_key(&reader, account, id(3));
        let sealed = seal_request_name("Karim Benali", request, &key).unwrap();
        let served = RequestName { key_id: sealed.key_id, sealed: sealed.sealed.clone() };

        assert_eq!(open_request_name(&own(1), account, request, &served).as_deref(), Some("Karim Benali"));
        assert_eq!(open_request_name(&reader, account, id(9), &served), None, "moved to another request");
        assert_eq!(open_request_name(&reader, id(9), request, &served), None, "another account");
        assert_eq!(open_request_name(&reader, account, request, &RequestName { key_id: id(9), ..served.clone() }), None, "another key");
        assert_eq!(open_request_name(&own(2), account, request, &served), None, "after a key change");
    }

    #[test]
    fn a_friend_name_opens_under_the_pinned_sender_and_its_friendship_alone() {
        let (karim, me) = (own(1), own(2));
        let (karim_id, my_id, friendship) = (id(1), id(2), id(3));
        let sent = seal_friend_name(&karim, karim_id, &friend_of(&me, friendship, my_id), "Karim").unwrap();
        let served = Friend { name: Some(sent.sealed.clone()), ..friend_of(&karim, friendship, karim_id) };
        let pin = URL_SAFE_NO_PAD.encode(&karim.x25519_public);

        assert_eq!(open_friend_name(&me, my_id, &served, &pin).as_deref(), Some("Karim"));
        let substituted = Friend { public_key: Some(own(9).x25519_public), ..served.clone() };
        assert_eq!(open_friend_name(&me, my_id, &substituted, &pin).as_deref(), Some("Karim"), "kept while the new code waits");
        assert_eq!(open_friend_name(&me, my_id, &served, &URL_SAFE_NO_PAD.encode(own(9).x25519_public)), None, "another sender");
        assert_eq!(open_friend_name(&me, my_id, &Friend { id: id(9), ..served.clone() }, &pin), None, "another friendship");
        assert_eq!(open_friend_name(&karim, karim_id, &served, &pin), None, "its own sender is not its reader");
        assert!(seal_friend_name(&karim, karim_id, &Friend { public_key: None, ..friend_of(&me, friendship, my_id) }, "Karim").is_none(), "held keys");
    }

    #[test]
    fn every_name_makes_a_box_of_one_length_and_is_cut_on_a_character() {
        let (reader, key) = (own(1), request_key(&own(1), id(1), id(3)));
        for name in ["K", &"é".repeat(500), &"\"".repeat(500), &"\u{1}".repeat(500), &"👩".repeat(200)] {
            let sealed = seal_request_name(name, id(2), &key).unwrap();
            assert_eq!(B64.decode(&sealed.sealed).unwrap().len(), shared::NAME_BOX_LENGTH);
            let read = open_request_name(&reader, id(1), id(2), &RequestName { key_id: sealed.key_id, sealed: sealed.sealed }).unwrap();
            assert!(name.starts_with(&read) && !read.is_empty());
        }
        assert!(seal_request_name("  ", id(2), &key).is_none());
    }

    #[test]
    fn a_request_name_is_never_read_as_a_friend_name() {
        assert_eq!(read(FRIEND_USE, &plaintext(REQUEST_USE, "Karim").unwrap()), None);
        assert_eq!(read(REQUEST_USE, &plaintext(REQUEST_USE, "Karim").unwrap()).as_deref(), Some("Karim"));
    }

    /// Fixed vector: a change here strands every key already left on a server.
    #[test]
    fn the_derived_keys_never_change() {
        use sha2::Digest;
        let key = request_key(&own(7), id(1), id(3));
        let digest = |s: &str| URL_SAFE_NO_PAD.encode(Sha256::digest(B64.decode(s).unwrap()));
        assert_eq!((digest(&key.x25519).as_str(), digest(&key.kem).as_str()), ("xhLdvgsITyTknIZfy0TUk1KrD1G-_gF0aEsZSRyKDVs", "y02gVdJyRl0OKgOT7MY5JY1LfqJnt4y9u2Hgg9oxwKI"));
    }
}
