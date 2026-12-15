//! The signed roster of SPEC §15.8.3 and §15.10.4: the envelope of every entry kind, its reader,
//! `roster_hash`, the box key and its record, and the chain walk a device runs over the clear
//! entries (sequence, previous hash, signer, role, certificates, instances, revocations and the
//! project's format entries of §15.5.1). Reference code for the §16 vectors; nothing in the app
//! calls it yet.

use crate::v2_identity::{cert_hash, field, key_field, read_cert, signer, uuid_field, verifies, verify_cert, verify_pcert, Fields};
use crate::v2_json::{ext_bytes, read_ext_bytes, ExtEntry, Malformed};
use curve25519_dalek::montgomery::MontgomeryPoint;
use hkdf::Hkdf;
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};
use shared::composite_sig::{VerifyingKey, PUBLIC_KEY_LENGTH, SIGNATURE_LENGTH};
use shared::recovery_sign::revocation_authorised;
use shared::KEM_PUBLIC_KEY_LENGTH;
use std::collections::BTreeMap;
use uuid::Uuid;

pub const ROSTER_CONTEXT: &[u8] = b"roster";
pub const MEMBER: u8 = 1;
pub const ADMIN: u8 = 2;
pub const SWITCH: u8 = 1;
pub const REPAIR: u8 = 2;
pub const SELF_HEAL: u8 = 4;
pub const REMOVAL: u8 = 5;
const MAX_EPOCH: u32 = i32::MAX as u32;
const MAX_SEQUENCE: u64 = i64::MAX as u64;
const ZERO: [u8; 32] = [0; 32];

type Read<T> = Result<T, Malformed>;

/// `member_ref` of the notation: `u8(1) || account id` or `u8(2) || device id`.
pub type MemberRef = [u8; 17];

pub fn account_ref(account: Uuid) -> MemberRef {
    member_ref(1, account)
}

pub fn device_ref(device: Uuid) -> MemberRef {
    member_ref(2, device)
}

