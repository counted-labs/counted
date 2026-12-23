//! Forward key epochs of SPEC §15.10: the keyring page (its plaintext, pair and `keyring_hash`),
//! the chain a device opens and the checks of §15.10.2, the key that opens a row (§15.10.3) and a
//! set-aside row's exception, what a removal reseals or sets aside (§15.10.6), the
//! switch rule with its repair and fork cases and the signed rotation entries that bind a chain
//! from the F2b floor (§15.10.4), the heads a switch and a self-heal write, the gap fill, the
//! rotation box with its device recipient, and the sealed `kep` of a v1 payload (§15.10.1).
//! Reference code for the §16 vectors; nothing in the app calls it yet.

use crate::crypto::claim_verifier;
use crate::v2_json::{array, b64, b64_value, b64url, b64url_value, ext_value, id, id_value, object, one_of, only_true, present, read, read_ext, string, uint, uint_value, write, ExtEntry, Key, Malformed, Value, EPOCHS, EXT, U16S};
use crate::v2_manifest::{check_carried, Carried, Entry, Link, Owner, Row, Stored};
use crate::v2_pair::{open_slot, seal_slot, seal_with, Field, Keys, Opened, Pick, Slot, Under};
use crate::v2_roster::{Refused as Walk, Roster, SELF_HEAL};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use sha2::{Digest, Sha256};
use shared::{EncryptedPair, HybridBox, MAX_PAYLOAD_LENGTH, V2_MARKER};
use std::collections::BTreeMap;
use std::ops::Range;
use uuid::Uuid;

pub const MAX_ENTRIES: usize = 512;
const MAX_EPOCH: u32 = i32::MAX as u32;
const ZERO: [u8; 32] = [0; 32];
const BOX_CONTEXT: &[u8] = b"counted-rotate-v1";

/// One entry of a page's `keys`: the key of an epoch, or a gap range marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Listed {
    Key(u32, [u8; 32]),
    Gap(u32, u32),
}

impl Listed {
    fn first(&self) -> u32 {
        match self {
            Listed::Key(epoch, _) | Listed::Gap(epoch, _) => *epoch,
        }
    }

    fn last(&self) -> u32 {
        match self {
            Listed::Key(epoch, _) | Listed::Gap(_, epoch) => *epoch,
        }
    }
}

/// A keyring page's plaintext (SPEC §15.10.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub project: Uuid,
    pub epoch: u32,
    pub live: u32,
    pub prev: Option<[u8; 32]>,
    pub keys: Vec<Listed>,
    pub ext: Vec<ExtEntry>,
}

/// What the request that writes a page sends in clear, and its AAD binds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clear {
    pub a: u32,
    pub prev: Option<[u8; 32]>,
    pub live: u32,
}

const PAGE: [Key; 7] = [Key::required("use"), Key::required("project"), Key::required("epoch"), Key::required("live"), Key::optional("prev"), Key::required("keys"), EXT];
const KEY_ENTRY: [Key; 2] = [Key::required("epoch"), Key::required("key")];
const GAP_ENTRY: [Key; 3] = [Key::required("from"), Key::required("to"), Key::required("gap")];

fn epoch_value(n: u32) -> Result<Value, Malformed> {
    uint_value(n.into(), EPOCHS)
}

fn epoch_of(value: Option<&Value>) -> Result<u32, Malformed> {
    Ok(uint(present(value)?, EPOCHS)? as u32)
}

fn key_of(value: Option<&Value>) -> Result<[u8; 32], Malformed> {
    Ok(b64url(present(value)?, Some(32))?.try_into().expect("32 bytes"))
}

impl Page {
    /// The page's first epoch a.
    pub fn a(&self) -> u32 {
        self.keys.first().map_or(self.epoch, Listed::first)
    }

    pub fn clear(&self) -> Clear {
        Clear { a: self.a(), prev: self.prev, live: self.live }
    }

    pub fn listed(&self, epoch: u32) -> Option<Listed> {
        self.keys.iter().copied().find(|listed| (listed.first()..=listed.last()).contains(&epoch))
    }

    /// Whether the page lists `epoch` as a key, its own epoch, whose key opens it, counted as one;
    /// `None` below its first epoch (SPEC §15.8.2 "The report", backlog 0.223 (b)).
    pub fn lists_key(&self, epoch: u32) -> Option<bool> {
        if epoch >= self.epoch {
            return Some(epoch == self.epoch);
        }
        self.listed(epoch).map(|listed| matches!(listed, Listed::Key(..)))
    }

    /// The plaintext, read back before it is returned.
    pub fn plaintext(&self) -> Result<String, Malformed> {
        let entry = |listed: &Listed| -> Result<Value, Malformed> {
            Ok(match listed {
                Listed::Key(epoch, key) => Value::Object(vec![("epoch".into(), epoch_value(*epoch)?), ("key".into(), b64url_value(key))]),
                Listed::Gap(from, to) => Value::Object(vec![("from".into(), epoch_value(*from)?), ("to".into(), epoch_value(*to)?), ("gap".into(), Value::Bool(true))]),
            })
        };
        let mut object = vec![
            ("use".into(), Value::Str("keyring".into())),
            ("project".into(), id_value(self.project)?),
            ("epoch".into(), epoch_value(self.epoch)?),
            ("live".into(), epoch_value(self.live)?),
        ];
        if let Some(prev) = &self.prev {
            object.push(("prev".into(), b64url_value(prev)));
        }
        object.push(("keys".into(), Value::Array(self.keys.iter().map(entry).collect::<Result<_, _>>()?)));
        if let Some(ext) = ext_value(&self.ext)? {
            object.push(("ext".into(), ext));
        }
        let text = write(&Value::Object(object));
        if &Page::read(text.as_bytes())? != self {
            return Err(Malformed::NotCanonical);
        }
        Ok(text)
    }

