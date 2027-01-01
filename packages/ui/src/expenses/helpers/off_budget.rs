//! E1 (plan personal-tracker-next.md): a personal expense left out of the budget. It still counts
//! in "Vous avez dépensé"; the meter, the ceilings, "Reste" and the carry leave it out.

use shared::{EditableExpense, Expense, ExpensePayload, HistoryAction, HistoryEntity, HistoryPayload};

use crate::entity_ids::{decrypt_row, sealed_history};

pub const KEY: &str = "ob";

pub fn is_off_budget(extra: &shared::Unknown) -> bool {
    extra.get(KEY) == Some(&serde_json::Value::Bool(true))
}

pub fn set_off_budget(extra: &mut shared::Unknown, on: bool) {
    if on {
        extra.insert(KEY.into(), serde_json::Value::Bool(true));
    } else {
        extra.remove(KEY);
    }
}

/// The row `stored` with only its flag changed, every other field kept as stored.
pub fn toggled(key: &[u8; 32], stored: &Expense, actor: Option<i32>, summary: String, on: bool) -> Result<EditableExpense, String> {
    let mut payload: ExpensePayload = decrypt_row(key, &stored.payload)?;
    set_off_budget(&mut payload.extra, on);
    let history = match actor {
        Some(actor_user_id) => Some(sealed_history(
            key,
            HistoryPayload {
                summary,
                actor_user_id: Some(actor_user_id),
                action: Some(HistoryAction::Updated),
                entity: Some(HistoryEntity::Expense),
                entity_id: Some(stored.id),
                extra: Default::default(),
            },
        )?),
        None => None,
    };
    Ok(EditableExpense {
        id: stored.id,
        payload: crate::crypto::encrypt_padded_json_from(key, &payload, crate::entity_ids::PERSONAL_ROW_PAD, usize::MAX)?,
        project_id: stored.project_id,
        payers: Vec::new(),
        debtors: Vec::new(),
        author_id: None,
        history,
        eid: None,
        expected_rev: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_fixtures::{make_expense, test_key};
    use crate::crypto::decrypt_json;
    use shared::ExpenseType;

    #[test]
    fn the_flag_is_true_or_absent() {
        let mut extra = shared::Unknown::new();
        set_off_budget(&mut extra, true);
        assert!(is_off_budget(&extra));
        set_off_budget(&mut extra, false);
        assert!(extra.is_empty());
        extra.insert(KEY.into(), serde_json::json!("yes"));
        assert!(!is_off_budget(&extra), "only true counts");
    }

    #[test]
    fn a_toggle_changes_the_flag_and_keeps_every_other_field() {
        let key = test_key();
        let mut stored = make_expense(&key, 3, "Ordinateur", 1299.0, ExpenseType::Expense, "2026-12-10");
        let mut original: ExpensePayload = decrypt_json(&key, &stored.payload).unwrap();
        original.extra.insert("future".into(), serde_json::json!(1));
        stored.payload = crate::crypto::encrypt_json(&key, &original).unwrap();

        let on = toggled(&key, &stored, Some(1), "edited".into(), true).unwrap();
        let after: ExpensePayload = decrypt_json(&key, &on.payload).unwrap();
        assert!(is_off_budget(&after.extra));
        assert_eq!(after.extra.get("future"), Some(&serde_json::json!(1)));
        assert_eq!((after.name.as_str(), after.amount, after.date.as_str()), ("Ordinateur", 1299.0, "2026-12-10"));
        assert!(on.history.is_some());

        stored.payload = on.payload;
        let off = toggled(&key, &stored, None, "edited".into(), false).unwrap();
        assert!(!is_off_budget(&decrypt_json::<ExpensePayload>(&key, &off.payload).unwrap().extra));
        assert!(off.history.is_none(), "no actor, no history row");
    }
}