fn member_ref(kind: u8, id: Uuid) -> MemberRef {
    let mut out = [kind; 17];
    out[1..].copy_from_slice(id.as_bytes());
    out
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Member {
    pub member: MemberRef,
    pub signing_key: Vec<u8>,
    pub role: u8,
    pub index: u32,
    pub x25519: [u8; 32],
    pub kem: Vec<u8>,
    pub fetch: Option<[u8; 32]>,
    pub c_p: Option<[u8; 32]>,
    pub sealed: Option<[u8; 32]>,
    pub vouch: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Revoke {
    pub replaced: Vec<u8>,
    pub new: Vec<u8>,
    pub certs: Vec<[u8; 32]>,
    pub box_keys: Vec<[u8; 32]>,
    pub generation: u32,
    pub c_p_next: [u8; 32],
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Rotation {
    pub signer: [u8; 32],
    pub kind: u8,
    pub n: u32,
    pub head_n: [u8; 32],
    pub m: u32,
    pub head_m: [u8; 32],
    pub a: u32,
    pub page_prev: Option<[u8; 32]>,
    pub live: u32,
    pub v_m: [u8; 32],
    pub boxes: Vec<([u8; 32], [u8; 32])>,
    pub instances: Vec<[u8; 32]>,
    pub gap: Option<(u32, u32)>,
    pub notice: Option<(u32, [u8; 32], u8)>,
    pub claim_secret_hash: Option<[u8; 32]>,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Body {
    Genesis { memberships: Vec<(MemberRef, u8)>, omitted: Vec<MemberRef>, cert: Vec<u8>, cert_sig: Vec<u8> },
    Member(Member),
    Role { signer: [u8; 32], member: MemberRef, role: u8 },
    Device { cert: Vec<u8>, cert_sig: Vec<u8> },
    Revoke(Revoke),
    Rotation(Rotation),
    Format { signer: [u8; 32], min: u16 },
}

/// A roster entry's clear signed bytes `E`, parsed.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Entry {
    pub project: Uuid,
    pub s: u64,
    pub prev: [u8; 32],
    pub body: Body,
    pub ext: Vec<ExtEntry>,
}

/// An entry as served: `E`, its signature and its trailer.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Signed {
    pub e: Vec<u8>,
    pub sig: Vec<u8>,
    pub t: Vec<u8>,
}

impl Entry {
    /// `E`, read back before it is returned: the writer refuses what the reader refuses.
    pub fn bytes(&self) -> Read<Vec<u8>> {
        let ext = field(&ext_bytes(&self.ext)?);
        let fields: Vec<Vec<u8>> = match &self.body {
            Body::Genesis { memberships, omitted, cert, cert_sig } => vec![
                field(&memberships.iter().flat_map(|(member, role)| [&member[..], &[*role]].concat()).collect::<Vec<u8>>()),
                field(&omitted.concat()),
                field(cert),
                field(cert_sig),
            ],
            Body::Member(member) => vec![
                field(&member.member),
                field(&member.signing_key),
                field(&[member.role]),
                field(&member.index.to_be_bytes()),
                field(&member.x25519),
                field(&member.kem),
                field(member.fetch.as_ref().map_or(&[][..], |fetch| fetch)),
                field(member.c_p.as_ref().map_or(&[][..], |c_p| c_p)),
                field(member.sealed.as_ref().map_or(&[][..], |sealed| sealed)),
                field(&member.vouch),
            ],
            Body::Role { signer, member, role } => vec![field(signer), field(member), field(&[*role])],
            Body::Device { cert, cert_sig } => vec![field(cert), field(cert_sig)],
            Body::Revoke(revoke) => vec![
                field(&revoke.replaced),
                field(&revoke.new),
                field(&revoke.certs.concat()),
                field(&revoke.box_keys.concat()),
                field(&revoke.generation.to_be_bytes()),
                field(&revoke.c_p_next),
            ],
            Body::Rotation(rotation) => vec![
                field(&rotation.signer),
                field(&[rotation.kind]),
                field(&rotation.n.to_be_bytes()),
                field(&rotation.head_n),
                field(&rotation.m.to_be_bytes()),
                field(&rotation.head_m),
                field(&rotation.a.to_be_bytes()),
                field(rotation.page_prev.as_ref().map_or(&[][..], |prev| prev)),
                field(&rotation.live.to_be_bytes()),
                field(&rotation.v_m),
                field(&rotation.boxes.iter().flat_map(|(key, hash)| [&key[..], &hash[..]].concat()).collect::<Vec<u8>>()),
                field(&rotation.instances.concat()),
                field(&rotation.gap.map_or(vec![], |(from, to)| [from.to_be_bytes(), to.to_be_bytes()].concat())),
                field(&rotation.notice.map_or(vec![], |(epoch, head, reason)| [&epoch.to_be_bytes()[..], &head, &[reason]].concat())),
                field(rotation.claim_secret_hash.as_ref().map_or(&[][..], |hash| hash)),
            ],
            Body::Format { signer, min } => vec![field(signer), field(&min.to_be_bytes())],
        };
        let label = [&b"counted/v2/roster/"[..], kind_name(&self.body).as_bytes()].concat();
        let bytes = [field(&label), field(self.project.as_bytes()), field(&self.s.to_be_bytes()), field(&self.prev), fields.concat(), ext].concat();
        if &Entry::read(&bytes)? != self {
            return Err(Malformed::NotCanonical);
        }
        Ok(bytes)
    }

    pub fn read(bytes: &[u8]) -> Read<Entry> {
        let mut fields = Fields::new(bytes);
        let label = fields.any()?;
        let kind = label.strip_prefix(&b"counted/v2/roster/"[..]).ok_or(Malformed::Form)?;
        let project = uuid_field(fields.sized(16)?)?;
        let s = u64::from_be_bytes(fields.array()?);
        if s > MAX_SEQUENCE {
            return Err(Malformed::Range);
        }
        let prev: [u8; 32] = fields.array()?;
        if (s == 0) != (kind == b"genesis") || (s == 0 && prev != ZERO) {
            return Err(Malformed::Form);
        }
        let body = match kind {
            b"genesis" => genesis(&mut fields)?,
            b"member" => Body::Member(member(&mut fields)?),
            b"role" => Body::Role { signer: fields.array()?, member: member_ref_of(fields.sized(17)?)?, role: role(&mut fields)? },
            b"device" => {
                let cert = fields.any()?.to_vec();
                read_cert(&cert)?;
                Body::Device { cert, cert_sig: signature_field(&mut fields)? }
            }
            b"revoke" => Body::Revoke(revoke(&mut fields)?),
            b"rotation" => Body::Rotation(rotation(&mut fields)?),
            b"format" => {
                let signer = fields.array()?;
                let min = u16::from_be_bytes(fields.array()?);
                if min == 0 {
                    return Err(Malformed::Range);
                }
                Body::Format { signer, min }
            }
            _ => return Err(Malformed::Form),
        };
        let ext = read_ext_bytes(fields.any()?)?;
        fields.end()?;
        Ok(Entry { project, s, prev, body, ext })
    }
}

fn kind_name(body: &Body) -> &'static str {
    match body {
        Body::Genesis { .. } => "genesis",
        Body::Member(_) => "member",
        Body::Role { .. } => "role",
        Body::Device { .. } => "device",
        Body::Revoke(_) => "revoke",
        Body::Rotation(_) => "rotation",
        Body::Format { .. } => "format",
    }
}

pub(crate) fn member_ref_of(bytes: &[u8]) -> Read<MemberRef> {
    let member: MemberRef = bytes.try_into().map_err(|_| Malformed::Form)?;
    if !matches!(member[0], 1 | 2) {
        return Err(Malformed::Form);
    }
    uuid_field(&member[1..])?;
    Ok(member)
}

fn role(fields: &mut Fields) -> Read<u8> {
    let [role] = fields.array()?;
    if !matches!(role, MEMBER | ADMIN) {
        return Err(Malformed::Range);
    }
    Ok(role)
}

fn epoch(fields: &mut Fields) -> Read<u32> {
    let epoch = u32::from_be_bytes(fields.array()?);
    if epoch > MAX_EPOCH {
        return Err(Malformed::Range);
    }
    Ok(epoch)
}

fn optional<const N: usize>(fields: &mut Fields) -> Read<Option<[u8; N]>> {
    let value = fields.any()?;
    match value.len() {
        0 => Ok(None),
        len if len == N => Ok(Some(value.try_into().expect("N bytes"))),
        _ => Err(Malformed::Form),
    }
}

/// A list of fixed-size items in strictly ascending order of their first `key` bytes.
fn list(fields: &mut Fields, size: usize, key: usize) -> Read<Vec<Vec<u8>>> {
    let bytes = fields.any()?;
    if bytes.len() % size != 0 {
        return Err(Malformed::Form);
    }
    let items: Vec<Vec<u8>> = bytes.chunks(size).map(<[u8]>::to_vec).collect();
    crate::v2_json::strictly_ascending(&items, |item| item[..key].to_vec())?;
    Ok(items)
}

fn hashes(fields: &mut Fields) -> Read<Vec<[u8; 32]>> {
    Ok(list(fields, 32, 32)?.into_iter().map(|item| item.try_into().expect("32 bytes")).collect())
}

fn signature_field(fields: &mut Fields) -> Read<Vec<u8>> {
    let bytes = fields.sized(SIGNATURE_LENGTH)?;
    shared::composite_sig::Signature::from_bytes(bytes).ok_or(Malformed::Form)?;
    Ok(bytes.to_vec())
}

fn genesis(fields: &mut Fields) -> Read<Body> {
    let memberships = list(fields, 18, 17)?
        .into_iter()
        .map(|item| {
            let role = item[17];
            if !matches!(role, MEMBER | ADMIN) {
                return Err(Malformed::Range);
            }
            Ok((member_ref_of(&item[..17])?, role))
        })
        .collect::<Read<Vec<_>>>()?;
    let omitted = list(fields, 17, 17)?.iter().map(|item| member_ref_of(item)).collect::<Read<Vec<_>>>()?;
    if omitted.iter().any(|member| memberships.iter().any(|(named, _)| named == member)) {
        return Err(Malformed::Form);
    }
    let cert = fields.any()?.to_vec();
    read_cert(&cert)?;
    Ok(Body::Genesis { memberships, omitted, cert, cert_sig: signature_field(fields)? })
}

fn member(fields: &mut Fields) -> Read<Member> {
    let member = Member {
        member: member_ref_of(fields.sized(17)?)?,
        signing_key: key_field(fields.sized(PUBLIC_KEY_LENGTH)?)?,
        role: role(fields)?,
        index: epoch(fields)?,
        x25519: fields.array()?,
        kem: fields.sized(KEM_PUBLIC_KEY_LENGTH)?.to_vec(),
        fetch: optional(fields)?,
        c_p: optional(fields)?,
        sealed: optional(fields)?,
        vouch: fields.any()?.to_vec(),
    };
    let link_only = member.member[0] == 2;
    if member.fetch.is_some() != link_only || (link_only && (member.c_p.is_some() || member.role != MEMBER)) {
        return Err(Malformed::Form);
    }
    if !member.vouch.is_empty() {
        read_vouch(&member.vouch)?;
    }
    Ok(member)
}

fn revoke(fields: &mut Fields) -> Read<Revoke> {
    Ok(Revoke {
        replaced: key_field(fields.sized(PUBLIC_KEY_LENGTH)?)?,
        new: key_field(fields.sized(PUBLIC_KEY_LENGTH)?)?,
        certs: hashes(fields)?,
        box_keys: hashes(fields)?,
        generation: u32::from_be_bytes(fields.array()?),
        c_p_next: fields.array()?,
    })
}

fn rotation(fields: &mut Fields) -> Read<Rotation> {
    let signer = fields.array()?;
    let [kind] = fields.array()?;
    if !matches!(kind, SWITCH | REPAIR | SELF_HEAL | REMOVAL) {
        return Err(Malformed::Range);
    }
    let rotation = Rotation {
        signer,
        kind,
        n: epoch(fields)?,
        head_n: fields.array()?,
        m: epoch(fields)?,
        head_m: fields.array()?,
        a: epoch(fields)?,
        page_prev: optional(fields)?,
        live: epoch(fields)?,
        v_m: fields.array()?,
        boxes: list(fields, 64, 32)?
            .into_iter()
            .map(|item| (item[..32].try_into().expect("32 bytes"), item[32..].try_into().expect("32 bytes")))
            .collect(),
        instances: hashes(fields)?,
        gap: optional::<8>(fields)?.map(|gap| (u32::from_be_bytes(gap[..4].try_into().expect("4")), u32::from_be_bytes(gap[4..].try_into().expect("4")))),
        notice: optional::<37>(fields)?.map(|notice| (u32::from_be_bytes(notice[..4].try_into().expect("4")), notice[4..36].try_into().expect("32"), notice[36])),
        claim_secret_hash: optional(fields)?,
    };
    let removal = kind == REMOVAL;
    let heal = kind == SELF_HEAL;
    if rotation.instances.is_empty() == removal || rotation.claim_secret_hash.is_some() != removal || rotation.gap.is_some() != heal || rotation.notice.is_some() != heal {
        return Err(Malformed::Form);
    }
    let gap_ok = rotation.gap.is_none_or(|(from, to)| from <= to && to <= MAX_EPOCH);
    let notice_ok = rotation.notice.is_none_or(|(epoch, _, reason)| epoch <= MAX_EPOCH && (1..=6).contains(&reason));
    if !gap_ok || !notice_ok {
        return Err(Malformed::Range);
    }
    Ok(rotation)
}

pub fn roster_hash(e: &[u8], sig: &[u8], t: &[u8]) -> [u8; 32] {
    Sha256::new().chain_update(b"counted/v2/roster-hash").chain_update(field(e)).chain_update(field(sig)).chain_update(field(t)).finalize().into()
}

/// The membership instance a genesis names (SPEC §15.8.3).
pub fn genesis_instance(genesis_hash: &[u8; 32], member: &MemberRef) -> [u8; 32] {
    Sha256::digest([field(b"counted/v2/genesis-instance"), field(genesis_hash), field(member)].concat()).into()
}

/// An account member's box key `i` in a project (SPEC §15.10.4): its X25519 public key and its
/// ML-KEM-768 encapsulation key.
pub fn box_key(master_key: &[u8; 32], project: Uuid, index: u32) -> ([u8; 32], Vec<u8>) {
    let okm = box_key_okm(master_key, project, index);
    let x25519 = MontgomeryPoint::mul_base_clamped(okm[..32].try_into().expect("32 bytes")).to_bytes();
    (x25519, crate::hybrid::kem_public_key(okm[32..].try_into().expect("64 bytes")))
}

pub fn box_key_okm(master_key: &[u8; 32], project: Uuid, index: u32) -> [u8; 96] {
    let mut okm = [0u8; 96];
    Hkdf::<Sha256>::new(Some(b"counted/v2/box-key"), master_key)
        .expand(&[field(project.as_bytes()), field(&index.to_be_bytes())].concat(), &mut okm)
        .expect("96 bytes is a valid HKDF-SHA256 length");
    okm
}

/// The box-key record `R` (SPEC §15.8.3), signed under `roster` as its member entry is.
pub fn box_key_record(project: Uuid, member: &MemberRef, index: u32, x25519: &[u8; 32], kem: &[u8], ext: &[ExtEntry]) -> Read<Vec<u8>> {
    if index > MAX_EPOCH || kem.len() != KEM_PUBLIC_KEY_LENGTH {
        return Err(Malformed::Range);
    }
    Ok([
        field(b"counted/v2/box-key-record"),
        crate::v2_identity::id_field(project)?,
        field(&member_ref_of(member)?),
        field(&index.to_be_bytes()),
        field(x25519),
        field(kem),
        field(&ext_bytes(ext)?),
    ]
    .concat())
}

/// Whether a box-key record verifies under the member's signing key.
pub fn record_verifies(record: &[u8], signature: &[u8], signing_key: &[u8]) -> bool {
    verifies(signing_key, ROSTER_CONTEXT, record, signature)
}

fn hmac(key: &[u8; 32], e: &[u8], sig: &[u8]) -> Hmac<Sha256> {
    let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(key).expect("HMAC takes any key length");
    mac.update(&field(e));
    mac.update(&field(sig));
    mac
}

fn derived(key: &[u8; 32], info: &[u8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    Hkdf::<Sha256>::new(None, key).expand(info, &mut out).expect("32 bytes is a valid HKDF-SHA256 length");
    out
}

/// A rotation entry's trailer (SPEC §15.10.4): only a holder of K_m can check it.
pub fn confirmation_tag(k_m: &[u8; 32], e: &[u8], sig: &[u8]) -> [u8; 32] {
    hmac(&derived(k_m, b"counted/v2/confirm"), e, sig).finalize().into_bytes().into()
}

pub fn confirms(k_m: &[u8; 32], rotation: &Signed) -> bool {
    hmac(&derived(k_m, b"counted/v2/confirm"), &rotation.e, &rotation.sig).verify_slice(&rotation.t).is_ok()
}

/// A link join's trailer (SPEC §15.8.3), under the key of the epoch current at the entry.
pub fn join_tag(k_e: &[u8; 32], e: &[u8], sig: &[u8]) -> [u8; 32] {
    hmac(&derived(k_e, b"counted/v2/link-join"), e, sig).finalize().into_bytes().into()
}

/// An invitation's vouch (SPEC §15.8.3): `field(signer) || field(vouch_msg) || field(signature)`.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Vouch {
    pub signer: [u8; 32],
    pub project: Uuid,
    pub member: MemberRef,
    pub invitee_identity_key: Vec<u8>,
    pub role: u8,
    pub head_s: u64,
    pub head_hash: [u8; 32],
    pub signature: Vec<u8>,
}

const VOUCH_LABEL: &[u8] = b"counted/v2/invite-vouch";

pub fn vouch_message(vouch: &Vouch) -> Read<Vec<u8>> {
    Ok([
        field(VOUCH_LABEL),
        crate::v2_identity::id_field(vouch.project)?,
        field(&member_ref_of(&vouch.member)?),
        field(&key_field(&vouch.invitee_identity_key)?),
        field(&[vouch.role]),
        field(&vouch.head_s.to_be_bytes()),
        field(&vouch.head_hash),
    ]
    .concat())
}

pub fn vouch_bytes(vouch: &Vouch) -> Read<Vec<u8>> {
    let bytes = [field(&vouch.signer), field(&vouch_message(vouch)?), field(&vouch.signature)].concat();
    if read_vouch(&bytes)? != *vouch {
        return Err(Malformed::NotCanonical);
    }
    Ok(bytes)
}

pub fn read_vouch(bytes: &[u8]) -> Read<Vouch> {
    let mut outer = Fields::new(bytes);
    let signer = outer.array()?;
    let message = outer.any()?;
    let signature = signature_field(&mut outer)?;
    outer.end()?;
    let mut fields = Fields::new(message);
    fields.label(VOUCH_LABEL)?;
    let vouch = Vouch {
        signer,
        project: uuid_field(fields.sized(16)?)?,
        member: member_ref_of(fields.sized(17)?)?,
        invitee_identity_key: key_field(fields.sized(PUBLIC_KEY_LENGTH)?)?,
        role: role(&mut fields)?,
        head_s: u64::from_be_bytes(fields.array()?),
        head_hash: fields.array()?,
        signature,
    };
    fields.end()?;
    if vouch.head_s > MAX_SEQUENCE {
        return Err(Malformed::Range);
    }
    Ok(vouch)
}

/// Why the chain walk refused an entry: each is an entry chain that does not complete.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Refused {
    Malformed(Malformed),
    /// `s` is not one above the head.
    Sequence,
    /// `prev` is not the head's `roster_hash`.
    Prev,
    Signature,
    /// The key the kind names is not one that counts at that position.
    Signer,
    /// The signer lacks the role the kind needs, or the entry sets a role it may not.
    Role,
    /// The entry names a member, key or certificate the roster does not give it.
    Binding,
    /// A member entry that starts an instance with neither vouch nor join tag, or with a vouch
    /// that does not verify.
    Proof,
    /// A trailer the kind and the entry do not allow.
    Trailer,
    /// A revocation, or a `c_P` change, not signed by the recovery signing key the roster binds.
    Authority,
    /// A format entry whose `min` is not one above the counting one.
    Format,
    /// A rotation entry whose epochs or previous head do not follow the one before (SPEC §15.10.4, A6).
    Epoch,
    /// A rotation entry that moves `live` other than as a removal to its own epoch.
    Live,
    /// A self-heal whose gap run does not end at the epoch it moves from.
    Gap,
    /// A confirmation tag that does not verify under the key the device holds for its epoch.
    Tag,
    /// A roster served shorter than the device's floor: a server fault.
    Short,
    /// A genesis that leaves out what the device knows: the fork path of SPEC §15.10.4.
    Fork,
}