    /// The page's form: `keys` not empty, at most 512 entries, ascending and covering every epoch
    /// from a to `epoch` - 1 once, a marker only `true` and never empty, `live` not above `epoch`.
    pub fn read(bytes: &[u8]) -> Result<Page, Malformed> {
        let value = read(bytes)?;
        let [use_, project, epoch, live, prev, keys, ext] = object(&value, &PAGE)?;
        one_of(present(use_)?, &["keyring"])?;
        let page = Page {
            project: id(present(project)?)?,
            epoch: epoch_of(epoch)?,
            live: epoch_of(live)?,
            prev: prev.map(|prev| key_of(Some(prev))).transpose()?,
            keys: array(present(keys)?)?.iter().map(read_listed).collect::<Result<_, _>>()?,
            ext: ext.map(read_ext).transpose()?.unwrap_or_default(),
        };
        if page.keys.is_empty() || page.keys.len() > MAX_ENTRIES || page.live > page.epoch {
            return Err(Malformed::Range);
        }
        let mut next = page.a();
        for listed in &page.keys {
            if listed.first() != next || listed.last() < listed.first() {
                return Err(Malformed::Order);
            }
            next = listed.last() + 1;
        }
        if next != page.epoch {
            return Err(Malformed::Order);
        }
        Ok(page)
    }
}

fn read_listed(value: &Value) -> Result<Listed, Malformed> {
    let Value::Object(entries) = value else {
        return Err(Malformed::Type);
    };
    if entries.first().is_some_and(|(name, _)| name == "from") {
        let [from, to, gap] = object(value, &GAP_ENTRY)?;
        only_true(present(gap)?)?;
        return Ok(Listed::Gap(epoch_of(from)?, epoch_of(to)?));
    }
    let [epoch, key] = object(value, &KEY_ENTRY)?;
    Ok(Listed::Key(epoch_of(epoch)?, key_of(key)?))
}

/// Why a device refused a page, a chain or a candidate key.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Refused {
    Pair(crate::v2_pair::Refused),
    Malformed(Malformed),
    /// The decoded `ct` passes `MAX_PAYLOAD_LENGTH`.
    TooLarge,
    /// The plaintext names another project, epoch, a, `prev` or `live` than the pair and its AAD.
    Binding,
    /// A page the chain names was not served, or `prev` is absent where it must be or present
    /// where it must not.
    Missing,
    /// A served page whose `keyring_hash` is not the `prev` that named it, or whose `epoch` is not
    /// the first epoch of the page that named it.
    Prev,
    /// A key equal to the key that opens its page, or to another key of the chain.
    Equal,
    /// A gap marker no verified self-heal's gap run contains.
    Gap,
    /// `live` outside f to `epoch`, below the device's, or moved as the rules do not allow.
    Live,
    /// A listed key whose verifier is not the V_e its counted entry binds.
    Verifier,
    /// Check 1 or 2 of the switch rule: the candidate is the held key, or its epoch is not above
    /// the pin, or the head is not the candidate's epoch.
    Candidate,
    /// Check 4 before the F2b floor: the keyring does not list the held key at its epoch.
    Unlisted,
    /// Two keys for one epoch: a pinned key rewritten, a mismatch that is no repair, or a repair
    /// that reverts one the device made or followed.
    Fork,
    /// A served epoch, head or `live` below the device's pins: a server fault.
    Rewind,
    /// An entry chain that does not complete (SPEC §15.10.4): a server fault, never a self-heal.
    Chain(Walk),
}

impl From<Malformed> for Refused {
    fn from(malformed: Malformed) -> Self {
        Refused::Malformed(malformed)
    }
}

impl Refused {
    /// Whether this refusal is one a self-heal answers (SPEC §15.10.4): a key change whose entries
    /// verify and whose content does not. A chain that does not complete, a rewind and a fork are
    /// server faults or a link's matter.
    pub fn self_heals(&self) -> bool {
        !matches!(self, Refused::Chain(_) | Refused::Rewind | Refused::Fork | Refused::Candidate)
    }
}

fn page_ids(clear: &Clear) -> [Field<'_>; 3] {
    [Field::U32(clear.a), Field::Bytes(clear.prev.as_ref().map_or(&[][..], |prev| prev)), Field::U32(clear.live)]
}

pub fn seal_page(page: &Page, key: &[u8; 32]) -> Result<EncryptedPair, Refused> {
    let mut nonce = [0u8; 24];
    getrandom::getrandom(&mut nonce).expect("no CSPRNG available");
    seal_page_with(page, key, nonce)
}

pub(crate) fn seal_page_with(page: &Page, key: &[u8; 32], nonce: [u8; 24]) -> Result<EncryptedPair, Refused> {
    let clear = page.clear();
    let ids = page_ids(&clear);
    let under = Under::Project { project: page.project, epoch: page.epoch, key };
    seal_with(&Slot { name: "keyring", ids: &ids, rev: None }, under, page.plaintext()?.as_bytes(), nonce).map_err(Refused::Pair)
}

fn decoded(text: &str) -> Result<Vec<u8>, Refused> {
    let text = text.strip_prefix(V2_MARKER).ok_or(Refused::Pair(crate::v2_pair::Refused::Marker))?;
    STANDARD.decode(text).map_err(|_| Refused::Pair(crate::v2_pair::Refused::Base64))
}

/// The clear epoch in front of a project-key pair's commitment.
fn pair_epoch(pair: &EncryptedPair) -> Option<u32> {
    decoded(&pair.ct).ok()?.first_chunk::<4>().map(|epoch| u32::from_be_bytes(*epoch))
}

/// A page sealed at `epoch` under `key`, with the clear a, `prev` and `live` it was served with.
pub fn open_page(project: Uuid, epoch: u32, key: &[u8; 32], clear: &Clear, pair: &EncryptedPair) -> Result<Page, Refused> {
    if decoded(&pair.ct)?.len() > MAX_PAYLOAD_LENGTH {
        return Err(Refused::TooLarge);
    }
    let ids = page_ids(clear);
    let pick = |at: u32| if at == epoch { Pick::Key(*key) } else { Pick::Unreadable };
    let opened = open_slot(&Slot { name: "keyring", ids: &ids, rev: None }, &Keys::Project { project, pick: &pick }, true, pair).map_err(Refused::Pair)?;
    let Opened::V2(plaintext) = opened else {
        return Err(Refused::Pair(crate::v2_pair::Refused::Marker));
    };
    let page = Page::read(&plaintext)?;
    if page.project != project || page.epoch != epoch || page.clear() != *clear {
        return Err(Refused::Binding);
    }
    Ok(page)
}

