//! The F2a read of a served manifest (SPEC 15.8.2 "The read on the wire", backlog 0.430): every
//! answer that carries `project` is judged against the pin and the floor this device keeps, the pin
//! written before any entry is read, and nothing the pin guards taken when that write fails (SPEC
//! 15.10.7 "When a pin is written"). F2a has no roster or keyring reader: `bound` is `None` and the
//! window is never open. It takes the whole list at every sync and keeps it in memory only (backlog
//! 0.580 (a)), so it never names `listSince`; the rows are compared with it in `manifest_rows`.

use base64::{engine::general_purpose::STANDARD, Engine as _};
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use shared::{ProjectSync, ServedManifest};
use std::future::Future;
use uuid::Uuid;

use crate::common::local_storage::{cached_project_row, key_of, read_from_ls, upsert_project_key, write_or_refuse, LocalStorageProject, LocalStorageState};
use crate::common::{haptic, Haptic};
use crate::crypto::{decrypt, key_from_fragment, key_to_fragment};
use crate::icons::{ClockIcon, RefreshIcon, ICON_INLINE};
use crate::manifest_rows::{check as check_rows, record_held_at, whole, By, Held, Keys, Rows};
use crate::server_fault::{apply, fault_error, judge as judge_key, Verdict};
use crate::tid;
use crate::v2_manifest::{check_anchor, check_manifest, check_secret, check_unopened, on_refusal, read_list, Checked, Entry, Manifest, OnRefusal, Pin, Refused};

/// `KeyChange`: a manifest above the epoch this device holds, read once it follows the key change.
/// `Member`: the anchor of a window after a self-heal, waiting for a member to check the list again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Waiting {
    KeyChange,
    Member,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// No manifest, and neither pin nor floor: the rows as 15.7 says.
    AsV1,
    Taken,
    /// The manifest was accepted and its list refused: asked again once, with no `listSince`.
    AskWhole,
    Waiting(Waiting),
    Refused { on: OnRefusal, floor: Option<Pin> },
    /// Backlog 0.951: an answer that holds against the pin and floor its request was made under,
    /// below the higher of those another read wrote while it was out: no rollback, and nothing
    /// recorded or taken.
    Superseded,
}

/// The manifest pin and floor a request was made under, and its key epoch pin (`server_fault::pin`).
pub type Asked = (Option<Pin>, Option<Pin>, i32);

/// `Asked` per project, for a batch request.
pub type BatchAsked = (Uuid, Option<Pin>, Option<Pin>, i32);

pub fn asked_under(state: &LocalStorageState, id: Uuid) -> Asked {
    state.projects.iter().find(|p| p.project_id == id).map_or((None, None, 0), |p| (p.manifest_pin.clone(), p.manifest_floor.clone(), crate::server_fault::pin(p)))
}

/// `pin` is the pin that moved, written before any entry is read; `accepted` ends the update state;
/// `rows`, with `Taken`, what the rows came to against the list.
#[derive(Debug, Clone, PartialEq)]
pub struct Read {
    pub pin: Option<Pin>,
    pub accepted: bool,
    pub outcome: Outcome,
    pub rows: Option<Rows>,
}

impl Read {
    fn of(outcome: Outcome) -> Read {
        Read { pin: None, accepted: false, outcome, rows: None }
    }

    /// The rows of an answer this read takes, its unreadable ones blanked and its list kept, with
    /// the record the cache write of its expense rows stamps (`manifest_rows::stamp_kept`).
    pub fn take(&self, sync: &mut ProjectSync) {
        if let Some(rows) = &self.rows {
            crate::manifest_rows::blank(rows, sync);
            crate::manifest_rows::keep(rows, rows.checked(sync), By::Page);
        }
    }

    pub fn faults(&self) -> bool {
        matches!(&self.outcome, Outcome::Refused { on: OnRefusal::ServerFault | OnRefusal::UpdateAppAndServerFault | OnRefusal::Rebuild, .. })
    }

    /// Whether the served rows are taken, `pinned` once this read is recorded: a pinned device takes
    /// none it cannot check against an accepted manifest, one with a floor alone reads as 15.7.
    pub fn takes_rows(&self, pinned: bool) -> bool {
        match &self.outcome {
            Outcome::AsV1 | Outcome::Taken => true,
            Outcome::AskWhole | Outcome::Superseded => false,
            Outcome::Waiting(_) => !pinned,
            Outcome::Refused { on, .. } => match on {
                OnRefusal::AsWithoutManifest => true,
                OnRefusal::UpdateApp | OnRefusal::UpdateAppAndServerFault => !pinned,
                OnRefusal::ServerFault | OnRefusal::Rebuild => false,
            },
        }
    }
}

