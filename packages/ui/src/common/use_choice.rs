use std::collections::{BTreeSet, HashMap, HashSet};

use dioxus::prelude::*;
use shared::merge::{Group, Side};
use uuid::Uuid;

use super::local_storage::{cached_project_row, key_of, read_from_ls, LocalStorageState};
use super::offline_queue::{read_queue, Entry, Queue, QueuedOp, Slot, BUILD};
use super::queue_choice::{
    after_discard, after_write, apply_picks, cancel_after_copy, rederives, copy_read, discard_move_choice, found_gone, move_copy, move_view, reads_row, haptic_after_discard, haptic_after_write, discard_choice, kind_of, opened, opened_on, view_of, write_choice, write_move_anyway, Applied, Asked, Basis, CopyRead, Failure, Kind, Material, MoveCopy, Picks, Then, View,
};
use super::queue_replay::prepare;
use super::queue_send::fresh_entry;
use super::queue_store::{device_store, in_one_step, Snapshot};
use super::write_fresh::{check_for, expense_check, look, Address, KeySealer, Looked, Outcome, Park, Rows, Slot as FreshSlot};
use super::write_fresh_rows::ServerRows;
use super::Flash;
use crate::categories::custom::ProjectCategories;
use crate::tid;

/// The parked entry whose sheet is open, from its row or its line in the unsent list.
pub static CHOICE_OPEN: GlobalSignal<Option<Uuid>> = Signal::global(|| None);

/// The versions whose sheet found their row deleted: their line says they can only be discarded.
pub static GONE: GlobalSignal<HashSet<String>> = Signal::global(HashSet::new);

/// Raises the neutral toast when an entry gets parked after the first read, or parked again.
pub fn use_choice_toast(pending: Signal<Queue>, mut flash: Signal<Option<Flash>>) {
    let seen = use_hook(|| std::rc::Rc::new(std::cell::RefCell::new(None)));
    use_effect(move || {
        let queue = pending.read();
        let fresh = super::queue_choice::newly_parked(&mut seen.borrow_mut(), &queue);
        match super::queue_choice::toast_name(&fresh, |e| e.op.as_ref().map(|q| q.label()).unwrap_or_default()) {
            Some(name) if name.is_empty() => flash.set(Some(Flash::neutral(tid!("choice-toast-unnamed")))),
            Some(name) => flash.set(Some(Flash::neutral(tid!("choice-toast", name: name)))),
            None => {}
        }
    });
}

pub fn open_choice(id: Uuid) {
    *CHOICE_OPEN.write() = Some(id);
}

pub fn close_choice() {
    *CHOICE_OPEN.write() = None;
}

/// What the cards and the values need from the project, as this device last saw it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shown {
    pub currency: String,
    pub names: HashMap<i32, String>,
    pub categories: ProjectCategories,
    /// The project's status column, which a payload with no `status` leaves in force.
    pub status: Option<shared::ProjectStatus>,
}

pub fn shown_for(state: &LocalStorageState, project_id: Option<Uuid>) -> Shown {
    let Some(held) = state.projects.iter().find(|p| Some(p.project_id) == project_id) else { return Shown::default() };
    let Some(key) = key_of(held) else { return Shown::default() };
    let row = cached_project_row(state, held.project_id);
    let payload = row.and_then(|row| crate::crypto::decrypt_json::<shared::ProjectPayload>(&key, &row.payload).ok());
    Shown {
        currency: payload.as_ref().map(|p| p.currency.clone()).unwrap_or_default(),
        names: held.cached_users.iter().flatten().filter_map(|u| crate::decrypted::decrypt_user(&key, &crate::ids::Directory::build(), u).ok()).filter_map(|u| Some((u.id.legacy_row()?, u.name))).collect(),
        categories: payload.as_ref().map(ProjectCategories::from_payload).unwrap_or_default(),
        status: row.map(|row| row.status.clone()),
    }
}

fn fresh_slot(slot: Slot) -> FreshSlot {
    match slot {
        Slot::Expense => FreshSlot::Expense,
        Slot::Project => FreshSlot::Project,
    }
}

fn slot_of(entry: &Entry) -> Slot {
    match kind_of(entry) {
        Some(Kind::Project) => Slot::Project,
        _ => Slot::Expense,
    }
}