/// `keyring_hash` over the decoded `ct` and nonce after their markers (SPEC §15.10.2).
pub fn keyring_hash(pair: &EncryptedPair) -> Result<[u8; 32], Refused> {
    let field = |bytes: &[u8]| [&(bytes.len() as u32).to_be_bytes()[..], bytes].concat();
    let (ct, nonce) = (decoded(&pair.ct)?, decoded(&pair.iv)?);
    Ok(Sha256::new().chain_update(b"counted/v2/keyring-hash").chain_update(field(&ct)).chain_update(field(&nonce)).finalize().into())
}

/// A head or page as served: the pair and its clear a, `prev` and `live`.
#[derive(Debug, Clone, PartialEq)]
pub struct Served {
    pub pair: EncryptedPair,
    pub clear: Clear,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Known {
    key: [u8; 32],
    held: bool,
}

/// What the switch rule takes as evidence for a chain (check 4).
pub enum Evidence<'a> {
    /// Before the F2b floor: the keyring lists the held key at the held epoch.
    Listing,
    /// From the F2b floor: the walked roster, whose counted rotation entries bind the chain.
    Roster(&'a Roster),
}

/// What a device knows of a project's keys (SPEC §15.10.3): its pin, f, `live`, every key it holds
/// or took from a page, the gap-marked epochs and the fills it took, the hash of every page it
/// opened and of the head of each epoch it held, and the key each repair replaced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keyring {
    project: Uuid,
    pin: u32,
    f: Option<u32>,
    live: u32,
    keys: BTreeMap<u32, Known>,
    gaps: Vec<(u32, u32)>,
    fills: BTreeMap<u32, [u8; 32]>,
    pages: BTreeMap<[u8; 32], Page>,
    heads: BTreeMap<u32, [u8; 32]>,
    repaired: BTreeMap<u32, [u8; 32]>,
    repairs_due: Vec<u32>,
}

/// What a device does with a row stored at an epoch (SPEC §15.10.3).
pub type Opens<'a> = &'a dyn Fn(u32, &[u8; 32]) -> bool;

/// Why a removal sets a row aside at its stored epoch, its entry carried (SPEC §15.10.6, backlog
/// 0.232 (b)): it does not open under its epoch's key, its epoch is one the removal's own head
/// marks as a gap, or it is below the previous `live`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aside {
    Junk,
    Gap,
    BelowLive,
}

/// A served row as a removal reads it: a v2 pair in its slot, or a v1 pair with the epoch the
/// server stores, if any, and whether its slot carries `kep` (SPEC §15.10.1).
pub enum Form<'a> {
    V2 { slot: &'a Slot<'a>, sig: Option<&'a EncryptedPair> },
    V1 { stored: Option<u32>, kep: bool },
}

/// What a removal's staged rewrite does with a served row (SPEC §15.10.6). `Ended`: the removed
/// member's own row in a membership slot, which the commit's closing tombstone ends unread
/// (backlog 0.234 (c)). `Follow`: an epoch above the device's, whose key it follows first.
#[derive(Debug, Clone, PartialEq)]
pub enum Staged {
    Resealed(EncryptedPair, Option<EncryptedPair>),
    Aside(Aside),
    Ended,
    Follow(u32),
}

/// A set-aside row opened through its carried entry (SPEC §15.10.2 "The one exception"), shown
/// marked as set aside: its plaintext and the carries its chain verified.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetAside {
    pub plaintext: Vec<u8>,
    pub carried: Carried,
}

/// The carried entry a set-aside row opens through: the entry the verified manifest at secret `s`
/// lists for its key, the chain served with the row, and the row's slot, ids, `rev` and `fmt`.
pub struct Through<'a> {
    pub listed: &'a Entry,
    pub s: u32,
    pub chain: &'a [Link],
    pub owner: Option<Owner<'a>>,
    pub row: Row<'a>,
    pub stored: Stored<'a>,
}

impl Keyring {
    /// A project whose key the device holds at `epoch` and that has no keyring: the one-key keyring.
    pub fn held(project: Uuid, epoch: u32, key: [u8; 32]) -> Keyring {
        Keyring {
            project,
            pin: epoch,
            f: None,
            live: 0,
            keys: BTreeMap::from([(epoch, Known { key, held: true })]),
            gaps: vec![],
            fills: BTreeMap::new(),
            pages: BTreeMap::new(),
            heads: BTreeMap::from([(epoch, ZERO)]),
            repaired: BTreeMap::new(),
            repairs_due: vec![],
        }
    }

    /// A fresh device given the key of `epoch` (escrow, a link or an invitation) with the head served
    /// with the project: the chain it is first served is a first sight (SPEC §15.7, §15.10.3).
    pub fn first_sight(project: Uuid, epoch: u32, key: [u8; 32], head: &Served, fetch: &dyn Fn(&[u8; 32]) -> Option<Served>, evidence: &Evidence, opens: Opens) -> Result<Keyring, Refused> {
        let empty = Keyring { pin: 0, keys: BTreeMap::new(), heads: BTreeMap::new(), ..Keyring::held(project, 0, ZERO) };
        empty.chain(epoch, key, head, fetch, evidence, opens)
    }

    pub fn pin(&self) -> u32 {
        self.pin
    }

    pub fn live(&self) -> u32 {
        self.live
    }

    pub fn f(&self) -> Option<u32> {
        self.f
    }

    /// The epochs whose listed key this device kept against a chain, for which it owes a repair.
    pub fn repairs_due(&self) -> &[u32] {
        &self.repairs_due
    }

    pub fn head_hash(&self, epoch: u32) -> Option<[u8; 32]> {
        self.heads.get(&epoch).copied()
    }

    /// The head of `epoch` this device opened, if it followed that epoch.
    pub fn head(&self, epoch: u32) -> Option<&Page> {
        self.heads.get(&epoch).and_then(|hash| self.pages.get(hash))
    }