impl From<Malformed> for Refused {
    fn from(malformed: Malformed) -> Self {
        Refused::Malformed(malformed)
    }
}

/// The device key that signs at a position, and whom it speaks for.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum SignerKey {
    Device { account: Uuid, key: Vec<u8> },
    LinkOnly { member: MemberRef, key: Vec<u8> },
}

#[derive(Debug, PartialEq, Eq, Clone)]
struct CertState {
    signer: [u8; 32],
    account: Uuid,
    key: Vec<u8>,
    hash: [u8; 32],
    project_identity_key: Vec<u8>,
    revoked: bool,
}

#[derive(Debug, PartialEq, Eq, Clone)]
struct Instance {
    id: [u8; 32],
    role: u8,
    key: Option<Vec<u8>>,
    c_p: Option<[u8; 32]>,
    box_keys: Vec<[u8; 32]>,
    entered: bool,
}

/// The roster as it stood after one entry.
#[derive(Debug, Default, PartialEq, Eq, Clone)]
struct State {
    certs: Vec<CertState>,
    members: BTreeMap<MemberRef, Instance>,
    replaced: Vec<Vec<u8>>,
    formats: Vec<(u64, [u8; 32], u16)>,
}

/// A verified chain from entry 0, with the state after each entry.
pub struct Roster {
    project: Uuid,
    hashes: Vec<[u8; 32]>,
    states: Vec<State>,
    rotations: Vec<(u64, Rotation, Signed)>,
}

