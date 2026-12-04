//! Goldens the typed ids must leave unchanged (docs/plans/format-v2-f2a.md §3.3, stage T): the
//! balances, suggestions and written JSON here, the list orders in `expenses_tab.rs`, the chart
//! orders in `charts/model.rs`, the export bytes in `export.rs`, each a test in the module whose
//! private items it reads. Ids print as their row numbers through [`participant_row`] and
//! [`expense_row`], so a commit that types the decrypted layer changes those two lines, never a
//! fixture.

use std::fmt::Write;
use std::sync::OnceLock;

use shared::time::{Date, DateTime};
use shared::{EncryptedPair, Expense, ExpenseType, HistoryAction, User};
use uuid::Uuid;

use crate::common::local_storage::{clear_user_id, upsert_project, upsert_project_key, LocalStorageState};
use crate::common::test_fixtures::{large_project, make_payment, make_user, test_key};
use crate::crypto::{decrypt, encrypt_json};
use crate::entity_ids::{new_participant_with, participant_edit};
use crate::expenses::helpers::expense_modal_helpers::{expense_payload, with_shares};
use crate::expenses::helpers::project_data::{self, LiveData};
use crate::recurring::model::{DecryptedRule, Ends, Freq, RecurringPayload, Rule, Side, Template};
use crate::recurring::requests::{edit_request, history, materialize_request};
use crate::time_golden::{check_golden, Rng};

pub(crate) fn participant_row(id: crate::ids::ParticipantId) -> i32 {
    id.legacy_row().unwrap()
}

pub(crate) fn expense_row(id: crate::ids::ExpenseId) -> i32 {
    id.legacy_row().unwrap()
}

const USER_IDS: [i32; 16] = [0, 1, 2, 3, 4, 7, 10, 11, 100, -1, -5, i32::MIN, i32::MIN + 1, i32::MAX, i32::MAX - 1, 2_000_000_000];
const EXPENSE_IDS: [i32; 17] = [0, 1, 2, 3, 5, 8, 13, 21, 40, 41, 1000, -1, -2, -3, -1000, i32::MIN, i32::MAX];
const CENTS: [i64; 8] = [1, 100, 150, 200, 300, 333, 450, 600];
const NAMES: [&str; 8] = ["Pizza", "Taxi", "Hôtel", "Cinéma", "Courses", "Loyer", "Essence", "Cadeau"];
const DATES: [&str; 5] = ["2026-01-02", "2026-01-02", "2026-01-01", "2025-12-31", "pas-une-date"];

fn created_at(rng: &mut Rng) -> DateTime {
    let base = Date::from_ymd_opt(2026, 1, 1).unwrap().at_midnight();
    let offset = [0, 0, 3600, 3600, 88_200][rng.range(0, 4) as usize];
    base.checked_add_seconds(offset).unwrap()
}

fn pick<T: Copy>(rng: &mut Rng, pool: &[T], n: usize) -> Vec<T> {
    let mut left = pool.to_vec();
    (0..n.min(left.len())).map(|_| left.remove(rng.range(0, left.len() as i64 - 1) as usize)).collect()
}

fn split(cents: i64, ids: &[i32]) -> Vec<(i32, f64)> {
    let n = ids.len() as i64;
    ids.iter().enumerate().map(|(pos, id)| (*id, (cents / n + i64::from((pos as i64) < cents % n)) as f64 / 100.0)).collect()
}

/// Tie-heavy amounts, ids at the bounds and in gaps, payments naming a participant with no row,
/// both share formats, gains with and without the gain rule, an expense under another key.
fn ledger(rng: &mut Rng, n: u128) -> LiveData {
    let key = test_key();
    let other = [0x11u8; 32];
    let project_id = Uuid::from_u128(n);
    let users_n = rng.range(1, 6) as usize;
    let ghosts_n = rng.range(0, 2) as usize;
    let ids = pick(rng, &USER_IDS, users_n + ghosts_n);
    let users: Vec<User> = ids[..users_n].iter().map(|id| make_user(&key, *id, &format!("user {id}"))).collect();
    let (mut expenses, mut payments) = (vec![], vec![]);
    let expenses_n = rng.range(0, 9) as usize;
    for id in pick(rng, &EXPENSE_IDS, expenses_n) {
        let kind = match rng.next() % 6 {
            0 => ExpenseType::Gain,
            1 => ExpenseType::Transfer,
            _ => ExpenseType::Expense,
        };
        let cents = CENTS[rng.range(0, 7) as usize];
        let payers_n = rng.range(1, 2) as usize;
        let payers = split(cents, &pick(rng, &ids, payers_n));
        let debtors_n = rng.range(1, ids.len() as i64) as usize;
        let debtors = split(cents, &pick(rng, &ids, debtors_n));
        let name = NAMES[rng.range(0, 7) as usize];
        let date = DATES[rng.range(0, 4) as usize];
        let at = created_at(rng);
        let in_payload = rng.next().is_multiple_of(2);
        let k = if rng.next().is_multiple_of(12) { &other } else { &key };
        let mut payload = expense_payload(name, cents as f64 / 100.0, date, &kind, None, None);
        if in_payload {
            payload = with_shares(payload, Some(ids[0]), &payers, &debtors);
        } else {
            for (side, is_debt) in [(&payers, false), (&debtors, true)] {
                for (user_id, amount) in side {
                    payments.push(make_payment(&key, payments.len() as i32 + 1, id, *user_id, is_debt, *amount));
                }
            }
        }
        expenses.push(Expense {
            id,
            author_id: Some(ids[0]),
            project_id,
            created_at: at,
            payload: encrypt_json(k, &payload).unwrap(),
            eid: None,
            rev: None,
        });
    }
    LiveData { project_id, project: None, users, expenses, payments, version: None, gain_rule_pinned: rng.next().is_multiple_of(3) }
}