    /// [`Page::lists_key`] through the head of `c` this device opened and the older pages it opened;
    /// `None` when it lacks one it needs.
    pub fn lists_key(&self, c: u32, epoch: u32) -> Option<bool> {
        let mut page = self.head(c)?;
        loop {
            if let Some(listed) = page.lists_key(epoch) {
                return Some(listed);
            }
            page = self.pages.get(&page.prev?)?;
        }
    }

    pub fn key(&self, epoch: u32) -> Option<[u8; 32]> {
        self.keys.get(&epoch).map(|known| known.key).or_else(|| self.fills.get(&epoch).copied())
    }

    fn marked(&self, epoch: u32) -> bool {
        self.gaps.iter().any(|(from, to)| (*from..=*to).contains(&epoch))
    }

    /// The key that opens a served row naming `epoch` (SPEC §15.10.3).
    pub fn pick(&self, epoch: u32) -> Pick {
        if epoch > self.pin {
            return Pick::Follow;
        }
        if epoch < self.live {
            return Pick::Unreadable;
        }
        self.key(epoch).map_or(Pick::Unreadable, Pick::Key)
    }

    /// The key for what the device itself cached or queued, `live` not applying.
    pub fn pick_own(&self, epoch: u32) -> Pick {
        if epoch > self.pin {
            return Pick::Follow;
        }
        self.key(epoch).map_or(Pick::Unreadable, Pick::Key)
    }

    /// The `live` of the head of `epoch` this device opened.
    pub fn live_at(&self, epoch: u32) -> Option<u32> {
        self.head(epoch).map(|page| page.live)
    }

    /// SPEC §15.10.2 "The one exception" (backlog 0.231 (b)): a served row at `epoch` below `live`
    /// opens only if `epoch` is at or above the `live` that the first removal whose head's `live`
    /// is above it moved from, as `live_at` gives that head's and the one before it (the heads this
    /// device opened, [`Keyring::live_at`], or the counted rotation entries binding them), the
    /// device holds that epoch's key or a fill, `open` opens the row with it and gives its
    /// plaintext and version hash (§15.4.1, a v1 row after its `kep` check), and the carried chain
    /// of `through` holds against them ([`check_carried`]). That removal is sought up to `live`
    /// only, so a row at or above `live` is no exception. `None` otherwise: unreadable.
    pub fn open_set_aside(&self, epoch: u32, live_at: impl Fn(u32) -> Option<u32>, through: &Through, k_entry: impl Fn(u32) -> Option<[u8; 32]>, open: impl FnOnce(&[u8; 32]) -> Option<(Vec<u8>, [u8; 32])>) -> Option<SetAside> {
        let removal = (epoch + 1..=self.live).find(|h| live_at(*h) == Some(*h))?;
        if live_at(removal - 1)? > epoch {
            return None;
        }
        let (plaintext, hash) = open(&self.key(epoch)?)?;
        let carried = check_carried(through.listed, through.s, through.chain, k_entry, through.owner.as_ref(), &through.row, &hash, &through.stored).ok()?;
        Some(SetAside { plaintext, carried })
    }

    /// SPEC §15.10.6 (backlog 0.232 (b)): what a removal at the next epoch m, under `k_m`, stages
    /// for a served row other than the project row and the removed participant's (8.5), the
    /// project's served `key_epoch` read as [`Keyring::served`]. `Ended` when `ends`, unread; above
    /// the pin `Follow` when `key_epoch` is above it too, else junk, a server fault (§15.10.7) that
    /// stalls no removal; set aside below this device's `live`, the previous one, at an epoch its
    /// chain marks as a gap with no key or fill held, which its head at m marks too
    /// ([`next_head`]), and as junk when the row, or a v2 blob's `sig` pair at its epoch
    /// (§15.4.1), does not open under its epoch's key, a v1 payload fails its `kep` check, or one
    /// of a slot that carries no `kep` names it, which every reader would refuse at m; else
    /// resealed at m: a v2 pair's plaintext in its slot with its `sig` pair's, a v1 payload with
    /// `kep` written as m when its slot carries it and it is a JSON object, else byte for byte.
    pub fn stage(&self, form: Form, pair: &EncryptedPair, ends: bool, key_epoch: u32, k_m: &[u8; 32]) -> Result<Staged, Refused> {
        let moved = self.served(key_epoch)?;
        if ends {
            return Ok(Staged::Ended);
        }
        let junk = Ok(Staged::Aside(Aside::Junk));
        let epoch = match form {
            Form::V2 { .. } => match pair_epoch(pair) {
                Some(epoch) => epoch,
                None => return junk,
            },
            Form::V1 { stored, .. } => self.v1_epoch(stored),
        };
        if epoch > self.pin {
            return if moved { Ok(Staged::Follow(epoch)) } else { junk };
        }
        if epoch < self.live {
            return Ok(Staged::Aside(Aside::BelowLive));
        }
        let Some(key) = self.key(epoch) else {
            return Ok(Staged::Aside(if self.marked(epoch) { Aside::Gap } else { Aside::Junk }));
        };
        let m = self.pin + 1;
        match form {
            Form::V2 { slot, sig } => {
                let pick = |at: u32| if at == epoch { Pick::Key(key) } else { Pick::Unreadable };
                let keys = Keys::Project { project: self.project, pick: &pick };
                let under = Under::Project { project: self.project, epoch: m, key: k_m };
                let sig_ids: Vec<Field> = [Field::Bytes(slot.name.as_bytes())].into_iter().chain(slot.ids.iter().copied()).collect();
                let sig_slot = Slot { name: "sig", ids: &sig_ids, rev: slot.rev };
                let Ok(Opened::V2(plaintext)) = open_slot(slot, &keys, true, pair) else {
                    return junk;
                };
                let sig_plain = match sig.map(|sig| open_slot(&sig_slot, &keys, true, sig)) {
                    None => None,
                    Some(Ok(Opened::V2(sig_plain))) => Some(sig_plain),
                    Some(_) => return junk,
                };
                let resealed = seal_slot(slot, under, &plaintext).map_err(Refused::Pair)?;
                let sig = sig_plain.map(|sig_plain| seal_slot(&sig_slot, under, &sig_plain)).transpose().map_err(Refused::Pair)?;
                Ok(Staged::Resealed(resealed, sig))
            }
            Form::V1 { stored, kep } => {
                let Ok(plaintext) = crate::crypto::decrypt_bytes(&key, pair) else {
                    return junk;
                };
                let text = std::str::from_utf8(&plaintext).ok();
                let names_kep = |text: &str| top_level(text).is_some_and(|(keys, _)| keys.iter().any(|(name, _)| name == "kep"));
                if text.is_some_and(|text| check_kep(text, epoch, kep, stored.is_some()).is_err() || (!kep && names_kep(text))) {
                    return junk;
                }
                let written = text.filter(|_| kep).and_then(|text| with_kep(text, m)).map_or(plaintext, String::into_bytes);
                crate::crypto::encrypt_bytes(k_m, &written).map(|pair| Staged::Resealed(pair, None)).map_err(|_| Refused::Pair(crate::v2_pair::Refused::Aead))
            }
        }
    }