impl State {
    fn cert_counts(&self, cert: &CertState) -> bool {
        !cert.revoked && !self.replaced.contains(&cert.project_identity_key)
    }

    fn signer_key(&self, signer_hash: &[u8; 32]) -> Option<SignerKey> {
        if let Some(cert) = self.certs.iter().find(|cert| &cert.signer == signer_hash && self.cert_counts(cert)) {
            return Some(SignerKey::Device { account: cert.account, key: cert.key.clone() });
        }
        self.members.iter().find_map(|(member, instance)| {
            let key = instance.key.as_ref().filter(|key| member[0] == 2 && &signer(key) == signer_hash)?;
            Some(SignerKey::LinkOnly { member: *member, key: key.clone() })
        })
    }

    fn role_of(&self, key: &SignerKey) -> Option<u8> {
        let member = match key {
            SignerKey::Device { account, .. } => account_ref(*account),
            SignerKey::LinkOnly { member, .. } => *member,
        };
        self.members.get(&member).map(|instance| instance.role)
    }

    fn format_counts(&self, signer_hash: &[u8; 32]) -> bool {
        !self.certs.iter().any(|cert| &cert.signer == signer_hash && !self.cert_counts(cert))
    }

    fn min_upto(&self, s: u64) -> u16 {
        self.formats.iter().filter(|(at, signer, _)| *at <= s && self.format_counts(signer)).map(|(.., min)| *min).max().unwrap_or(1)
    }
}

