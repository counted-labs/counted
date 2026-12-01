//! The user's side of an entry parked for its choice (SPEC 15.9.5): what its sheet shows, the
//! version its picks write, its discard, the rows badged for it, its line in the unsent list and
//! when its toast is raised. Only an entry read as 3.4.1 is ever parked, so under 3.4.0 every
//! function here finds nothing.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use serde_json::Value;
use shared::entity::{EID, SLOT};
use shared::merge::{self, Conflict, Group, Payload, Side};
use shared::{EncryptedPair, ExpensePayload, ExpenseType, ProjectPayload};
use uuid::Uuid;

use super::haptics::Haptic;
use super::local_storage::{cached_project_row, key_of, previous_keys_of, LocalStorageState};
use super::offline_queue::{Build, Entry, OpKind, RemoveOp, Slot, WriteOp};
use super::queue_store::{leave, takes_version, write_version, Snapshot, Store};
use super::write_fresh::{adopt, Looked, NextVersion, Outcome, Park, Pending, Resolution, Sealer, Seen};

/// A pair as this build's typed payload reads it.
pub fn opened(sealer: &impl Sealer, slot: Slot, pair: &EncryptedPair) -> Option<Payload> {
    let plain = sealer.open(pair).ok()?;
    let value = match slot {
        Slot::Expense => serde_json::from_str::<ExpensePayload>(&plain).and_then(serde_json::to_value),
        Slot::Project => serde_json::from_str::<ProjectPayload>(&plain).and_then(serde_json::to_value),
    };
    match value.ok()? {
        Value::Object(payload) => Some(payload),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Edit,
    Delete,
    Add,
    Project,
}

pub fn kind_of(entry: &Entry) -> Option<Kind> {
    match &entry.op.as_ref()?.op {
        OpKind::Write(w) if w.slot == Slot::Project => Some(Kind::Project),
        OpKind::Write(_) if entry.creates() => Some(Kind::Add),
        OpKind::Write(_) => Some(Kind::Edit),
        OpKind::Remove(_) => Some(Kind::Delete),
        _ => None,
    }
}

fn slot_of(entry: &Entry) -> Slot {
    match kind_of(entry) {
        Some(Kind::Project) => Slot::Project,
        _ => Slot::Expense,
    }
}

/// The status line of a parked entry in the unsent list. `gone` holds the keys of the versions
/// whose sheet found their row deleted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Waiting,
    DiscardOnly,
}

pub fn unsent_line(entry: &Entry, gone: &HashSet<String>) -> Option<Line> {
    if !entry.parked() {
        return None;
    }
    match kind_of(entry) {
        Some(Kind::Add) => Some(Line::DiscardOnly),
        _ if moving(entry) => Some(Line::DiscardOnly),
        _ if gone.contains(&entry.key) => Some(Line::DiscardOnly),
        _ => Some(Line::Waiting),
    }
}

pub fn unsent_lines(unsent: &[(Entry, String)], gone: &HashSet<String>) -> Vec<Option<Line>> {
    unsent.iter().map(|(entry, _)| unsent_line(entry, gone)).collect()
}

/// The name the entry's row has in this device's copy of the project, as its row shows it: `None`
/// for an entry with no row, a row not cached here, one that opens under no key held here, and
/// every entry read as 3.4.0, which reads no `write` or `remove`.
pub fn row_name(entry: &Entry, state: &LocalStorageState) -> Option<String> {
    let held = state.projects.iter().find(|p| Some(p.project_id) == entry.project)?;
    let keys: Vec<[u8; 32]> = key_of(held).into_iter().chain(previous_keys_of(held)).collect();
    let name = match kind_of(entry)? {
        Kind::Project => {
            let row = cached_project_row(state, held.project_id)?;
            keys.iter().find_map(|k| crate::decrypted::decrypt_project(k, row).ok())?.name
        }
        Kind::Edit | Kind::Delete => {
            let id = i32::try_from(entry.row()?).ok()?;
            let row = held.cached_expenses.as_ref()?.iter().find(|e| e.id == id)?;
            keys.iter().find_map(|k| crate::decrypted::decrypt_expense(k, row).ok())?.name
        }
        Kind::Add => return None,
    };
    Some(name).filter(|n| !n.is_empty())
}