    /// The epoch of a v1 row: the one the server stores, else f, else the held key's.
    pub fn v1_epoch(&self, stored: Option<u32>) -> u32 {
        stored.unwrap_or(self.f.unwrap_or(self.pin))
    }

    /// A served `key_epoch` below the pin, or a head of an epoch below it, is a server fault
    /// (SPEC §15.10.7); one above it is a key to follow.
    pub fn served(&self, key_epoch: u32) -> Result<bool, Refused> {
        if key_epoch < self.pin {
            return Err(Refused::Rewind);
        }
        Ok(key_epoch > self.pin)
    }

    /// The switch rule (SPEC §15.10.4): `key` for `epoch` from a candidate, with the head served
    /// under its token and the pages fetched by hash. The device's state is unchanged on refusal.
    pub fn follow(&mut self, epoch: u32, key: [u8; 32], head: &Served, fetch: &dyn Fn(&[u8; 32]) -> Option<Served>, evidence: &Evidence, opens: Opens) -> Result<(), Refused> {
        if epoch < self.pin {
            return Err(Refused::Rewind);
        }
        if epoch == self.pin || self.keys.get(&self.pin).is_some_and(|known| known.key == key) {
            return Err(Refused::Candidate);
        }
        *self = self.chain(epoch, key, head, fetch, evidence, opens)?;
        Ok(())
    }

    fn chain(&self, m: u32, k_m: [u8; 32], head: &Served, fetch: &dyn Fn(&[u8; 32]) -> Option<Served>, evidence: &Evidence, opens: Opens) -> Result<Keyring, Refused> {
        let fresh = self.keys.is_empty();
        let head_page = open_page(self.project, m, &k_m, &head.clear, &head.pair)?;
        let head_hash = keyring_hash(&head.pair)?;
        let mut pages = vec![(head_hash, head_page.clone(), k_m)];
        while let Some((_, page, _)) = pages.last() {
            let a = page.a();
            let Some(prev) = page.prev.filter(|prev| !self.pages.contains_key(prev)) else { break };
            let k_a = match page.listed(a) {
                Some(Listed::Key(_, key)) => key,
                _ => self.key(a).ok_or(Refused::Missing)?,
            };
            let served = fetch(&prev).ok_or(Refused::Missing)?;
            if keyring_hash(&served.pair)? != prev || pair_epoch(&served.pair) != Some(a) {
                return Err(Refused::Prev);
            }
            let older = open_page(self.project, a, &k_a, &served.clear, &served.pair)?;
            pages.push((prev, older, k_a));
        }
        let lowest = pages.last().map_or(m, |(_, page, _)| page.a());
        let f = self.f.unwrap_or(lowest);
        if pages.iter().any(|(_, page, _)| page.prev.is_some() != (page.a() > f)) {
            return Err(Refused::Missing);
        }
        if pages.iter().any(|(_, page, _)| page.live < f) {
            return Err(Refused::Live);
        }
        let one_step = m == self.pin + 1;
        if head_page.live < self.live || (!fresh && one_step && head_page.live != self.live && head_page.live != m) {
            return Err(Refused::Live);
        }

        let (verifiers, heals, signed_from) = match evidence {
            Evidence::Listing => (BTreeMap::new(), vec![], None),
            Evidence::Roster(roster) => {
                let (verifiers, heals) = self.walk(roster, m, &k_m, &head_hash, &head_page)?;
                (verifiers, heals, roster.first_signed())
            }
        };

        let mut listed: BTreeMap<u32, [u8; 32]> = BTreeMap::new();
        let mut gaps: Vec<(u32, u32)> = self.gaps.iter().copied().filter(|(_, to)| *to < lowest).collect();
        for (_, page, opener) in &pages {
            for entry in &page.keys {
                match *entry {
                    Listed::Key(epoch, key) => {
                        if key == *opener || listed.insert(epoch, key).is_some() {
                            return Err(Refused::Equal);
                        }
                    }
                    Listed::Gap(from, to) => {
                        let healed = |epoch: u32| heals.iter().any(|(at, run_from, run_to)| *at <= page.epoch && (*run_from..=*run_to).contains(&epoch));
                        if !(from..=to).all(healed) {
                            return Err(Refused::Gap);
                        }
                        gaps.push((from, to));
                    }
                }
            }
        }
        let mut all: Vec<[u8; 32]> = listed.values().copied().chain([k_m]).collect();
        all.extend(self.keys.iter().filter(|(epoch, _)| !listed.contains_key(epoch) && **epoch != m).map(|(_, known)| known.key));
        all.sort();
        if all.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(Refused::Equal);
        }
        if listed.iter().any(|(epoch, key)| verifiers.get(epoch).is_some_and(|v_e| claim_verifier(key) != *v_e)) {
            return Err(Refused::Verifier);
        }
        let listing_is_evidence = signed_from.is_none_or(|first| self.pin < first);
        if !fresh && listing_is_evidence {
            let held = self.keys.get(&self.pin).map(|known| known.key);
            if listed.get(&self.pin).copied() != held && self.pin >= lowest {
                return Err(Refused::Unlisted);
            }
        }

