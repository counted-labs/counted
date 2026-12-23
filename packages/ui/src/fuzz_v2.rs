//! Entry points for the format v2 targets of `packages/ui/fuzz` (SPEC §15.10.10, backlog 37.10):
//! every v2 reader a device runs on bytes the server serves or a key holder writes. Besides no
//! panic, whatever a reader with a writer accepts is written back to the same bytes, and the
//! manifest's and the keyring's checks keep the invariants their property tests state. Each
//! returns whether the input was accepted, so a test can check that every seed is.

use crate::v2_json::{ext_bytes, ext_value, read, read_ext, read_ext_bytes, read_padded, write, write_padded};
use crate::v2_keyring::{check_kep, keyring_hash, open_page, with_kep, Clear, Evidence, Kep, Keyring, Listed, Page, Recipient, Served};
use crate::v2_manifest::{self as manifest, Manifest, Tree};
use crate::v2_pair::{seal_with, Field, Slot, Under};
use crate::v2_shapes::{self as shapes, RosterSealed};
use shared::composite_sig::{SigningKey, VerifyingKey};
use std::collections::BTreeMap;
use std::fmt::Debug;
use std::sync::OnceLock;
use uuid::Uuid;

const PROJECT: Uuid = Uuid::from_u128(1);
const ACCOUNT: Uuid = Uuid::from_u128(0xc);
const DEVICE: Uuid = Uuid::from_u128(0xd);
const NONCE: [u8; 24] = [0x05; 24];
const ESCROW_KEY: [u8; 32] = [0x07; 32];
const SEPARATOR: u8 = 0xff;

struct Fixed {
    identity: VerifyingKey,
    identity_bytes: Vec<u8>,
    c_p: [u8; 32],
}

/// The account identity key and `c_P` of the §16 "Payload shapes" vectors.
fn fixed() -> &'static Fixed {
    static FIXED: OnceLock<Fixed> = OnceLock::new();
    FIXED.get_or_init(|| {
        let identity = SigningKey::from_seed(&[0x12; 32]).verifying_key();
        let rpk = shared::recovery_sign::rpk(&[0x1a; 32], ACCOUNT, 0);
        Fixed { identity_bytes: identity.to_bytes(), identity, c_p: shared::recovery_sign::commitment(PROJECT, &rpk) }
    })
}

/// The key of epoch `e` in the §16 "Pages" vector: `u32_be(e)` eight times.
pub(crate) fn epoch_key(e: u32) -> [u8; 32] {
    e.to_be_bytes().repeat(8).try_into().expect("32 bytes")
}

fn written_back<T, E: Debug>(bytes: &[u8], read: Result<T, impl Debug>, write: impl Fn(&T) -> Result<String, E>) -> bool {
    let Ok(value) = read else { return false };
    let written = write(&value).expect("a writer takes what its reader accepts");
    assert_eq!(written.as_bytes(), bytes, "a reader accepts only the writer's bytes");
    true
}

fn written_back_bytes<T, E: Debug>(bytes: &[u8], read: Result<T, impl Debug>, write: impl Fn(&T) -> Result<Vec<u8>, E>) -> bool {
    let Ok(value) = read else { return false };
    assert_eq!(write(&value).expect("a writer takes what its reader accepts"), bytes, "a reader accepts only the writer's bytes");
    true
}

/// The JSON plaintexts: the first byte picks the reader (`mode % 16`) and, for the member entry's
/// sealed part and the rotation box, whose they are (`mode / 16`); with mode 4 the low bit of
/// `mode / 16` picks a payment-method copy over a participant.
pub fn plaintext(data: &[u8]) -> bool {
    let Some((&mode, bytes)) = data.split_first() else { return false };
    let bit = |n: u8| (mode >> 4) & (1 << n) != 0;
    match mode % 16 {
        0 => {
            let read = read(bytes);
            if let Ok(value) = &read {
                assert_eq!(crate::v2_json::read(write(value).as_bytes()).as_ref(), Ok(value));
            }
            written_back(bytes, read, |value| Ok::<_, ()>(write(value)))
        }
        1 => written_back(bytes, read_padded(bytes), |value| Ok::<_, ()>(write_padded(value))),
        2 => {
            let Ok(value) = read(bytes) else { return false };
            let Ok(entries) = read_ext(&value) else { return false };
            assert_eq!(ext_value(&entries), Ok(Some(value)));
            true
        }
        3 => written_back(bytes, shapes::read_project(bytes), shapes::write_project),
        4 if bit(0) => written_back(bytes, shapes::read_payment_copy(bytes), shapes::write_payment_copy),
        4 => written_back(bytes, shapes::read_participant(bytes), shapes::write_participant),
        5 => written_back(bytes, shapes::read_expense(bytes), shapes::write_expense),
        6 => written_back(bytes, shapes::read_rule(bytes), shapes::write_rule),
        7 => written_back(bytes, shapes::read_history(bytes), shapes::write_history),
        8 => written_back(bytes, shapes::read_device_list(bytes), shapes::write_device_list),
        9 => {
            let c_p = fixed().c_p;
            let entry = shapes::Entry { project: PROJECT, account_member: bit(0), c_p: bit(1).then_some(&c_p) };
            written_back(bytes, shapes::read_roster_sealed(bytes, entry), |sealed: &RosterSealed| shapes::write_roster_sealed(sealed, entry))
        }
        10 => {
            let identity = &fixed().identity;
            written_back(bytes, shapes::read_recovery_record(bytes, ACCOUNT, identity), |record| shapes::write_recovery_record(record, ACCOUNT, identity))
        }
        11 => written_back(bytes, crate::v2_identity::read_identity_wrap(bytes, ACCOUNT, &fixed().identity_bytes), |seed| crate::v2_identity::identity_wrap_plaintext(ACCOUNT, seed)),
        12 => {
            let me = if bit(0) { Recipient::Device(DEVICE) } else { Recipient::Account(ACCOUNT) };
            let Ok(candidate) = crate::v2_keyring::read_rotate(bytes, PROJECT, me, 2) else { return false };
            let with_min = crate::v2_keyring::rotate_plaintext(PROJECT, me, 2, &candidate.key, Some(candidate.min)).expect("a writer takes what its reader accepts");
            let without = crate::v2_keyring::rotate_plaintext(PROJECT, me, 2, &candidate.key, None).expect("a writer takes what its reader accepts");
            assert!(with_min.as_bytes() == bytes || (candidate.min == 1 && without.as_bytes() == bytes), "a reader accepts only the writer's bytes");
            true
        }
        13 => {
            let ids = [Field::Id(PROJECT), Field::U32(2)];
            let Ok(pair) = seal_with(&Slot { name: "escrow", ids: &ids, rev: None }, Under::Other(&ESCROW_KEY), bytes, NONCE) else { return false };
            crate::v2_pair::open_escrow(&ESCROW_KEY, PROJECT, 2, &pair).is_ok()
        }
        14 => std::str::from_utf8(bytes).ok().and_then(crate::v2_pair::link_candidate).is_some(),
        _ => {
            let Ok(text) = std::str::from_utf8(bytes) else { return false };
            let Ok(both) = crate::v2_identity::read_friend_qr(text) else { return false };
            assert_eq!(crate::v2_identity::friend_qr_text(&both), text, "a reader accepts only the writer's text");
            true
        }
    }
}