fn key_of(key: &SignerKey) -> &[u8] {
    match key {
        SignerKey::Device { key, .. } | SignerKey::LinkOnly { key, .. } => key,
    }
}

fn signed_by(key: &[u8], signed: &Signed) -> Result<(), Refused> {
    if !verifies(key, ROSTER_CONTEXT, &signed.e, &signed.sig) {
        return Err(Refused::Signature);
    }
    Ok(())
}

fn from_identity(refused: crate::v2_identity::Refused) -> Refused {
    match refused {
        crate::v2_identity::Refused::Malformed(malformed) => Refused::Malformed(malformed),
        crate::v2_identity::Refused::Signature => Refused::Signature,
        _ => Refused::Binding,
    }
}

impl Roster {
    pub fn new(project: Uuid) -> Self {
        Roster { project, hashes: vec![], states: vec![], rotations: vec![] }
    }

    /// Verifies the next entry against the chain and takes it in.
    pub fn append(&mut self, signed: &Signed) -> Result<[u8; 32], Refused> {
        let entry = Entry::read(&signed.e)?;
        if entry.project != self.project {
            return Err(Refused::Binding);
        }
        if entry.s != self.hashes.len() as u64 {
            return Err(Refused::Sequence);
        }
        if entry.prev != self.hashes.last().copied().unwrap_or(ZERO) {
            return Err(Refused::Prev);
        }
        let trailer_fits = match &entry.body {
            Body::Rotation(_) => signed.t.len() == 32,
            Body::Revoke(_) | Body::Member(_) => true,
            _ => signed.t.is_empty(),
        };
        if !trailer_fits {
            return Err(Refused::Trailer);
        }
        let hash = roster_hash(&signed.e, &signed.sig, &signed.t);
        let mut state = self.states.last().cloned().unwrap_or_default();
        match &entry.body {
            Body::Genesis { memberships, cert, cert_sig, .. } => self.genesis(&mut state, signed, &hash, memberships, cert, cert_sig)?,
            Body::Member(member) => self.member(&mut state, signed, &hash, member)?,
            Body::Role { signer, member, role } => {
                let key = state.signer_key(signer).ok_or(Refused::Signer)?;
                signed_by(key_of(&key), signed)?;
                if !matches!(key, SignerKey::Device { .. }) || state.role_of(&key) != Some(ADMIN) {
                    return Err(Refused::Role);
                }
                if *role == ADMIN && member[0] == 2 {
                    return Err(Refused::Role);
                }
                state.members.get_mut(member).ok_or(Refused::Binding)?.role = *role;
            }
            Body::Device { cert, cert_sig } => {
                let read = read_cert(cert)?;
                let instance = state.members.get(&account_ref(read.account)).ok_or(Refused::Binding)?;
                let pik = instance.key.clone().ok_or(Refused::Binding)?;
                verify_cert(cert, cert_sig, self.project, read.account, &pik).map_err(from_identity)?;
                signed_by(&read.device_key, signed)?;
                state.certs.push(cert_state(cert, read.account, &read.device_key, &pik));
            }
            Body::Revoke(revoke) => self.revoke(&mut state, signed, revoke)?,
            Body::Rotation(rotation) => {
                let key = state.signer_key(&rotation.signer).ok_or(Refused::Signer)?;
                signed_by(key_of(&key), signed)?;
                let role = state.role_of(&key).filter(|_| matches!(key, SignerKey::Device { .. })).ok_or(Refused::Role)?;
                self.consecutive(rotation)?;
                if rotation.kind == REMOVAL {
                    if role != ADMIN {
                        return Err(Refused::Role);
                    }
                    for id in &rotation.instances {
                        let member = state.members.iter().find(|(_, instance)| &instance.id == id).map(|(member, _)| *member).ok_or(Refused::Binding)?;
                        state.members.remove(&member);
                    }
                }
            }
            Body::Format { signer, min } => {
                let key = state.signer_key(signer).ok_or(Refused::Signer)?;
                signed_by(key_of(&key), signed)?;
                let role = state.role_of(&key).ok_or(Refused::Role)?;
                if role != ADMIN && state.members.values().any(|instance| instance.role == ADMIN) {
                    return Err(Refused::Role);
                }
                if u32::from(*min) != u32::from(state.min_upto(entry.s)) + 1 {
                    return Err(Refused::Format);
                }
                state.formats.push((entry.s, *signer, *min));
            }
        }
        if let Body::Rotation(rotation) = entry.body {
            self.rotations.push((entry.s, rotation, signed.clone()));
        }
        self.hashes.push(hash);
        self.states.push(state);
        Ok(hash)
    }

