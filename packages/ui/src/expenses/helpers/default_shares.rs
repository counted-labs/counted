//! The project's default share counts (backlog 16.23, docs/plans/default-shares.md): the sheet's
//! stepper, the row's summary, and the write of what the sheet changed, online or queued.

use std::collections::BTreeMap;

use shared::{EditableProject, HistoryContext, ProjectDto, ProjectPayload, DEFAULT_SHARES_RANGE};
use uuid::Uuid;

use crate::common::offline_queue::Build;
use crate::common::queue_intent::project_write_of;
use crate::common::OpKind;
use crate::crypto::{decrypt_json, encrypt_padded_json};

pub fn count_of(counts: &BTreeMap<i32, u32>, row: i32) -> u32 {
    counts.get(&row).copied().unwrap_or(1)
}

/// `count` one step up or down, held in [`DEFAULT_SHARES_RANGE`].
pub fn stepped(count: u32, up: bool) -> u32 {
    let next = if up { count.saturating_add(1) } else { count.saturating_sub(1) };
    next.clamp(*DEFAULT_SHARES_RANGE.start(), *DEFAULT_SHARES_RANGE.end())
}

pub fn at_floor(count: u32) -> bool {
    count <= *DEFAULT_SHARES_RANGE.start()
}

pub fn at_ceiling(count: u32) -> bool {
    count >= *DEFAULT_SHARES_RANGE.end()
}

/// "2 · 2 · 1 · 1": each participant's count, in the order `rows` lists them.
pub fn summary(rows: &[i32], counts: &BTreeMap<i32, u32>) -> String {
    rows.iter().map(|row| count_of(counts, *row).to_string()).collect::<Vec<_>>().join(" · ")
}

/// The counts of `rows` that differ from those the sheet opened with: the only ones a save writes,
/// so a count another device set since for someone else is kept.
pub fn changed(rows: &[i32], opened: &BTreeMap<i32, u32>, now: &BTreeMap<i32, u32>) -> Vec<(i32, u32)> {
    rows.iter().map(|row| (*row, count_of(now, *row))).filter(|(row, count)| count_of(opened, *row) != *count).collect()
}

pub fn apply(payload: &mut ProjectPayload, changes: &[(i32, u32)]) {
    for (row, count) in changes {
        payload.set_default_shares(*row, *count);
    }
}

/// The online write of `changes` on the row as stored now.
pub fn edit_of(key: &[u8; 32], project_id: Uuid, stored: &ProjectDto, changes: &[(i32, u32)], history: Option<HistoryContext>) -> Result<EditableProject, String> {
    let mut payload: ProjectPayload = decrypt_json(key, &stored.payload)?;
    apply(&mut payload, changes);
    Ok(EditableProject {
        claim_secret_hash: None,
        id: project_id,
        payload: Some(encrypt_padded_json(key, &payload)?),
        status: None,
        history,
        expected_iv: None,
        notify_closed: false,
        expected_rev: None,
    })
}

/// The entry `changes` queues offline, built on `served`, the row the sheet stood on.
pub fn queued(build: Build, served: &ProjectDto, key: &[u8; 32], changes: &[(i32, u32)]) -> Result<OpKind, String> {
    project_write_of(build, served, key, |payload| apply(payload, changes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_fixtures::{make_project, TEST_KEY};

    const PROJECT: Uuid = Uuid::from_u128(0x5e1f0000_0000_4000_8000_000000000016);

    fn counts(pairs: &[(i32, u32)]) -> BTreeMap<i32, u32> {
        pairs.iter().copied().collect()
    }

    #[test]
    fn the_stepper_moves_by_one_from_1_to_99() {
        assert_eq!((stepped(1, false), stepped(1, true), stepped(2, false)), (1, 2, 1));
        assert_eq!((stepped(99, true), stepped(99, false)), (99, 98));
        assert_eq!((stepped(0, true), stepped(500, false)), (1, 99));
        assert!(at_floor(1) && !at_floor(2) && at_ceiling(99) && !at_ceiling(98));
    }

    #[test]
    fn the_summary_lists_every_count_in_the_row_order() {
        assert_eq!(summary(&[11, 12, 13, 14], &counts(&[(11, 2), (12, 2)])), "2 · 2 · 1 · 1");
        assert_eq!(summary(&[13, 11], &counts(&[(11, 2), (99, 5)])), "1 · 2");
        assert_eq!(summary(&[], &counts(&[(11, 2)])), "");
    }

    #[test]
    fn a_save_writes_only_the_counts_the_sheet_changed() {
        let opened = counts(&[(11, 2), (12, 3)]);
        let now = counts(&[(11, 2), (12, 1), (13, 4)]);
        assert_eq!(changed(&[11, 12, 13, 14], &opened, &now), vec![(12, 1), (13, 4)]);
        assert!(changed(&[11, 12], &opened, &opened).is_empty());
    }

    #[test]
    fn the_online_write_lays_the_changes_over_the_row_as_stored_now() {
        let mut stored = make_project(&TEST_KEY, PROJECT, "Lisbonne", "EUR");
        let mut held: ProjectPayload = decrypt_json(&TEST_KEY, &stored.payload).unwrap();
        held.set_default_shares(14, 5);
        held.set_default_shares(12, 3);
        held.extra.insert("later".into(), serde_json::json!({"k": 1}));
        stored.payload = encrypt_padded_json(&TEST_KEY, &held).unwrap();

        let edit = edit_of(&TEST_KEY, PROJECT, &stored, &[(11, 2), (12, 1)], None).unwrap();
        let written: ProjectPayload = decrypt_json(&TEST_KEY, &edit.payload.unwrap()).unwrap();
        assert_eq!(written.default_shares_map(), counts(&[(11, 2), (14, 5)]));
        assert_eq!((written.name.as_str(), written.extra["later"].clone()), ("Lisbonne", serde_json::json!({"k": 1})));
        assert_eq!((edit.id, edit.status, edit.notify_closed), (PROJECT, None, false));
    }

    #[test]
    fn the_offline_entry_is_a_whole_project_write_based_on_the_row_the_sheet_stood_on() {
        use crate::common::offline_queue::{Slot, BUILD};
        let served = shared::ProjectDto { rev: Some(4), ..make_project(&TEST_KEY, PROJECT, "Lisbonne", "EUR") };
        let OpKind::Write(write) = queued(BUILD, &served, &TEST_KEY, &[(11, 2)]).unwrap() else { panic!("not a write") };
        assert_eq!((write.project_id, write.slot, write.eid, write.row, write.base_rev), (PROJECT, Slot::Project, None, None, Some(4)));
        assert_eq!(write.base, Some(served.payload.clone()));
        let intent: ProjectPayload = decrypt_json(&TEST_KEY, &write.intent).unwrap();
        assert_eq!((intent.default_shares(11), intent.name.as_str()), (2, "Lisbonne"));
    }
}