/// M8, a parked move's `remove` read from 3.5.0: the look on the original, then, once its copy
/// landed in another project, the copy read there, under that project's key.
async fn decide_move(entry: &Entry, state: &LocalStorageState, copy: MoveCopy) -> View {
    if let MoveCopy::Parked(id) = copy {
        return View::Redirect(id);
    }
    let (Ok((sealed, key)), Some(id)) = (prepare(entry, state), entry.id) else { return View::DiscardOnly };
    let sealer = KeySealer(&key);
    let looked = match fresh_entry(id, entry.gen, &sealed.op) {
        Ok(fresh) => look(&mut ServerRows { key }, &sealer, &fresh, expense_check).await,
        Err(refusal) => Looked::Now(Outcome::Refused(refusal)),
    };
    let asks = matches!(looked, Looked::WouldSend | Looked::Now(Outcome::Parked(Park::ChangedSinceRemoved(_))));
    let (read, project) = match copy {
        MoveCopy::Landed { row: Some(row), into: Some(into) } if asks => match state.projects.iter().find(|p| p.project_id == into).and_then(key_of) {
            Some(target_key) => {
                let read = match i32::try_from(row) {
                    Ok(row) => copy_read(ServerRows { key: target_key }.read(Address::Expense { project_id: into, row }).await, &KeySealer(&target_key)),
                    Err(_) => CopyRead::Unreadable,
                };
                let name = cached_project_row(state, into).and_then(|row| crate::decrypted::decrypt_project(&target_key, row).ok()).map(|p| p.name).unwrap_or_default();
                (Some(read), name)
            }
            None => (Some(CopyRead::Unreadable), String::new()),
        },
        _ => (None, String::new()),
    };
    move_view(entry, copy, looked, read, &project, &sealer)
}

/// The view, and whether the entry is a move whose copy is live: its discard is then M6's.
async fn decide(entry: &Entry, state: &LocalStorageState) -> (View, bool) {
    if entry.whole_move() {
        return match move_copy(&Snapshot::read_as(BUILD, &mut device_store()), entry) {
            Some(copy) => (decide_move(entry, state, copy).await, matches!(copy, MoveCopy::Live { .. })),
            None => (View::DiscardOnly, false),
        };
    }
    (decide_entry(entry, state).await, false)
}

/// The row read now for an edit or a remove, a creation's own values without any request.
async fn decide_entry(entry: &Entry, state: &LocalStorageState) -> View {
    let label = entry.op.as_ref().map(|q| q.label()).unwrap_or_default();
    let Ok((sealed, key)) = prepare(entry, state) else { return View::DiscardOnly };
    let sealer = KeySealer(&key);
    let slot = slot_of(entry);
    let check = check_for(fresh_slot(slot));
    let material = match (kind_of(entry), &sealed.op, entry.id) {
        (_, _, None) => Material::Unopened,
        (Some(Kind::Add), super::OpKind::Write(w), _) => Material::Creation(opened(&sealer, Slot::Expense, &w.intent)),
        (Some(Kind::Add), super::OpKind::Arrive(a), _) => Material::Creation(opened(&sealer, Slot::Expense, &a.intent)),
        _ if !reads_row(entry) => Material::Unopened,
        (_, op, Some(id)) => match fresh_entry(id, entry.gen, op) {
            Ok(fresh) => Material::Looked(look(&mut ServerRows { key }, &sealer, &fresh, check).await),
            Err(refusal) => Material::Looked(Looked::Now(Outcome::Refused(refusal))),
        },
    };
    view_of(entry, material, &label, check, &sealer)
}

#[derive(Clone, Copy, PartialEq)]
pub struct Choice {
    pub view: Signal<Option<View>>,
    pub picks: Signal<Picks>,
    pub shown: Signal<Shown>,
    pub failure: Signal<Option<Failure>>,
    copy_live: Signal<bool>,
    entry: Signal<Entry>,
    /// The entry's `l`, `x` and `s` keys in the read the sheet opened on, a choice's `ends`.
    read: Signal<Option<BTreeSet<String>>>,
    pending: Signal<Queue>,
    flash: Signal<Option<Flash>>,
}

#[cfg(test)]
pub fn use_test_choice(entry: Entry, view: View, picks: Picks, shown: Shown) -> Choice {
    Choice {
        view: use_signal(|| Some(view)),
        picks: use_signal(|| picks),
        shown: use_signal(|| shown),
        failure: use_signal(|| None),
        copy_live: use_signal(|| false),
        entry: use_signal(|| entry),
        read: use_signal(|| Some(BTreeSet::new())),
        pending: use_signal(Vec::new),
        flash: use_signal(|| None),
    }
}

pub fn use_choice(entry: Entry) -> Choice {
    let pending = use_context::<Signal<Queue>>();
    let flash = use_context::<Signal<Option<Flash>>>();
    let shown = use_signal(|| shown_for(&read_from_ls(), entry.project));
    let read = use_signal(|| in_one_step(|store| opened_on(store, BUILD, &entry)).flatten());
    let entry = use_signal(|| entry);
    let view = use_signal(|| None);
    let copy_live = use_signal(|| false);
    use_hook(move || derive(entry.peek().clone(), view, copy_live));
    Choice { view, picks: use_signal(Picks::new), shown, failure: use_signal(|| None), copy_live, entry, read, pending, flash }
}

/// The view of `entry`, decided from storage and the server now, and whether it is a move whose
/// copy is live.
fn derive(entry: Entry, mut view: Signal<Option<View>>, mut copy_live: Signal<bool>) {
    spawn(async move {
        let (decided, live) = decide(&entry, &read_from_ls()).await;
        if let View::Redirect(copy) = decided {
            open_choice(copy);
            return;
        }
        if found_gone(&decided) {
            GONE.write().insert(entry.key.clone());
        }
        copy_live.set(live);
        view.set(Some(decided));
    });
}

