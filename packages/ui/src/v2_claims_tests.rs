//! SPEC §15.8.2 "Claims under the flag" (backlog 0.228 (d), 0.273): §16 "Claims under type 2".

use super::*;
use crate::v2_json::ext_bytes;

const PROJECT: Uuid = Uuid::from_u128(1);
const E: Uuid = Uuid::from_u128(0xb);
const E2: Uuid = Uuid::from_u128(0xd);
const REMOVED: Uuid = Uuid::from_u128(0xc);
const ACCOUNT_E: Uuid = Uuid::from_u128(0xe);
const ACCOUNT_F: Uuid = Uuid::from_u128(0x17);
const KEY_2: [u8; 32] = [0x09; 32];
const KEY_3: [u8; 32] = [0x23; 32];
const KEY_4: [u8; 32] = [0x24; 32];
const S_2: &str = "97571f4f08b91c43fe43a640f97e118acc58951bc78fdce58bb5ce440422cd21";
const S_4: &str = "3b2d05f17749d3f1516405f214cb9d12f28904aef60b004ebf4e8399e455da0a";
const TAG_E_2: &str = "48c0924284f41d38b0de80167c2bd5a32e8e8a884632a842edeaa352c2641726";
const TAG_E2_2: &str = "dcd478024d9ef17c188bd0fde15f3e76d0ab42e5fc4d3e0060d030ba135c6b87";
const ADDR_E_F_2: &str = "c70a0a4a54c14fbc9121ef274481993e06c2a57d514639f201d34fa0f66f3e33";
const TAG_E_4: &str = "93fc9c67f56a0e82b3e62750ec48a3988f9a099e3114aa015b21cdf431840ce8";
const TAG_E2_4: &str = "004ea938f3e71e88108a4732a7b585633bd9a86578b78820ea32872bde5015d8";
const K_E_F_4: &str = "3d89ef4e0b88606e56fa4b6d2db61426ae3aea8ee2ff9676fd3b717ceb5615fe";
const ADDR_E_F_4: &str = "cffb3cd6217739660aa1f921c6cc59591e4432f2c3f67811fca95ac1f04d8be6";
const ADDR_E2_E_2: &str = "52105ca1736fdbb27c488dec4af0db11a37cefd722f4280a2d5f3f47ee8e11f7";
const K_E2_E_4: &str = "fcf1091af9cb76a8fa183949494cd99cbd666653f302b407e7ca3bb0482f06fa";
const ADDR_E2_E_4: &str = "31fc9a07f08713c281dbf3dad740e32c4572f31afdbef6b79c66ba421986258c";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(text: &str) -> [u8; 32] {
    std::array::from_fn(|i| u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap())
}

fn at(secret: &str) -> Claims {
    Claims { secret: unhex(secret) }
}

fn manifest(epoch: u32, claims_at: Option<u32>) -> Manifest {
    let ext = ext_bytes(&Provisional { claims_at, ..Provisional::default() }.entries()).unwrap();
    Manifest { project: PROJECT, epoch, s: epoch, mepoch: 3, count: 0, root: [0; 32], ext }
}

fn keys(held: &[(u32, [u8; 32])]) -> impl Fn(u32) -> Option<[u8; 32]> + '_ {
    |epoch| held.iter().find(|(at, _)| *at == epoch).map(|(_, key)| *key)
}

#[test]
fn the_claim_keys_match_their_known_answers() {
    assert_eq!(hex(&manifest_secret(&KEY_2)), S_2);
    assert_eq!(hex(&manifest_secret(&KEY_4)), S_4);
    assert_eq!(hex(&Claims { secret: [0x25; 32] }.tag(PROJECT, E)), "345e81551425a08dfa5dbf09f384be34a6a7f53ff58d10c6c8afc1d320e904a8");
    assert_eq!(hex(&Claims { secret: [0x25; 32] }.addr(PROJECT, E, ACCOUNT_F)), "22b95e4dbe4653435fe5b2f845eaeccc4cdf223fccf1f0dfbadb9e4ccaae100e");
    let (s2, s4) = (at(S_2), at(S_4));
    assert_eq!((hex(&s2.tag(PROJECT, E)), hex(&s2.tag(PROJECT, E2))), (TAG_E_2.to_string(), TAG_E2_2.to_string()));
    assert_eq!((hex(&s2.addr(PROJECT, E, ACCOUNT_F)), hex(&s2.addr(PROJECT, E2, ACCOUNT_E))), (ADDR_E_F_2.to_string(), ADDR_E2_E_2.to_string()));
    assert_eq!((hex(&s4.tag(PROJECT, E)), hex(&s4.tag(PROJECT, E2))), (TAG_E_4.to_string(), TAG_E2_4.to_string()));
    assert_eq!((hex(&s4.opening(PROJECT, E, ACCOUNT_F)), hex(&s4.addr(PROJECT, E, ACCOUNT_F))), (K_E_F_4.to_string(), ADDR_E_F_4.to_string()));
    assert_eq!((hex(&s4.opening(PROJECT, E2, ACCOUNT_E)), hex(&s4.addr(PROJECT, E2, ACCOUNT_E))), (K_E2_E_4.to_string(), ADDR_E2_E_4.to_string()));
}

