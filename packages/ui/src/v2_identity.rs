//! The identity keys of SPEC §15.8.1 and §9.2: the account identity key's wrap, the per-project
//! device key and its certificate, the project identity certificate's reader, the account's signed
//! encryption keys and friend code, and the account's format entry of §15.5.1. Reference code for
//! the §16 vectors; nothing in the app calls it yet.

use crate::v2_json::{b64url, b64url_value, ext_bytes, id, id_value, object, one_of, present, read, read_ext_bytes, write, ExtEntry, Key, Malformed, Value};
use crate::v2_pair::{open_slot, seal_slot, Field, Keys, Opened, Slot, Under};
use hkdf::Hkdf;
use sha2::{Digest, Sha256};
use shared::composite_sig::{Signature, SigningKey, VerifyingKey, PUBLIC_KEY_LENGTH};
use shared::EncryptedPair;
use uuid::Uuid;

pub const IDENTITY_CONTEXT: &[u8] = b"identity";
pub const PROJECT_IDENTITY_CONTEXT: &[u8] = b"project-identity";
pub const ACCOUNT_KEYS_CONTEXT: &[u8] = shared::account_keys::ACCOUNT_KEYS_CONTEXT;
pub const FORMAT_CONTEXT: &[u8] = b"format";
pub const FRIEND_CODE_LENGTH: usize = 26;
pub const FRIEND_QR_PREFIX: &str = "COUNTED-FC1:";
pub const FRIEND_QR_LENGTH: usize = 115;
const BASE32: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Refused {
    Malformed(Malformed),
    Pair(crate::v2_pair::Refused),
    /// The structure names another project, account or key than the one it is read for.
    Binding,
    Signature,
    /// An account format entry whose `min` is below the one the device pinned.
    Below,
}

impl From<Malformed> for Refused {
    fn from(malformed: Malformed) -> Self {
        Refused::Malformed(malformed)
    }
}

type Read<T> = Result<T, Malformed>;

pub(crate) fn field(bytes: &[u8]) -> Vec<u8> {
    let length = u32::try_from(bytes.len()).expect("a field fits in u32");
    [&length.to_be_bytes()[..], bytes].concat()
}

/// A signed message read field by field, as the notation of SPEC §15 reads one.
pub(crate) struct Fields<'a> {
    rest: &'a [u8],
}

impl<'a> Fields<'a> {
    pub(crate) fn new(bytes: &'a [u8]) -> Self {
        Fields { rest: bytes }
    }

    pub(crate) fn any(&mut self) -> Read<&'a [u8]> {
        let (length, rest) = self.rest.split_first_chunk::<4>().ok_or(Malformed::Truncated)?;
        let length = usize::try_from(u32::from_be_bytes(*length)).map_err(|_| Malformed::Truncated)?;
        let (value, rest) = rest.split_at_checked(length).ok_or(Malformed::Truncated)?;
        self.rest = rest;
        Ok(value)
    }

    pub(crate) fn sized(&mut self, length: usize) -> Read<&'a [u8]> {
        let value = self.any()?;
        if value.len() != length {
            return Err(Malformed::Form);
        }
        Ok(value)
    }

    pub(crate) fn array<const N: usize>(&mut self) -> Read<[u8; N]> {
        Ok(self.sized(N)?.try_into().expect("sized"))
    }

    pub(crate) fn label(&mut self, label: &[u8]) -> Read<()> {
        if self.any()? != label {
            return Err(Malformed::Form);
        }
        Ok(())
    }

    pub(crate) fn end(self) -> Read<()> {
        if !self.rest.is_empty() {
            return Err(Malformed::Form);
        }
        Ok(())
    }
}

pub(crate) fn uuid_field(bytes: &[u8]) -> Read<Uuid> {
    let id = Uuid::from_slice(bytes).map_err(|_| Malformed::Form)?;
    if id.is_nil() {
        return Err(Malformed::Form);
    }
    Ok(id)
}

pub(crate) fn id_field(id: Uuid) -> Read<Vec<u8>> {
    if id.is_nil() {
        return Err(Malformed::Form);
    }
    Ok(field(id.as_bytes()))
}

/// A composite public key that parses (SPEC §15.11).
pub(crate) fn key_field(bytes: &[u8]) -> Read<Vec<u8>> {
    VerifyingKey::from_bytes(bytes).ok_or(Malformed::Form)?;
    Ok(bytes.to_vec())
}

pub(crate) fn verifies(key: &[u8], context: &[u8], message: &[u8], signature: &[u8]) -> bool {
    match (VerifyingKey::from_bytes(key), Signature::from_bytes(signature)) {
        (Some(key), Some(signature)) => key.verify(context, message, &signature),
        _ => false,
    }
}