impl Choice {
    pub fn pick(mut self, group: Group, side: Side) {
        super::haptic(super::Haptic::Selection);
        self.picks.write().insert(group, side);
    }

    pub fn close(self) {
        close_choice();
    }

    fn refresh(mut self) {
        let shown = read_queue();
        if *self.pending.peek() != shown {
            self.pending.set(shown);
        }
    }

    pub fn apply(mut self) {
        let Some(View::Conflict(asked)) = self.view.peek().clone() else { return };
        let entry = self.entry.peek().clone();
        let Some(own) = entry.op.as_ref().map(|q| q.op.clone()) else { return };
        let Ok((_, key)) = prepare(&entry, &read_from_ls()) else {
            super::haptic(super::Haptic::Error);
            self.follow(Then::Fail(Failure::NotSaved));
            return;
        };
        let applied = apply_picks(&asked, &self.picks.peek(), &own, check_for(fresh_slot(asked.slot)), &KeySealer(&key));
        match applied {
            Applied::Write(op) => self.write(&op),
            Applied::Again(pending) => {
                self.picks.write().clear();
                self.view.set(Some(View::Conflict(Box::new(Asked { basis: Basis::Pick(pending), ..*asked }))));
            }
            Applied::Refused => self.view.set(Some(View::DiscardOnly)),
        }
    }

    pub fn delete_anyway(self) {
        let Some(View::Remove(removal)) = self.view.peek().clone() else { return };
        self.write(&removal.op);
    }

    fn write(self, op: &super::OpKind) {
        let entry = self.entry.peek().clone();
        let read = self.read.peek().clone();
        let written = in_one_step(|store| write_choice(store, BUILD, &entry, op, read.as_ref(), Uuid::new_v4()));
        if let Some(kind) = haptic_after_write(written) {
            super::haptic(kind);
        }
        self.follow(after_write(written));
    }

    /// M6: a move's `remove` whose copy the sheet found live is discarded as that copy.
    pub fn discard(self) {
        let entry = self.entry.peek().clone();
        let copy_live = *self.copy_live.peek();
        let discarded = in_one_step(|store| match copy_live {
            true => discard_move_choice(store, BUILD, &entry),
            false => discard_choice(store, BUILD, &entry),
        });
        self.discarded(discarded);
    }

    fn discarded(self, discarded: Option<super::queue_choice::Discarded>) {
        if let Some(kind) = haptic_after_discard(discarded) {
            super::haptic(kind);
        }
        self.follow(after_discard(discarded));
    }

    /// Sheet 13: M6. Sheet 14: the `remove`'s `x`, then the copy's `remove` queued, in one step,
    /// only while this device holds the copy's project key; without it the sheet is derived again,
    /// discard only (M8, the copy cannot be read).
    pub fn cancel_move(self) {
        let Some(View::Moved(moved)) = self.view.peek().clone() else { return self.discard() };
        let entry = self.entry.peek().clone();
        let label = entry.op.as_ref().map(|q| q.label()).unwrap_or_default();
        let held = read_from_ls().projects.iter().any(|p| p.project_id == moved.into && key_of(p).is_some());
        let Some(copy_remove) = held.then(|| serde_json::to_value(QueuedOp::new(Uuid::new_v4(), &label, moved.cancel.clone())).ok()).flatten() else {
            return self.follow(Then::Reload);
        };
        let discarded = in_one_step(|store| cancel_after_copy(store, BUILD, &entry, &copy_remove));
        self.discarded(discarded);
    }

    /// Sheets 13 and 14: a choice on the `remove`, `base` the row read; on sheet 14 refused while
    /// a removal of the copy is live.
    pub fn move_anyway(self) {
        match self.view.peek().clone() {
            Some(View::Move(removal)) => self.write(&removal.op),
            Some(View::Moved(moved)) => {
                let entry = self.entry.peek().clone();
                let read = self.read.peek().clone();
                let written = in_one_step(|store| write_move_anyway(store, BUILD, &entry, &moved.removal.op, moved.into, moved.row, read.as_ref(), Uuid::new_v4()));
                if let Some(kind) = haptic_after_write(written) {
                    super::haptic(kind);
                }
                self.follow(after_write(written));
            }
            _ => {}
        }
    }

    fn follow(mut self, then: Then) {
        self.failure.set(match then {
            Then::Fail(failure) => Some(failure),
            _ => None,
        });
        match then {
            Then::Close => close_choice(),
            Then::CloseNothingLeft => {
                close_choice();
                self.flash.set(Some(Flash::neutral(tid!("choice-nothing-left"))));
            }
            Then::Reload if rederives(&self.entry.peek(), then) => {
                let entry = self.entry.peek().clone();
                self.read.set(in_one_step(|store| opened_on(store, BUILD, &entry)).flatten());
                self.view.set(None);
                derive(self.entry.peek().clone(), self.view, self.copy_live);
            }
            Then::Reload | Then::Fail(_) => {}
        }
        self.refresh();
    }

    pub fn kind(&self) -> Option<Kind> {
        kind_of(&self.entry.read())
    }

    pub fn label(&self) -> String {
        self.entry.read().op.as_ref().map(|q| q.label()).unwrap_or_default()
    }
}