fn b64(text: &str) -> Result<Vec<u8>, Refused> {
    let bytes = STANDARD.decode(text).map_err(|_| Refused::Malformed)?;
    if STANDARD.encode(&bytes) != text {
        return Err(Refused::Malformed);
    }
    Ok(bytes)
}

fn b64_32(text: &str) -> Result<[u8; 32], Refused> {
    b64(text)?.try_into().map_err(|_| Refused::Malformed)
}

/// The manifest built from its served values and the id of the project asked for, and its `mac`.
pub fn decode(project: Uuid, served: &ServedManifest) -> Result<(Manifest, [u8; 32]), Refused> {
    let ext = match served.ext.as_deref() {
        None => Vec::new(),
        Some("") => return Err(Refused::Malformed),
        Some(ext) => b64(ext)?,
    };
    let manifest = Manifest {
        project,
        epoch: u32::try_from(served.e).map_err(|_| Refused::Malformed)?,
        s: u32::try_from(served.s).map_err(|_| Refused::Malformed)?,
        mepoch: served.mepoch,
        count: served.count,
        root: b64_32(&served.root)?,
        ext,
    };
    Ok((manifest, b64_32(&served.mac)?))
}

/// The pin of the manifest `sync` serves, as `judge` names the rows compared with its list.
pub fn served_at(project: Uuid, sync: &ProjectSync) -> Option<Pin> {
    let (manifest, mac) = decode(project, sync.manifest.as_ref()?).ok()?;
    Some(Pin { epoch: manifest.epoch, mepoch: manifest.mepoch, mac, ext: manifest.ext })
}

fn entries(manifest: &Manifest, sync: &ProjectSync) -> Result<Vec<Entry>, Refused> {
    match (&sync.list, &sync.delta) {
        (Some(list), None) => read_list(manifest, &list.iter().map(|entry| b64(entry)).collect::<Result<Vec<_>, _>>()?),
        _ => Err(Refused::Malformed),
    }
}

/// The previous keys this device kept for the project, by the epoch they served.
pub fn previous(entry: Option<&LocalStorageProject>) -> Vec<(u32, [u8; 32])> {
    entry.into_iter().flat_map(|e| &e.previous_keys).filter_map(|(epoch, key)| Some((u32::try_from(*epoch).ok()?, key_from_fragment(key).ok()?))).collect()
}

/// The epoch and key this device holds as current, when `used` opens the served project row.
pub fn current(used: &[u8; 32], sync: &ProjectSync) -> Option<(u32, [u8; 32])> {
    let project = sync.project.as_ref()?;
    decrypt(used, &project.payload).ok()?;
    Some((u32::try_from(project.key_epoch).ok()?, *used))
}