        let mut next = self.clone();
        next.repairs_due.clear();
        for (epoch, theirs) in &listed {
            let Some(ours) = self.keys.get(epoch).copied() else {
                next.keys.insert(*epoch, Known { key: *theirs, held: false });
                continue;
            };
            if ours.key == *theirs {
                continue;
            }
            match self.judge(*epoch, ours, *theirs, head_page.live, opens)? {
                Judged::KeepOurs => {}
                Judged::Repair => {
                    next.repaired.insert(*epoch, *theirs);
                    next.repairs_due.push(*epoch);
                }
                Judged::TakeTheirs => {
                    next.repaired.insert(*epoch, ours.key);
                    next.keys.insert(*epoch, Known { key: *theirs, held: false });
                }
            }
        }
        next.keys.insert(m, Known { key: k_m, held: true });
        next.pin = m;
        next.f = Some(f);
        next.live = head_page.live;
        next.gaps = gaps;
        next.heads.insert(m, head_hash);
        for (hash, page, _) in pages {
            next.pages.insert(hash, page);
        }
        Ok(next)
    }

    /// A key at `epoch` other than the device's: a fork at the pin, kept below `live`, else the
    /// repair case of SPEC §15.10.4, settled by trying the rows stored at `epoch` under both keys.
    fn judge(&self, epoch: u32, ours: Known, theirs: [u8; 32], live: u32, opens: Opens) -> Result<Judged, Refused> {
        if epoch == self.pin || self.repaired.get(&epoch) == Some(&theirs) {
            return Err(Refused::Fork);
        }
        if epoch < live {
            return Ok(Judged::KeepOurs);
        }
        if !self.pages.values().any(|page| page.listed(epoch) == Some(Listed::Key(epoch, ours.key))) {
            return Err(Refused::Fork);
        }
        match (opens(epoch, &ours.key), opens(epoch, &theirs)) {
            (true, true) => Err(Refused::Fork),
            (true, false) => Ok(Judged::Repair),
            (false, true) if !ours.held => Ok(Judged::TakeTheirs),
            (false, true) => Err(Refused::Fork),
            (false, false) if ours.held => Ok(Judged::Repair),
            (false, false) => Ok(Judged::TakeTheirs),
        }
    }

    /// The signed rotation entries that bind a chain (SPEC §15.10.4): the counted entry of `m`
    /// names the served head, its a, `prev`, `live` and V_m, and its tag verifies under K_m; the
    /// entries down to the pin are counted ones and the last names the head the device kept; a
    /// self-heal's gap run starts after the last key its head lists at or above its `live`. Below
    /// the first signed entry, check 4 is the listing of the held key. Returns the verifier of
    /// every epoch an entry binds and every self-heal's gap run with its epoch.
    #[allow(clippy::type_complexity)]
    fn walk(&self, roster: &Roster, m: u32, k_m: &[u8; 32], head_hash: &[u8; 32], head: &Page) -> Result<(BTreeMap<u32, [u8; 32]>, Vec<(u32, u32, u32)>), Refused> {
        let chain = Refused::Chain;
        let (_, entry, signed) = roster.rotation(m).ok_or(chain(Walk::Short))?;
        if entry.head_m != *head_hash || entry.live != head.live || entry.a != head.a() || entry.page_prev != head.prev {
            return Err(chain(Walk::Binding));
        }
        if !crate::v2_roster::confirms(k_m, signed) {
            return Err(chain(Walk::Tag));
        }
        if entry.v_m != claim_verifier(k_m) {
            return Err(Refused::Verifier);
        }
        let mut verifiers = BTreeMap::new();
        let mut heals = vec![];
        for (_, rotation, _) in roster.rotations() {
            verifiers.insert(rotation.m, rotation.v_m);
            if let Some((from, to)) = rotation.gap {
                heals.push((rotation.m, from, to));
            }
        }
        let first = roster.first_signed().expect("the entry of m");
        if self.pin >= first && !self.keys.is_empty() {
            let (_, lowest, _) = roster.rotation(self.pin + 1).ok_or(chain(Walk::Short))?;
            if self.heads.get(&self.pin).is_some_and(|kept| *kept != lowest.head_n) {
                return Err(chain(Walk::Prev));
            }
        }
        if let Some((from, _)) = entry.gap.filter(|_| entry.kind == SELF_HEAL) {
            let h = from.checked_sub(1).ok_or(chain(Walk::Gap))?;
            if !matches!(head.listed(h), Some(Listed::Key(..))) || h < head.live {
                return Err(chain(Walk::Gap));
            }
        }
        roster.anchored_in(|epoch| if epoch == m { Some(*k_m) } else { self.keys.get(&epoch).map(|known| known.key) }, m).map_err(chain)?;
        Ok((verifiers, heals))
    }

    /// A gap fill (SPEC §15.10.4), taken only for an epoch the chain marks as a gap and only if
    /// its key's verifier is V_e: the counted entry's, or before the first signed entry the
    /// previous verifier the server serves.
    pub fn take_fill(&mut self, epoch: u32, key: [u8; 32], v_e: &[u8; 32]) -> Result<(), Refused> {
        if !self.marked(epoch) {
            return Err(Refused::Gap);
        }
        if claim_verifier(&key) != *v_e {
            return Err(Refused::Verifier);
        }
        self.fills.insert(epoch, key);
        Ok(())
    }
}

enum Judged {
    KeepOurs,
    Repair,
    TakeTheirs,
}