/// The rows of `project_id` an entry waits on its user for, each with that entry's id.
pub fn badged_rows(queue: &[Entry], project_id: Uuid) -> HashMap<i32, Uuid> {
    queue
        .iter()
        .filter(|e| e.parked() && e.project == Some(project_id) && matches!(kind_of(e), Some(Kind::Edit | Kind::Delete)))
        .filter_map(|e| Some((i32::try_from(e.row()?).ok()?, e.id?)))
        .collect()
}

/// A park writes the next version of a ready one, and a ready version past the first is a choice:
/// so a parked version from generation 2 was chosen on and parked again.
pub fn asked_again(entry: &Entry) -> bool {
    entry.parked() && entry.gen >= 2
}

/// The entries the drain may still send: a parked one counts only once it is chosen on.
pub fn sendable(queue: &[Entry]) -> usize {
    queue.iter().filter(|e| !e.parked()).count()
}

/// The retry trigger: true when more entries may be sent than at the last call, a choice included,
/// which leaves the queue as long as it was.
pub fn sendable_grew(last: &std::cell::Cell<usize>, queue: &[Entry]) -> bool {
    let now = sendable(queue);
    now > last.replace(now)
}

/// The versions parked since the last call, by storage key; the first call only learns what is
/// already parked.
pub fn newly_parked<'a>(seen: &mut Option<BTreeSet<String>>, queue: &'a [Entry]) -> Vec<&'a Entry> {
    let now: BTreeSet<String> = queue.iter().filter(|e| e.parked()).map(|e| e.key.clone()).collect();
    let fresh = match seen.as_ref() {
        Some(before) => queue.iter().filter(|e| e.parked() && !before.contains(&e.key)).collect(),
        None => Vec::new(),
    };
    *seen = Some(now);
    fresh
}

