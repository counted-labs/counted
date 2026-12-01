use std::collections::{HashMap, HashSet};

use dioxus::prelude::*;
use shared::merge::{Group, Side};
use uuid::Uuid;

use super::local_storage::{cached_project_row, key_of, read_from_ls, LocalStorageState};
use super::offline_queue::{read_queue, Entry, Queue, Slot, BUILD};
use super::queue_choice::{
    after_discard, after_write, apply_picks, found_gone, reads_row, haptic_after_discard, haptic_after_write, discard_choice, kind_of, opened, view_of, write_choice, Applied, Asked, Basis, Failure, Kind, Material, Picks, Then, View,
};
use super::queue_replay::prepare;
use super::queue_send::fresh_entry;
use super::queue_store::in_one_step;
use super::write_fresh::{check_for, look, KeySealer, Looked, Outcome, Slot as FreshSlot};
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
        names: held.cached_users.iter().flatten().filter_map(|u| crate::decrypted::decrypt_user(&key, u).ok()).map(|u| (u.id, u.name)).collect(),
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

/// The row read now for an edit or a remove, a creation's own values without any request.
async fn decide(entry: &Entry, state: &LocalStorageState) -> View {
    let label = entry.op.as_ref().map(|q| q.label()).unwrap_or_default();
    let Ok((sealed, key)) = prepare(entry, state) else { return View::DiscardOnly };
    let sealer = KeySealer(&key);
    let slot = slot_of(entry);
    let check = check_for(fresh_slot(slot));
    let material = match (kind_of(entry), &sealed.op, entry.id) {
        (_, _, None) => Material::Unopened,
        (Some(Kind::Add), super::OpKind::Write(w), _) => Material::Creation(opened(&sealer, Slot::Expense, &w.intent)),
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
    entry: Signal<Entry>,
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
        entry: use_signal(|| entry),
        pending: use_signal(Vec::new),
        flash: use_signal(|| None),
    }
}

pub fn use_choice(entry: Entry) -> Choice {
    let pending = use_context::<Signal<Queue>>();
    let flash = use_context::<Signal<Option<Flash>>>();
    let shown = use_signal(|| shown_for(&read_from_ls(), entry.project));
    let entry = use_signal(|| entry);
    let mut view = use_signal(|| None);
    use_hook(move || {
        spawn(async move {
            let entry = entry.peek().clone();
            let decided = decide(&entry, &read_from_ls()).await;
            if found_gone(&decided) {
                GONE.write().insert(entry.key.clone());
            }
            view.set(Some(decided));
        })
    });
    Choice { view, picks: use_signal(Picks::new), shown, failure: use_signal(|| None), entry, pending, flash }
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
        let written = in_one_step(|store| write_choice(store, BUILD, &entry, op, Uuid::new_v4()));
        if let Some(kind) = haptic_after_write(written) {
            super::haptic(kind);
        }
        self.follow(after_write(written));
    }

    pub fn discard(self) {
        let entry = self.entry.peek().clone();
        let discarded = in_one_step(|store| discard_choice(store, BUILD, &entry));
        if let Some(kind) = haptic_after_discard(discarded) {
            super::haptic(kind);
        }
        self.follow(after_discard(discarded));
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