/// The head a key change from `base` to `epoch` writes (SPEC §15.10.2, §15.10.4): the entries of
/// the head of `base`, each gap range split by the keys `known` gives, then the key of `base`,
/// then for a self-heal one gap range marker up to `epoch` - 1. When that passes 512 entries the
/// head of `base` is closed and named by `prev`.
pub fn next_head(project: Uuid, base: Option<(&Page, [u8; 32])>, k_base: [u8; 32], base_epoch: u32, epoch: u32, live: u32, known: &dyn Fn(u32) -> Option<[u8; 32]>) -> Page {
    let mut keys = vec![];
    for listed in base.map_or(&[][..], |(page, _)| &page.keys) {
        match *listed {
            Listed::Key(..) => keys.push(*listed),
            Listed::Gap(from, to) => {
                let mut run: Option<u32> = None;
                for at in from..=to {
                    match known(at) {
                        Some(key) => {
                            if let Some(start) = run.take() {
                                keys.push(Listed::Gap(start, at - 1));
                            }
                            keys.push(Listed::Key(at, key));
                        }
                        None => {
                            run.get_or_insert(at);
                        }
                    }
                }
                if let Some(start) = run {
                    keys.push(Listed::Gap(start, to));
                }
            }
        }
    }
    let mut tail = vec![Listed::Key(base_epoch, k_base)];
    if epoch > base_epoch + 1 {
        tail.push(Listed::Gap(base_epoch + 1, epoch - 1));
    }
    let (keys, prev) = match base {
        Some((page, _)) if keys.len() + tail.len() <= MAX_ENTRIES => ([keys, tail].concat(), page.prev),
        Some((_, hash)) => (tail, Some(hash)),
        None => (tail, None),
    };
    Page { project, epoch, live, prev, keys, ext: vec![] }
}

const FILL: [Key; 4] = [Key::required("use"), Key::required("project"), Key::required("epoch"), Key::required("key")];

/// A gap fill's plaintext (SPEC §15.10.4).
pub fn fill_plaintext(project: Uuid, epoch: u32, key: &[u8; 32]) -> Result<String, Malformed> {
    Ok(write(&Value::Object(vec![
        ("use".into(), Value::Str("fill".into())),
        ("project".into(), id_value(project)?),
        ("epoch".into(), epoch_value(epoch)?),
        ("key".into(), b64url_value(key)),
    ])))
}

pub(crate) fn seal_fill_with(project: Uuid, current: u32, k_current: &[u8; 32], epoch: u32, key: &[u8; 32], nonce: [u8; 24]) -> Result<EncryptedPair, Refused> {
    let ids = [Field::U32(epoch)];
    let under = Under::Project { project, epoch: current, key: k_current };
    seal_with(&Slot { name: "keyring-fill", ids: &ids, rev: None }, under, fill_plaintext(project, epoch, key)?.as_bytes(), nonce).map_err(Refused::Pair)
}

pub fn seal_fill(project: Uuid, current: u32, k_current: &[u8; 32], epoch: u32, key: &[u8; 32]) -> Result<EncryptedPair, Refused> {
    let mut nonce = [0u8; 24];
    getrandom::getrandom(&mut nonce).expect("no CSPRNG available");
    seal_fill_with(project, current, k_current, epoch, key, nonce)
}

/// The key a fill carries for `epoch`, read through the keyring like a row (`pick_own`).
pub fn open_fill(project: Uuid, epoch: u32, keyring: &Keyring, pair: &EncryptedPair) -> Result<[u8; 32], Refused> {
    let ids = [Field::U32(epoch)];
    let pick = |at: u32| keyring.pick_own(at);
    let Opened::V2(plaintext) = open_slot(&Slot { name: "keyring-fill", ids: &ids, rev: None }, &Keys::Project { project, pick: &pick }, true, pair).map_err(Refused::Pair)? else {
        return Err(Refused::Pair(crate::v2_pair::Refused::Marker));
    };
    let value = read(&plaintext)?;
    let [use_, named, at, key] = object(&value, &FILL)?;
    one_of(present(use_)?, &["fill"])?;
    if id(present(named)?)? != project || epoch_of(at)? != epoch {
        return Err(Refused::Binding);
    }
    Ok(key_of(key)?)
}

/// Whom a rotation box is for (SPEC §15.10.4): an account member, or a link-only member's device.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recipient {
    Account(Uuid),
    Device(Uuid),
}

impl Recipient {
    fn text(&self) -> Result<String, Malformed> {
        let (prefix, id) = match self {
            Recipient::Account(id) => ("", id),
            Recipient::Device(id) => ("device:", id),
        };
        if id.is_nil() {
            return Err(Malformed::Form);
        }
        Ok(format!("{prefix}{}", id.hyphenated()))
    }
}

const ROTATE: [Key; 6] = [Key::required("use"), Key::required("project"), Key::required("to"), Key::required("key_epoch"), Key::required("key"), Key::optional("min")];

/// The plaintext of a rotation box, `"min"` after `key` from the F2b floor (SPEC §15.5.2).
pub fn rotate_plaintext(project: Uuid, to: Recipient, epoch: u32, key: &[u8; 32], min: Option<u16>) -> Result<String, Malformed> {
    let mut object = vec![
        ("use".into(), Value::Str("rotate".into())),
        ("project".into(), id_value(project)?),
        ("to".into(), Value::Str(to.text()?)),
        ("key_epoch".into(), epoch_value(epoch)?),
        ("key".into(), b64_value(key)),
    ];
    if let Some(min) = min {
        object.push(("min".into(), uint_value(min.into(), U16S)?));
    }
    Ok(write(&Value::Object(object)))
}

/// The key a rotation box carries, opened only for this project, recipient and epoch; `min` 1
/// when it names none.
pub fn read_rotate(plaintext: &[u8], project: Uuid, me: Recipient, epoch: u32) -> Result<crate::v2_pair::Candidate, Refused> {
    let value = read(plaintext)?;
    let [use_, named, to, at, key, min] = object(&value, &ROTATE)?;
    one_of(present(use_)?, &["rotate"])?;
    if id(present(named)?)? != project || string(present(to)?)? != me.text()? || epoch_of(at)? != epoch {
        return Err(Refused::Binding);
    }
    let key: [u8; 32] = b64(present(key)?)?.try_into().map_err(|_| Malformed::Form)?;
    let min = min.map(|min| uint(min, U16S)).transpose()?.unwrap_or(1) as u16;
    Ok(crate::v2_pair::Candidate { key, min })
}

