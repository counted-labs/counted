//! The F2a read of a served manifest (SPEC 15.8.2 "The read on the wire", backlog 0.430): every
//! answer that carries `project` is judged against the pin and the floor this device keeps, the pin
//! written before any entry is read, and nothing the pin guards taken when that write fails (SPEC
//! 15.10.7 "When a pin is written"). F2a has no roster or keyring reader: `bound` is `None` and the
//! window is never open. It keeps no entry list (backlog 0.745), so it never names `listSince`, and
//! does not compare rows with their entries.

use base64::{engine::general_purpose::STANDARD, Engine as _};
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use shared::{ProjectSync, ServedManifest};
use std::future::Future;
use uuid::Uuid;

use crate::common::local_storage::{cached_project_row, key_of, read_from_ls, write_or_refuse, LocalStorageProject, LocalStorageState};
use crate::common::{haptic, Haptic};
use crate::crypto::decrypt;
use crate::icons::{ClockIcon, RefreshIcon, ICON_INLINE};
use crate::server_fault::{apply, fault_error, judge as judge_key, Verdict};
use crate::tid;
use crate::v2_manifest::{check_anchor, check_manifest, check_secret, on_refusal, read_list, Checked, Manifest, OnRefusal, Pin, Refused};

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
}

/// `pin` is the pin that moved, written before any entry is read; `accepted` ends the update state.
#[derive(Debug, Clone, PartialEq)]
pub struct Read {
    pub pin: Option<Pin>,
    pub accepted: bool,
    pub outcome: Outcome,
}

impl Read {
    fn of(outcome: Outcome) -> Read {
        Read { pin: None, accepted: false, outcome }
    }

    pub fn faults(&self) -> bool {
        matches!(&self.outcome, Outcome::Refused { on: OnRefusal::ServerFault | OnRefusal::UpdateAppAndServerFault | OnRefusal::Rebuild, .. })
    }

    /// Whether the served rows are taken, `pinned` once this read is recorded: a pinned device takes
    /// none it cannot check against an accepted manifest, one with a floor alone reads as 15.7.
    pub fn takes_rows(&self, pinned: bool) -> bool {
        match &self.outcome {
            Outcome::AsV1 | Outcome::Taken => true,
            Outcome::AskWhole => false,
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

fn entries(manifest: &Manifest, sync: &ProjectSync) -> Result<(), Refused> {
    match (&sync.list, &sync.delta) {
        (Some(list), None) => read_list(manifest, &list.iter().map(|entry| b64(entry)).collect::<Result<Vec<_>, _>>()?).map(|_| ()),
        _ => Err(Refused::Malformed),
    }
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
/// list holds.
pub fn judge(pin: Option<Pin>, floor: Option<Pin>, project: Uuid, current: Option<(u32, [u8; 32])>, sync: &ProjectSync, retried: bool) -> Read {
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
        None => Ok(Checked::Wait),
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
    let outcome = match entries(&manifest, sync) {
        Ok(()) => Outcome::Taken,
        Err(_) if !retried => Outcome::AskWhole,
        Err(refused) => refuse(moved.clone().or(pin), floor, refused).outcome,
    };
    Read { pin: moved, accepted: outcome == Outcome::Taken, outcome }
}

/// What `read` leaves in the store: the moved pin, the floor dropped by an acceptance or set by a
/// newer writer, the waiting shown, and the server fault's first sight.
pub fn record(entry: &mut LocalStorageProject, read: &Read, now: i64) {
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

/// `None`: the list was refused, to be asked again.
fn step(id: Uuid, used: &[u8; 32], synced: Result<ProjectSync, ServerFnError>, retried: bool, now: i64) -> Option<Taken> {
    let stored = read_from_ls();
    let entry = stored.projects.iter().find(|p| p.project_id == id);
    let verdict = judge_key(entry, used, &synced);
    let read = match &synced {
        Ok(sync) if verdict != Verdict::Fault && sync.project.is_some() => {
            Some(judge(entry.and_then(|e| e.manifest_pin.clone()), entry.and_then(|e| e.manifest_floor.clone()), id, current(used, sync), sync, retried))
        }
        _ => None,
    };
    let shown = match &read {
        Some(read) if read.faults() => Verdict::Fault,
        None | Some(Read { outcome: Outcome::AsV1 | Outcome::Taken | Outcome::Refused { on: OnRefusal::AsWithoutManifest, .. }, .. }) => verdict,
        Some(_) => Verdict::Unknown,
    };
    let (written, landed) = write_or_refuse(|state| {
        apply(state, id, shown, now);
        if let (Some(read), Some(entry)) = (&read, state.projects.iter_mut().find(|p| p.project_id == id)) {
            record(entry, read, now);
        }
    });
    if !landed && guards(&stored, id) != guards(&written, id) {
        return Some(Taken { synced: Err(fault_error()), unsaved: true });
    }
    let pinned = written.projects.iter().any(|p| p.project_id == id && p.manifest_pin.is_some());
    let taken = match &read {
        _ if verdict == Verdict::Fault => Err(fault_error()),
        Some(read) if read.outcome == Outcome::AskWhole => return None,
        Some(read) if !read.takes_rows(pinned) => Err(fault_error()),
        _ => synced,
    };
    Some(Taken { synced: taken, unsaved: false })
}

/// One project's answer through the judge and the store, `again` the same request with no
/// `listSince`, sent once after a refused list.
pub async fn take<Fut: Future<Output = Result<ProjectSync, ServerFnError>>>(id: Uuid, used: [u8; 32], synced: Result<ProjectSync, ServerFnError>, again: impl FnOnce() -> Fut, now: i64) -> Taken {
    match step(id, &used, synced, false, now) {
        Some(taken) => taken,
        None => step(id, &used, again().await, true, now).expect("a retried read never asks again"),
    }
}

/// The batch's judge for one answer, on the state the batch writes once: `None` when the answer
/// carries no project this device holds.
pub fn judge_in(state: &mut LocalStorageState, sync: &ProjectSync, retried: bool, now: i64) -> Option<Read> {
    let id = sync.project.as_ref()?.id;
    let entry = state.projects.iter_mut().find(|p| p.project_id == id)?;
    let current = key_of(entry).and_then(|key| current(&key, sync));
    let read = judge(entry.manifest_pin.clone(), entry.manifest_floor.clone(), id, current, sync, retried);
    record(entry, &read, now);
    Some(read)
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

pub fn pins(state: &LocalStorageState) -> Vec<(Uuid, Option<Pin>, Option<Pin>)> {
    state.projects.iter().map(|p| (p.project_id, p.manifest_pin.clone(), p.manifest_floor.clone())).collect()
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