/// 200 seeded ledgers, then `large_project()`. Built once per test binary: they encrypt for real.
pub(crate) fn ledgers() -> &'static [LiveData] {
    static CACHE: OnceLock<Vec<LiveData>> = OnceLock::new();
    CACHE.get_or_init(|| {
        let mut rng = Rng::new(0x5EED_1D50_0000_0001);
        let mut out: Vec<LiveData> = (0..200).map(|n| ledger(&mut rng, n + 1)).collect();
        let p = large_project();
        out.push(LiveData {
            project_id: Uuid::nil(),
            project: None,
            users: p.users.clone(),
            expenses: p.expenses.clone(),
            payments: p.payments.clone(),
            version: None,
            gain_rule_pinned: false,
        });
        out
    })
}

fn settlement_transcript() -> String {
    let mut out = String::new();
    for (n, live) in ledgers().iter().enumerate() {
        let data = project_data::build(Some(test_key()), Some(live), None);
        writeln!(out, "ledger\t{n}\t{}\t{}\t{:?}", live.gain_rule_pinned, data.unreadable_expenses, data.global_total).unwrap();
        let mut balances: Vec<(i32, f64)> = data.summary.summary.iter().map(|(id, b)| (participant_row(*id), *b)).collect();
        balances.sort_by_key(|(row, _)| *row);
        for (row, balance) in balances {
            writeln!(out, "balance\t{row}\t{balance:?}").unwrap();
        }
        for s in &data.summary.reimbursement_suggestions {
            writeln!(out, "suggest\t{}\t{}\t{:?}", participant_row(s.user_id_debtor), participant_row(s.user_id_payer), s.amount).unwrap();
        }
    }
    out
}

#[test]
fn settlement_matches_golden() {
    check_golden("ids", "settlement.tsv", &settlement_transcript());
}

/// The plaintext a writer sealed, with the entity id it drew at random replaced.
fn sealed_text(pair: &EncryptedPair, drawn: Option<Uuid>) -> String {
    let plain = decrypt(&test_key(), pair).unwrap();
    let text = match drawn {
        Some(eid) => plain.replace(&eid.hyphenated().to_string(), "<drawn>"),
        None => plain.clone(),
    };
    format!("{}\t{}", plain.len(), text.trim_end())
}

fn rule(author_id: Option<i32>) -> DecryptedRule {
    DecryptedRule {
        id: Uuid::from_u128(1),
        version: 4,
        author_id,
        created_at: DateTime::default(),
        payload: RecurringPayload {
            template: Template {
                name: "Loyer".to_string(),
                expense_type: "expense".to_string(),
                category: None,
                amount: 1450.0,
                payers: Side { exact: true, entries: vec![(i32::MIN, 1000.0), (0, 450.0)] },
                debtors: Side { exact: false, entries: vec![(-5, 1.0), (0, 1.0), (i32::MAX, 1.0), (7, 0.0)] },
                source_currency: None,
                source_amount: None,
                rate: None,
                rate_ack: None,
                variable: false,
                extra: Default::default(),
            },
            rule: Rule { freq: Freq::Monthly, interval: 1, anchor: Date::from_ymd_opt(2026, 8, 1).unwrap(), ends: Ends::Never },
            next: 0,
            paused: false,
            seed: Uuid::from_u128(99),
            author_id: None,
            extra: Default::default(),
        },
    }
}