/// The binary encodings of `field()`s: the first byte picks the reader (`mode % 8`).
pub fn fields(data: &[u8]) -> bool {
    use crate::v2_identity::{account_format_bytes, cert_bytes, read_account_format, read_cert, read_pcert};
    let Some((&mode, bytes)) = data.split_first() else { return false };
    match mode % 8 {
        0 => written_back_bytes(bytes, crate::v2_roster::Entry::read(bytes), crate::v2_roster::Entry::bytes),
        1 => written_back_bytes(bytes, crate::v2_roster::read_vouch(bytes), crate::v2_roster::vouch_bytes),
        2 => written_back_bytes(bytes, read_cert(bytes), cert_bytes),
        3 => written_back_bytes(bytes, read_pcert(bytes), |p| shapes::pcert(p.project, p.account, &p.project_identity_key, &p.account_identity_key, &p.ext)),
        4 => written_back_bytes(bytes, read_account_format(bytes), account_format_bytes),
        5 => written_back_bytes(bytes, crate::v2_sig::read_sig_plain(bytes), crate::v2_sig::sig_plain_bytes),
        6 => written_back_bytes(bytes, read_ext_bytes(bytes), |entries| ext_bytes(entries)),
        _ => written_back_bytes(bytes, manifest::Entry::parse(bytes), |entry| Ok::<_, ()>(entry.bytes())),
    }
}

/// `[len u8][bytes]` repeated; a last chunk cut short keeps what is left.
fn chunks(mut rest: &[u8]) -> Vec<&[u8]> {
    let mut out = Vec::new();
    while let Some((&len, tail)) = rest.split_first() {
        let (chunk, after) = tail.split_at(usize::from(len).min(tail.len()));
        out.push(chunk);
        rest = after;
    }
    out
}

fn honest(entries: impl IntoIterator<Item = manifest::Entry>) -> (Manifest, Vec<manifest::Entry>) {
    let set: BTreeMap<[u8; 32], manifest::Entry> = entries.into_iter().map(|entry| (entry.key(), entry)).collect();
    let sorted: Vec<manifest::Entry> = set.into_values().collect();
    let root = manifest::root(&sorted).expect("ascending by key");
    (Manifest { project: PROJECT, epoch: 1, s: 1, mepoch: 1, count: sorted.len() as u64, root, ext: vec![] }, sorted)
}

fn ascending(entries: &[manifest::Entry]) -> bool {
    entries.windows(2).all(|pair| pair[0].key() < pair[1].key())
}

