//! A server that went back below what this device verified (SPEC 15.10.7 A5, backlog 0.36). Before
//! the F2b writer there is no signed roster, so a project's pinned facts are its `key_epoch` and the
//! key this device opened rows with, and an account's is its `amk_epoch`. A rewind of either is a
//! server fault: the device keeps its keys, pins and cache, writes nothing for it, and says so. No
//! rule here reads the operator's freeze (IA4); the banner moves from "Waiting" to "Ask for link" on
//! this device's clock alone.

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use shared::{ProjectDto, ProjectSync};
use uuid::Uuid;

use crate::common::local_storage::{key_of, LocalStorageProject, LocalStorageState};
use crate::common::{haptic, Haptic, ListRow, RowTile};
use crate::crypto::{decrypt, key_to_fragment};
use crate::icons::{ClockIcon, KeyIcon, ICON_INLINE};
use crate::tid;

/// How long "Waiting" lasts before the banner offers to ask for a link.
pub const ASK_AFTER_SECS: i64 = 24 * 3600;
const CHANGES_KEPT: usize = 16;
pub const SERVER_FAULT: &str = "server-fault";

/// A key change this device made: a removal names the participant it removed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Change {
    pub epoch: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removee: Option<i32>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Verdict {
    Fault,
    /// The server is on this device's chain, at the epoch served when it said.
    Healthy(Option<i32>),
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Banner {
    Waiting,
    AskForLink,
    EraseDevice,
    ReplaceKeys,
}

/// The highest key epoch this device holds proof of: its pin, or one above its last replaced key.
pub fn pin(entry: &LocalStorageProject) -> i32 {
    let replaced = entry.previous_keys.iter().map(|(epoch, _)| epoch + 1).max().unwrap_or(0);
    entry.key_epoch_pin.max(replaced)
}

fn is_key_required(e: &ServerFnError) -> bool {
    matches!(e, ServerFnError::ServerError { message, code: 403, .. } if message == shared::errors::PROJECT_KEY_REQUIRED)
}

/// What a sync under `used` says of the server. A `key_epoch` below the pin is a rewind, whether or
/// not the held key opens the row (backlog 0.941); so is the held key, which opened rows past epoch
/// 0, refused as unknown rather than as replaced: the server no longer knows the key it served those
/// rows under.
pub fn judge(entry: Option<&LocalStorageProject>, used: &[u8; 32], synced: &Result<ProjectSync, ServerFnError>) -> Verdict {
    let Some(entry) = entry.filter(|e| key_of(e) == Some(*used)) else { return Verdict::Unknown };
    match synced {
        Ok(sync) => match &sync.project {
            Some(p) if p.key_epoch < pin(entry) => Verdict::Fault,
            Some(p) if decrypt(used, &p.payload).is_err() => Verdict::Unknown,
            Some(p) => Verdict::Healthy(Some(p.key_epoch)),
            None => Verdict::Healthy(None),
        },
        Err(e) if is_key_required(e) && entry.key_opened && pin(entry) > 0 => Verdict::Fault,
        Err(_) => Verdict::Unknown,
    }
}

/// Records `verdict`: a fault keeps the time it was first seen, a healthy answer clears it and
/// raises the pin. Nothing else changes, the keys and caches least of all.
pub fn apply(state: &mut LocalStorageState, project_id: Uuid, verdict: Verdict, now: i64) {
    let Some(entry) = state.projects.iter_mut().find(|p| p.project_id == project_id) else { return };
    match verdict {
        Verdict::Fault => {
            entry.fault_since.get_or_insert(now);
        }
        Verdict::Healthy(served) => {
            entry.fault_since = None;
            entry.key_epoch_pin = entry.key_epoch_pin.max(served.unwrap_or(0));
        }
        Verdict::Unknown => {}
    }
}

pub fn banner(since: i64, now: i64) -> Banner {
    if now - since >= ASK_AFTER_SECS { Banner::AskForLink } else { Banner::Waiting }
}

/// The account fault's banner. Only a rewound `amk_epoch` is undone by erasing this device: a
/// device with no pin goes through (SPEC 7.5), where a keypair fault fails sign-in on any device
/// and ends with the compromise rotation's fresh keypair (backlog 0.123).
pub fn account_banner(since: i64, rewound: bool, now: i64) -> Banner {
    match banner(since, now) {
        Banner::AskForLink if rewound => Banner::EraseDevice,
        Banner::AskForLink => Banner::ReplaceKeys,
        waiting => waiting,
    }
}

/// The sync's answer while the project is in the fault state: the page reads its cache, as offline.
pub fn fault_error() -> ServerFnError {
    ServerFnError::ServerError { message: SERVER_FAULT.into(), code: 0, details: None }
}

pub fn is_server_fault(e: &ServerFnError) -> bool {
    matches!(e, ServerFnError::ServerError { message, code: 0, .. } if message == SERVER_FAULT)
}

/// A key change this device committed at `epoch`. A redo of a lost one takes it off the list.
pub fn record_change(state: &mut LocalStorageState, project_id: Uuid, epoch: i32, removee: Option<i32>) {
    let Some(entry) = state.projects.iter_mut().find(|p| p.project_id == project_id) else { return };
    entry.key_epoch_pin = entry.key_epoch_pin.max(epoch);
    entry.own_changes.push(Change { epoch, removee });
    let over = entry.own_changes.len().saturating_sub(CHANGES_KEPT);
    entry.own_changes.drain(..over);
    if let Some(i) = entry.to_redo.iter().position(|c| c.removee == removee) {
        entry.to_redo.remove(i);
    }
}

/// The fork rule's replacement (SPEC 15.10.4): a link a member sent, opened while the project is in
/// the fault state, replaces the project here. Its keys, pins and caches go, the link is a first
/// sight, and the key changes the server lost become the "To redo" list. Who this device is in the
/// project stays. False, and nothing changed, outside the fault state or when `candidate` does not
/// open the served row.
pub fn replace_forked(state: &mut LocalStorageState, project_id: Uuid, candidate: &[u8; 32], served: &ProjectDto) -> bool {
    let Some(entry) = state.projects.iter_mut().find(|p| p.project_id == project_id) else { return false };
    if entry.fault_since.is_none() || served.id != project_id || decrypt(candidate, &served.payload).is_err() {
        return false;
    }
    let to_redo = entry.own_changes.iter().filter(|c| c.epoch > served.key_epoch).cloned().collect();
    *entry = LocalStorageProject {
        project_id,
        user_id: entry.user_id,
        anon_member_id: entry.anon_member_id,
        member_rotation: entry.member_rotation,
        synced_account: entry.synced_account,
        admin: entry.admin,
        encryption_key: Some(key_to_fragment(candidate)),
        key_opened: true,
        key_epoch_pin: served.key_epoch,
        to_redo,
        ..Default::default()
    };
    true
}

/// An account served below this device's pin (SPEC 15.10.7 A5): marked, never signed out of.
pub fn mark_account(state: &mut LocalStorageState, account: Uuid, rewound: bool, now: i64) {
    if rewound {
        state.account_faults.entry(account).or_insert(now);
    } else {
        state.account_faults.remove(&account);
    }
}

/// "Waiting", or the action once `asking` and a way to act is given: "Ask for link" unless
/// `ask_label` names another.
#[component]
pub fn ServerFaultBanner(id: String, asking: bool, on_ask: Option<EventHandler<()>>, ask_label: Option<String>) -> Element {
    let ask = on_ask.filter(|_| asking);
    let ask_label = ask_label.unwrap_or_else(|| tid!("fault-ask-link"));
    rsx! {
        div { id: "{id}", role: "status", class: "alert alert-warning alert-soft text-sm flex items-center gap-3",
            ClockIcon { size: ICON_INLINE }
            span { class: "flex-1 min-w-0 flex flex-col",
                span { class: "font-semibold", {tid!("fault-title")} }
                if ask.is_none() {
                    span { id: "{id}-waiting", {tid!("fault-waiting")} }
                }
            }
            if let Some(ask) = ask {
                button {
                    id: "{id}-ask",
                    r#type: "button",
                    class: "btn btn-sm btn-primary rounded-full shrink-0",
                    onclick: move |_| {
                        haptic(Haptic::Light);
                        ask.call(());
                    },
                    "{ask_label}"
                }
            }
        }
    }
}

/// The changes the server lost, one tap each.
#[component]
pub fn ToRedoList(rows: Vec<String>, on_redo: EventHandler<usize>) -> Element {
    rsx! {
        section { id: "to-redo", class: "flex flex-col",
            h2 { class: "list-header", {tid!("fault-to-redo")} }
            ul { class: "list-group", style: "--separator-inset: 3.75rem",
                for (i , label) in rows.into_iter().enumerate() {
                    ListRow {
                        key: "{i}",
                        id: "to-redo-{i}",
                        title: label,
                        chevron: true,
                        onclick: move |_| {
                            haptic(Haptic::Light);
                            on_redo.call(i);
                        },
                        RowTile { tint: "bg-base-200 text-base-content/70", KeyIcon {} }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_fixtures::make_project;
    use crate::crypto::generate_key;

    fn held(key: &[u8; 32], pin: i32) -> LocalStorageState {
        let mut state = LocalStorageState::default();
        state.projects.push(LocalStorageProject {
            project_id: Uuid::from_u128(1),
            user_id: Some(4),
            encryption_key: Some(key_to_fragment(key)),
            key_opened: true,
            key_epoch_pin: pin,
            ..Default::default()
        });
        state
    }

    fn served(key: &[u8; 32], epoch: i32) -> Result<ProjectSync, ServerFnError> {
        let mut project = make_project(key, Uuid::from_u128(1), "Voyage", "EUR");
        project.key_epoch = epoch;
        Ok(sync(Some(project)))
    }

    fn sync(project: Option<ProjectDto>) -> ProjectSync {
        ProjectSync { claim_secret_hash: None, reminder_handle_kid: None, manifest: None, list: None, delta: None, claims: None, data_version: 1, project, users: None, expenses: None, payments: None, recurring: None, server_date: None, server_time: None, rotated: None }
    }

    fn refused(message: &str, code: u16) -> Result<ProjectSync, ServerFnError> {
        Err(ServerFnError::ServerError { message: message.into(), code, details: None })
    }

    /// SPEC 15.10.7 A5 (backlog 0.36): a `key_epoch` below the one this device verified puts the
    /// project in the fault state, keys and cache untouched, and a sync back on the chain lifts it.
    #[test]
    fn a_rewound_key_epoch_puts_the_project_in_the_fault_state() {
        let key = generate_key();
        let mut state = held(&key, 2);
        let before = state.projects[0].clone();

        let verdict = judge(state.projects.first(), &key, &served(&key, 1));
        assert_eq!(verdict, Verdict::Fault);
        apply(&mut state, Uuid::from_u128(1), verdict, 1_000);
        assert_eq!(state.projects[0].fault_since, Some(1_000));
        assert_eq!(LocalStorageProject { fault_since: None, ..state.projects[0].clone() }, before, "keys, pins and cache kept");

        apply(&mut state, Uuid::from_u128(1), Verdict::Fault, 5_000);
        assert_eq!(state.projects[0].fault_since, Some(1_000), "first seen, not last");

        let back = judge(state.projects.first(), &key, &served(&key, 3));
        assert_eq!(back, Verdict::Healthy(Some(3)));
        apply(&mut state, Uuid::from_u128(1), back, 9_000);
        assert_eq!((state.projects[0].fault_since, state.projects[0].key_epoch_pin), (None, 3));
    }

    #[test]
    fn a_held_key_the_server_no_longer_knows_is_a_rewind_past_epoch_0_only() {
        let key = generate_key();
        let key_required = refused(shared::errors::PROJECT_KEY_REQUIRED, 403);
        assert_eq!(judge(held(&key, 1).projects.first(), &key, &key_required), Verdict::Fault);

        let mut replaced = held(&key, 0);
        replaced.projects[0].previous_keys = vec![(0, key_to_fragment(&generate_key()))];
        assert_eq!(judge(replaced.projects.first(), &key, &key_required), Verdict::Fault, "a replaced key is proof of epoch 1");

        assert_eq!(judge(held(&key, 0).projects.first(), &key, &key_required), Verdict::Unknown);
        let unopened = LocalStorageProject { key_opened: false, ..held(&key, 1).projects[0].clone() };
        assert_eq!(judge(Some(&unopened), &key, &key_required), Verdict::Unknown);
        assert_eq!(judge(held(&key, 1).projects.first(), &generate_key(), &key_required), Verdict::Unknown, "another key than the one held");
        for other in [refused(shared::errors::PROJECT_KEY_ROTATED, 403), refused("x", 500)] {
            assert_eq!(judge(held(&key, 1).projects.first(), &key, &other), Verdict::Unknown);
        }
        assert_eq!(judge(held(&key, 1).projects.first(), &key, &served(&generate_key(), 1)), Verdict::Unknown, "a row the key does not open");
        assert_eq!(judge(held(&key, 1).projects.first(), &key, &served(&generate_key(), 2)), Verdict::Unknown, "a key change to follow");
        let unchanged = Ok(sync(None));
        assert_eq!(judge(held(&key, 1).projects.first(), &key, &unchanged), Verdict::Healthy(None));
    }

    /// Backlog 0.941: a restore below the key change this device followed serves rows under the
    /// older key, which the held key does not open; their `key_epoch` is below the pin all the same.
    #[test]
    fn an_older_epochs_row_the_held_key_does_not_open_is_a_rewind() {
        let (k_old, k_held) = (generate_key(), generate_key());
        let mut replaced = held(&k_held, 0);
        replaced.projects[0].previous_keys = vec![(1, key_to_fragment(&k_old))];
        assert_eq!(judge(replaced.projects.first(), &k_held, &served(&k_old, 1)), Verdict::Fault);
        assert_eq!(judge(held(&k_held, 2).projects.first(), &k_held, &served(&k_old, 1)), Verdict::Fault);
    }

    #[test]
    fn the_banner_waits_a_day_on_this_devices_clock_then_asks_for_a_link() {
        assert_eq!(banner(1_000, 1_000), Banner::Waiting);
        assert_eq!(banner(1_000, 1_000 + ASK_AFTER_SECS - 1), Banner::Waiting);
        assert_eq!(banner(1_000, 1_000 + ASK_AFTER_SECS), Banner::AskForLink);
    }

    /// The fork rule: a link opened in the fault state replaces the project, and what this device
    /// changed above the served epoch is listed to redo; a redo takes its line off.
    #[test]
    fn a_link_opened_in_the_fault_state_replaces_the_project_and_lists_what_to_redo() {
        let (k_old, k_held) = (generate_key(), generate_key());
        let mut state = held(&k_held, 3);
        record_change(&mut state, Uuid::from_u128(1), 2, None);
        record_change(&mut state, Uuid::from_u128(1), 3, Some(7));
        let mut project = make_project(&k_old, Uuid::from_u128(1), "Voyage", "EUR");
        project.key_epoch = 1;

        assert!(!replace_forked(&mut state, Uuid::from_u128(1), &k_old, &project), "only in the fault state");
        state.projects[0].fault_since = Some(1);
        assert!(!replace_forked(&mut state, Uuid::from_u128(1), &generate_key(), &project), "a key that opens nothing");
        assert!(replace_forked(&mut state, Uuid::from_u128(1), &k_old, &project));

        let entry = &state.projects[0];
        assert_eq!(entry.encryption_key, Some(key_to_fragment(&k_old)));
        assert_eq!((entry.key_epoch_pin, entry.fault_since, entry.user_id), (1, None, Some(4)));
        assert!(entry.previous_keys.is_empty() && entry.own_changes.is_empty());
        assert_eq!(entry.to_redo, vec![Change { epoch: 2, removee: None }, Change { epoch: 3, removee: Some(7) }]);

        record_change(&mut state, Uuid::from_u128(1), 2, Some(7));
        assert_eq!(state.projects[0].to_redo, vec![Change { epoch: 2, removee: None }]);
    }

    /// Backlog 0.119: a rewound account waits a day on this device's clock, then points to Erase
    /// this device.
    #[test]
    fn a_rewound_account_points_to_erasing_this_device_after_a_day() {
        assert_eq!(account_banner(1_000, true, 1_000 + ASK_AFTER_SECS - 1), Banner::Waiting);
        assert_eq!(account_banner(1_000, true, 1_000 + ASK_AFTER_SECS), Banner::EraseDevice);
    }

    /// Backlog 0.123: a keypair fault waits a day, then offers the compromise rotation, which writes
    /// a fresh keypair; an erased device could not sign in again.
    #[test]
    fn a_keypair_fault_offers_to_replace_the_keys_after_a_day() {
        assert_eq!(account_banner(1_000, false, 1_000 + ASK_AFTER_SECS - 1), Banner::Waiting);
        assert_eq!(account_banner(1_000, false, 1_000 + ASK_AFTER_SECS), Banner::ReplaceKeys);
        assert_eq!(account_banner(1_000, true, 1_000 + 30 * ASK_AFTER_SECS), Banner::EraseDevice);
    }

    #[test]
    fn an_account_fault_is_marked_once_and_lifted_when_the_server_is_back() {
        let mut state = LocalStorageState::default();
        let account = Uuid::from_u128(9);
        mark_account(&mut state, account, true, 10);
        mark_account(&mut state, account, true, 20);
        assert_eq!(state.account_faults.get(&account), Some(&10));
        mark_account(&mut state, account, false, 30);
        assert!(state.account_faults.is_empty());
    }
}