fn dto_transcript() -> String {
    let key = test_key();
    let mut out = String::new();
    let plain = || expense_payload("Pizza", 30.0, "2026-01-02", &ExpenseType::Expense, None, None);
    let cases = [
        (Some(7), vec![(1, 30.0)], vec![(1, 15.0), (2, 15.0)]),
        (None, vec![(0, 30.0)], vec![(0, 30.0)]),
        (Some(0), vec![(i32::MIN, 10.0), (i32::MAX, 20.0)], vec![(-1, 10.0), (i32::MIN, 10.0), (100, 10.0)]),
        (Some(i32::MIN), vec![(-5, 30.0)], vec![(7, 30.0)]),
        (Some(i32::MAX), vec![(3, 15.0), (3, 15.0)], vec![(3, 30.0)]),
    ];
    for (author, payers, debtors) in cases {
        writeln!(out, "with-shares\t{}", serde_json::to_string(&with_shares(plain(), author, &payers, &debtors)).unwrap()).unwrap();
    }

    let today = Date::from_ymd_opt(2026, 9, 20).unwrap();
    let due = [(0, Date::from_ymd_opt(2026, 8, 1).unwrap()), (1, Date::from_ymd_opt(2026, 9, 1).unwrap())];
    for (author, actor) in [(Some(3), 9), (None, 9), (Some(i32::MIN), 0)] {
        let r = rule(author);
        let edit = edit_request(&key, Uuid::nil(), &r, &r.payload, None).unwrap();
        writeln!(out, "recurring-edit\t{author:?}\t{}", sealed_text(&edit.payload, None)).unwrap();
        let req = materialize_request(&key, Uuid::nil(), &r, &due, today, actor, |d| format!("auto {}", d.ymd())).unwrap();
        writeln!(out, "recurring-advanced\t{author:?}\t{actor}\t{}", sealed_text(&req.payload, None)).unwrap();
        for o in &req.occurrences {
            let h = o.history.as_ref().unwrap();
            writeln!(out, "recurring-occurrence\t{author:?}\t{actor}\t{:?}\t{}", o.author_id, sealed_text(&o.payload, None)).unwrap();
            writeln!(out, "recurring-occurrence-history\t{author:?}\t{actor}\t{:?}\t{}", h.actor_user_id, sealed_text(&h.payload, h.eid)).unwrap();
        }
    }

    for (actor, action) in [(Some(2), HistoryAction::Updated), (Some(i32::MIN), HistoryAction::Created), (Some(0), HistoryAction::Deleted), (None, HistoryAction::Created)] {
        match history(&key, actor, "Loyer".to_string(), action.clone()) {
            Some(h) => writeln!(out, "history\t{actor:?}\t{action:?}\t{:?}\t{}", h.actor_user_id, sealed_text(&h.payload, h.eid)).unwrap(),
            None => writeln!(out, "history\t{actor:?}\t{action:?}\tnone").unwrap(),
        }
    }

    let bound = new_participant_with(&key, Uuid::nil(), "Ana".into(), false, Uuid::from_u128(5)).unwrap();
    let bare = encrypt_json(&key, &serde_json::json!({ "name": "Bo", "removed": true, "x": 1 })).unwrap();
    for (row, payload) in [(i32::MIN, bound.payload), (0, bare.clone()), (i32::MAX, bare)] {
        let served = User { id: row, payload, ..Default::default() };
        for removed in [true, false] {
            let edit = participant_edit(&key, Uuid::nil(), &served, removed).unwrap();
            writeln!(out, "participant-edit\t{row}\t{removed}\t{}\t{:?}\t{:?}\t{}", edit.id, edit.eid, edit.expected_rev, sealed_text(&edit.payload, None)).unwrap();
        }
    }

    let mut state = LocalStorageState::default();
    let (a, b, c) = (Uuid::from_u128(10), Uuid::from_u128(11), Uuid::from_u128(12));
    upsert_project(&mut state, a, Some(i32::MIN));
    upsert_project(&mut state, a, None);
    upsert_project(&mut state, b, Some(0));
    upsert_project_key(&mut state, b, "a2V5".into());
    upsert_project(&mut state, c, Some(i32::MAX));
    clear_user_id(&mut state, c);
    upsert_project(&mut state, c, Some(-3));
    let stored = serde_json::to_string(&state).unwrap();
    writeln!(out, "local-storage\t{stored}").unwrap();
    let read: LocalStorageState = serde_json::from_str(&stored).unwrap();
    let pins: Vec<String> = read.projects.iter().map(|p| format!("{}={:?}", p.project_id, p.user_id)).collect();
    writeln!(out, "local-storage-read\t{}", pins.join(",")).unwrap();
    out
}

#[test]
fn written_json_matches_golden() {
    check_golden("ids", "dto.tsv", &dto_transcript());
}