/// A list of entries, `[len u8][bytes]` each, after a mode byte: each entry written back, the
/// list read whole and as a delta after the first `mode` entries against the manifest of what it
/// holds, by the reader and by the `Tree` a device keeps, which must agree; every way to an entry
/// or to the key of `mode` checked against that root; then the manifest check on a manifest made
/// of the input; each entry carried; an anchor below the current epoch checked against its window
/// and key by the bits of `mode` (SPEC §15.8.2, backlog 0.210 (viii), (xi)).
pub fn manifest(data: &[u8]) -> bool {
    let Some((&mode, rest)) = data.split_first() else { return false };
    let list: Vec<Vec<u8>> = chunks(rest).into_iter().map(<[u8]>::to_vec).collect();
    let parsed: Vec<Option<manifest::Entry>> = list.iter().map(|bytes| manifest::Entry::parse(bytes).ok()).collect();
    for (bytes, entry) in list.iter().zip(&parsed) {
        if let Some(entry) = entry {
            assert_eq!(&entry.bytes(), bytes, "an entry parses only from its own bytes");
        }
        let carried = manifest::Entry::carried(&epoch_key(3), bytes);
        assert_eq!(carried.as_ref().ok().map(|carried| (carried.key(), carried.rev, carried.fmt)), entry.as_ref().map(|entry| (entry.key(), entry.rev, entry.fmt)), "a carry keeps its entry's key, rev and fmt");
        if let Ok(carried) = carried {
            assert_eq!(carried.mac, manifest::carried_mac(&epoch_key(3), bytes));
            assert_eq!(manifest::Entry::parse(&carried.bytes()).as_ref(), Ok(&carried));
        }
    }
    let all_parse = parsed.iter().all(Option::is_some);
    let entries: Vec<manifest::Entry> = parsed.iter().flatten().cloned().collect();

    let (whole, sorted) = honest(entries.clone());
    let read = manifest::read_list(&whole, &list);
    let tree = Tree::read_list(&whole, &list);
    assert_eq!(read.is_ok(), all_parse && ascending(&entries), "{read:?}");
    assert_eq!(read.as_ref().ok(), tree.as_ref().ok().map(Tree::entries).as_ref());

    let split = usize::from(mode) % (list.len() + 1);
    let kept: Vec<manifest::Entry> = parsed[..split].iter().flatten().cloned().collect();
    if let Ok(mut kept_tree) = Tree::new(&kept) {
        let delta_parsed: Vec<manifest::Entry> = parsed[split..].iter().flatten().cloned().collect();
        let (after, _) = honest(kept.iter().cloned().chain(delta_parsed.iter().cloned()));
        let applied = manifest::apply_delta(&kept, manifest::Answer::Delta(&list[split..]), &after);
        let delta_ok = parsed[split..].iter().all(Option::is_some) && ascending(&delta_parsed);
        assert_eq!(applied.is_ok(), delta_ok, "{applied:?}");
        let before = (kept_tree.root(), kept_tree.count());
        let by_tree = kept_tree.apply_delta(manifest::Answer::Delta(&list[split..]), &after);
        assert_eq!(applied.is_ok(), by_tree.is_ok());
        match applied {
            Ok(applied) => assert_eq!((applied, kept_tree.root(), kept_tree.count()), (kept_tree.entries(), after.root, after.count)),
            Err(_) => assert_eq!((kept_tree.root(), kept_tree.count()), before, "a refused delta leaves the tree as it was"),
        }
    }

    let other = manifest::key("expense", Some(Uuid::from_u128(u128::from(mode) + 1).into()));
    for key in sorted.iter().map(manifest::Entry::key).chain([other]) {
        let way = manifest::way(&sorted, &key).expect("ascending by key");
        match sorted.iter().find(|entry| entry.key() == key) {
            Some(entry) => assert_eq!(manifest::check_path(&whole.root, &key, &way).as_ref(), Ok(entry)),
            None => assert_eq!(manifest::check_absent(&whole.root, &key, &way), Ok(())),
        }
    }
    if let Some(way) = list.last() {
        if let Ok(entry) = manifest::check_path(&whole.root, &other, way) {
            assert!(entry.key() == other && sorted.contains(&entry), "a path proves only a listed entry");
        }
        if manifest::check_absent(&whole.root, &other, way).is_ok() {
            assert!(sorted.iter().all(|entry| entry.key() != other), "an absent proves only an unlisted key");
        }
        let served = Manifest { project: PROJECT, epoch: u32::from(mode % 4), mepoch: u64::from(mode / 4), ext: way.clone(), ..whole.clone() };
        let mac = if mode % 2 == 0 { served.mac(&epoch_key(2)) } else { list.first().and_then(|first| first.get(..32)).and_then(|mac| mac.try_into().ok()).unwrap_or_default() };
        let pinned = Some(manifest::Pin { epoch: 2, mepoch: 3, mac: [mode; 32], ext: vec![] });
        if let Ok(manifest::Checked::Pin(pin)) = manifest::check_manifest(pinned, None, PROJECT, 2, &epoch_key(2), &served, &mac) {
            assert_eq!(pin, manifest::Pin { epoch: served.epoch, mepoch: served.mepoch, mac, ext: served.ext.clone() });
        }
    }
    let anchor = Manifest { project: PROJECT, epoch: 1, mepoch: u64::from(mode % 16), ext: vec![], ..whole.clone() };
    let (open, key) = (mode & 0x10 == 0, (mode & 0x20 == 0).then(|| epoch_key(1)));
    let anchor_mac = if mode & 0x40 == 0 { anchor.mac(&epoch_key(1)) } else { anchor.mac(&epoch_key(2)) };
    let pinned = (mode & 0x80 != 0).then_some(manifest::Pin { epoch: 1, mepoch: 3, mac: [mode; 32], ext: vec![] });
    match manifest::check_anchor(pinned.clone(), None, PROJECT, 2, Some(1), key.as_ref(), &anchor, &anchor_mac, open) {
        Ok(manifest::Checked::Pin(pin)) => assert!(open && key.is_some() && pin == manifest::Pin { epoch: 1, mepoch: anchor.mepoch, mac: anchor_mac, ext: vec![] }),
        Ok(manifest::Checked::Window) => assert!(open && key.is_none() && anchor.mepoch >= 1 && pinned.is_none_or(|pin| anchor.mepoch > pin.mepoch)),
        Ok(checked) => panic!("{checked:?}"),
        Err(manifest::Refused::Rollback | manifest::Refused::Fork) => assert!(open && pinned.is_some_and(|pin| anchor.mepoch <= pin.mepoch), "below or at the pin, with or without the key"),
        Err(refused) => assert!(!open || anchor.mepoch == 0 || (key.is_some() && refused != manifest::Refused::Epoch), "{refused:?}"),
    }
    read.is_ok()
}