#[test]
fn claims_follow_type_2s_s_while_it_stands_and_else_the_manifests() {
    let both = [(2, KEY_2), (4, KEY_4)];
    assert_eq!(claims(&manifest(4, Some(2)), keys(&both)), Ok(Some(at(S_2))), "type 2's s, not the manifest's");
    assert_eq!(claims(&manifest(4, None), keys(&both)), Ok(Some(at(S_4))), "no type 2: the manifest's s");
    assert_eq!(claims(&manifest(4, Some(4)), keys(&both)), Ok(Some(at(S_4))));
    assert_eq!(claims(&manifest(4, Some(5)), keys(&both)), Err(Refused::Malformed), "type 2 above s");
    let three = [(3, KEY_3), (4, KEY_4)];
    assert_eq!(claims(&Manifest { s: 3, ..manifest(4, None) }, keys(&three)), Ok(Some(Claims { secret: manifest_secret(&KEY_3) })), "no type 2: the manifest's s, not its e");
    assert_eq!(claims(&Manifest { s: 3, ..manifest(4, Some(4)) }, keys(&three)), Err(Refused::Malformed), "type 2 at e, above s");
}

#[test]
fn a_device_lacking_the_key_of_type_2s_s_holds_its_claims_and_membership_writes_back() {
    let current = [(4, KEY_4)];
    assert_eq!(claims(&manifest(4, Some(2)), keys(&current)), Ok(None), "it holds K_4, the manifest's, not K_2");
    assert_eq!(claims(&manifest(4, None), keys(&current)), Ok(Some(at(S_4))));
    assert_eq!(claims(&manifest(4, None), keys(&[(2, KEY_2)])), Ok(None));
}

#[test]
fn the_first_holders_rebuild_restages_every_claim_it_maps_under_type_2s_secret() {
    let (from, to) = (at(S_2), at(S_4));
    let served = [
        Claim { tag: unhex(TAG_E_2), account: ACCOUNT_F },
        Claim { tag: from.tag(PROJECT, REMOVED), account: Uuid::from_u128(0x99) },
        Claim { tag: unhex(TAG_E2_2), account: ACCOUNT_E },
        Claim { tag: [0x77; 32], account: Uuid::from_u128(0x98) },
        Claim { tag: to.tag(PROJECT, E), account: Uuid::from_u128(0x97) },
    ];
    let (restaged, unmapped) = restage(PROJECT, &from, &to, &[E, E2], &served);
    assert_eq!(
        restaged,
        vec![
            Restaged { participant: E, account: ACCOUNT_F, read: unhex(TAG_E_2), tag: unhex(TAG_E_4), from: unhex(ADDR_E_F_2), addr: unhex(ADDR_E_F_4), k: unhex(K_E_F_4) },
            Restaged { participant: E2, account: ACCOUNT_E, read: unhex(TAG_E2_2), tag: unhex(TAG_E2_4), from: unhex(ADDR_E2_E_2), addr: unhex(ADDR_E2_E_4), k: unhex(K_E2_E_4) },
        ],
        "a removed participant's, an unknown tag and one already under the new secret left out"
    );
    assert_eq!(unmapped, vec![served[1], served[3], served[4]], "and given back, for the caller to act on");
}

#[test]
fn a_device_that_cannot_accept_the_manifest_takes_no_claims_from_its_type_2() {
    assert_eq!(claims(&manifest(4, Some(2)), keys(&[(2, KEY_2)])), Ok(None), "K_2 alone: P at 4 unchecked, its type 2 the server's word");
}