const WRAP: [Key; 3] = [Key::required("use"), Key::required("account"), Key::required("key")];

/// The identity wrap's plaintext, `KeyWrap` with `use` `identity`, unpadded.
pub fn identity_wrap_plaintext(account: Uuid, seed: &[u8; 32]) -> Read<String> {
    Ok(write(&Value::Object(vec![
        ("use".into(), Value::Str("identity".into())),
        ("account".into(), id_value(account)?),
        ("key".into(), b64url_value(seed)),
    ])))
}

/// The seed, only if the plaintext is exactly the writer's form for `account` and gives the
/// identity public key the server serves for it.
pub fn read_identity_wrap(bytes: &[u8], account: Uuid, served_key: &[u8]) -> Result<[u8; 32], Refused> {
    let value = read(bytes)?;
    let [kind, wrapped, key] = object(&value, &WRAP)?;
    one_of(present(kind)?, &["identity"])?;
    let wrapped = id(present(wrapped)?)?;
    let seed: [u8; 32] = b64url(present(key)?, Some(32))?.try_into().expect("32 bytes");
    if wrapped != account || SigningKey::from_seed(&seed).verifying_key().to_bytes() != served_key {
        return Err(Refused::Binding);
    }
    Ok(seed)
}

fn identity_slot<'a>(ids: &'a [Field<'a>; 1]) -> Slot<'a> {
    Slot { name: "identity-key", ids, rev: None }
}

pub fn seal_identity_wrap(master_key: &[u8; 32], account: Uuid, seed: &[u8; 32]) -> Result<EncryptedPair, Refused> {
    let plaintext = identity_wrap_plaintext(account, seed)?;
    seal_slot(&identity_slot(&[Field::Id(account)]), Under::Other(master_key), plaintext.as_bytes()).map_err(Refused::Pair)
}

pub fn open_identity_wrap(master_key: &[u8; 32], account: Uuid, served_key: &[u8], pair: &EncryptedPair) -> Result<[u8; 32], Refused> {
    match open_slot(&identity_slot(&[Field::Id(account)]), &Keys::Other(master_key), true, pair).map_err(Refused::Pair)? {
        Opened::V2(plaintext) => read_identity_wrap(&plaintext, account, served_key),
        _ => Err(Refused::Pair(crate::v2_pair::Refused::Marker)),
    }
}

/// An account member's device key seed in a project (SPEC §15.11).
pub fn device_key_seed(device_seed: &[u8; 32], project: Uuid) -> [u8; 32] {
    let mut seed = [0u8; 32];
    Hkdf::<Sha256>::new(Some(b"counted/v2/device-key"), device_seed)
        .expand(&field(project.as_bytes()), &mut seed)
        .expect("32 bytes is a valid HKDF-SHA256 length");
    seed
}

/// `signer` of SPEC §15.4.1 and §15.8.3: the hash that names a device key.
pub fn signer(public_key: &[u8]) -> [u8; 32] {
    Sha256::digest([field(b"counted/v2/signer"), field(public_key)].concat()).into()
}

/// A device certificate (SPEC §15.8.1).
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Cert {
    pub project: Uuid,
    pub account: Uuid,
    pub device_key: Vec<u8>,
    pub project_identity_key: Vec<u8>,
    pub ext: Vec<ExtEntry>,
}

const CERT_LABEL: &[u8] = b"counted/v2/device-cert";

pub fn cert_bytes(cert: &Cert) -> Read<Vec<u8>> {
    let bytes = [
        field(CERT_LABEL),
        id_field(cert.project)?,
        id_field(cert.account)?,
        field(&cert.device_key),
        field(&cert.project_identity_key),
        field(&ext_bytes(&cert.ext)?),
    ]
    .concat();
    read_cert(&bytes)?;
    Ok(bytes)
}

pub fn read_cert(bytes: &[u8]) -> Read<Cert> {
    let mut fields = Fields::new(bytes);
    fields.label(CERT_LABEL)?;
    let cert = Cert {
        project: uuid_field(fields.sized(16)?)?,
        account: uuid_field(fields.sized(16)?)?,
        device_key: key_field(fields.sized(PUBLIC_KEY_LENGTH)?)?,
        project_identity_key: key_field(fields.sized(PUBLIC_KEY_LENGTH)?)?,
        ext: read_ext_bytes(fields.any()?)?,
    };
    fields.end()?;
    Ok(cert)
}

pub fn cert_hash(cert: &[u8]) -> [u8; 32] {
    Sha256::new().chain_update(b"counted/v2/device-cert-hash").chain_update(field(cert)).finalize().into()
}

/// Accepts a certificate only if it parses, names `project` and `account`, is certified by
/// `project_identity_key` (the account's at that roster position) and its signature verifies.
pub fn verify_cert(cert: &[u8], cert_sig: &[u8], project: Uuid, account: Uuid, project_identity_key: &[u8]) -> Result<Cert, Refused> {
    let read = read_cert(cert)?;
    if read.project != project || read.account != account || read.project_identity_key != project_identity_key {
        return Err(Refused::Binding);
    }
    if !verifies(project_identity_key, IDENTITY_CONTEXT, cert, cert_sig) {
        return Err(Refused::Signature);
    }
    Ok(read)
}

/// A project identity certificate, `pcert` (SPEC §15.8.1); its bytes are `v2_shapes::pcert`.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Pcert {
    pub project: Uuid,
    pub account: Uuid,
    pub project_identity_key: Vec<u8>,
    pub account_identity_key: Vec<u8>,
    pub ext: Vec<ExtEntry>,
}