/// SPEC 15.8.2 "The read on the wire": `check_manifest`, or `check_anchor` below the current epoch,
/// then `check_secret`, then `on_refusal`; the list only once the manifest holds. `retried`: this
/// answer is the one asked again after a refused list, whose refusal is the server fault. A manifest
/// above the epoch of a project row the held key opens is refused, not waited on: the row and the
/// manifest come from one snapshot, so no key change is left to follow. The floor stands until a
/// list holds. The rows are then compared with the list (`manifest_rows`): an answer with no expense
/// rows is asked again for every row unless the rows `held` were compared with this manifest's list
/// at this `data_version` (`rows_held_at`).
#[allow(clippy::too_many_arguments)]
pub fn judge(pin: Option<Pin>, floor: Option<Pin>, project: Uuid, current: Option<(u32, [u8; 32])>, previous: &[(u32, [u8; 32])], sync: &ProjectSync, retried: bool, held: Held) -> Read {
    let refuse = |pin: Option<Pin>, floor: Option<Pin>, refused: Refused| {
        let newer = match &refused {
            Refused::Newer(floor) => Some(floor.clone()),
            _ => None,
        };
        Read::of(Outcome::Refused { on: on_refusal(pin, floor, refused), floor: newer })
    };
    let Some(served) = &sync.manifest else {
        return match (sync.list.is_some() || sync.delta.is_some(), &pin, &floor) {
            (false, None, None) => Read::of(Outcome::AsV1),
            _ => refuse(pin, floor, Refused::Malformed),
        };
    };
    let (manifest, mac) = match decode(project, served) {
        Ok(decoded) => decoded,
        Err(refused) => return refuse(pin, floor, refused),
    };
    let checked = match current {
        None => check_unopened(pin.clone(), floor.clone(), project, &manifest, &mac),
        Some((epoch, key)) => match check_manifest(pin.clone(), floor.clone(), project, epoch, &key, &manifest, &mac) {
            Err(Refused::Epoch) if manifest.epoch < epoch => check_anchor(pin.clone(), floor.clone(), project, epoch, None, None, &manifest, &mac, false),
            Ok(Checked::Wait) => Err(Refused::Epoch),
            checked => checked,
        },
    }
    .and_then(|checked| check_secret(checked, &manifest, None));
    let moved = match checked {
        Err(refused) => return refuse(pin, floor, refused),
        Ok(Checked::Wait) => return Read::of(Outcome::Waiting(Waiting::KeyChange)),
        Ok(Checked::Window) => return Read::of(Outcome::Waiting(Waiting::Member)),
        Ok(Checked::Pin(moved)) => Some(moved),
        Ok(Checked::Same) => None,
    };
    let Some((epoch, key)) = current else { return Read::of(Outcome::Waiting(Waiting::KeyChange)) };
    let keys = Keys { epoch, key, previous: previous.to_vec() };
    let at = Pin { epoch: manifest.epoch, mepoch: manifest.mepoch, mac, ext: manifest.ext.clone() };
    let stood_on = (!whole(sync)).then(|| record_held_at(project, &at, sync.data_version, held));
    let unheld = stood_on.as_ref().is_some_and(Option::is_none);
    let rows = entries(&manifest, sync).and_then(|entries| {
        let unreadable = check_rows(&manifest, &entries, sync, &keys)?;
        Ok(Rows { manifest: manifest.clone(), at, data_version: sync.data_version, entries, unreadable, stood_on: stood_on.flatten() })
    });
    let fault = |refused| refuse(moved.clone().or(pin.clone()), floor.clone(), refused).outcome;
    let (outcome, rows) = match rows {
        Ok(_) if unheld && !retried => (Outcome::AskWhole, None),
        Ok(_) if unheld => (fault(Refused::Row), None),
        Ok(rows) => (Outcome::Taken, Some(rows)),
        Err(Refused::Row) => (fault(Refused::Row), None),
        Err(_) if !retried => (Outcome::AskWhole, None),
        Err(refused) => (fault(refused), None),
    };
    Read { pin: moved, accepted: outcome == Outcome::Taken, outcome, rows }
}

/// `judge` against the store's pin and floor, unless the answer serves no manifest or one below the
/// higher of them and holds against `asked`, the pin and floor its request was made under, refused
/// there for nothing but a newer writer: another read raised them while it was out, and it is
/// superseded.
#[allow(clippy::too_many_arguments)]
fn judge_landed(asked: &Asked, pin: Option<Pin>, floor: Option<Pin>, project: Uuid, current: Option<(u32, [u8; 32])>, previous: &[(u32, [u8; 32])], sync: &ProjectSync, retried: bool, held: Held) -> Read {
    let raised = pin.iter().chain(&floor).map(|p| (p.epoch, p.mepoch)).max();
    let served = sync.manifest.as_ref().and_then(|served| decode(project, served).ok()).map(|(m, _)| (m.epoch, m.mepoch));
    if raised.is_some_and(|raised| served.is_none_or(|served| served < raised)) {
        let then = judge(asked.0.clone(), asked.1.clone(), project, current, previous, sync, retried, held);
        if !matches!(then.outcome, Outcome::Refused { floor: None, .. }) {
            return Read::of(Outcome::Superseded);
        }
    }
    judge(pin, floor, project, current, previous, sync, retried, held)
}

/// What `read` leaves in the store: the moved pin, the floor dropped by an acceptance or set by a
/// newer writer, the waiting shown, and the server fault's first sight.
pub fn record(entry: &mut LocalStorageProject, read: &Read, now: i64) {
    if read.outcome == Outcome::Superseded {
        return;
    }
    if let Some(pin) = &read.pin {
        entry.manifest_pin = Some(pin.clone());
    }
    if read.accepted {
        entry.manifest_floor = None;
    }
    entry.manifest_waiting = match &read.outcome {
        Outcome::Waiting(waiting) if entry.manifest_pin.is_some() => Some(*waiting),
        _ => None,
    };
    if let Outcome::Refused { floor: Some(floor), .. } = &read.outcome {
        entry.manifest_floor = Some(floor.clone());
    }
    if read.faults() {
        entry.fault_since.get_or_insert(now);
    }
}