pub fn seal_rotate(x25519: &[u8], kem: &[u8], plaintext: &str) -> Option<HybridBox> {
    crate::hybrid::seal(x25519, kem, BOX_CONTEXT, plaintext.as_bytes())
}

pub fn open_rotate(x25519: &[u8; 32], kem_seed: &[u8; crate::hybrid::KEM_SEED_LENGTH], sealed: &HybridBox, project: Uuid, me: Recipient, epoch: u32) -> Result<crate::v2_pair::Candidate, Refused> {
    let plaintext = crate::hybrid::open(x25519, kem_seed, BOX_CONTEXT, sealed).ok_or(Refused::Binding)?;
    read_rotate(&plaintext, project, me, epoch)
}

/// `box_hash` over the four columns a box is stored as (SPEC §15.10.4).
pub fn box_hash(sealed: &HybridBox) -> [u8; 32] {
    let field = |bytes: &[u8]| [&(bytes.len() as u32).to_be_bytes()[..], bytes].concat();
    Sha256::new()
        .chain_update(b"counted/v2/box-hash")
        .chain_update(field(&sealed.ephemeral))
        .chain_update(field(&sealed.kem_ct))
        .chain_update(field(&sealed.nonce))
        .chain_update(field(&sealed.ct))
        .finalize()
        .into()
}

/// Why a v1 payload is unreadable under the `kep` rules of SPEC §15.10.1.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Kep {
    /// `kep` names another epoch than the key that opened the pair.
    Other,
    /// `kep` not an integer in plain decimal from 0 to 2^31 - 1, named twice, or in an object that is no JSON.
    Form,
    /// No `kep` in an object payload of a slot that carries it, in a row served with a stored epoch.
    Absent,
}

fn skip_space(bytes: &[u8], mut at: usize) -> usize {
    while bytes.get(at).is_some_and(|b| matches!(b, b' ' | b'\t' | b'\n' | b'\r')) {
        at += 1;
    }
    at
}

fn string_end(bytes: &[u8], mut at: usize) -> usize {
    at += 1;
    while bytes[at] != b'"' {
        at += if bytes[at] == b'\\' { 2 } else { 1 };
    }
    at + 1
}

fn value_end(bytes: &[u8], at: usize) -> usize {
    match bytes[at] {
        b'"' => string_end(bytes, at),
        b'{' | b'[' => {
            let (mut depth, mut i) = (0usize, at);
            loop {
                match bytes[i] {
                    b'"' => {
                        i = string_end(bytes, i);
                        continue;
                    }
                    b'{' | b'[' => depth += 1,
                    b'}' | b']' => {
                        depth -= 1;
                        if depth == 0 {
                            return i + 1;
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
        }
        _ => {
            let mut i = at;
            while !matches!(bytes.get(i), None | Some(b',' | b'}' | b']' | b' ' | b'\t' | b'\n' | b'\r')) {
                i += 1;
            }
            i
        }
    }
}

type TopLevel = Vec<(String, Range<usize>)>;

/// Every top-level key of a JSON object with the byte range of its value, duplicates kept, and
/// the position of its closing brace; `None` when the text is no JSON object.
fn top_level(text: &str) -> Option<(TopLevel, usize)> {
    serde_json::from_str::<serde::de::IgnoredAny>(text).ok()?;
    let bytes = text.as_bytes();
    let mut at = skip_space(bytes, 0);
    if bytes.get(at) != Some(&b'{') {
        return None;
    }
    at += 1;
    let mut keys = vec![];
    loop {
        at = skip_space(bytes, at);
        match bytes[at] {
            b'}' => return Some((keys, at)),
            b',' => at = skip_space(bytes, at + 1),
            _ => {}
        }
        let key_end = string_end(bytes, at);
        let key: String = serde_json::from_str(&text[at..key_end]).ok()?;
        at = skip_space(bytes, skip_space(bytes, key_end) + 1);
        let end = value_end(bytes, at);
        keys.push((key, at..end));
        at = end;
    }
}

/// `kep` written as `epoch` (SPEC §15.10.1): its value replaced in place when the payload names
/// it, else `,"kep":<epoch>` inserted before the closing brace, every other byte kept, then padded
/// again. `None` for a payload that is no JSON object, which is resealed byte for byte.
pub fn with_kep(plaintext: &str, epoch: u32) -> Option<String> {
    if epoch > MAX_EPOCH {
        return None;
    }
    let text = plaintext.trim_end_matches(' ');
    let (keys, close) = top_level(text)?;
    let written = match keys.iter().find(|(name, _)| name == "kep") {
        Some((_, range)) => format!("{}{epoch}{}", &text[..range.start], &text[range.end..]),
        None => {
            let comma = if keys.is_empty() { "" } else { "," };
            format!("{}{comma}\"kep\":{epoch}{}", &text[..close], &text[close..])
        }
    };
    Some(shared::pad_json(written))
}

/// The `kep` check of a v1 payload that opened under the key of `epoch` (SPEC §15.10.1).
/// `carries`: the slot is one that carries `kep`; `stored`: the row was served with a stored epoch.
pub fn check_kep(plaintext: &str, epoch: u32, carries: bool, stored: bool) -> Result<(), Kep> {
    let Some((keys, _)) = top_level(plaintext) else {
        return if plaintext.trim_start().starts_with('{') { Err(Kep::Form) } else { Ok(()) };
    };
    let mut keps = keys.iter().filter(|(name, _)| name == "kep");
    match (keps.next(), keps.next()) {
        (Some(_), Some(_)) => Err(Kep::Form),
        (Some((_, range)), None) => {
            let text = &plaintext[range.clone()];
            let plain = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()) && (text == "0" || !text.starts_with('0'));
            let named: u32 = plain.then(|| text.parse().ok()).flatten().filter(|n| *n <= MAX_EPOCH).ok_or(Kep::Form)?;
            if named != epoch {
                return Err(Kep::Other);
            }
            Ok(())
        }
        (None, _) if carries && stored => Err(Kep::Absent),
        (None, _) => Ok(()),
    }
}

#[cfg(test)]
#[path = "v2_keyring_tests.rs"]
mod tests;