    /// Counted rotation entries (SPEC §15.10.4, A6): each moves from the epoch and head the one
    /// before moved to, by one; only a removal moves `live`, to its own epoch; a self-heal's gap
    /// run ends at the epoch it moves from.
    fn consecutive(&self, rotation: &Rotation) -> Result<(), Refused> {
        if rotation.n.checked_add(1) != Some(rotation.m) {
            return Err(Refused::Epoch);
        }
        let previous = self.rotations.last().map(|(_, previous, _)| previous);
        if previous.is_some_and(|previous| previous.m != rotation.n || previous.head_m != rotation.head_n) {
            return Err(Refused::Epoch);
        }
        let live_kept = previous.is_none_or(|previous| previous.live == rotation.live);
        if (rotation.kind == REMOVAL && rotation.live != rotation.m) || (rotation.kind != REMOVAL && !live_kept) {
            return Err(Refused::Live);
        }
        if rotation.gap.is_some_and(|(_, to)| to != rotation.n) {
            return Err(Refused::Gap);
        }
        Ok(())
    }

    fn genesis(&self, state: &mut State, signed: &Signed, hash: &[u8; 32], memberships: &[(MemberRef, u8)], cert: &[u8], cert_sig: &[u8]) -> Result<(), Refused> {
        let read = read_cert(cert)?;
        verify_cert(cert, cert_sig, self.project, read.account, &read.project_identity_key).map_err(from_identity)?;
        signed_by(&read.device_key, signed)?;
        let own = account_ref(read.account);
        if !memberships.iter().any(|(member, _)| *member == own) {
            return Err(Refused::Binding);
        }
        for (member, role) in memberships {
            if *role == ADMIN && member[0] == 2 {
                return Err(Refused::Role);
            }
            let key = (*member == own).then(|| read.project_identity_key.clone());
            let instance = Instance { id: genesis_instance(hash, member), role: *role, key, c_p: None, box_keys: vec![], entered: false };
            state.members.insert(*member, instance);
        }
        state.certs.push(cert_state(cert, read.account, &read.device_key, &read.project_identity_key));
        Ok(())
    }