fn page_fields(clear: &Clear) -> [Field<'_>; 3] {
    [Field::U32(clear.a), Field::Bytes(clear.prev.as_ref().map_or(&[][..], |prev| prev)), Field::U32(clear.live)]
}

fn sealed_page(project: Uuid, epoch: u32, clear: Clear, plaintext: &[u8]) -> Option<Served> {
    let ids = page_fields(&clear);
    let under = Under::Project { project, epoch, key: &epoch_key(epoch) };
    let pair = seal_with(&Slot { name: "keyring", ids: &ids, rev: None }, under, plaintext, NONCE).ok()?;
    Some(Served { pair, clear })
}

/// The keyring: the first byte picks a page's reader and opener (`mode % 3` 0), a key change
/// (1) or the `kep` of a v1 payload (2). See [`keyring_chain`] and [`kep`].
pub fn keyring(data: &[u8]) -> bool {
    let Some((&mode, rest)) = data.split_first() else { return false };
    match mode % 3 {
        0 => keyring_page(rest),
        1 => keyring_chain(mode / 3 % 2 == 1, rest),
        _ => kep(rest),
    }
}

/// A page's plaintext, read and written back, then sealed under the key of its epoch and opened.
fn keyring_page(text: &[u8]) -> bool {
    let read = Page::read(text);
    if let Ok(page) = &read {
        assert_eq!(page.plaintext().as_deref().map(str::as_bytes), Ok(text), "a reader accepts only the writer's bytes");
    }
    let (project, epoch, clear) = read.as_ref().map_or((PROJECT, 1, Clear { a: 0, prev: None, live: 0 }), |page| (page.project, page.epoch, page.clear()));
    if let Some(served) = sealed_page(project, epoch, clear, text) {
        let opened = open_page(project, epoch, &epoch_key(epoch), &clear, &served.pair);
        assert_eq!(opened.ok(), read.clone().ok());
        assert!(keyring_hash(&served.pair).is_ok());
    }
    read.is_ok()
}

/// A device at pin `control[0]` (or a fresh one) follows a head and the older pages it names,
/// up to four plaintexts after the control bytes, each after a 0xff (no byte of UTF-8). The key
/// of epoch e is [`epoch_key`]; a page that reads takes the project, and its `prev` the hash of
/// the page sealed below it unless `control[2]` is odd, and is sealed under the key the page
/// above lists at its a; `control[1]` says which rows open under which key. Refused, the device
/// is unchanged; accepted, it is pinned at the head's epoch with its key, keeps its held key
/// and never lowers `live`.
fn keyring_chain(fresh: bool, rest: &[u8]) -> bool {
    let mut parts = rest.split(|&b| b == SEPARATOR);
    let control = parts.next().unwrap_or_default();
    let texts: Vec<&[u8]> = parts.take(4).collect();
    let byte = |i: usize| control.get(i).copied().unwrap_or(0);
    let (pin, rows, keep_prev) = (u32::from(byte(0)), byte(1), byte(2) % 2 == 1);
    if texts.is_empty() {
        return false;
    }
    let mut pages: Vec<Result<Page, &[u8]>> = texts.iter().map(|text| Page::read(text).map_err(|_| *text)).collect();
    for page in pages.iter_mut().flatten() {
        page.project = PROJECT;
    }
    let m = match &pages[0] {
        Ok(page) => page.epoch,
        Err(_) => pin + 1 + u32::from(byte(3) % 4),
    };
    let mut openers = vec![(m, epoch_key(m))];
    while let Some(Ok(page)) = pages.get(openers.len() - 1).filter(|_| openers.len() < pages.len()) {
        let a = page.a();
        let key = match page.listed(a) {
            Some(Listed::Key(_, key)) => key,
            _ => epoch_key(a),
        };
        openers.push((a, key));
    }
    pages.truncate(openers.len());

    let mut served = Vec::new();
    let mut below: Option<[u8; 32]> = None;
    for (page, &(epoch, key)) in pages.iter_mut().zip(&openers).rev() {
        let (text, clear) = match page {
            Ok(page) => {
                if !keep_prev && page.prev.is_some() && below.is_some() {
                    page.prev = below;
                }
                let Ok(text) = page.plaintext() else { return false };
                (text.into_bytes(), page.clear())
            }
            Err(raw) => (raw.to_vec(), Clear { a: epoch, prev: below, live: 0 }),
        };
        let ids = page_fields(&clear);
        let Ok(pair) = seal_with(&Slot { name: "keyring", ids: &ids, rev: None }, Under::Project { project: PROJECT, epoch, key: &key }, &text, NONCE) else { return false };
        below = keyring_hash(&pair).ok();
        served.push(Served { pair, clear });
    }
    served.reverse();
    let fetch = |hash: &[u8; 32]| served.iter().find(|page| keyring_hash(&page.pair).ok().as_ref() == Some(hash)).cloned();
    let opens = |epoch: u32, key: &[u8; 32]| (rows >> ((epoch as u8 ^ key[0]) % 8)) & 1 == 1;
    let k_m = epoch_key(m);

    if fresh {
        let Ok(keyring) = Keyring::first_sight(PROJECT, m, k_m, &served[0], &fetch, &Evidence::Listing, &opens) else { return false };
        assert_eq!((keyring.pin(), keyring.key(m)), (m, Some(k_m)));
        assert!(keyring.live() <= m);
        return true;
    }
    let mut keyring = Keyring::held(PROJECT, pin, epoch_key(pin));
    let before = keyring.clone();
    match keyring.follow(m, k_m, &served[0], &fetch, &Evidence::Listing, &opens) {
        Err(_) => {
            assert_eq!(keyring, before, "a refused chain leaves the device as it was");
            false
        }
        Ok(()) => {
            assert_eq!((keyring.pin(), keyring.key(m), keyring.key(pin)), (m, Some(k_m), Some(epoch_key(pin))));
            assert!(before.live() <= keyring.live() && keyring.live() <= m);
            true
        }
    }
}