/// Whether a reader that judges no manifest may use `sync`'s rows: this device keeps neither pin
/// nor floor for the project and the answer carries nothing of a manifest.
pub fn unjudged_rows_usable(state: &LocalStorageState, project: Uuid, sync: &ProjectSync) -> bool {
    let entry = state.projects.iter().find(|p| p.project_id == project);
    entry.is_none_or(|e| e.manifest_pin.is_none() && e.manifest_floor.is_none()) && sync.manifest.is_none() && sync.list.is_none() && sync.delta.is_none()
}

/// The page's sync once judged. `unsaved`: the write did not land, so nothing was taken, and the
/// user is to be told.
pub struct Taken {
    pub synced: Result<ProjectSync, ServerFnError>,
    pub unsaved: bool,
}

/// `None`: the list was refused, to be asked again. `first_open`: no key was held here when the
/// request went out; with no entry then, one is stored with the key before a manifest is recorded,
/// so a failed write takes nothing. An entry gone since a key was held is a project left meanwhile,
/// whose manifested rows are not taken. `live`: the version the page's own rows are complete at,
/// with their digest, asked for only by a manifested answer with no expense rows (backlog 0.863).
/// A superseded answer is asked again once. A `key_epoch` below the key epoch pin
/// `asked` holds is the server fault whatever key is held; one at or above it, below the pin a key
/// change followed while the request was out raised, is superseded (backlog 0.992). The key epoch
/// fault ends any wait for a key change (backlog 0.950).
#[allow(clippy::too_many_arguments)]
fn step(id: Uuid, used: &[u8; 32], first_open: bool, asked: &Asked, synced: Result<ProjectSync, ServerFnError>, retried: bool, live: &dyn Fn() -> Option<(i64, [u8; 32])>, now: i64) -> Option<Taken> {
    let stored = read_from_ls();
    let entry = stored.projects.iter().find(|p| p.project_id == id);
    let landed = synced.as_ref().ok().and_then(|sync| sync.project.as_ref()).map(|p| p.key_epoch);
    let (verdict, overtaken) = match judge_key(entry, used, &synced) {
        _ if landed.is_some_and(|epoch| epoch < asked.2) => (Verdict::Fault, false),
        Verdict::Fault if landed.is_some() => (Verdict::Unknown, true),
        verdict => (verdict, false),
    };
    let read = match &synced {
        Ok(_) if overtaken => Some(Read::of(Outcome::Superseded)),
        Ok(sync) if verdict != Verdict::Fault && sync.project.is_some() => {
            let live = sync.manifest.as_ref().filter(|_| !whole(sync)).and_then(|_| live());
            Some(judge_landed(asked, entry.and_then(|e| e.manifest_pin.clone()), entry.and_then(|e| e.manifest_floor.clone()), id, current(used, sync), &previous(entry), sync, retried, Held { cache: entry, live }))
        }
        _ => None,
    };
    let shown = match &read {
        Some(read) if read.faults() => Verdict::Fault,
        None | Some(Read { outcome: Outcome::AsV1 | Outcome::Taken | Outcome::Refused { on: OnRefusal::AsWithoutManifest, .. }, .. }) => verdict,
        Some(_) => Verdict::Unknown,
    };
    let manifested = read.as_ref().is_some_and(|read| read.outcome != Outcome::AsV1);
    if entry.is_none() && manifested && !first_open {
        return Some(Taken { synced: Err(fault_error()), unsaved: false });
    }
    let stores_entry = entry.is_none() && manifested;
    let (written, landed) = write_or_refuse(|state| {
        if stores_entry {
            upsert_project_key(state, id, key_to_fragment(used));
        }
        apply(state, id, shown, now);
        if let Some(entry) = state.projects.iter_mut().find(|p| p.project_id == id) {
            match &read {
                Some(read) => record(entry, read, now),
                None if verdict == Verdict::Fault => entry.manifest_waiting = None,
                None => {}
            }
        }
    });
    if !landed && guards(&stored, id) != guards(&written, id) {
        return Some(Taken { synced: Err(fault_error()), unsaved: true });
    }
    let pinned = written.projects.iter().any(|p| p.project_id == id && p.manifest_pin.is_some());
    let taken = match &read {
        _ if verdict == Verdict::Fault => Err(fault_error()),
        Some(read) if read.outcome == Outcome::AskWhole || (read.outcome == Outcome::Superseded && !retried) => return None,
        Some(read) if !read.takes_rows(pinned) => Err(fault_error()),
        Some(read) => synced.map(|mut sync| {
            read.take(&mut sync);
            sync
        }),
        None => synced,
    };
    Some(Taken { synced: taken, unsaved: false })
}