    fn member(&self, state: &mut State, signed: &Signed, hash: &[u8; 32], member: &Member) -> Result<(), Refused> {
        signed_by(&member.signing_key, signed)?;
        let box_key = shared::box_key_hash(&member.x25519, &member.kem);
        let Some(instance) = state.members.get_mut(&member.member) else {
            match (member.vouch.is_empty(), signed.t.len()) {
                (false, 0) => self.vouched(state, member)?,
                (true, 32) if member.role == MEMBER => {}
                (true, 32) => return Err(Refused::Role),
                (true, 0) => return Err(Refused::Proof),
                _ => return Err(Refused::Trailer),
            }
            let instance = Instance { id: *hash, role: member.role, key: Some(member.signing_key.clone()), c_p: member.c_p, box_keys: vec![box_key], entered: true };
            state.members.insert(member.member, instance);
            return Ok(());
        };
        if !member.vouch.is_empty() {
            return Err(Refused::Proof);
        }
        if instance.key.as_ref().is_some_and(|key| *key != member.signing_key) {
            return Err(Refused::Binding);
        }
        if member.role != instance.role {
            return Err(Refused::Role);
        }
        let first_binding = !instance.entered && instance.c_p.is_none();
        if member.c_p != instance.c_p && !first_binding {
            let (Some(old), Some(_)) = (instance.c_p, member.c_p) else {
                return Err(Refused::Authority);
            };
            if !revocation_authorised(self.project, &old, None, &signed.e, &signed.t) {
                return Err(Refused::Authority);
            }
        } else if !signed.t.is_empty() {
            return Err(Refused::Trailer);
        }
        instance.key = Some(member.signing_key.clone());
        instance.c_p = member.c_p;
        instance.box_keys.push(box_key);
        instance.entered = true;
        Ok(())
    }

    /// A vouch counts if it names this project and member, was signed at a head of this chain by
    /// the device key of an account member there, and grants at least the entry's role; only an
    /// admin's vouch grants admin. Any account member may vouch (backlog 37.50 (a)). The voucher
    /// must still count in `now`, the roster at the entry's position: a device revoked or a
    /// member removed since the vouch's head vouches for no one (backlog 37.52 (b)).
    fn vouched(&self, now: &State, member: &Member) -> Result<(), Refused> {
        let vouch = read_vouch(&member.vouch)?;
        let head = usize::try_from(vouch.head_s).map_err(|_| Refused::Proof)?;
        let (Some(state), Some(hash)) = (self.states.get(head), self.hashes.get(head)) else {
            return Err(Refused::Proof);
        };
        if vouch.project != self.project || vouch.member != member.member || *hash != vouch.head_hash {
            return Err(Refused::Proof);
        }
        let key = state.signer_key(&vouch.signer).filter(|key| matches!(key, SignerKey::Device { .. })).ok_or(Refused::Proof)?;
        if state.role_of(&key).is_none() || !verifies(key_of(&key), ROSTER_CONTEXT, &vouch_message(&vouch)?, &vouch.signature) {
            return Err(Refused::Proof);
        }
        let still = now.signer_key(&vouch.signer).filter(|key| matches!(key, SignerKey::Device { .. }));
        if still.as_ref().and_then(|key| now.role_of(key)).is_none() {
            return Err(Refused::Proof);
        }
        if member.role > vouch.role || (vouch.role == ADMIN && state.role_of(&key) != Some(ADMIN)) {
            return Err(Refused::Role);
        }
        Ok(())
    }

    fn revoke(&self, state: &mut State, signed: &Signed, revoke: &Revoke) -> Result<(), Refused> {
        signed_by(&revoke.new, signed)?;
        let (account, instance) = state
            .members
            .iter()
            .find(|(member, instance)| member[0] == 1 && instance.key.as_ref() == Some(&revoke.replaced))
            .map(|(member, instance)| (*member, instance.clone()))
            .ok_or(Refused::Binding)?;
        let c_p = instance.c_p.ok_or(Refused::Authority)?;
        if signed.t.is_empty() {
            return Err(Refused::Trailer);
        }
        if !revocation_authorised(self.project, &c_p, None, &signed.e, &signed.t) {
            return Err(Refused::Authority);
        }
        let own_cert = |hash: &[u8; 32]| state.certs.iter().any(|cert| &cert.hash == hash && account_ref(cert.account) == account);
        if revoke.new == revoke.replaced || !revoke.certs.iter().all(own_cert) || !revoke.box_keys.iter().all(|key| instance.box_keys.contains(key)) {
            return Err(Refused::Binding);
        }
        for cert in state.certs.iter_mut().filter(|cert| revoke.certs.contains(&cert.hash)) {
            cert.revoked = true;
        }
        state.replaced.push(revoke.replaced.clone());
        let instance = state.members.get_mut(&account).expect("found above");
        instance.key = Some(revoke.new.clone());
        instance.c_p = Some(revoke.c_p_next);
        Ok(())
    }

    /// The counted rotation entry of epoch `m`, with its roster position.
    pub fn rotation(&self, m: u32) -> Option<(u64, &Rotation, &Signed)> {
        self.rotations.iter().find(|(_, rotation, _)| rotation.m == m).map(|(s, rotation, signed)| (*s, rotation, signed))
    }

    /// The epoch the first signed rotation entry moves from, below which no entry is signed.
    pub fn first_signed(&self) -> Option<u32> {
        self.rotations.first().map(|(_, rotation, _)| rotation.n)
    }

    pub fn rotations(&self) -> impl Iterator<Item = (u64, &Rotation, &Signed)> {
        self.rotations.iter().map(|(s, rotation, signed)| (*s, rotation, signed))
    }