/// A v1 payload's `kep` (SPEC §15.10.1) after a four-byte epoch: checked, and written by
/// `with_kep` to a payload whose check passes at that epoch unless the payload's own `kep` was
/// malformed.
fn kep(rest: &[u8]) -> bool {
    let Some((epoch, text)) = rest.split_first_chunk::<4>() else { return false };
    let Ok(text) = std::str::from_utf8(text) else { return false };
    let epoch = u32::from_be_bytes(*epoch);
    let checked = check_kep(text, epoch, true, true);
    if let Some(written) = with_kep(text, epoch) {
        if check_kep(text, epoch, false, false) != Err(Kep::Form) {
            assert_eq!(check_kep(&written, epoch, true, true), Ok(()), "{written}");
        }
    }
    checked.is_ok()
}

/// The honest inputs of `verify`, mode byte first: the SPEC §16 vectors, checked against their
/// writers by `the_v2_verify_seeds_are_the_section_16_vectors`.
const VERIFY_SEEDS: [&[u8]; 17] = [
    include_bytes!("../fuzz/seeds/v2_verify/pcert"),
    include_bytes!("../fuzz/seeds/v2_verify/cert"),
    include_bytes!("../fuzz/seeds/v2_verify/account_format"),
    include_bytes!("../fuzz/seeds/v2_verify/account_keys"),
    include_bytes!("../fuzz/seeds/v2_verify/box_key_record"),
    include_bytes!("../fuzz/seeds/v2_verify/recovery_record"),
    include_bytes!("../fuzz/seeds/v2_verify/recovery_record_full"),
    include_bytes!("../fuzz/seeds/v2_verify/device_list_one"),
    include_bytes!("../fuzz/seeds/v2_verify/row"),
    include_bytes!("../fuzz/seeds/v2_verify/roster_genesis"),
    include_bytes!("../fuzz/seeds/v2_verify/roster_member"),
    include_bytes!("../fuzz/seeds/v2_verify/roster_format"),
    include_bytes!("../fuzz/seeds/v2_verify/roster_device"),
    include_bytes!("../fuzz/seeds/v2_verify/roster_role"),
    include_bytes!("../fuzz/seeds/v2_verify/roster_rotation"),
    include_bytes!("../fuzz/seeds/v2_verify/roster_revoke"),
    include_bytes!("../fuzz/seeds/v2_verify/roster_member_vouch"),
];
const ROSTER_MODE: u8 = 8;
const VOUCHED_MODE: u8 = 15;
const ROTATION_MODE: u8 = 13;
const EXPENSE: Uuid = Uuid::from_u128(0xa);
const EPOCH_2_KEY: [u8; 32] = [0x09; 32];
const MASTER_KEY: [u8; 32] = [0x07; 32];

/// Every part but the last after its `u16` big-endian length; a length past the end takes what
/// is left.
fn parts<const N: usize>(mut rest: &[u8]) -> [&[u8]; N] {
    let mut out = [&[][..]; N];
    for part in out.iter_mut().take(N - 1) {
        let len = rest.get(..2).map_or(0, |len| usize::from(u16::from_be_bytes([len[0], len[1]])));
        rest = rest.get(2..).unwrap_or_default();
        (*part, rest) = rest.split_at(len.min(rest.len()));
    }
    out[N - 1] = rest;
    out
}

fn honest_seeds(mode: u8) -> impl Iterator<Item = &'static [u8]> {
    VERIFY_SEEDS.iter().filter(move |seed| seed[0] % 16 == mode).map(|seed| &seed[1..])
}

fn honest_signed(mode: u8) -> crate::v2_roster::Signed {
    let [e, sig, t] = parts::<3>(honest_seeds(mode).next().expect("a seed per mode"));
    crate::v2_roster::Signed { e: e.to_vec(), sig: sig.to_vec(), t: t.to_vec() }
}

/// The verified roster after the first `s` entries of the §16 chain, for s in 0..=6.
fn rosters() -> &'static [crate::v2_roster::Roster] {
    static ROSTERS: OnceLock<Vec<crate::v2_roster::Roster>> = OnceLock::new();
    ROSTERS.get_or_init(|| {
        let mut roster = crate::v2_roster::Roster::new(PROJECT);
        let mut out = vec![roster.clone()];
        for mode in ROSTER_MODE..VOUCHED_MODE - 1 {
            roster.append(&honest_signed(mode)).expect("the §16 chain verifies");
            out.push(roster.clone());
        }
        out
    })
}

fn project_identity_key() -> &'static [u8] {
    static KEY: OnceLock<Vec<u8>> = OnceLock::new();
    KEY.get_or_init(|| SigningKey::from_seed(&shapes::project_identity_seed(&MASTER_KEY, PROJECT)).verifying_key().to_bytes())
}