pub fn read_pcert(bytes: &[u8]) -> Read<Pcert> {
    let mut fields = Fields::new(bytes);
    fields.label(b"counted/v2/project-identity-cert")?;
    let pcert = Pcert {
        project: uuid_field(fields.sized(16)?)?,
        account: uuid_field(fields.sized(16)?)?,
        project_identity_key: key_field(fields.sized(PUBLIC_KEY_LENGTH)?)?,
        account_identity_key: key_field(fields.sized(PUBLIC_KEY_LENGTH)?)?,
        ext: read_ext_bytes(fields.any()?)?,
    };
    fields.end()?;
    Ok(pcert)
}

/// A member entry's project identity key counts as the account's only if `pcert` names the
/// entry's project, account and key and `pcert_sig` verifies under the account identity key the
/// device pinned, or on first sight the one served.
pub fn verify_pcert(pcert: &[u8], pcert_sig: &[u8], project: Uuid, account: Uuid, project_identity_key: &[u8], account_identity_key: &VerifyingKey) -> Result<Pcert, Refused> {
    let read = read_pcert(pcert)?;
    if read.project != project
        || read.account != account
        || read.project_identity_key != project_identity_key
        || read.account_identity_key != account_identity_key.to_bytes()
    {
        return Err(Refused::Binding);
    }
    let signature = Signature::from_bytes(pcert_sig).ok_or(Refused::Signature)?;
    if !account_identity_key.verify(PROJECT_IDENTITY_CONTEXT, pcert, &signature) {
        return Err(Refused::Signature);
    }
    Ok(read)
}

/// `keys_stmt` of SPEC §9.2, signed by the account identity key under `account-keys`.
pub fn keys_stmt(account: Uuid, x25519: &[u8], kem: &[u8], ext: &[ExtEntry]) -> Read<Vec<u8>> {
    if x25519.len() != 32 || kem.len() != shared::KEM_PUBLIC_KEY_LENGTH {
        return Err(Malformed::Form);
    }
    id_field(account)?;
    Ok(shared::account_keys::keys_stmt(account, x25519, kem, &ext_bytes(ext)?))
}

/// Whether a friend's served encryption keys may be taken: `keys_sig` verifies under the
/// identity key pinned for that friend.
pub fn account_keys_verify(account: Uuid, x25519: &[u8], kem: &[u8], ext: &[ExtEntry], keys_sig: &[u8], identity_key: &VerifyingKey) -> bool {
    let (Ok(stmt), Some(signature)) = (keys_stmt(account, x25519, kem, ext), Signature::from_bytes(keys_sig)) else {
        return false;
    };
    identity_key.verify(ACCOUNT_KEYS_CONTEXT, &stmt, &signature)
}

fn friend_digest(identity_key: &[u8]) -> [u8; 32] {
    Sha256::digest([field(b"counted/v2/friend-code"), field(identity_key)].concat()).into()
}

fn base32(bytes: &[u8]) -> String {
    let mut text = String::with_capacity((bytes.len() * 8).div_ceil(5));
    let (mut held, mut bits) = (0u16, 0u32);
    for byte in bytes {
        held = (held << 8) | u16::from(*byte);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            text.push(BASE32[usize::from((held >> bits) & 31)] as char);
        }
    }
    if bits > 0 {
        text.push(BASE32[usize::from((held << (5 - bits)) & 31)] as char);
    }
    text
}