    /// Tag anchoring (SPEC §15.10.4): every rotation entry's tag verifies under the key the device
    /// holds for its epoch, wherever it holds one.
    pub fn anchored(&self, key_of: impl Fn(u32) -> Option<[u8; 32]>) -> Result<(), Refused> {
        for (_, rotation, signed) in &self.rotations {
            if key_of(rotation.m).is_some_and(|key| !confirms(&key, signed)) {
                return Err(Refused::Tag);
            }
        }
        Ok(())
    }

    /// The fresh-device and joiner rule (SPEC §15.10.4): a device with no pinned roster head, given
    /// `key` for epoch `m`, takes its view from the counted entry of `m`, whose tag verifies under
    /// it, and a joiner by invitation from its vouch's head as well; the floor returned is the
    /// higher. A roster served without them is a server fault.
    pub fn fresh_view(&self, key: &[u8; 32], m: u32, vouch_head: Option<(u64, [u8; 32])>) -> Result<u64, Refused> {
        let from_tag = match self.rotation(m) {
            Some((s, _, signed)) if confirms(key, signed) => s,
            Some(_) => return Err(Refused::Tag),
            None if self.first_signed().is_some_and(|first| m > first) => return Err(Refused::Short),
            None => 0,
        };
        let from_vouch = match vouch_head {
            Some((s, hash)) if self.position(&hash) == Some(s) => s,
            Some(_) => return Err(Refused::Short),
            None => 0,
        };
        Ok(from_tag.max(from_vouch))
    }

    pub fn head(&self) -> Option<(u64, [u8; 32])> {
        self.hashes.last().map(|hash| (self.hashes.len() as u64 - 1, *hash))
    }

    pub fn position(&self, hash: &[u8; 32]) -> Option<u64> {
        self.hashes.iter().position(|known| known == hash).map(|s| s as u64)
    }

    /// The key `signer` names, if it counts at `s`: a device certificate that sits at or below `s`
    /// and that no revocation at or below `s` revoked or replaced, or a link-only member's key.
    pub fn signer_at(&self, s: u64, signer: &[u8; 32]) -> Option<SignerKey> {
        self.states.get(usize::try_from(s).ok()?)?.signer_key(signer)
    }

    /// Whether a revocation in the whole verified chain revoked or replaced `signer`'s certificate.
    pub fn revoked(&self, signer: &[u8; 32]) -> bool {
        self.states.last().is_some_and(|state| !state.format_counts(signer))
    }

    /// The highest `min` among the format entries at or below `s` that still count in the whole
    /// verified chain, 1 when none.
    pub fn min_at(&self, s: u64) -> u16 {
        self.states.last().map_or(1, |state| state.min_upto(s))
    }
}

/// Once the sealed part of a member entry that carries a vouch opens, its `pcert` chains the
/// entry's project identity key to the vouch's invitee identity key (SPEC §15.8.3).
pub fn vouch_pcert(project: Uuid, member: &Member, pcert: &[u8], pcert_sig: &[u8]) -> Result<(), Refused> {
    if member.vouch.is_empty() {
        return Ok(());
    }
    let vouch = read_vouch(&member.vouch)?;
    if member.member[0] != 1 {
        return Err(Refused::Binding);
    }
    let account = uuid_field(&member.member[1..])?;
    let invitee = VerifyingKey::from_bytes(&vouch.invitee_identity_key).ok_or(Refused::Binding)?;
    verify_pcert(pcert, pcert_sig, project, account, &member.signing_key, &invitee).map_err(from_identity)?;
    Ok(())
}

/// A device's check of a genesis written for an existing project (SPEC §15.10.4): the fork path
/// when it names a membership the device saw deleted, leaves out its own account, or omits a
/// membership whose directory entry the device can open; otherwise the memberships named with
/// another role than the one the device last saw, to show and not to refuse.
pub fn check_genesis(body: &Body, own: MemberRef, deleted: &[MemberRef], openable: &[(MemberRef, u8)]) -> Result<Vec<MemberRef>, Refused> {
    let Body::Genesis { memberships, .. } = body else {
        return Err(Refused::Binding);
    };
    let named = |member: &MemberRef| memberships.iter().find(|(named, _)| named == member).map(|(_, role)| *role);
    if memberships.iter().any(|(member, _)| deleted.contains(member)) || named(&own).is_none() || openable.iter().any(|(member, _)| named(member).is_none()) {
        return Err(Refused::Fork);
    }
    Ok(openable.iter().filter(|(member, role)| named(member) != Some(*role)).map(|(member, _)| *member).collect())
}

pub const CANNOT_OPEN_CONTEXT: &[u8] = b"cannot-open";

/// The signed bytes of a cannot-open notice (SPEC §15.10.4).
pub fn cannot_open_message(project: Uuid, m: u32, box_key_hash: &[u8; 32]) -> Read<Vec<u8>> {
    if m > MAX_EPOCH {
        return Err(Malformed::Range);
    }
    Ok([field(b"counted/v2/cannot-open"), crate::v2_identity::id_field(project)?, field(&m.to_be_bytes()), field(box_key_hash)].concat())
}

/// A link-only device's `fetch` (SPEC §15.10.4).
pub fn fetch(fetch_secret: &[u8; 32]) -> [u8; 32] {
    Sha256::new().chain_update(b"counted/v2/box-fetch").chain_update(fetch_secret).finalize().into()
}

fn cert_state(cert: &[u8], account: Uuid, key: &[u8], project_identity_key: &[u8]) -> CertState {
    CertState { signer: signer(key), account, key: key.to_vec(), hash: cert_hash(cert), project_identity_key: project_identity_key.to_vec(), revoked: false }
}

#[cfg(test)]
#[path = "v2_roster_tests.rs"]
pub(crate) mod tests;
