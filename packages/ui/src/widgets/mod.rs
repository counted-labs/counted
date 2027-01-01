//! Home screen widgets (backlog 50.1, note n-50-1). The app writes what the widgets show into one
//! sealed store after each sync of the projects page, and only while a widget is placed; the widget
//! process opens it with the store key, renders it with [`view`] and never reaches the network.
//! Nothing here goes to the server.

#[cfg(not(target_arch = "wasm32"))]
pub mod view;
mod host;
mod sheet;

pub use host::{WidgetHost, WIDGET_PICK};
pub use sheet::{PickRow, WidgetSheet};

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};
use uuid::Uuid;

use crate::common::fx_cache::CachedFx;
use crate::common::{persist, LocalStorageState};
use crate::expenses::helpers::my_spending::{personal_month, GroupLedger};

pub const STORE: &str = "counted_widgets";
const LABEL: &str = "widgets";
/// The medium widget's rows: me and the members who owe most (backlog 50.6).
const ROWS: usize = 4;
const CATEGORIES: usize = 3;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct WidgetStore {
    pub lang: String,
    /// The last sync of the projects page, unix seconds; 0 before the first.
    pub synced_at: i64,
    pub placed: BTreeMap<i32, Placement>,
    pub list: bool,
    pub projects: Vec<Snapshot>,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    pub project_id: Uuid,
    pub hide: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub project_id: Uuid,
    pub name: String,
    pub emoji: Option<String>,
    pub currency: String,
    pub writable: bool,
    pub kind: Kind,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum Kind {
    /// Mine, positive when I am owed; `None` until I picked my participant there. `members` from
    /// who owes most, up to [`ROWS`] with me among them, `others` the members left out; both empty
    /// for a project only the list shows.
    Group {
        balance: Option<f64>,
        #[serde(default)]
        members: Vec<Member>,
        #[serde(default)]
        others: usize,
    },
    /// `None` until the personal project has been opened on this device.
    Personal(Option<Month>),
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Member {
    pub name: String,
    /// Positive when the group owes them.
    pub balance: f64,
    pub me: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Spend {
    /// A built-in parent's stable id, translated where it is drawn.
    pub category: String,
    /// The user's rename of it.
    pub name: Option<String>,
    pub amount: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Month {
    pub year: i32,
    pub month: u32,
    pub own: f64,
    pub groups: f64,
    /// Every ceiling together, `(limit, spent)`.
    pub budget: Option<(f64, f64)>,
    /// The month's biggest parent categories, own spending and counted shares together.
    #[serde(default)]
    pub categories: Vec<Spend>,
}

/// The widgets the launcher holds for this app. `balance` are the one-project widgets.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Placed {
    pub balance: Vec<i32>,
    pub list: bool,
}

pub struct NativeWidgets {
    pub placed: Arc<dyn Fn() -> Placed + Send + Sync>,
    pub reload: Arc<dyn Fn() + Send + Sync>,
}

static NATIVE: OnceLock<NativeWidgets> = OnceLock::new();

/// Installed by `mobile` on Android. Web, desktop and iOS have none, and nothing here runs there.
pub fn set_native(widgets: NativeWidgets) {
    let _ = NATIVE.set(widgets);
}

pub fn available() -> bool {
    NATIVE.get().is_some()
}

/// What the projects page knows once its ledgers are decrypted.
pub struct Inputs<'a> {
    pub state: &'a LocalStorageState,
    pub ledgers: &'a [GroupLedger],
    pub uncounted: &'a crate::preferences::Uncounted,
    pub fx: Option<&'a CachedFx>,
    pub today: shared::time::Date,
    pub lang: String,
    /// Set when `ledgers` come from a sync answered now, not from the cache alone.
    pub synced_at: Option<i64>,
}

/// The store the widgets read, rewritten only when it changes; removed when no widget is placed.
pub fn refresh(inputs: &Inputs) {
    let Some(native) = NATIVE.get() else { return };
    let previous = read();
    let next = build(previous.clone(), &(native.placed)(), inputs);
    if next != previous {
        write(next.as_ref(), native);
    }
}

fn write(store: Option<&WidgetStore>, native: &NativeWidgets) {
    match store {
        Some(store) => {
            persist::write_json(STORE, LABEL, store);
        }
        None => persist::remove_store(STORE),
    }
    (native.reload)();
}

/// The widget `id` now shows `project_id`.
pub fn assign(id: i32, project_id: Uuid, hide: bool, inputs: &Inputs) {
    let Some(native) = NATIVE.get() else { return };
    let mut store = read().unwrap_or_default();
    store.placed.insert(id, Placement { project_id, hide });
    write(build(Some(store), &(native.placed)(), inputs).as_ref(), native);
}

/// Sign-out and erase: nothing stays for a widget to show, and every widget asks for a project again.
pub fn clear() {
    let Some(native) = NATIVE.get() else { return };
    persist::remove_store(STORE);
    (native.reload)();
}

pub fn placement(id: i32) -> Option<Placement> {
    read().and_then(|s| s.placed.get(&id).copied())
}

fn read() -> Option<WidgetStore> {
    persist::read_json(STORE)
}

/// The projects the picker offers: the personal one, then each group where I picked my participant.
pub fn choices(state: &LocalStorageState, ledgers: &[GroupLedger]) -> Vec<Uuid> {
    let personal = state.personal_project.filter(|id| ledgers.iter().any(|l| l.project_id == *id));
    personal
        .into_iter()
        .chain(ledgers.iter().filter(|l| Some(l.project_id) != personal && l.data.project_status != shared::ProjectStatus::Archived).map(|l| l.project_id))
        .collect()
}

pub fn pick_rows(inputs: &Inputs) -> Vec<PickRow> {
    choices(inputs.state, inputs.ledgers)
        .into_iter()
        .filter_map(|id| snapshot(id, inputs))
        .map(|s| PickRow {
            project_id: s.project_id,
            detail: detail(&s, &inputs.lang),
            personal: matches!(s.kind, Kind::Personal(_)),
            name: s.name,
            emoji: s.emoji,
        })
        .collect()
}

/// The web has no widgets, and no locale but the one it loaded.
#[cfg(not(target_arch = "wasm32"))]
fn detail(s: &Snapshot, lang: &str) -> String {
    view::detail(s, lang, shared::time::DateTime::now_utc().unix_secs())
}

#[cfg(target_arch = "wasm32")]
fn detail(_: &Snapshot, _: &str) -> String {
    String::new()
}

pub fn build(previous: Option<WidgetStore>, placed: &Placed, inputs: &Inputs) -> Option<WidgetStore> {
    let mut store = previous.unwrap_or_default();
    store.placed.retain(|id, _| placed.balance.contains(id));
    store.list = placed.list;
    if store.placed.is_empty() && !store.list {
        return None;
    }
    store.lang = inputs.lang.clone();
    if let Some(at) = inputs.synced_at {
        store.synced_at = at;
    }
    let listed = if store.list { choices(inputs.state, inputs.ledgers) } else { Vec::new() };
    let shown: Vec<Uuid> = listed.into_iter().chain(store.placed.values().map(|p| p.project_id)).fold(Vec::new(), |mut out, id| {
        if !out.contains(&id) {
            out.push(id);
        }
        out
    });
    let placed: Vec<Uuid> = store.placed.values().map(|p| p.project_id).collect();
    store.projects = shown
        .iter()
        .filter_map(|id| snapshot(*id, inputs))
        .map(|mut s| {
            if !placed.contains(&s.project_id) {
                match &mut s.kind {
                    Kind::Group { members, others, .. } => {
                        members.clear();
                        *others = 0;
                    }
                    Kind::Personal(Some(m)) => m.categories.clear(),
                    Kind::Personal(None) => {}
                }
            }
            s
        })
        .collect();
    Some(store)
}

fn snapshot(id: Uuid, inputs: &Inputs) -> Option<Snapshot> {
    let ledger = inputs.ledgers.iter().find(|l| l.project_id == id)?;
    let personal = inputs.state.personal_project == Some(id);
    let kind = if personal {
        Kind::Personal(personal_month(inputs.state, id, inputs.ledgers, inputs.uncounted, inputs.fx, inputs.today).map(|m| Month {
            year: m.month.year(),
            month: m.month.month(),
            own: m.totals.personal,
            groups: m.totals.groups,
            budget: m.budget,
            categories: m.categories.into_iter().take(CATEGORIES).map(|(category, name, amount)| Spend { category: category.into(), name, amount }).collect(),
        }))
    } else {
        let balance = ledger.me.map(|me| ledger.data.summary.summary.get(&me).copied().unwrap_or(0.0));
        let (members, others) = ranked(ledger);
        Kind::Group { balance, members, others }
    };
    Some(Snapshot {
        project_id: id,
        name: ledger.name.clone(),
        emoji: match crate::common::tile_text(&ledger.name, ledger.emoji.as_deref()) {
            (e, true) => Some(e),
            _ => None,
        },
        currency: ledger.data.currency.clone(),
        writable: ledger.data.project_status == shared::ProjectStatus::Ongoing && !ledger.data.read_only,
        kind,
    })
}

/// Who owes most first, me kept whatever my rank.
fn ranked(ledger: &GroupLedger) -> (Vec<Member>, usize) {
    let mut all: Vec<Member> = ledger
        .data
        .summary
        .summary
        .iter()
        .map(|(id, balance)| Member {
            name: ledger.data.user_names.get(id).cloned().unwrap_or_default(),
            balance: *balance,
            me: ledger.me == Some(*id),
        })
        .collect();
    all.sort_by(|a, b| a.balance.total_cmp(&b.balance).then_with(|| a.name.cmp(&b.name)));
    let total = all.len();
    let room = ROWS - usize::from(all.iter().any(|m| m.me));
    let mut taken = 0;
    all.retain(|m| {
        m.me || {
            taken += 1;
            taken <= room
        }
    });
    let others = total - all.len();
    (all, others)
}

/// The views the Android widget process asks for, as JSON: opened with the store key it unwrapped,
/// with no Dioxus runtime, or with none when the phone has no store key. `lang` is the phone's, for
/// a widget the app has not written yet; `now` and `offset` are the phone's clock and UTC offset, in
/// seconds.
#[cfg(not(target_arch = "wasm32"))]
pub fn views_json(data_dir: &std::path::Path, store_key: Option<&[u8; 32]>, ids: &[i32], lang: &str, now: i64, offset: i32) -> Option<String> {
    let store = store_key.and_then(|key| open_store(data_dir, key));
    let views: BTreeMap<i32, view::View> = ids.iter().map(|id| (*id, view::balance(store.as_ref(), *id, lang, now, offset))).collect();
    serde_json::to_string(&views).ok()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn list_json(data_dir: &std::path::Path, store_key: Option<&[u8; 32]>, lang: &str, now: i64, offset: i32) -> Option<String> {
    serde_json::to_string(&view::list(store_key.and_then(|key| open_store(data_dir, key)).as_ref(), lang, now, offset)).ok()
}

#[cfg(not(target_arch = "wasm32"))]
fn open_store(data_dir: &std::path::Path, store_key: &[u8; 32]) -> Option<WidgetStore> {
    let bytes = std::fs::read(data_dir.join(format!("{STORE}.json"))).ok()?;
    serde_json::from_slice(&crate::common::store_seal::open(store_key, STORE, &bytes)?).ok()
}

#[cfg(test)]
mod tests;