/// The toast's name: the entry's own when one entry is new, none for several.
pub fn toast_name(fresh: &[&Entry], name: impl Fn(&Entry) -> String) -> Option<String> {
    match fresh {
        [] => None,
        [one] => Some(name(one)),
        _ => Some(String::new()),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Discarded {
    Done,
    /// Nothing of the entry is live any more: sent or discarded elsewhere.
    NothingLeft,
    /// Storage holds another version than the one shown, or it is no longer parked: nothing is
    /// discarded.
    Moved,
    Failed,
}

/// The `x` key of `shown`, written only while `shown` is still the live version and parked.
pub fn discard_choice(store: &mut dyn Store, build: Build, shown: &Entry) -> Discarded {
    let snap = Snapshot::read_as(build, store);
    let Some(live) = snap.entries().into_iter().find(|e| e.id.is_some() && e.id == shown.id) else { return Discarded::NothingLeft };
    if live.key != shown.key || !live.parked() {
        return Discarded::Moved;
    }
    match leave(store, &snap, &live) {
        true => Discarded::Done,
        false => Discarded::Failed,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Written {
    Done,
    /// Nothing of the entry is live any more.
    Gone,
    /// Storage holds another version than the one shown, or it is no longer parked.
    Moved,
    Rejected,
    Failed,
}

/// A failure the open sheet shows itself: a toast would sit under it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    NotSaved,
    NotDiscarded,
}

/// What the sheet does once storage answered. `Reload` keeps it open on the entry's current
/// version, which the host mounts anew, or closes when that version is no longer parked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Then {
    Close,
    CloseNothingLeft,
    Reload,
    Fail(Failure),
}

/// `None` is a step storage could not run.
pub fn after_write(written: Option<Written>) -> Then {
    match written {
        Some(Written::Done | Written::Gone) => Then::Close,
        Some(Written::Moved) => Then::Reload,
        Some(Written::Rejected | Written::Failed) | None => Then::Fail(Failure::NotSaved),
    }
}

pub fn after_discard(discarded: Option<Discarded>) -> Then {
    match discarded {
        Some(Discarded::Done) => Then::Close,
        Some(Discarded::NothingLeft) => Then::CloseNothingLeft,
        Some(Discarded::Moved) => Then::Reload,
        Some(Discarded::Failed) | None => Then::Fail(Failure::NotDiscarded),
    }
}

/// Played once storage answered: success only for a choice this sheet wrote, an error for a
/// failure the sheet shows, nothing for a change gone or moved elsewhere.
pub fn haptic_after_write(written: Option<Written>) -> Option<Haptic> {
    match written {
        Some(Written::Done) => Some(Haptic::Success),
        Some(Written::Gone | Written::Moved) => None,
        Some(Written::Rejected | Written::Failed) | None => Some(Haptic::Error),
    }
}

pub fn haptic_after_discard(discarded: Option<Discarded>) -> Option<Haptic> {
    match after_discard(discarded) {
        Then::Close => Some(Haptic::Warning),
        Then::Fail(_) => Some(Haptic::Error),
        _ => None,
    }
}

/// The choice `op`, written as the next version of `shown` only while `shown` is still the live
/// version and parked.
pub fn write_choice(store: &mut dyn Store, build: Build, shown: &Entry, op: &OpKind, rid: Uuid) -> Written {
    let snap = Snapshot::read_as(build, store);
    let Some(live) = snap.entries().into_iter().find(|e| e.id.is_some() && e.id == shown.id) else { return Written::Gone };
    if live.key != shown.key || !live.parked() {
        return Written::Moved;
    }
    if !takes_version(&snap, &live, op, None) {
        return Written::Rejected;
    }
    match write_version(store, &snap, &live, op, None, rid) {
        true => Written::Done,
        false => Written::Failed,
    }
}

/// The entry's own `op` with what its user chose: its target and type kept.
pub fn chosen_op(own: &OpKind, next: &NextVersion) -> Option<OpKind> {
    match (own, &next.intent) {
        (OpKind::Write(w), Some(intent)) => {
            Some(OpKind::Write(WriteOp { base: Some(next.base.clone()), base_rev: next.base_rev, intent: intent.clone(), ..w.clone() }))
        }
        (OpKind::Remove(r), None) => Some(OpKind::Remove(RemoveOp { base: Some(next.base.clone()), base_rev: next.base_rev, ..r.clone() })),
        _ => None,
    }
}

/// What the sheet was given to decide on.
#[derive(Clone, Debug, PartialEq)]
pub enum Material {
    Looked(Looked),
    /// A creation's own values, its project gone; `None` when they do not open.
    Creation(Option<Payload>),
    /// The entry opens under no key held here.
    Unopened,
}

#[derive(Clone, Debug)]
pub enum Basis {
    Pick(Pending),
    /// Nothing left to pick: this version is written as it stands.
    Ready(OpKind),
}

impl PartialEq for Basis {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Basis::Pick(a), Basis::Pick(b)) => a == b,
            (Basis::Ready(a), Basis::Ready(b)) => serde_json::to_value(a).ok() == serde_json::to_value(b).ok(),
            _ => false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Asked {
    pub basis: Basis,
    pub slot: Slot,
    /// The expense or project as it is on the project now.
    pub name: String,
    pub again: bool,
    /// The user's side is what this device holds, not a change: an entry with no `base`.
    pub on_device: bool,
}

/// A remove its user confirms: the row as it is now, and `op`, the remove of that row. `changed`
/// only when the row is known to have changed since the user deleted it.
#[derive(Clone, Debug)]
pub struct Removal {
    pub row: Payload,
    pub op: OpKind,
    pub changed: bool,
    pub again: bool,
}

impl PartialEq for Removal {
    fn eq(&self, other: &Self) -> bool {
        self.row == other.row && self.changed == other.changed && self.again == other.again && serde_json::to_value(&self.op).ok() == serde_json::to_value(&other.op).ok()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum View {
    Conflict(Box<Asked>),
    Remove(Box<Removal>),
    GoneExpense(Payload),
    NotAdded(Payload),
    GoneProject(Payload),
    RemovedGone,
    DiscardOnly,
    Unreachable(super::write_fresh::Later),
}

impl View {
    pub fn discard_only(&self) -> bool {
        matches!(self, View::GoneExpense(_) | View::NotAdded(_) | View::GoneProject(_) | View::RemovedGone | View::DiscardOnly)
    }
}

/// Deleted wins: a creation is only discarded, and so is a row gone or an entry this build cannot
/// write on. A remove is confirmed on the row shown, or discarded; a move's only discarded.
pub fn view_of(entry: &Entry, material: Material, label: &str, check: impl Fn(&Payload) -> Vec<Group>, sealer: &impl Sealer) -> View {
    let Some(own) = entry.op.as_ref().map(|q| q.op.clone()) else { return View::DiscardOnly };
    let slot = slot_of(entry);
    let asked = |basis: Basis, name: String, on_device: bool| {
        View::Conflict(Box::new(Asked { basis, slot, name: if name.is_empty() { label.to_string() } else { name }, again: asked_again(entry), on_device }))
    };
    match (kind_of(entry), material) {
        (Some(Kind::Add), Material::Creation(Some(mine))) => View::NotAdded(mine),
        (Some(Kind::Add) | None, _) => View::DiscardOnly,
        (Some(Kind::Delete), _) if moving(entry) => View::DiscardOnly,
        (_, Material::Creation(_) | Material::Unopened) => View::DiscardOnly,
        (Some(Kind::Delete), Material::Looked(looked)) => removal(entry, &own, looked, sealer).unwrap_or(View::DiscardOnly),
        (_, Material::Looked(Looked::WouldSend) | Material::Looked(Looked::Now(Outcome::Landed { .. }))) if has_base(&own) => {
            asked(Basis::Ready(own), String::new(), false)
        }
        (_, Material::Looked(Looked::Now(outcome))) => match outcome {
            Outcome::Parked(Park::Conflict(pending)) => {
                let name = name_of(&pending.seen.payload);
                asked(Basis::Pick(*pending), name, false)
            }
            Outcome::Parked(Park::NoBase { seen, mine: Some(mine) }) => {
                let name = name_of(&seen.payload);
                match unbased(slot, seen, &mine, &own, check, sealer) {
                    Some(basis) => asked(basis, name, true),
                    None => View::DiscardOnly,
                }
            }
            Outcome::Parked(Park::Gone { mine }) if slot == Slot::Project => View::GoneProject(mine),
            Outcome::Parked(Park::Gone { mine }) => View::GoneExpense(mine),
            Outcome::RetryLater(later) => View::Unreachable(later),
            _ => View::DiscardOnly,
        },
        _ => View::DiscardOnly,
    }
}

fn removal(entry: &Entry, own: &OpKind, looked: Looked, sealer: &impl Sealer) -> Option<View> {
    let (row, base, base_rev, changed) = match looked {
        Looked::Now(Outcome::Parked(Park::ChangedSinceRemoved(seen))) => (seen.payload, seen.pair, seen.rev, true),
        Looked::Now(Outcome::Parked(Park::NoBase { seen, mine: None })) => (seen.payload, seen.pair, seen.rev, false),
        Looked::WouldSend => match own {
            OpKind::Remove(RemoveOp { base: Some(base), base_rev, .. }) => (opened(sealer, Slot::Expense, base)?, base.clone(), *base_rev, false),
            _ => return None,
        },
        Looked::Now(Outcome::Landed { sent: false, .. }) => return Some(View::RemovedGone),
        Looked::Now(Outcome::RetryLater(later)) => return Some(View::Unreachable(later)),
        _ => return None,
    };
    let op = chosen_op(own, &NextVersion { base, base_rev, intent: None })?;
    Some(View::Remove(Box::new(Removal { row, op, changed, again: changed && asked_again(entry) })))
}

/// A move's remove, which names its creation in `after`: only discarded until moves have a sheet.
fn moving(entry: &Entry) -> bool {
    kind_of(entry) == Some(Kind::Delete) && entry.after.is_some()
}

/// Whether the sheet reads the row as it is now.
pub fn reads_row(entry: &Entry) -> bool {
    matches!(kind_of(entry), Some(Kind::Edit | Kind::Project | Kind::Delete)) && !moving(entry)
}

/// The sheet found the row deleted: the entry's line says it can only be discarded.
pub fn found_gone(view: &View) -> bool {
    matches!(view, View::GoneExpense(_) | View::GoneProject(_) | View::RemovedGone)
}

fn has_base(op: &OpKind) -> bool {
    matches!(op, OpKind::Write(w) if w.base.is_some())
}

fn name_of(payload: &Payload) -> String {
    payload.get("name").and_then(Value::as_str).unwrap_or_default().to_string()
}

const NO_BASE: &str = "\u{0}counted.no-base";

/// The groups a form of this build lets its user change: the only ones an entry with no `base` can
/// have changed. Any other differs because the row moved, and keeps what the row holds.
fn editable(slot: Slot, group: &str) -> bool {
    match slot {
        Slot::Expense => matches!(group, "money" | "name" | "date" | "description" | "category"),
        Slot::Project => matches!(group, "name" | "emoji" | "status"),
    }
}

fn merge_kind(slot: Slot) -> merge::Kind {
    match slot {
        Slot::Expense => merge::Kind::Expense,
        Slot::Project => merge::Kind::Project,
    }
}

/// An entry with no `base` (a 3.4.0 entry parked by 3.4.1): every editable group in which the row
/// and the user's values differ is asked, as both sides changed it. So is an entry with no
/// `base_rev` whose `base` or row is of the old format and not as its user saw it: the version its
/// picks make has the row read as `base`, its pair, which the replay writes while that pair is served.
pub fn unbased(slot: Slot, seen: Seen, mine: &Payload, own: &OpKind, check: impl Fn(&Payload) -> Vec<Group>, sealer: &impl Sealer) -> Option<Basis> {
    let mut mine = mine.clone();
    for key in [EID, SLOT] {
        if let (false, Some(value)) = (mine.contains_key(key), seen.payload.get(key)) {
            mine.insert(key.to_string(), value.clone());
        }
    }
    let mut base = mine.clone();
    for (group, keys) in merge::groups(merge_kind(slot)) {
        if editable(slot, group) && keys.iter().any(|k| seen.payload.get(*k) != mine.get(*k)) {
            for key in keys.iter() {
                base.insert(key.to_string(), Value::String(NO_BASE.into()));
            }
        }
    }
    match merge::merge(merge_kind(slot), &base, &seen.payload, &mine, check) {
        merge::Outcome::Choose(choice) if !choice.conflicts.iter().any(|c| c.group == Group::Known("entity")) => {
            Some(Basis::Pick(Pending { choice, seen }))
        }
        merge::Outcome::Merged { payload, .. } => chosen_op(own, &adopt(&seen, Some(&payload), sealer).ok()?).map(Basis::Ready),
        _ => None,
    }
}

/// How one pair of cards is drawn. `Newer` is a part this build cannot show, which it cannot let
/// its user pick either.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartKind {
    Money,
    Name,
    Date,
    Description,
    Category,
    ProjectName,
    Emoji,
    Status,
    Newer,
}

pub fn part_kind(slot: Slot, group: &Group) -> PartKind {
    match (slot, group) {
        (Slot::Expense, Group::Known("money")) => PartKind::Money,
        (Slot::Expense, Group::Known("name")) => PartKind::Name,
        (Slot::Expense, Group::Known("date")) => PartKind::Date,
        (Slot::Expense, Group::Known("description")) => PartKind::Description,
        (Slot::Expense, Group::Known("category")) => PartKind::Category,
        (Slot::Project, Group::Known("name")) => PartKind::ProjectName,
        (Slot::Project, Group::Known("emoji")) => PartKind::Emoji,
        (Slot::Project, Group::Known("status")) => PartKind::Status,
        _ => PartKind::Newer,
    }
}

pub type Picks = BTreeMap<Group, Side>;

/// The confirm is on once every part is picked; a part this build cannot show never is.
pub fn all_picked(asked: &Asked, picks: &Picks) -> bool {
    match &asked.basis {
        Basis::Ready(_) => true,
        Basis::Pick(pending) => pending.choice.conflicts.iter().all(|c| part_kind(asked.slot, &c.group) != PartKind::Newer && picks.contains_key(&c.group)),
    }
}

#[derive(Clone, Debug)]
pub enum Applied {
    Write(OpKind),
    /// The form refuses the picks: asked again over these parts.
    Again(Pending),
    Refused,
}

/// The version the picks make of `own`, as `write_fresh::resolve` computes it on the row shown.
pub fn apply_picks(asked: &Asked, picks: &Picks, own: &OpKind, check: impl Fn(&Payload) -> Vec<Group>, sealer: &impl Sealer) -> Applied {
    let pending = match &asked.basis {
        Basis::Ready(op) => return Applied::Write(op.clone()),
        Basis::Pick(pending) => pending,
    };
    if !all_picked(asked, picks) {
        return Applied::Refused;
    }
    let pick = |g: &Group| picks.get(g).copied().unwrap_or(Side::Theirs);
    match super::write_fresh::resolve(pending, pick, check, sealer) {
        Resolution::Version(next) => chosen_op(own, &next).map_or(Applied::Refused, Applied::Write),
        Resolution::Again(pending) => Applied::Again(*pending),
        Resolution::Refused(_) => Applied::Refused,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Money {
    pub amount: Option<f64>,
    pub expense_type: Option<ExpenseType>,
    pub payers: Vec<i32>,
    pub debts: Vec<(i32, f64)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Card {
    Money(Money),
    Text(Option<String>),
    Date(Option<String>),
    /// The category, or `None` for the one the name gives, and that name.
    Category(Option<String>, String),
    Project { name: String, description: Option<String> },
    Emoji(Option<String>),
    /// `None` when the project's column holds it.
    Status(Option<shared::ProjectStatus>),
    Newer,
}

fn text(p: &Payload, key: &str) -> Option<String> {
    p.get(key).and_then(Value::as_str).map(str::to_string)
}

fn money_of(p: &Payload) -> Money {
    let shares: Vec<(i32, f64, bool)> = p
        .get("shares")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|s| {
            let user = i32::try_from(s.get("userId")?.as_i64()?).ok()?;
            Some((user, s.get("amount")?.as_f64()?, s.get("isDebt")?.as_bool()?))
        })
        .collect();
    Money {
        amount: p.get("amount").and_then(Value::as_f64),
        expense_type: p.get("expenseType").and_then(Value::as_str).and_then(ExpenseType::parse),
        payers: shares.iter().filter(|s| !s.2 && s.1 > 0.0).map(|s| s.0).collect(),
        debts: shares.iter().filter(|s| s.2 && s.1 > 0.0).map(|s| (s.0, s.1)).collect(),
    }
}

pub fn card(kind: PartKind, side: &Payload) -> Card {
    match kind {
        PartKind::Money => Card::Money(money_of(side)),
        PartKind::Name | PartKind::Description => Card::Text(text(side, if kind == PartKind::Name { "name" } else { "description" })),
        PartKind::Date => Card::Date(text(side, "date")),
        PartKind::Category => Card::Category(text(side, "category"), text(side, "name").unwrap_or_default()),
        PartKind::ProjectName => Card::Project { name: text(side, "name").unwrap_or_default(), description: text(side, "description") },
        PartKind::Emoji => Card::Emoji(text(side, "emoji")),
        PartKind::Status => Card::Status(side.get("status").and_then(|s| serde_json::from_value(s.clone()).ok())),
        PartKind::Newer => Card::Newer,
    }
}

/// One side's card. A category is shown as its row shows it, with the name that side would leave
/// on the row: its own when the name is asked too, else the row's.
pub fn side_card(asked: &Asked, conflict: &Conflict, side: Side) -> Card {
    let kind = part_kind(asked.slot, &conflict.group);
    let part = match side {
        Side::Theirs => &conflict.theirs,
        Side::Mine => &conflict.mine,
    };
    if kind != PartKind::Category {
        return card(kind, part);
    }
    let asked_name = match &asked.basis {
        Basis::Pick(pending) => pending.choice.conflicts.iter().find(|c| c.group == Group::Known("name")),
        Basis::Ready(_) => None,
    };
    let name = match (asked_name, side) {
        (Some(c), Side::Theirs) => text(&c.theirs, "name"),
        (Some(c), Side::Mine) => text(&c.mine, "name"),
        (None, _) => None,
    };
    Card::Category(text(part, "category"), name.unwrap_or_else(|| asked.name.clone()))
}

/// One value the user had entered, in the order the deleted sheets list them; empty ones left out.
#[derive(Clone, Debug, PartialEq)]
pub enum Field {
    Name(String),
    Amount(f64),
    Date(String),
    PaidBy(Vec<i32>),
    For(Vec<i32>),
    /// The category, or `None` for the one the name gives, and that name.
    Category(Option<String>, String),
    Description(String),
    ProjectName(String),
    Emoji(String),
}

pub fn entered(slot: Slot, p: &Payload) -> Vec<Field> {
    let filled = |key: &str| text(p, key).filter(|t| !t.trim().is_empty());
    let mut fields = Vec::new();
    match slot {
        Slot::Expense => {
            let money = money_of(p);
            fields.extend(filled("name").map(Field::Name));
            fields.extend(money.amount.map(Field::Amount));
            fields.extend(filled("date").map(Field::Date));
            if !money.payers.is_empty() {
                fields.push(Field::PaidBy(money.payers));
            }
            if !money.debts.is_empty() {
                fields.push(Field::For(money.debts.into_iter().map(|d| d.0).collect()));
            }
            fields.push(Field::Category(text(p, "category"), text(p, "name").unwrap_or_default()));
            fields.extend(filled("description").map(Field::Description));
        }
        Slot::Project => {
            fields.extend(filled("name").map(Field::ProjectName));
            fields.extend(filled("description").map(Field::Description));
            fields.extend(filled("emoji").map(Field::Emoji));
        }
    }
    fields
}

#[cfg(test)]
#[path = "queue_choice_tests.rs"]
mod tests;
