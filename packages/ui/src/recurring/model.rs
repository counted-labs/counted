use serde::{Deserialize, Serialize};
use shared::time::{Date, DateTime};
use shared::{ExpenseType, RecurringExpense};
use uuid::Uuid;

use crate::entity_ids::decrypt_row;

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Freq {
    Weekly,
    Monthly,
    Yearly,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase", tag = "kind", content = "value")]
pub enum Ends {
    Never,
    On(Date),
    After(u32),
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Rule {
    pub freq: Freq,
    pub interval: u32,
    pub anchor: Date,
    pub ends: Ends,
}

/// One side of the split. `exact` amounts are written as they are; otherwise the values are
/// weights, re-split on every occurrence so the leftover cent rotates between participants.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Side {
    pub exact: bool,
    pub entries: Vec<(i32, f64)>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Template {
    pub name: String,
    pub expense_type: String,
    #[serde(default)]
    pub category: Option<String>,
    /// In the project currency, frozen when the rule is set up.
    pub amount: f64,
    pub payers: Side,
    pub debtors: Side,
    #[serde(default)]
    pub source_currency: Option<String>,
    #[serde(default)]
    pub source_amount: Option<f64>,
    #[serde(default)]
    pub rate: Option<f64>,
    /// The last rate a member saw and chose to keep; the drift warning compares against it.
    #[serde(default)]
    pub rate_ack: Option<f64>,
    /// "Amount changes each time": occurrences are written as estimates to confirm.
    #[serde(default)]
    pub variable: bool,
    #[serde(flatten)]
    pub extra: shared::Unknown,
}

impl Template {
    pub fn expense_type(&self) -> ExpenseType {
        ExpenseType::parse(&self.expense_type).unwrap_or(ExpenseType::Expense)
    }

    pub fn conversion(&self) -> Option<(f64, &str, f64)> {
        let currency = self.source_currency.as_deref()?;
        let amount = self.source_amount?;
        let rate = self.rate?;
        (amount.is_finite() && shared::is_valid_rate(rate)).then_some((amount, currency, rate))
    }

    pub fn participant_ids(&self) -> Vec<i32> {
        let mut ids: Vec<i32> =
            self.payers.entries.iter().chain(&self.debtors.entries).map(|(id, _)| *id).collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    }
}

/// The whole rule, encrypted under the project key. `next` is the index of the first occurrence
/// not yet written; `seed` keys every occurrence's `client_op_id` and never leaves the ciphertext.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RecurringPayload {
    pub template: Template,
    pub rule: Rule,
    pub next: u32,
    #[serde(default)]
    pub paused: bool,
    pub seed: Uuid,
    /// Replaces `recurring_expenses.author_id` - see docs/plans/participant-links-encryption.md.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author_id: Option<i32>,
    #[serde(flatten)]
    pub extra: shared::Unknown,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DecryptedRule {
    pub id: Uuid,
    pub version: i64,
    /// The `iv` of the payload `version` and `payload` were served with, named by every write built
    /// on them (backlog 0.901).
    pub iv: String,
    pub author_id: Option<i32>,
    pub created_at: DateTime,
    pub payload: RecurringPayload,
}

/// Rules whose ciphertext does not open are dropped, like expenses.
pub fn decrypt_rules(key: &[u8; 32], rules: &[RecurringExpense]) -> Vec<DecryptedRule> {
    rules
        .iter()
        .filter_map(|r| {
            let payload = decrypt_row::<RecurringPayload>(key, &r.payload).ok()?;
            Some(DecryptedRule {
                id: r.id,
                version: r.version,
                iv: r.payload.iv.clone(),
                author_id: payload.author_id.or(r.author_id),
                created_at: r.created_at,
                payload,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_fixtures::test_key;
    use crate::crypto::encrypt_json;

    pub(crate) fn template() -> Template {
        Template {
            name: "Rent".to_string(),
            expense_type: "expense".to_string(),
            category: None,
            amount: 1450.0,
            payers: Side { exact: true, entries: vec![(1, 1450.0)] },
            debtors: Side { exact: false, entries: vec![(1, 1.0), (2, 1.0), (3, 1.0)] },
            source_currency: None,
            source_amount: None,
            rate: None,
            rate_ack: None,
            variable: false,
            extra: Default::default(),
        }
    }

    #[test]
    fn a_rule_round_trips_through_the_ciphertext() {
        let key = test_key();
        let payload = RecurringPayload {
            template: template(),
            rule: Rule {
                freq: Freq::Monthly,
                interval: 1,
                anchor: Date::from_ymd_opt(2026, 8, 1).unwrap(),
                ends: Ends::After(12),
            },
            next: 2,
            paused: false,
            seed: Uuid::new_v4(),
            author_id: None,
            extra: Default::default(),
        };
        let row = RecurringExpense { chain: None,
            id: Uuid::new_v4(),
            project_id: Uuid::nil(),
            author_id: Some(1),
            payload: encrypt_json(&key, &payload).unwrap(),
            version: 3,
            created_at: DateTime::default(),
            listed_participants: false,
        };
        let rules = decrypt_rules(&key, &[row]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].payload, payload);
        assert_eq!(rules[0].version, 3);
    }

    #[test]
    fn a_rule_under_another_key_is_dropped() {
        let payload = encrypt_json(&[9u8; 32], &"x").unwrap();
        let row = RecurringExpense { chain: None,
            id: Uuid::new_v4(),
            project_id: Uuid::nil(),
            author_id: None,
            payload,
            version: 0,
            created_at: DateTime::default(),
            listed_participants: false,
        };
        assert!(decrypt_rules(&test_key(), &[row]).is_empty());
    }

    #[test]
    fn a_rule_that_fails_r1_or_r2_is_dropped_and_a_bound_one_kept() {
        let key = test_key();
        let row = |slot: &str, eid: String| {
            let mut payload = RecurringPayload {
                template: template(),
                rule: Rule { freq: Freq::Weekly, interval: 1, anchor: Date::from_ymd_opt(2026, 8, 1).unwrap(), ends: Ends::Never },
                next: 0,
                paused: false,
                seed: Uuid::new_v4(),
                author_id: None,
                extra: Default::default(),
            };
            payload.extra.insert("eid".into(), eid.into());
            payload.extra.insert("slot".into(), slot.into());
            RecurringExpense { chain: None,
                id: Uuid::new_v4(),
                project_id: Uuid::nil(),
                author_id: None,
                payload: encrypt_json(&key, &payload).unwrap(),
                version: 0,
                created_at: DateTime::default(),
                listed_participants: false,
            }
        };
        let id = Uuid::new_v4().to_string();
        assert_eq!(decrypt_rules(&key, &[row("rule", id.clone())]).len(), 1);
        assert!(decrypt_rules(&key, &[row("expense", id.clone())]).is_empty(), "R1");
        assert!(decrypt_rules(&key, &[row("rule", id.to_uppercase())]).is_empty(), "R2");
    }

    #[test]
    fn every_key_of_a_rule_belongs_to_a_merge_group() {
        let mut payload = RecurringPayload {
            template: template(),
            rule: Rule { freq: Freq::Monthly, interval: 1, anchor: Date::from_ymd_opt(2026, 8, 1).unwrap(), ends: Ends::After(12) },
            next: 2,
            paused: true,
            seed: Uuid::new_v4(),
            author_id: Some(1),
            extra: Default::default(),
        };
        shared::entity::bind(&mut payload.extra, shared::entity::Slot::Rule, Uuid::new_v4());
        let keys: std::collections::BTreeSet<String> =
            serde_json::to_value(&payload).unwrap().as_object().unwrap().keys().cloned().collect();
        let grouped: std::collections::BTreeSet<String> = shared::merge::groups(shared::merge::Kind::Rule)
            .iter()
            .flat_map(|(_, keys)| keys.iter().map(|k| k.to_string()))
            .collect();
        assert_eq!(keys, grouped);
    }

    #[test]
    fn participants_are_both_sides_without_duplicates() {
        assert_eq!(template().participant_ids(), vec![1, 2, 3]);
    }
}