/// The QR on a friend's row (SPEC §9.2, backlog 37.49 (b), 37.56 (b)): both parties' full digests,
/// sorted, so one scan checks both pins; never offered for sharing.
pub fn friend_qr(own_identity_key: &[u8], friend_identity_key: &[u8]) -> String {
    let mut both = [friend_digest(own_identity_key), friend_digest(friend_identity_key)];
    both.sort();
    friend_qr_text(&both)
}

pub(crate) fn friend_qr_text(both: &[[u8; 32]; 2]) -> String {
    format!("{FRIEND_QR_PREFIX}{}", base32(&both.concat()))
}

/// The two digests of a friend QR's text, read strictly so that one QR has one text (SPEC §9.2):
/// upper case only, 103 base32 characters, the 3 pad bits zero, the digests in order.
pub fn read_friend_qr(text: &str) -> Read<[[u8; 32]; 2]> {
    let symbols = text.strip_prefix(FRIEND_QR_PREFIX).ok_or(Malformed::Form)?.as_bytes();
    if symbols.len() != FRIEND_QR_LENGTH - FRIEND_QR_PREFIX.len() {
        return Err(Malformed::Form);
    }
    let mut bytes = [0u8; 64];
    let (mut held, mut bits, mut at) = (0u16, 0u32, 0usize);
    for symbol in symbols {
        let value = BASE32.iter().position(|c| c == symbol).ok_or(Malformed::Form)?;
        held = (held << 5) | value as u16;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            bytes[at] = (held >> bits) as u8;
            at += 1;
        }
    }
    if held & ((1 << bits) - 1) != 0 {
        return Err(Malformed::Padding);
    }
    let both = [bytes[..32].try_into().expect("32 bytes"), bytes[32..].try_into().expect("32 bytes")];
    if both[0] > both[1] {
        return Err(Malformed::Order);
    }
    Ok(both)
}

/// The 128-bit friend code of SPEC §9.2: 26 base32 characters grouped 5-5-5-5-6 with hyphens
/// (backlog 37.49 (b)).
pub fn friend_code(identity_key: &[u8]) -> String {
    let digest = friend_digest(identity_key);
    let bits = u128::from_be_bytes(digest[..16].try_into().expect("16 bytes"));
    let mut code = String::with_capacity(FRIEND_CODE_LENGTH + 4);
    for i in 0..FRIEND_CODE_LENGTH {
        if i > 0 && i % 5 == 0 && i < 25 {
            code.push('-');
        }
        let shift = 128 - 5 * (i as i32 + 1);
        let chunk = if shift >= 0 { bits >> shift } else { bits << -shift };
        code.push(BASE32[(chunk & 31) as usize] as char);
    }
    code
}

/// The account's format entry `F` (SPEC §15.5.1).
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct AccountFormat {
    pub account: Uuid,
    pub min: u16,
    pub ext: Vec<ExtEntry>,
}

const ACCOUNT_FORMAT_LABEL: &[u8] = b"counted/v2/account-format";

pub fn account_format_bytes(format: &AccountFormat) -> Read<Vec<u8>> {
    if format.min == 0 {
        return Err(Malformed::Range);
    }
    Ok([field(ACCOUNT_FORMAT_LABEL), id_field(format.account)?, field(&format.min.to_be_bytes()), field(&ext_bytes(&format.ext)?)].concat())
}

pub fn read_account_format(bytes: &[u8]) -> Read<AccountFormat> {
    let mut fields = Fields::new(bytes);
    fields.label(ACCOUNT_FORMAT_LABEL)?;
    let account = uuid_field(fields.sized(16)?)?;
    let min = u16::from_be_bytes(fields.array()?);
    let ext = read_ext_bytes(fields.any()?)?;
    fields.end()?;
    if min == 0 {
        return Err(Malformed::Range);
    }
    Ok(AccountFormat { account, min, ext })
}

/// The `min` a device pins from a served `F`: it verifies under the account's current identity key
/// and is not below the pinned one; the device pins the highest.
pub fn check_account_format(bytes: &[u8], signature: &[u8], account: Uuid, identity_key: &VerifyingKey, pinned: Option<u16>) -> Result<u16, Refused> {
    let format = read_account_format(bytes)?;
    if format.account != account {
        return Err(Refused::Binding);
    }
    let signature = Signature::from_bytes(signature).ok_or(Refused::Signature)?;
    if !identity_key.verify(FORMAT_CONTEXT, bytes, &signature) {
        return Err(Refused::Signature);
    }
    if pinned.is_some_and(|pinned| format.min < pinned) {
        return Err(Refused::Below);
    }
    Ok(format.min)
}

#[cfg(test)]
#[path = "v2_identity_tests.rs"]
mod tests;