/// What a verifier was given against the honest inputs of its mode: it accepts one of them and
/// nothing else, since the fuzzer cannot forge a signature, and refuses one that differs only in
/// part `signature` as one of `bad_signature`.
fn judged<const N: usize, T, E: PartialEq + Debug>(mode: u8, given: [&[u8]; N], signature: Option<usize>, verdict: &Result<T, E>, bad_signature: &[E]) -> bool {
    let honest: Vec<[&[u8]; N]> = honest_seeds(mode).map(parts::<N>).collect();
    match verdict {
        Ok(_) => assert!(honest.contains(&given), "mode {mode}: a verifier accepted bytes changed from its honest input"),
        Err(refused) => {
            assert!(!honest.contains(&given), "mode {mode}: an honest input refused: {refused:?}");
            let only_signature = |seed: &[&[u8]; N]| (0..N).all(|i| Some(i) == signature || seed[i] == given[i]);
            if signature.is_some() && honest.iter().any(only_signature) {
                assert!(bad_signature.contains(refused), "mode {mode}: a changed signature refused as {refused:?}");
            }
        }
    }
    verdict.is_ok()
}

fn judged_bool<const N: usize>(mode: u8, given: [&[u8]; N], signature: Option<usize>, verifies: bool) -> bool {
    judged(mode, given, signature, &if verifies { Ok(()) } else { Err(()) }, &[()])
}