/// One project's answer to a request made under `asked` through the judge and the store, `again`
/// the same request with no `listSince` and no known version, sent once after a refused list,
/// unchecked held rows or a superseded answer.
#[allow(clippy::too_many_arguments)]
pub async fn take<Fut: Future<Output = Result<ProjectSync, ServerFnError>>>(id: Uuid, used: [u8; 32], first_open: bool, asked: Asked, synced: Result<ProjectSync, ServerFnError>, again: impl FnOnce() -> Fut, live: impl Fn() -> Option<(i64, [u8; 32])>, now: i64) -> Taken {
    match step(id, &used, first_open, &asked, synced, false, &live, now) {
        Some(taken) => taken,
        None => {
            let asked = asked_under(&read_from_ls(), id);
            step(id, &used, first_open, &asked, again().await, true, &live, now).expect("a retried read never asks again")
        }
    }
}

/// The batch's judge for one answer, on the state the batch writes once: `None` when the answer
/// carries no project this device holds. An answer with no expense rows stands on `cache`'s rows,
/// the state the batch's claims were made from. A `key_epoch` below the key epoch pin of `asked`, the
/// pins its request was made under, is the server fault, as on the page's read (`server_fault::judge`):
/// a key change followed while the request was out raises the store's above an honest answer (backlog
/// 0.960). The manifest is judged against the pins of `asked` as `judge_landed` reads them. One at or
/// above that key epoch pin and below the store's, a key change followed meanwhile, is judged as
/// `judge_landed` does under the key it was sent under: the server fault there, superseded otherwise
/// (backlog 0.990).
pub fn judge_in(state: &mut LocalStorageState, cache: &LocalStorageState, asked: &[BatchAsked], sync: &ProjectSync, retried: bool, now: i64) -> Option<Read> {
    let project = sync.project.as_ref()?;
    let id = project.id;
    let entry = state.projects.iter_mut().find(|p| p.project_id == id)?;
    let current = key_of(entry).and_then(|key| current(&key, sync));
    let held = Held { cache: cache.projects.iter().find(|p| p.project_id == id), live: None };
    let read = match asked.iter().find(|(p, ..)| *p == id) {
        Some((.., key_pin)) if project.key_epoch < *key_pin => Read::of(Outcome::Refused { on: OnRefusal::ServerFault, floor: None }),
        Some((_, pin, floor, key_pin)) if project.key_epoch < crate::server_fault::pin(entry) => {
            let keys = previous(Some(&*entry));
            let sent = keys.iter().find(|(epoch, _)| i64::from(*epoch) == i64::from(project.key_epoch)).and_then(|(_, key)| self::current(key, sync));
            let then = judge_landed(&(pin.clone(), floor.clone(), *key_pin), entry.manifest_pin.clone(), entry.manifest_floor.clone(), id, sent, &keys, sync, retried, held);
            Read::of(if then.faults() { then.outcome } else { Outcome::Superseded })
        }
        asked => {
            let asked = asked.map_or((None, None, 0), |(_, pin, floor, key_pin)| (pin.clone(), floor.clone(), *key_pin));
            judge_landed(&asked, entry.manifest_pin.clone(), entry.manifest_floor.clone(), id, current, &previous(Some(&*entry)), sync, retried, held)
        }
    };
    record(entry, &read, now);
    Some(read)
}

