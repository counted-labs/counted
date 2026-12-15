//! What a form queues for a change of an expense or of the project row (SPEC 15.9.5). Under 3.4.0
//! the types up to 3.4.0, as the forms built them. From 3.4.1 what the user meant: a `write` or a
//! `remove` naming the row by the id and the clear id it was served with, the payload the form
//! started from as `base` and its `rev`, when served, as `base_rev`, built into a request and given
//! its history entry only when it is sent. A creation stays an `add_expense`, sent as before.

use shared::{DeleteExpenseRequest, EditableExpense, EncryptedPair, Expense, ProjectDto, ProjectPayload};

use crate::crypto::{decrypt_json, encrypt_padded_json};

use super::offline_queue::{ArriveOp, Build, OpKind, ProjectEdit, QueuedOp, RemoveOp, Slot, WriteOp};

/// The `base` and `base_rev` a served row gives: its payload always (owner's decision, an entry is
/// merged by content), its `rev` only when served one of 1 or more (Q1 holds one below 1).
fn based(payload: &EncryptedPair, rev: Option<i64>) -> (Option<i64>, Option<EncryptedPair>) {
    (rev.filter(|rev| *rev >= 1), Some(payload.clone()))
}

/// The edit `edit` of the row `served`, the row the form opened.
pub fn edit_of(build: Build, edit: EditableExpense, served: &Expense) -> OpKind {
    if build < Build::V341 {
        return OpKind::EditExpense(edit);
    }
    let (base_rev, base) = based(&served.payload, served.rev);
    OpKind::Write(WriteOp { project_id: edit.project_id, slot: Slot::Expense, eid: served.eid, row: Some(edit.id.into()), base_rev, base, intent: edit.payload })
}

/// The delete `delete` of the row `served`, as the page listed it; with no row known, the entry
/// waits for its user's choice.
pub fn removal_of(build: Build, delete: DeleteExpenseRequest, served: Option<&Expense>) -> OpKind {
    if build < Build::V341 {
        return OpKind::DeleteExpense(delete);
    }
    let (base_rev, base) = served.map_or((None, None), |row| based(&row.payload, row.rev));
    OpKind::Remove(RemoveOp { project_id: delete.project_id, slot: Slot::Expense, eid: served.and_then(|row| row.eid), row: Some(delete.id.into()), base_rev, base })
}

/// A move's two entries, in the order they are written (Q2d): `remove`, the delete of the original
/// naming the copy in `after`, then the copy. Before 3.5.0 the copy is the form's `add_expense`;
/// from 3.5.0 it is an `arrive` of the same id, label and payload naming that `remove` in `of`
/// (F1, F3), whose history entry is built when it is sent.
pub fn move_of(build: Build, remove: QueuedOp, add: QueuedOp) -> Vec<QueuedOp> {
    let remove = QueuedOp { after: Some(add.id), ..remove };
    let copy = match (&add.op, build < Build::V350) {
        (OpKind::AddExpense(c), false) => {
            let arrive = ArriveOp { project_id: c.project_id, slot: Slot::Expense, eid: add.id, intent: c.payload.clone(), of: remove.id };
            QueuedOp { op: OpKind::Arrive(arrive), ..add }
        }
        _ => add,
    };
    vec![remove, copy]
}

/// The name, description and emoji `edit` changes, on the project row `served` the form opened:
/// its `intent` is that row with the edit applied, sealed under `key`. A status is never queued
/// this way (owner's decision).
pub fn project_fields_of(build: Build, edit: ProjectEdit, served: &ProjectDto, key: &[u8; 32]) -> Result<OpKind, String> {
    if build < Build::V341 {
        return Ok(OpKind::EditProject(edit));
    }
    if edit.project_id != served.id || edit.status.is_some() {
        return Err("not a change of this project's fields".into());
    }
    let intent = edit.apply(key, served)?.payload.ok_or("a project edit that changes nothing")?;
    let (base_rev, base) = based(&served.payload, served.rev);
    Ok(OpKind::Write(WriteOp { project_id: edit.project_id, slot: Slot::Project, eid: None, row: None, base_rev, base, intent }))
}

/// A change `change` makes to the project row `served` that no `ProjectEdit` field carries, the
/// default share counts among them (backlog 16.23): a `write` whose `intent` is that row changed,
/// sealed under `key`, merged by key on its replay. Refused under 3.4.1, which has no `write`.
pub fn project_write_of(build: Build, served: &ProjectDto, key: &[u8; 32], change: impl FnOnce(&mut ProjectPayload)) -> Result<OpKind, String> {
    if build < Build::V341 {
        return Err("a project write is queued from 3.4.1".into());
    }
    let mut payload: ProjectPayload = decrypt_json(key, &served.payload)?;
    change(&mut payload);
    let intent = encrypt_padded_json(key, &payload)?;
    let (base_rev, base) = based(&served.payload, served.rev);
    Ok(OpKind::Write(WriteOp { project_id: served.id, slot: Slot::Project, eid: None, row: None, base_rev, base, intent }))
}

/// The name and the description, which travel together, a project form queues offline: under
/// 3.4.0 the form's pair; from 3.4.1, of the two, the one its user left as `shown` takes the value
/// of the row `served`, so the `intent` lays over it only what its user changed.
pub fn name_description_of(
    build: Build,
    pair: (String, Option<String>),
    shown: (&str, &str),
    served: &ProjectDto,
    key: &[u8; 32],
) -> Result<(String, Option<String>), String> {
    if build < Build::V341 {
        return Ok(pair);
    }
    let (name, description) = pair;
    let confirmed: ProjectPayload = decrypt_json(key, &served.payload)?;
    let name = if name != shown.0.trim() { name } else { confirmed.name };
    let description = if description.as_deref().unwrap_or("") != shown.1.trim() { description } else { confirmed.description };
    Ok((name, description))
}

#[cfg(test)]
#[path = "queue_intent_tests.rs"]
mod tests;