/// Every verifier of a composite signature over served bytes, each fed the bytes it checks as
/// `[len u16]`-framed parts (see [`parts`]) beside the §16 fixture keys and structures: the
/// first byte picks it (`mode % 16`). `pcert` (0), a device certificate (1), the account format
/// entry (2), the account keys statement (3), a box-key record (4), the recovery record (5), the
/// own-device list's entries (6), a signed row (7), and `Roster::append` of the entry at position
/// `mode - 8` of the §16 chain after the ones before it (8 to 14) or of f's member entry
/// carrying a vouch after the genesis (15).
pub fn verify(data: &[u8]) -> bool {
    use crate::v2_identity::{self as identity, Refused as Identity};
    let Some((&mode, rest)) = data.split_first() else { return false };
    let identity_key = &fixed().identity;
    match mode % 16 {
        0 => {
            let [pcert, sig] = parts(rest);
            let verdict = identity::verify_pcert(pcert, sig, PROJECT, ACCOUNT, project_identity_key(), identity_key);
            if let Ok(p) = &verdict {
                assert_eq!(shapes::pcert(p.project, p.account, &p.project_identity_key, &p.account_identity_key, &p.ext).as_deref(), Ok(pcert));
            }
            judged(0, [pcert, sig], Some(1), &verdict, &[Identity::Signature])
        }
        1 => {
            let [cert, sig] = parts(rest);
            let verdict = identity::verify_cert(cert, sig, PROJECT, ACCOUNT, project_identity_key());
            if let Ok(read) = &verdict {
                assert_eq!(identity::cert_bytes(read).as_deref(), Ok(cert));
            }
            judged(1, [cert, sig], Some(1), &verdict, &[Identity::Signature])
        }
        2 => {
            let [format, sig] = parts(rest);
            let verdict = identity::check_account_format(format, sig, ACCOUNT, identity_key, None);
            if verdict.is_ok() {
                assert_eq!(identity::read_account_format(format).and_then(|read| identity::account_format_bytes(&read)).as_deref(), Ok(format));
            }
            judged(2, [format, sig], Some(1), &verdict, &[Identity::Signature])
        }
        3 => {
            let [x25519, kem, ext, sig] = parts(rest);
            let (ext, read) = match read_ext_bytes(ext) {
                Ok(read) => (ext, read),
                Err(_) => (&[][..], vec![]),
            };
            let verifies = identity::account_keys_verify(ACCOUNT, x25519, kem, &read, sig, identity_key);
            judged_bool(3, [x25519, kem, ext, sig], Some(3), verifies)
        }
        4 => {
            let [record, sig] = parts(rest);
            judged_bool(4, [record, sig], Some(1), crate::v2_roster::record_verifies(record, sig, project_identity_key()))
        }
        5 => {
            let verdict = shapes::read_recovery_record(rest, ACCOUNT, identity_key);
            match &verdict {
                Ok(record) => assert_eq!(shapes::write_recovery_record(record, ACCOUNT, identity_key).as_deref().map(str::as_bytes), Ok(rest)),
                Err(refused) => assert!(matches!(refused, shapes::Refused::Signature | shapes::Refused::Malformed(_)), "{refused:?}"),
            }
            judged(5, [rest], None, &verdict, &[shapes::Refused::Signature])
        }
        6 => {
            let Ok(list) = shapes::read_device_list(rest) else { return false };
            let honest_entries: Vec<shapes::DeviceEntry> = honest_seeds(6).flat_map(|seed| shapes::read_device_list(seed).expect("an honest list").devices).collect();
            let mut all = !list.devices.is_empty();
            for entry in &list.devices {
                let counts = shapes::device_entry_counts(ACCOUNT, entry);
                assert_eq!(counts, honest_entries.contains(entry), "a device entry counts exactly when it is the honest one: {entry:?}");
                all &= counts;
            }
            all
        }
        7 => {
            let [payload, head, signature] = parts(rest);
            let ids = [Field::Id(EXPENSE)];
            let blob = crate::v2_sig::Blob { project: PROJECT, slot: "expense", ids: &ids, rev: Some(1), payload };
            let verdict = crate::v2_sig::verify(&blob, &[head, signature].concat(), &rosters()[1], None, None);
            if let Ok(checked) = &verdict {
                assert_eq!(crate::v2_sig::sig_plain_bytes(&checked.plain), Ok([head, signature].concat()));
            }
            let undecodable = crate::v2_sig::Refused::Malformed(crate::v2_json::Malformed::Form);
            let framed_by_head = (signature.len() == shared::composite_sig::SIGNATURE_LENGTH).then_some(2);
            judged(7, [payload, head, signature], framed_by_head, &verdict, &[crate::v2_sig::Refused::Signature, undecodable])
        }
        mode => {
            let s = if mode == VOUCHED_MODE { 1 } else { usize::from(mode - ROSTER_MODE) };
            let [e, sig, t] = parts(rest);
            let mut roster = rosters()[s].clone();
            let before = roster.head();
            let verdict = roster.append(&crate::v2_roster::Signed { e: e.to_vec(), sig: sig.to_vec(), t: t.to_vec() });
            match &verdict {
                Ok(hash) => {
                    assert_eq!(crate::v2_roster::Entry::read(e).and_then(|entry| entry.bytes()).as_deref(), Ok(e));
                    assert_eq!(*hash, crate::v2_roster::roster_hash(e, sig, t));
                }
                Err(_) => assert_eq!(roster.head(), before, "a refused entry leaves the roster as it was"),
            }
            let honest_t = honest_signed(mode).t;
            if mode != ROTATION_MODE || t.len() != honest_t.len() {
                return judged(mode, [e, sig, t], Some(1), &verdict, &[crate::v2_roster::Refused::Signature]);
            }
            if verdict.is_ok() {
                assert_eq!(roster.anchored_in(|m| (m == 2).then_some(EPOCH_2_KEY), 2).is_ok(), t == honest_t, "a rotation's tag is checked by anchoring");
            }
            judged(mode, [e, sig, &honest_t], Some(1), &verdict, &[crate::v2_roster::Refused::Signature])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seeds(target: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds").join(target)
    }

    #[test]
    fn every_v2_seed_is_accepted_by_its_target() {
        let makefile = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Makefile")).unwrap();
        let large: [&[&str]; 2] = [
            &["roster_sealed_account", "roster_sealed_pcert", "roster_sealed_rpk", "recovery_record", "recovery_record_full", "device_list_one", "payment_copy_full"],
            &["roster_genesis", "roster_device", "roster_revoke", "roster_member_vouch", "vouch"],
        ];
        let targets = [
            ("v2_plaintext", plaintext as fn(&[u8]) -> bool, 24561, large[0]),
            ("v2_fields", fields, 8893, large[1]),
            ("v2_manifest", manifest, 4096, &[][..]),
            ("v2_keyring", keyring, 4096, &[][..]),
            ("v2_verify", verify, 16385, &["recovery_record_full", "roster_revoke", "roster_member_vouch"][..]),
        ];
        assert!(makefile.contains("*) len=4096;;"));
        for (target, run, max_len, required) in targets {
            if max_len != 4096 {
                assert!(makefile.contains(&format!("{target}) len={max_len};;")), "{target}");
            }
            let mut names = Vec::new();
            for seed in std::fs::read_dir(seeds(target)).unwrap() {
                let path = seed.unwrap().path();
                let bytes = std::fs::read(&path).unwrap();
                assert!(bytes.len() <= max_len && run(&bytes), "{}", path.display());
                names.push(path.file_name().unwrap().to_string_lossy().into_owned());
            }
            assert!(!names.is_empty(), "{target}");
            for name in required {
                assert!(names.iter().any(|seed| seed == name), "{target}/{name}");
            }
        }
    }

    #[test]
    fn a_changed_recovery_record_is_read_up_to_its_signature() {
        for name in ["recovery_record", "recovery_record_full"] {
            let mut seed = std::fs::read(seeds("v2_plaintext").join(name)).unwrap();
            let at = seed.windows(13).position(|window| window == b"\"signature\":\"").unwrap() + 13;
            seed[at] = if seed[at] == b'A' { b'B' } else { b'A' };
            assert_eq!(shapes::read_recovery_record(&seed[1..], ACCOUNT, &fixed().identity), Err(shapes::Refused::Signature), "{name}");
            assert!(!plaintext(&seed), "{name}");
        }
    }

    fn framed(mode: u8, parts: &[&[u8]]) -> Vec<u8> {
        let (last, framed) = parts.split_last().unwrap();
        let mut out = vec![mode];
        for part in framed {
            out.extend_from_slice(&u16::try_from(part.len()).unwrap().to_be_bytes());
            out.extend_from_slice(part);
        }
        out.extend_from_slice(last);
        out
    }

    fn verify_seeds() -> Vec<(&'static str, Vec<u8>)> {
        use crate::v2_identity::{account_format_bytes, keys_stmt, signer, AccountFormat, ACCOUNT_KEYS_CONTEXT, FORMAT_CONTEXT, PROJECT_IDENTITY_CONTEXT};
        use crate::v2_roster::tests::{box_key_0, cert_of, chain, device, f_pik, genesis, pik, prev, public, sha256, RND};
        use crate::v2_roster::{account_ref, box_key_record, ROSTER_CONTEXT};
        use crate::v2_sig::{message, sig_plain_bytes, Blob, Kind, SigPlain, ROW_CONTEXT};
        let identity = SigningKey::from_seed(&[0x12; 32]);
        let other_seed = |target: &str, name: &str| std::fs::read(seeds(target).join(name)).unwrap()[1..].to_vec();
        let sign = |key: &SigningKey, context: &[u8], message: &[u8]| key.sign_for_vectors(context, message, RND).unwrap().to_bytes();

        let pcert = shapes::pcert(PROJECT, ACCOUNT, &public(&pik()), &public(&identity), &[]).unwrap();
        let pcert_sig = sign(&identity, PROJECT_IDENTITY_CONTEXT, &pcert);
        let (cert, cert_sig) = cert_of(&device(), &pik());
        let format = account_format_bytes(&AccountFormat { account: ACCOUNT, min: 2, ext: vec![] }).unwrap();
        let format_sig = sign(&identity, FORMAT_CONTEXT, &format);
        let x25519 = curve25519_dalek::montgomery::MontgomeryPoint::mul_base_clamped([0x09; 32]).to_bytes();
        let kem = crate::hybrid::kem_public_key(&[0x07; 64]);
        let keys_sig = sign(&identity, ACCOUNT_KEYS_CONTEXT, &keys_stmt(ACCOUNT, &x25519, &kem, &[]).unwrap());
        let (box_x25519, box_kem) = box_key_0();
        let record = box_key_record(PROJECT, &account_ref(ACCOUNT), 0, &box_x25519, &box_kem, &[]).unwrap();
        let record_sig = sign(&pik(), ROSTER_CONTEXT, &record);

        let payload = other_seed("v2_plaintext", "expense");
        let ids = [Field::Id(EXPENSE)];
        let blob = Blob { project: PROJECT, slot: "expense", ids: &ids, rev: Some(1), payload: &payload };
        let plain = SigPlain { kind: Kind::Row, author: account_ref(ACCOUNT), signer: signer(&public(&device())), seq: 1, parent: [0; 32], roster_head: prev(&[genesis()]), ext: vec![], signature: vec![] };
        let signature = sign(&device(), ROW_CONTEXT, &message(&blob, &plain).unwrap());
        let sig_plain = sig_plain_bytes(&SigPlain { signature, ..plain }).unwrap();
        assert_eq!(sha256(&sig_plain), "0910767c40f5825f73ba953893439ab710d03e037d25fe7094be75207afd4a35", "the §16 signed row");
        let (head, signature) = sig_plain.split_at(sig_plain.len() - shared::composite_sig::SIGNATURE_LENGTH);

        let vouched = other_seed("v2_fields", "roster_member_vouch");
        assert_eq!(sha256(&vouched), "755f013b68844b975d9e4419eb9b2de1c0d2230615730edb7ca6ca9206b508df", "the §16 member entry carrying a vouch");
        let vouched_sig = sign(&f_pik(), ROSTER_CONTEXT, &vouched);
        let chain = chain();
        let roster = |s: usize| framed(ROSTER_MODE + s as u8, &[&chain[s].e, &chain[s].sig, &chain[s].t]);

        vec![
            ("pcert", framed(0, &[&pcert, &pcert_sig])),
            ("cert", framed(1, &[&cert, &cert_sig])),
            ("account_format", framed(2, &[&format, &format_sig])),
            ("account_keys", framed(3, &[&x25519, &kem, &[], &keys_sig])),
            ("box_key_record", framed(4, &[&record, &record_sig])),
            ("recovery_record", framed(5, &[&other_seed("v2_plaintext", "recovery_record")])),
            ("recovery_record_full", framed(5, &[&other_seed("v2_plaintext", "recovery_record_full")])),
            ("device_list_one", framed(6, &[&other_seed("v2_plaintext", "device_list_one")])),
            ("row", framed(7, &[&payload, head, signature])),
            ("roster_genesis", roster(0)),
            ("roster_member", roster(1)),
            ("roster_format", roster(2)),
            ("roster_device", roster(3)),
            ("roster_role", roster(4)),
            ("roster_rotation", roster(5)),
            ("roster_revoke", roster(6)),
            ("roster_member_vouch", framed(VOUCHED_MODE, &[&vouched, &vouched_sig, &[]])),
        ]
    }

    #[test]
    fn the_v2_verify_seeds_are_the_section_16_vectors() {
        let built = verify_seeds();
        assert_eq!(built.len(), VERIFY_SEEDS.len());
        for ((name, bytes), included) in built.iter().zip(VERIFY_SEEDS) {
            assert_eq!(&std::fs::read(seeds("v2_verify").join(name)).unwrap(), bytes, "{name}");
            assert_eq!(included, &bytes[..], "{name}");
        }
    }

    #[test]
    fn a_v2_verify_seed_changed_in_its_body_or_signature_is_refused() {
        for (name, seed) in verify_seeds() {
            let signature_end = if name == "roster_rotation" { seed.len() - 32 } else { seed.len() };
            for at in [3, seed.len() / 3, seed.len() / 2, signature_end - 1, signature_end - 40] {
                let mut changed = seed.clone();
                changed[at] ^= 0x01;
                assert!(!verify(&changed), "{name} at {at}");
            }
        }
        let rotation = VERIFY_SEEDS[14];
        let mut changed_tag = rotation.to_vec();
        *changed_tag.last_mut().unwrap() ^= 0x01;
        assert!(verify(&changed_tag), "append leaves the tag to anchoring");
        let longer_row_signature = [VERIFY_SEEDS[8], &[0]].concat();
        assert!(!verify(&longer_row_signature));
        let mut undecodable_row_signature = VERIFY_SEEDS[8].to_vec();
        (undecodable_row_signature[2290], undecodable_row_signature[3915]) = (44, 81);
        assert!(!verify(&undecodable_row_signature));
        let shorter_row_signature = &VERIFY_SEEDS[8][..VERIFY_SEEDS[8].len() - 1];
        assert!(!verify(shorter_row_signature));
    }
}