/// The batch's first-round `reads`, made under the pins `asked` and judged on the state `judged` lists the pins of, judged again on
/// `state` as re-read after the ask-again await for each project whose pin or floor moved meanwhile;
/// one no longer held here is not taken. A read asked again is judged on its new answer. `lost`: the
/// records on disk when the first round's write did not land; the record of a read whose pins did not
/// move is made again on `state` where no other read changed them since (backlog 0.991), and its
/// fault where none stood beside whatever another read left: a wait written, swapped for the other
/// kind or cleared lifts nothing, the serial order of the batch then a read that writes or swaps a
/// wait, or of a read that clears it then the batch (backlog 0.1004,
/// 0.1010, 0.1017). A fault that stood and another read lifted stays lifted.
#[allow(clippy::too_many_arguments)]
pub fn judge_moved(state: &mut LocalStorageState, cache: &LocalStorageState, asked: &[BatchAsked], judged: &[BatchAsked], syncs: &[ProjectSync], reads: &mut [Option<Read>], lost: &[Recorded], now: i64) {
    for (sync, read) in syncs.iter().zip(reads.iter_mut()) {
        let Some(id) = sync.project.as_ref().map(|p| p.id) else { continue };
        let before = judged.iter().find(|(p, ..)| *p == id).map(|(_, pin, floor, _)| (pin, floor));
        let moved = before != state.projects.iter().find(|p| p.project_id == id).map(|p| (&p.manifest_pin, &p.manifest_floor));
        if read.as_ref().is_some_and(|r| r.outcome == Outcome::AskWhole) {
            continue;
        }
        if moved {
            *read = Some(judge_in(state, cache, asked, sync, false, now).unwrap_or_else(|| Read::of(Outcome::AskWhole)));
        } else if let (Some(first), Some(entry)) = (read.as_ref(), state.projects.iter_mut().find(|p| p.project_id == id)) {
            if lost.contains(&(id, entry.manifest_waiting, entry.fault_since)) {
                record(entry, first, now);
            } else if first.faults() && lost.iter().any(|&(p, _, since)| p == id && since.is_none()) {
                entry.fault_since.get_or_insert(now);
            }
        }
    }
}

/// What `record` leaves for a project besides its pins.
pub type Recorded = (Uuid, Option<Waiting>, Option<i64>);

pub fn recorded(state: &LocalStorageState) -> Vec<Recorded> {
    state.projects.iter().map(|p| (p.project_id, p.manifest_waiting, p.fault_since)).collect()
}

/// What a batch answer the device does not take stands for: its cached rows, as unchanged.
pub fn held_sync(state: &LocalStorageState, sync: &ProjectSync) -> Option<ProjectSync> {
    let id = sync.project.as_ref()?.id;
    let entry = state.projects.iter().find(|p| p.project_id == id)?;
    Some(ProjectSync {
        data_version: entry.cached_data_version.unwrap_or(shared::NO_CACHED_VERSION),
        project: Some(cached_project_row(state, id)?.clone()),
        users: entry.cached_users.clone(),
        expenses: None,
        payments: None,
        recurring: None,
        server_date: sync.server_date,
        server_time: sync.server_time,
        rotated: None,
        claims: None,
        claim_secret_hash: None,
        reminder_handle_kid: sync.reminder_handle_kid,
        manifest: None,
        list: None,
        delta: None,
    })
}

/// What a failed write may not lose: the key epoch pin, the manifest pin and the floor.
fn guards(state: &LocalStorageState, id: Uuid) -> Option<(i32, Option<Pin>, Option<Pin>)> {
    state.projects.iter().find(|p| p.project_id == id).map(|p| (p.key_epoch_pin, p.manifest_pin.clone(), p.manifest_floor.clone()))
}

pub fn pins(state: &LocalStorageState) -> Vec<BatchAsked> {
    state.projects.iter().map(|p| (p.project_id, p.manifest_pin.clone(), p.manifest_floor.clone(), crate::server_fault::pin(p))).collect()
}

/// "Update the app" while the floor stands, its one action the store on native; the wait for a key
/// change or a member otherwise.
#[component]
pub fn ManifestBanner(update: bool, waiting: Option<Waiting>) -> Element {
    let store = crate::common::STORE_URL.get().copied();
    if update {
        return rsx! {
            div { id: "manifest-update", role: "status", class: "alert alert-info alert-soft text-sm flex items-center gap-3",
                RefreshIcon { size: ICON_INLINE }
                span { class: "flex-1 min-w-0 font-semibold", {tid!("update-required-title")} }
                if let Some(store) = store {
                    a {
                        id: "manifest-update-button",
                        class: "btn btn-sm btn-primary rounded-full shrink-0",
                        href: store,
                        onclick: move |_| haptic(Haptic::Light),
                        {tid!("update-required-button")}
                    }
                }
            }
        };
    }
    let Some(waiting) = waiting else { return rsx! {} };
    let label = match waiting {
        Waiting::KeyChange => tid!("manifest-key-change"),
        Waiting::Member => tid!("manifest-member-check"),
    };
    rsx! {
        div { id: "manifest-waiting", role: "status", class: "alert alert-soft text-sm flex items-center gap-3",
            ClockIcon { size: ICON_INLINE }
            span { class: "flex-1 min-w-0", "{label}" }
        }
    }
}

#[cfg(test)]
#[path = "manifest_read_tests.rs"]
mod tests;

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "manifest_read_schedule_tests.rs"]
mod schedule_tests;
