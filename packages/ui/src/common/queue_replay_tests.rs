use super::*;
use crate::common::local_storage::LocalStorageProject;
use crate::common::offline_queue::ProjectEdit;
use crate::common::queue_store::tests::MemStore;
use crate::common::queue_store::{write_entries, Snapshot};
use crate::crypto::{decrypt_bytes, decrypt_json, encrypt_json, generate_key, key_to_fragment};
use shared::{
    CreatableExpense, DeleteExpenseRequest, EditableExpense, EditableProject, EncryptedPair, EncryptedUserAmount, HistoryContext,
    ProjectStatus,
};
use uuid::Uuid;

const PROJECT: Uuid = Uuid::from_u128(5);
const OTHER: Uuid = Uuid::from_u128(6);

fn prep(op: &QueuedOp, state: &LocalStorageState) -> Result<(QueuedOp, [u8; 32]), SyncFailure> {
    prepare(&Entry::new(op.clone()), state)
}

fn holding(current: &[u8; 32], previous: &[[u8; 32]]) -> LocalStorageState {
    let previous_keys = previous.iter().enumerate().map(|(epoch, k)| (epoch as i32, key_to_fragment(k))).collect();
    let entry = LocalStorageProject { project_id: PROJECT, encryption_key: Some(key_to_fragment(current)), previous_keys, ..Default::default() };
    LocalStorageState { projects: vec![entry], ..Default::default() }
}

fn seal(key: &[u8; 32], text: &str) -> EncryptedPair {
    encrypt_json(key, &text).unwrap()
}

fn history(key: &[u8; 32]) -> Option<HistoryContext> {
    Some(HistoryContext { actor_user_id: Some(1), payload: seal(key, "history"), eid: None })
}

fn shares(key: &[u8; 32]) -> Vec<EncryptedUserAmount> {
    (1..=3).map(|user_id| EncryptedUserAmount { user_id, payload: seal(key, "share") }).collect()
}

fn queued(label_key: &[u8; 32], op: OpKind) -> QueuedOp {
    QueuedOp { id: Uuid::new_v4(), label: String::new(), sealed_label: Some(seal(label_key, "Hôtel")), op, after: None, queued_at: None }
}

/// Every op the queue can hold, its pairs under `stale` and its label under `fresh`: the label is
/// sealed with the key held when the op is queued, the payload may come from an older draft.
fn every_kind(stale: &[u8; 32], fresh: &[u8; 32]) -> Vec<QueuedOp> {
    let add = CreatableExpense { project_id: PROJECT, author_id: Some(1), payload: seal(stale, "add"), payers: shares(stale), debtors: shares(stale), history: history(stale), client_op_id: None };
    let edit = EditableExpense { id: 3, project_id: PROJECT, author_id: Some(1), payload: seal(stale, "edit"), payers: shares(stale), debtors: shares(stale), history: history(stale), eid: None, expected_rev: None };
    let delete = DeleteExpenseRequest { id: 3, project_id: PROJECT, history: history(stale), eid: None, expected_rev: None };
    let status = EditableProject { claim_secret_hash: None, id: PROJECT, payload: None, status: Some(ProjectStatus::Closed), history: history(stale), expected_iv: None, notify_closed: true, expected_rev: None };
    let project_edit = ProjectEdit {
        project_id: PROJECT,
        name_description: Some(encrypt_json(stale, &("Corse", Some("été"))).unwrap()),
        status: Some(ProjectStatus::Closed),
        history: history(stale),
        emoji: Some(encrypt_json(stale, &Some("🏝️")).unwrap()),
    };
    vec![
        queued(fresh, OpKind::AddExpense(add)),
        queued(fresh, OpKind::EditExpense(edit)),
        queued(fresh, OpKind::DeleteExpense(delete)),
        queued(fresh, OpKind::UpdateProject(status)),
        queued(fresh, OpKind::EditProject(project_edit)),
    ]
}

fn pairs(op: &QueuedOp) -> Vec<EncryptedPair> {
    fn collect(value: &serde_json::Value, out: &mut Vec<EncryptedPair>) {
        match value {
            serde_json::Value::Object(map) if map.len() == 2 && map.contains_key("ct") && map.contains_key("iv") => {
                out.push(serde_json::from_value(value.clone()).unwrap())
            }
            serde_json::Value::Object(map) => map.values().for_each(|v| collect(v, out)),
            serde_json::Value::Array(items) => items.iter().for_each(|v| collect(v, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    collect(&serde_json::to_value(op).unwrap(), &mut out);
    out
}

fn opens_whole_under(key: &[u8; 32], op: &QueuedOp) -> bool {
    let pairs = pairs(op);
    !pairs.is_empty() && pairs.iter().all(|p| decrypt_bytes(key, p).is_ok())
}

/// I12, Q5: every pair goes out under the current key, resealed from a previous key in what is
/// sent.
#[test]
fn every_kind_of_op_goes_out_whole_under_the_current_key() {
    let (k1, k2, k3) = (generate_key(), generate_key(), generate_key());
    let cases = [(k1, k2, holding(&k2, &[k1])), (k1, k3, holding(&k3, &[k1, k2])), (k2, k2, holding(&k2, &[k1]))];
    for (stale, current, state) in cases {
        for op in every_kind(&stale, &current) {
            let (sent, key) = prep(&op, &state).unwrap_or_else(|_| panic!("{:?} is held", op.op));
            assert_eq!(key, current, "the token goes with the key the op was checked under");
            assert!(opens_whole_under(&current, &sent), "{:?}", sent.op);
            assert_eq!((pairs(&sent).len(), sent.id), (pairs(&op).len(), op.id));
        }
    }
}

#[test]
fn a_resealed_project_edit_keeps_what_it_changes() {
    let (k1, k2) = (generate_key(), generate_key());
    let op = every_kind(&k1, &k2).pop().unwrap();
    let (sent, _) = prep(&op, &holding(&k2, &[k1])).unwrap();
    let OpKind::EditProject(edit) = sent.op else { panic!("not a project edit") };
    let named: (String, Option<String>) = decrypt_json(&k2, edit.name_description.as_ref().unwrap()).unwrap();
    assert_eq!(named, ("Corse".to_string(), Some("été".to_string())));
    assert_eq!(decrypt_json::<Option<String>>(&k2, edit.emoji.as_ref().unwrap()).unwrap().as_deref(), Some("🏝️"));
}

/// S1: a project this device holds no key for (left, forgotten) sends nothing.
#[test]
fn an_op_for_a_project_with_no_key_held_is_held_not_sent() {
    let k1 = generate_key();
    let op = every_kind(&k1, &k1).remove(0);
    assert!(matches!(prep(&op, &LocalStorageState::default()), Err(SyncFailure::Held(_))), "no entry");
    let mut keyless = holding(&k1, &[]);
    keyless.projects[0].encryption_key = None;
    assert!(matches!(prep(&op, &keyless), Err(SyncFailure::Held(_))), "an entry without a key");
}

/// S2: a held op is named when its label opens, so the message can say which change stayed.
#[test]
fn a_held_op_is_named_when_its_label_opens() {
    let (k1, k2, stranger) = (generate_key(), generate_key(), generate_key());
    let state = holding(&k2, &[k1]);
    let foreign = every_kind(&stranger, &k1).remove(0);
    assert!(matches!(prep(&foreign, &state), Err(SyncFailure::Held(name)) if name == "Hôtel"), "label under a previous key");
    let unnamed = every_kind(&stranger, &stranger).remove(0);
    assert!(matches!(prep(&unnamed, &state), Err(SyncFailure::Held(name)) if name.is_empty()));
    let legacy = QueuedOp { label: "Café".into(), sealed_label: None, ..unnamed };
    assert!(matches!(prep(&legacy, &state), Err(SyncFailure::Held(name)) if name == "Café"), "a clear label from an older build");
}

/// S4: a block lasts only while the keys it was hit under are the ones held.
#[test]
fn a_key_change_lifts_a_blocked_replay() {
    let (k1, k2) = (generate_key(), generate_key());
    let mut state = holding(&k1, &[]);
    let blocked_at = held_keys(&state);
    let mut unrelated = state.clone();
    unrelated.onboarding_seen = true;
    assert!(still_blocked(Some(&blocked_at), &unrelated), "nothing about the keys changed");
    crate::common::upsert_project_key(&mut state, PROJECT, key_to_fragment(&k2));
    assert!(!still_blocked(Some(&blocked_at), &state), "the switch lifts it");
    assert!(!still_blocked(None, &state));
}

fn server_error(message: &str, code: u16) -> ServerFnError {
    ServerFnError::ServerError { message: message.into(), code, details: None }
}

/// I13, Q3: for the types up to 3.4.0 a 404 is a landing for a delete; any other is dropped with a
/// notice.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_404_lands_a_delete_and_drops_any_other_entry_with_a_notice() {
    let k = generate_key();
    let gone = || Err(server_error(shared::errors::EXPENSE_NOT_FOUND, 404));
    let ops = every_kind(&k, &k);
    crate::common::test_fixtures::with_data_dir("answer_404", |_| {
        assert!(matches!(answer(&ops[2], gone(), Build::V340), Answer::Landed(Some(Landed::Deleted(3)))));
        assert!(matches!(answer(&ops[1], gone(), Build::V340), Answer::Dropped(SyncFailure::ConflictEdit(_))));
        for op in [&ops[0], &ops[3], &ops[4]] {
            assert!(matches!(answer(op, gone(), Build::V340), Answer::Dropped(SyncFailure::ConflictOther(_))));
        }
    });
}

/// I13, Q4: refused for good is any refusal but a 404, a failure to reach the server, 5xx, 429 and
/// 409 `PROJECT_ROTATING`. 426 is kept out too: the update it asks for sends the entry.
#[test]
fn refusals_are_classified_and_only_a_refusal_for_good_is_listed() {
    let k = generate_key();
    let delete = every_kind(&k, &k).remove(2);
    let cases: Vec<(ServerFnError, bool)> = vec![
        (server_error(shared::errors::PROJECT_ROTATING, 409), false),
        (server_error("busy", 503), false),
        (server_error("boom", 500), false),
        (server_error("slow down", 429), false),
        (server_error("update", 426), false),
        (ServerFnError::StreamError("reset".into()), false),
        (ServerFnError::Deserialization("cut".into()), false),
        (server_error("Forbidden", 403), true),
        (server_error("Bad request", 400), true),
        (server_error("This was changed elsewhere", 409), true),
        (server_error(shared::errors::FORMAT_NEWER, 409), true),
        (server_error("Not Found", 404), true),
    ];
    for (err, for_good) in cases {
        let found = answer(&delete, Err(err.clone()), Build::V340);
        assert_eq!(matches!(found, Answer::Refused(_)), for_good, "{err:?}");
        assert_eq!(matches!(found, Answer::Retry(_)), !for_good, "{err:?}");
    }
}

/// SPEC 15.9.5 for the types up to 3.4.0 under 3.4.1: a 404 parks every type but a delete, which
/// lands; `REV_REQUIRED` parks every type but an `add_expense`, refused for good as 3.4.0 refuses
/// it, since a creation is parked only for a 404; a project edit stale on every attempt waits, unlisted;
/// every other answer is classified as 3.4.0 classifies it.
#[test]
fn rev_required_and_404_park_under_3_4_1() {
    let k = generate_key();
    let ops = every_kind(&k, &k);
    let gone = || Err(server_error(shared::errors::PROJECT_NOT_FOUND, 404));
    let rev_required = || Err(server_error(shared::errors::REV_REQUIRED, 409));
    assert!(matches!(answer(&ops[2], gone(), Build::V341), Answer::Landed(Some(Landed::Deleted(3)))));
    for op in [&ops[0], &ops[1], &ops[3], &ops[4]] {
        assert!(matches!(answer(op, gone(), Build::V341), Answer::Parked { gone: true }), "{:?}", op.op);
    }
    for op in &ops[1..] {
        assert!(matches!(answer(op, rev_required(), Build::V341), Answer::Parked { gone: false }), "{:?}", op.op);
    }
    assert!(matches!(answer(&ops[0], rev_required(), Build::V341), Answer::Refused(_)), "a creation is parked only for a 404");
    for op in &ops {
        assert!(matches!(answer(op, rev_required(), Build::V340), Answer::Refused(_)), "3.4.0 refuses it for good");
    }
    for stale in [shared::errors::STALE_REV, shared::errors::PROJECT_STALE] {
        assert!(matches!(answer(&ops[4], Err(server_error(stale, 409)), Build::V341), Answer::Waits));
        assert!(matches!(answer(&ops[4], Err(server_error(stale, 409)), Build::V340), Answer::Refused(_)));
    }
    let delete = &ops[2];
    for (err, for_good) in [(server_error("busy", 503), false), (server_error("Forbidden", 403), true), (ServerFnError::StreamError("reset".into()), false)] {
        let found = answer(delete, Err(err.clone()), Build::V341);
        assert_eq!((matches!(found, Answer::Refused(_)), matches!(found, Answer::Retry(_))), (for_good, !for_good), "{err:?}");
    }
}

/// Step A, owner's decision of 2026-11-26: under 3.4.1 an `add_expense` answered 404
/// `EXPENSE_NOT_FOUND`, an id the server stored and deleted since, ends quietly as landed; one
/// answered `PROJECT_NOT_FOUND` still parks, as does every other type's 404 but a delete's. 3.4.0
/// drops it with its notice, as before.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_creation_whose_row_was_deleted_since_ends_quietly_under_3_4_1_only() {
    let k = generate_key();
    let ops = every_kind(&k, &k);
    let deleted = || Err(server_error(shared::errors::EXPENSE_NOT_FOUND, 404));
    let project_gone = || Err(server_error(shared::PROJECT_NOT_FOUND, 404));
    crate::common::test_fixtures::with_data_dir("answer_deleted_since", |_| {
        assert!(matches!(answer(&ops[0], deleted(), Build::V341), Answer::DeletedSince));
        assert!(matches!(answer(&ops[0], project_gone(), Build::V341), Answer::Parked { gone: true }));
        assert!(matches!(answer(&ops[0], deleted(), Build::V340), Answer::Dropped(SyncFailure::ConflictOther(_))));
        assert!(matches!(answer(&ops[1], deleted(), Build::V341), Answer::Parked { gone: true }), "an edit of a row gone parks");
        assert!(matches!(answer(&ops[2], deleted(), Build::V341), Answer::Landed(Some(Landed::Deleted(3)))));
    });
}

/// What the drain does once such a creation is settled: landed here, out of the refused list, the
/// project read again, no message; storage that could not take it stops the drain (Q2c); one moot
/// meanwhile changes nothing.
#[test]
fn a_creation_ended_quietly_raises_nothing_and_reads_the_project_again() {
    use crate::common::queue_send::Settled;
    use dioxus::dioxus_core::{ScopeId, VirtualDom};
    let id = Uuid::from_u128(0x9a2b0000_0000_4000_8000_0000000000a7);
    let mut dom = VirtualDom::new(|| rsx! {});
    dom.rebuild_in_place();
    dom.in_scope(ScopeId::ROOT, || {
        REFUSED.write().insert(id, "earlier".into());
        let mut refetch = false;
        assert!(ended_quietly(Settled::Landed, id, &mut refetch));
        assert!(refetch && !REFUSED.peek().contains_key(&id) && landed_here(id));
        let other = Uuid::from_u128(0xa8);
        let mut untouched = false;
        assert!(ended_quietly(Settled::Moot, other, &mut untouched));
        assert!(!untouched && !landed_here(other));
        assert!(!ended_quietly(Settled::Storage, other, &mut untouched));
        assert!(!untouched && !landed_here(other));
    });
}

/// Review item 5c, at the function both drain arms call (`end_deleted_since`), which the drain
/// harness cannot reach without a server answer: a creation of either shape, stored on the device,
/// lands in storage with no row, quietly, and the project is read again; one whose discard reached
/// storage first stays discarded, and nothing is read again.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn both_drain_arms_end_a_creation_deleted_since_in_storage_quietly() {
    use crate::common::queue_store::in_one_step;
    use dioxus::dioxus_core::{ScopeId, VirtualDom};
    let k = generate_key();
    let id = Uuid::from_u128(0x9a2b0000_0000_4000_8000_0000000000b1);
    let payload = crate::crypto::encrypt_padded_json(&k, &serde_json::json!({ "name": "Taxi", "eid": id, "slot": "expense" })).unwrap();
    let old = serde_json::to_value(QueuedOp { id, ..queued(&k, OpKind::AddExpense(CreatableExpense { project_id: PROJECT, author_id: None, payload: payload.clone(), payers: vec![], debtors: vec![], history: None, client_op_id: Some(id) })) }).unwrap();
    let new = serde_json::json!({ "id": id, "label": "", "op": { "type": "write", "project_id": PROJECT, "slot": "expense", "eid": id, "row": null, "base_rev": null, "base": null, "intent": payload } });
    let mut dom = VirtualDom::new(|| rsx! {});
    dom.rebuild_in_place();
    for (shape, raw) in [("add_expense", old), ("write", new)] {
        for discarded in [false, true] {
            crate::common::test_fixtures::with_data_dir(&format!("deleted_since_{shape}_{discarded}"), |_| {
                let entry = in_one_step(|store| {
                    assert!(write_entries(store, std::slice::from_ref(&raw)));
                    Snapshot::read_as(Build::V341, store).queue().remove(0)
                })
                .unwrap();
                if discarded {
                    assert!(in_one_step(|store| store.set(&format!("counted_q.x.{id}.0"), "{\"seq\":5}")).unwrap());
                }
                let mut refetch = false;
                dom.in_scope(ScopeId::ROOT, || assert!(end_deleted_since(Build::V341, &entry, id, &mut refetch), "{shape}"));
                let keys = in_one_step(|store| store.all().into_iter().map(|(k, _)| k).collect::<Vec<_>>()).unwrap();
                let landed = keys.contains(&format!("counted_q.l.{id}.0"));
                assert_eq!((landed, refetch, keys.contains(&format!("counted_q.e.{id}"))), (!discarded, !discarded, discarded), "{shape} discarded {discarded}: {keys:?}");
            });
        }
    }
}

/// SPEC 15.9.5 and the owner's decision of 2026-11-25: a project row gone is parked on the copy
/// this device keeps, never on a row read before the 404; one refused with `REV_REQUIRED` on the
/// row read at the refusal, else on the row read at the park, a 404 to that read parking it as
/// gone and any other failure keeping it for later. An expense keeps its own payload.
#[test]
fn a_project_park_is_built_on_the_row_read_at_the_refusal_or_the_copy_kept_once_gone() {
    use crate::common::test_fixtures::make_project;
    let k = generate_key();
    let ops = every_kind(&k, &k);
    let (read, cached) = (make_project(&k, PROJECT, "Read", "EUR"), make_project(&k, PROJECT, "Kept", "EUR"));
    let named = |row: Option<shared::ProjectDto>| row.map(|r| decrypt_json::<shared::ProjectPayload>(&k, &r.payload).unwrap().name);
    let name = |on: ParkOn| match on {
        ParkOn::Row(row) => named(row),
        other => panic!("not a row: {other:?}"),
    };
    let known = |on: ParkRow| match on {
        ParkRow::Known(row) => named(row),
        ParkRow::Read => panic!("to read"),
    };
    for project in [&ops[3], &ops[4]] {
        let op = &project.op;
        assert_eq!(known(park_on(op, true, Some(read.clone()), Some(&cached))), Some("Kept".into()), "gone: the copy kept, not the row read");
        assert_eq!(known(park_on(op, true, None, None)), None, "gone, no copy: the fields it edits");
        assert_eq!(known(park_on(op, false, Some(read.clone()), Some(&cached))), Some("Read".into()), "REV_REQUIRED: the row read");
        assert!(matches!(park_on(op, false, None, Some(&cached)), ParkRow::Read), "REV_REQUIRED, nothing read: read it, the copy kept is not the row now");
    }
    for expense in &ops[..3] {
        assert!(matches!(park_on(&expense.op, false, None, Some(&cached)), ParkRow::Known(None)), "{:?}", expense.op);
    }
    assert_eq!(name(after_read(Ok(read.clone()), Some(&cached))), Some("Read".into()));
    assert_eq!(name(after_read(Err(server_error(shared::PROJECT_NOT_FOUND, 404)), Some(&cached))), Some("Kept".into()), "gone meanwhile");
    assert_eq!(name(after_read(Err(server_error(shared::PROJECT_NOT_FOUND, 404)), None)), None);
    let later = [
        server_error("busy", 503),
        server_error("update", 426),
        server_error("slow down", 429),
        server_error(shared::errors::PROJECT_ROTATING, 409),
        ServerFnError::StreamError("reset".into()),
    ];
    for failed in later {
        assert!(matches!(after_read(Err(failed.clone()), Some(&cached)), ParkOn::Later(_)), "{failed:?}: kept for later");
    }
    for refused in [server_error("Forbidden", 403), server_error("Bad request", 400), server_error(shared::errors::USER_NOT_FOUND, 404)] {
        assert!(matches!(after_read(Err(refused.clone()), Some(&cached)), ParkOn::Refused(_)), "{refused:?}: refused for good (Q4)");
    }
}

/// Review HIGH-2: a project row refused with `REV_REQUIRED` and parked on the row read at the
/// park holds a whole project payload, which the replay can open and send once chosen; only a
/// project gone with no copy kept holds the fields it edits alone, which can only be discarded.
#[test]
fn a_project_edit_parked_on_rev_required_holds_a_whole_project_payload() {
    use crate::common::queue_send::parked_conversion;
    use crate::common::test_fixtures::make_project;
    let k = generate_key();
    let edit = every_kind(&k, &k).pop().unwrap();
    let entry = Entry::new(edit.clone());
    let read_now = match after_read(Ok(make_project(&k, PROJECT, "Corse", "EUR")), None) {
        ParkOn::Row(row) => row,
        other => panic!("{other:?}"),
    };
    let intent = |row: Option<&shared::ProjectDto>| match parked_conversion(&entry, &edit, row, &k) {
        Some(OpKind::Write(w)) => w.intent,
        other => panic!("{other:?}"),
    };
    let whole: shared::ProjectPayload = decrypt_json(&k, &intent(read_now.as_ref())).unwrap();
    assert_eq!((whole.name.as_str(), whole.currency.as_str(), whole.status), ("Corse", "EUR", Some(ProjectStatus::Closed)));
    assert!(decrypt_json::<shared::ProjectPayload>(&k, &intent(None)).is_err(), "the fields it edits alone are no project payload");
}

/// A 3.4.1 entry the drain keeps raises the message a 3.4.0 replay raises for the same answer.
#[test]
fn a_kept_3_4_1_entry_is_worded_as_3_4_0_words_its_answer() {
    use crate::common::error_utils::error_key;
    use crate::common::write_fresh::Later;
    let cases = [
        (Later::Unreachable, "error-network"),
        (Later::Rotating, "error-project-rotating"),
        (Later::RevRequired, "error-rev-required"),
        (Later::Server(429), "error-rate-limited"),
        (Later::Server(503), "error-generic"),
        (Later::Server(426), "error-client-outdated"),
    ];
    for (later, key) in cases {
        assert_eq!(error_key(&later_error(later)), key, "{later:?}");
    }
    assert!(is_rate_limited(&later_error(Later::Server(429))) && !is_rate_limited(&later_error(Later::Server(503))));
}

/// I13, Q4, Q9: an entry refused for good stops its project only, the other projects drain, and it
/// is listed as unsent with what stands behind nothing.
#[test]
fn a_refusal_for_good_stops_its_project_and_is_listed() {
    let k = generate_key();
    let mut state = holding(&k, &[]);
    state.projects.push(LocalStorageProject { project_id: OTHER, encryption_key: Some(key_to_fragment(&k)), ..Default::default() });
    let ops = every_kind(&k, &k);
    let refused_op = ops[0].clone();
    let mut other = ops[0].clone();
    other.id = Uuid::new_v4();
    if let OpKind::AddExpense(c) = &mut other.op {
        c.project_id = OTHER;
    }
    let raws: Vec<serde_json::Value> = [refused_op.clone(), ops[0].clone(), other.clone()].iter().map(|op| serde_json::to_value(op).unwrap()).collect();
    let mut store = MemStore::new();
    for (n, raw) in raws.iter().enumerate() {
        let mut raw = raw.clone();
        if n == 1 {
            raw["id"] = serde_json::json!(Uuid::new_v4());
        }
        assert!(write_entries(&mut store, std::slice::from_ref(&raw)));
    }
    let queue = Snapshot::read(&mut store).queue();
    let refused: BTreeMap<Uuid, String> = [(refused_op.id, "Forbidden".to_string())].into();
    let next = next_to_send(&queue, |e| e.id.is_some_and(|id| refused.contains_key(&id)));
    assert_eq!(next.map(|i| queue[i].id), Some(Some(other.id)), "the other project drains, the add behind it waits");
    let behind_it = [refused_op.clone(), ops[1].clone()].iter().map(|op| serde_json::to_value(op).unwrap()).collect::<Vec<_>>();
    let mut store = MemStore::new();
    for raw in &behind_it {
        assert!(write_entries(&mut store, std::slice::from_ref(raw)));
    }
    let edits = Snapshot::read(&mut store).queue();
    assert_eq!(next_to_send(&edits, |e| e.id == Some(refused_op.id)), Some(1), "an edit of a row is about another row than a creation (Q4)");
    let listed: Vec<Option<Uuid>> = unsent(&queue, &state, &refused).iter().map(|(e, _)| e.id).collect();
    assert_eq!(listed, vec![Some(refused_op.id)]);
    assert_eq!(unsent(&queue, &state, &refused)[0].1, "Hôtel");
}

/// Q9: what its user may discard: held entries, those no key held here opens, those that wait on an
/// id of which nothing is stored, each named when its label opens.
#[test]
fn unsent_lists_what_this_build_will_not_send() {
    let (k1, stranger) = (generate_key(), generate_key());
    let state = holding(&k1, &[]);
    let mut raws: Vec<serde_json::Value> = every_kind(&k1, &k1).into_iter().map(|op| serde_json::to_value(op).unwrap()).collect();
    raws.push(serde_json::to_value(every_kind(&stranger, &k1).remove(0)).unwrap());
    raws.push(serde_json::json!({
        "id": Uuid::new_v4(), "label": "", "sealed_label": seal(&k1, "Taxi"),
        "op": { "type": "remove", "project_id": PROJECT, "slot": "expense", "eid": null, "row": 1, "base_rev": null, "base": null }
    }));
    let mut orphan = every_kind(&k1, &k1).remove(2);
    orphan.after = Some(Uuid::new_v4());
    orphan.sealed_label = Some(seal(&k1, "Train"));
    raws.push(serde_json::to_value(orphan).unwrap());
    let mut store = MemStore::new();
    for raw in &raws {
        assert!(write_entries(&mut store, std::slice::from_ref(raw)));
    }
    let queue = Snapshot::read(&mut store).queue();
    let names: Vec<String> = unsent(&queue, &state, &BTreeMap::new()).into_iter().map(|(_, name)| name).collect();
    assert_eq!(names, ["Hôtel", "Taxi", "Train"]);
    assert_eq!(unsent_count(&queue, &state, &BTreeMap::new()), names.len(), "the count the erase sheet shows, no name opened");
}

#[test]
fn only_a_queue_read_as_3_4_1_lists_choices() {
    assert!(lists_choices(Build::V341));
    assert!(!lists_choices(Build::V340));
    assert!(lists_choices(BUILD), "production lists the choices");
}

/// Q5, Q9 read as 3.4.1: a `write` goes out with its `base` and `intent` resealed under the current
/// key and is not listed, and a parked entry is listed as unsent (1b93c8ff). 3.4.0 holds both and
/// lists them.
#[test]
fn read_as_3_4_1_a_write_is_resealed_and_a_parked_entry_is_listed() {
    use crate::common::offline_queue::{Build, NEEDS_CHOICE};
    use crate::common::queue_store::write_version;
    let (k1, k2) = (generate_key(), generate_key());
    let state = holding(&k2, &[k1]);
    let raw = serde_json::json!({
        "id": Uuid::new_v4(), "label": "", "sealed_label": seal(&k2, "Taxi"),
        "op": { "type": "write", "project_id": PROJECT, "slot": "expense", "eid": null, "row": 3, "base_rev": 1, "base": seal(&k1, "base"), "intent": seal(&k1, "mine") }
    });
    let mut store = MemStore::new();
    assert!(write_entries(&mut store, std::slice::from_ref(&raw)));
    let snap = Snapshot::read_as(Build::V341, &mut store);
    let queue = snap.queue();
    let (sent, key) = prepare(&queue[0], &state).unwrap();
    assert_eq!(key, k2);
    let OpKind::Write(write) = &sent.op else { panic!("not a write: {:?}", sent.op) };
    assert_eq!(decrypt_json::<String>(&k2, &write.intent).unwrap(), "mine");
    assert_eq!(decrypt_json::<String>(&k2, write.base.as_ref().unwrap()).unwrap(), "base");
    assert!(unsent(&queue, &state, &BTreeMap::new()).is_empty());
    assert_eq!(unsent(&Snapshot::read_as(Build::V340, &mut store).queue(), &state, &BTreeMap::new()).len(), 1, "3.4.0 lists it");

    let own = queue[0].op.as_ref().unwrap().op.clone();
    assert!(write_version(&mut store, &snap, &queue[0], &own, Some(NEEDS_CHOICE), Uuid::new_v4()));
    let queue = Snapshot::read_as(Build::V341, &mut store).queue();
    assert_eq!(queue[0].status, Status::Parked);
    let listed = unsent(&queue, &state, &BTreeMap::new());
    assert_eq!((listed.len(), listed[0].1.as_str()), (1, "Taxi"), "parked for its user is unsent (Q9)");
    let held = Snapshot::read_as(Build::V340, &mut store).queue();
    assert_eq!((held[0].status, held[0].parked(), unsent(&held, &state, &BTreeMap::new()).len()), (Status::Held, false, 1));
}

/// Q9 read as 3.4.0 is unchanged: no read as 3.4.0 makes an entry parked, a `state` of any type
/// or a `write` or a `remove` being held, so what it lists is exactly what it listed before parked
/// entries were.
#[test]
fn read_as_3_4_0_no_entry_is_parked() {
    let k = generate_key();
    let state = holding(&k, &[]);
    let mut raws: Vec<serde_json::Value> = every_kind(&k, &k).into_iter().map(|op| serde_json::to_value(op).unwrap()).collect();
    for raw in raws.iter_mut().take(2) {
        raw["state"] = serde_json::json!("needs_choice");
    }
    raws.push(serde_json::json!({
        "id": Uuid::new_v4(), "label": "", "state": "needs_choice",
        "op": { "type": "write", "project_id": PROJECT, "slot": "expense", "eid": null, "row": 3, "base_rev": null, "base": null, "intent": seal(&k, "mine") }
    }));
    let mut store = MemStore::new();
    for raw in &raws {
        assert!(write_entries(&mut store, std::slice::from_ref(raw)));
    }
    let queue = Snapshot::read_as(crate::common::offline_queue::Build::V340, &mut store).queue();
    assert!(queue.iter().all(|e| !e.parked() && e.status != Status::Parked));
    let statuses: Vec<Status> = queue.iter().map(|e| e.status).collect();
    assert_eq!(statuses, [Status::Held, Status::Held, Status::Ready, Status::Ready, Status::Ready, Status::Held]);
    assert_eq!(unsent(&queue, &state, &BTreeMap::new()).len(), 3, "the held ones, as before");
}

/// Decision 2 of the owner: the history id comes from the entry id alone, so the one the replay
/// would derive is the same before and after a switch of project key, through the real `prepare`
/// and `outgoing`, which reseal every pair under the current key. Under a key that opens the pair,
/// as 1058e548 derived it, the two differ (review finding F1). The entry `write_fresh` is given is
/// the one the sender builds, `queue_send::fresh_entry`.
#[test]
fn the_history_id_is_the_same_before_and_after_a_key_switch_through_prepare() {
    use crate::common::offline_queue::{Build, Slot};
    use crate::common::queue_send::fresh_entry;
    use crate::common::write_fresh::history_id;
    let (k1, k2) = (generate_key(), generate_key());
    let raw = serde_json::json!({
        "id": Uuid::from_u128(0x1001), "label": "",
        "op": { "type": "write", "project_id": PROJECT, "slot": "expense", "eid": null, "row": 3, "base_rev": 1, "base": seal(&k1, "base"), "intent": seal(&k1, "mine") }
    });
    let mut store = MemStore::new();
    assert!(write_entries(&mut store, std::slice::from_ref(&raw)));
    let entry = Snapshot::read_as(Build::V341, &mut store).queue()[0].clone();
    let derived = |state: &LocalStorageState| {
        let (sent, key) = prepare(&entry, state).unwrap();
        let OpKind::Write(w) = &sent.op else { panic!("not a write: {:?}", sent.op) };
        assert_eq!((w.slot, decrypt_json::<String>(&key, &w.intent).unwrap()), (Slot::Expense, "mine".to_string()));
        let fresh = fresh_entry(sent.id, entry.gen, &sent.op).unwrap();
        assert_eq!((fresh.id, fresh.row, fresh.base.as_ref()), (entry.id.unwrap(), Some(3), w.base.as_ref()));
        (history_id(&fresh).unwrap(), fresh)
    };
    let (before, sent_before) = derived(&holding(&k1, &[]));
    let (after, sent_after) = derived(&holding(&k2, &[k1]));
    assert_ne!(sent_before.base, sent_after.base, "resealed under the new key");
    assert_eq!(before, after);
}

/// A replay that ends with an entry waiting on `STALE_REV` is tried again after the backoff; one
/// with nothing queued, or no wait, ends as before.
#[test]
fn a_wait_on_stale_rev_makes_the_end_transient() {
    let blocked = Some(vec![(PROJECT, None)]);
    assert!(done(blocked.clone(), false, true).transient);
    assert!(!done(blocked.clone(), false, false).transient, "3.4.0 never waits");
    assert!(!done(None, true, true).transient, "nothing left to try again");
    assert_eq!((done(blocked.clone(), true, false).blocked, done(blocked, true, false).refetch), (Some(vec![(PROJECT, None)]), true));
}


#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug, PartialEq)]
struct Drained {
    ended: &'static str,
    flash: Option<SyncFailure>,
    refused: BTreeMap<Uuid, String>,
    refused_now: HashSet<Uuid>,
    waited: bool,
    refetch: bool,
}

/// `drain` itself, under `build`, on a device holding `state` and what `setup` stores, polled
/// inside a component under the i18n provider as `AppLayout` polls it. Only for entries whose
/// outcome needs no request: no server answers here, so a request would end the drain as failed,
/// or leave it waiting.
#[cfg(not(target_arch = "wasm32"))]
fn drained(suffix: &str, build: Build, state: &LocalStorageState, setup: impl FnOnce(&mut dyn Store)) -> (Drained, Vec<Entry>) {
    use crate::common::local_storage::write_to_ls;
    use crate::common::queue_store::in_one_step;
    use dioxus::dioxus_core::VirtualDom;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[component]
    fn Harness(read_as: Build, out: Rc<RefCell<Option<Drained>>>) -> Element {
        crate::i18n::use_test_i18n();
        let pending = use_signal(Vec::new);
        let conflict = use_signal(|| None);
        let on_landed = use_callback(|_: Landed| {});
        use_hook(move || {
            spawn(async move {
                let (mut refetch, mut refused_now, mut waited) = (false, HashSet::new(), false);
                let end = drain(read_as, pending, conflict, on_landed, &DrainLock, &mut refetch, &mut refused_now, &mut HashSet::new(), &mut waited, &|key| ServerRows { key }).await;
                let ended = match end {
                    Session::Done(Some(_)) => "done, entries left",
                    Session::Done(None) => "done, queue empty",
                    Session::Failed(_) => "failed",
                    Session::RateLimited(_) => "rate limited",
                    Session::Yielded => "yielded",
                };
                *out.borrow_mut() = Some(Drained { ended, flash: conflict.peek().clone(), refused: REFUSED.peek().clone(), refused_now, waited, refetch });
            })
        });
        rsx! {}
    }

    crate::common::test_fixtures::with_data_dir(suffix, |_| {
        assert!(write_to_ls(state));
        assert!(in_one_step(setup).is_some());
        let out = Rc::new(RefCell::new(None));
        let mut dom = VirtualDom::new_with_props(Harness, HarnessProps { read_as: build, out: out.clone() });
        dom.rebuild_in_place();
        dom.process_events();
        let drained = out.borrow().clone().expect("the drain ended without waiting on a request");
        let left = in_one_step(|store| Snapshot::read_as(build, store).queue()).unwrap();
        (drained, left)
    })
}

/// Requirement 6 through the drain itself: an entry the sender refuses before any request, an
/// edit with no row naming a creation that landed, is listed (Q9), raises no message, waits with
/// its project for the rest of the replay, and stays stored; it is never sent.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_drain_lists_an_entry_refused_here_raises_nothing_and_sends_nothing() {
    use crate::common::queue_store::land;
    let k = generate_key();
    let state = holding(&k, &[]);
    let creation = Uuid::from_u128(0x9a2b0000_0000_4000_8000_0000000000c0);
    let edit = Uuid::from_u128(0x9a2b0000_0000_4000_8000_0000000000e1);
    let payload = |name: &str| crate::crypto::encrypt_padded_json(&k, &serde_json::json!({ "name": name, "eid": creation, "slot": "expense" })).unwrap();
    let created = serde_json::json!({ "id": creation, "label": "", "op": { "type": "write", "project_id": PROJECT, "slot": "expense", "eid": creation, "row": null, "base_rev": null, "base": null, "intent": payload("Taxi") } });
    let edited = serde_json::json!({
        "id": edit, "label": "", "sealed_label": seal(&k, "Taxi"), "after": creation,
        "op": { "type": "write", "project_id": PROJECT, "slot": "expense", "eid": creation, "row": null, "base_rev": 1, "base": payload("Taxi"), "intent": payload("Taxi de nuit") }
    });
    let (drained, left) = drained("drain_refused_here", Build::V341, &state, |store| {
        assert!(write_entries(store, &[created]));
        let snap = Snapshot::read_as(Build::V341, store);
        let made = snap.queue().remove(0);
        assert!(land(store, &snap, &made, Some(57)));
        assert!(write_entries(store, &[edited]));
    });
    assert_eq!(drained.ended, "done, entries left");
    assert_eq!(drained.flash, None, "no message for a refusal made here");
    assert_eq!(drained.refused.get(&edit).map(String::as_str), Some("Unaddressed"));
    assert!(drained.refused_now.contains(&edit));
    assert!(!drained.waited && !drained.refetch);
    assert_eq!(left.iter().map(|e| e.id).collect::<Vec<_>>(), [Some(edit)], "kept, never sent");
    assert_eq!(unsent(&left, &state, &drained.refused).len(), 1, "listed (Q9)");
}

/// The legacy whole-payload `update_project` through the drain, which sends nothing for it: 3.4.0
/// drops it with its notice, as before; 3.4.1 parks it for its user, with no message (SPEC Q3).
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_drain_drops_a_legacy_overwrite_under_3_4_0_and_parks_it_under_3_4_1() {
    let k = generate_key();
    let state = holding(&k, &[]);
    let whole = crate::crypto::encrypt_padded_json(&k, &serde_json::json!({ "name": "Corse", "currency": "EUR" })).unwrap();
    let overwrite = queued(&k, OpKind::UpdateProject(EditableProject {
        claim_secret_hash: None,
        id: PROJECT,
        payload: Some(whole),
        status: None,
        history: None,
        expected_iv: None,
        notify_closed: false,
        expected_rev: None,
    }));
    let raw = serde_json::to_value(&overwrite).unwrap();
    let (old, left) = drained("drain_legacy_340", Build::V340, &state, |store| assert!(write_entries(store, std::slice::from_ref(&raw))));
    assert_eq!((old.ended, old.flash, old.refetch), ("done, queue empty", Some(SyncFailure::ConflictOther("Hôtel".into())), true));
    assert!(left.is_empty() && old.refused.is_empty());
    let (new, left) = drained("drain_legacy_341", Build::V341, &state, |store| assert!(write_entries(store, std::slice::from_ref(&raw))));
    assert_eq!((new.ended, new.flash, new.refetch), ("done, entries left", None, true));
    assert_eq!((left.len(), left[0].status, left[0].gen), (1, Status::Parked, 1));
    assert!(matches!(&left[0].op.as_ref().unwrap().op, OpKind::Write(w) if w.slot == crate::common::offline_queue::Slot::Project && w.base.is_none()));
    assert_eq!(unsent(&left, &state, &new.refused).len(), 1);
}

/// Review round two, HIGH: a park `write_version` never takes, from a 3.4.1 entry or a type up to
/// 3.4.0, is refused here and the drain does not pick the entry again in this replay, which would
/// send its request again at every pace; a park that lands, is moot or fails to be stored is
/// handled as before. No conversion the real code builds is rejected, so this runs at the
/// function both drain arms share, with the drain's own `next_to_send` choice.
#[test]
fn a_rejected_park_is_refused_here_and_not_picked_again_in_this_replay() {
    use crate::common::queue_send::Settled;
    use dioxus::dioxus_core::{ScopeId, VirtualDom};
    let k = generate_key();
    let mut store = MemStore::new();
    let op = every_kind(&k, &k).remove(1);
    assert!(write_entries(&mut store, &[serde_json::to_value(&op).unwrap()]));
    let queue = Snapshot::read_as(Build::V341, &mut store).queue();
    let mut dom = VirtualDom::new(|| rsx! {});
    dom.rebuild_in_place();
    dom.in_scope(ScopeId::ROOT, || {
        let (mut refetch, mut refused_now) = (false, HashSet::new());
        assert_eq!(next_to_send(&queue, |e| e.id.is_some_and(|id| refused_now.contains(&id))), Some(0));
        assert!(settled_park(Settled::Rejected, op.id, &mut refetch, &mut refused_now));
        assert!(refused_now.contains(&op.id) && REFUSED.peek().contains_key(&op.id) && !refetch);
        assert_eq!(next_to_send(&queue, |e| e.id.is_some_and(|id| refused_now.contains(&id))), None, "not picked again");
        assert!(unsent(&queue, &holding(&k, &[]), &REFUSED.peek()).iter().any(|(e, _)| e.id == Some(op.id)), "listed");

        assert!(settled_park(Settled::Parked, op.id, &mut refetch, &mut refused_now));
        assert!(!REFUSED.peek().contains_key(&op.id) && refetch);
        let (mut untouched, mut none) = (false, HashSet::new());
        assert!(settled_park(Settled::Moot, op.id, &mut untouched, &mut none));
        assert!(!untouched && none.is_empty());
        assert!(!settled_park(Settled::Storage, op.id, &mut untouched, &mut none));
        assert!(none.is_empty());
    });
}

#[cfg(not(target_arch = "wasm32"))]
mod whole_move {
    use super::*;
    use crate::common::queue_send::{Created, Line, Listed};
    use crate::common::queue_store::{arrived_key, write_change_as};
    use crate::common::write_fresh::{Address, Answer, Deletion, Outgoing, Read, Served};
    use dioxus::dioxus_core::{ScopeId, VirtualDom};
    use serde_json::json;
    use shared::ExpenseWithPayments;
    use std::rc::Rc;

    const A: Uuid = Uuid::from_u128(0x5e1f0000_0000_4000_8000_0000000000a0);
    const B: Uuid = Uuid::from_u128(0x5e1f0000_0000_4000_8000_0000000000b0);
    const R: Uuid = Uuid::from_u128(0x9a2b0000_0000_4000_8000_0000000000e1);
    const C: Uuid = Uuid::from_u128(0x9a2b0000_0000_4000_8000_0000000000c1);
    const SERVED: Uuid = Uuid::from_u128(0x0f8e2c4a_6b1d_4e3f_9a7b_5c2d1e0f3a4b);

    #[derive(Default)]
    struct World {
        original: Option<EncryptedPair>,
        refuse_read: bool,
        read_later: bool,
        created: Vec<shared::Expense>,
        listed: Option<Listed>,
        lists: usize,
        calls: Vec<(&'static str, [u8; 32])>,
        refuse_creations: Option<(u16, String)>,
    }

    /// The server under one project key: it serves A's row only under A's key, and creates, serves
    /// and deletes B's rows only under B's, as the project token does.
    struct Fake {
        world: Rc<std::cell::RefCell<World>>,
        key: [u8; 32],
        a: [u8; 32],
        b: [u8; 32],
    }

    fn refused() -> (u16, String) {
        (403, shared::errors::PROJECT_KEY_REQUIRED.into())
    }

    impl Rows for Fake {
        async fn read(&mut self, at: Address) -> Read {
            let mut world = self.world.borrow_mut();
            world.calls.push(("read", self.key));
            if world.read_later {
                return Read::Unreachable;
            }
            match at {
                Address::Expense { project_id, .. } if project_id == A && self.key == self.a && !world.refuse_read => match &world.original {
                    Some(pair) => Read::Row(Served { payload: pair.clone(), rev: Some(1), eid: Some(SERVED) }),
                    None => Read::Gone,
                },
                Address::Expense { project_id, row } if project_id == B && self.key == self.b => match world.created.iter().find(|e| e.id == row) {
                    Some(e) => Read::Row(Served { payload: e.payload.clone(), rev: e.rev, eid: e.eid }),
                    None => Read::Gone,
                },
                _ => {
                    let (status, code) = refused();
                    Read::Refused { status, code }
                }
            }
        }

        async fn write(&mut self, _: Address, _: Outgoing) -> Answer {
            Answer::Refused { status: 400, code: String::new() }
        }

        async fn delete(&mut self, at: Address, _: Deletion) -> Answer {
            let mut world = self.world.borrow_mut();
            world.calls.push(("delete", self.key));
            match at {
                Address::Expense { project_id, .. } if project_id == A && self.key == self.a => world.original = None,
                Address::Expense { project_id, row } if project_id == B && self.key == self.b => world.created.retain(|e| e.id != row),
                _ => {
                    let (status, code) = refused();
                    return Answer::Refused { status, code };
                }
            }
            Answer::Landed { rev: None }
        }
    }

    impl Creations for Fake {
        async fn create(&mut self, request: CreatableExpense) -> Created {
            let mut world = self.world.borrow_mut();
            world.calls.push(("create", self.key));
            if let Some((status, code)) = world.refuse_creations.clone() {
                return Created::Refused { status, code };
            }
            if self.key != self.b {
                let (status, code) = refused();
                return Created::Refused { status, code };
            }
            let expense = shared::Expense { chain: None,
                id: 100 + world.created.len() as i32,
                author_id: None,
                project_id: request.project_id,
                created_at: shared::time::DateTime::from_unix_millis(0).unwrap(),
                payload: request.payload,
                eid: request.client_op_id,
                rev: Some(1),
            };
            world.created.push(expense.clone());
            Created::Landed(ExpenseWithPayments { expense, payments: Vec::new() })
        }
    }

    impl Listing for Fake {
        async fn list(&mut self, _: Uuid) -> Listed {
            let mut world = self.world.borrow_mut();
            world.calls.push(("list", self.key));
            world.lists += 1;
            world.listed.clone().unwrap_or_else(|| Listed::Rows(world.created.clone()))
        }
    }

    fn now<F: std::future::Future>(f: F) -> F::Output {
        use std::task::{Context, Poll, Waker};
        match std::pin::pin!(f).poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(v) => v,
            Poll::Pending => panic!("the fake server never waits"),
        }
    }

    fn worded(_: Line) -> String {
        "line".into()
    }

    fn taxi(key: &[u8; 32], eid: Uuid) -> EncryptedPair {
        let payload = json!({
            "name": "Taxi", "amount": 30.0, "expenseType": "expense", "date": "2026-11-23",
            "shares": [{"userId": 1, "amount": 30.0, "isDebt": false}, {"userId": 2, "amount": 30.0, "isDebt": true}],
            "eid": eid, "slot": "expense"
        });
        crate::crypto::encrypt_padded_json(key, &payload).unwrap()
    }

    struct Move {
        a: [u8; 32],
        b: [u8; 32],
        state: LocalStorageState,
        world: Rc<std::cell::RefCell<World>>,
        refused_now: HashSet<Uuid>,
        undone_now: HashSet<Uuid>,
        waited: bool,
        now_ms: i64,
    }

    /// A move from 3.5.0 stored on the device: R removes row 41 of A from the row the server holds,
    /// C is its copy in B. Each project is held under its own key.
    fn moved() -> Move {
        let (a, b) = (generate_key(), generate_key());
        let held = |project_id, key: &[u8; 32]| LocalStorageProject { project_id, encryption_key: Some(key_to_fragment(key)), ..Default::default() };
        let state = LocalStorageState { projects: vec![held(A, &a), held(B, &b)], ..Default::default() };
        assert!(crate::common::local_storage::write_to_ls(&state));
        let original = taxi(&a, SERVED);
        let remove = json!({ "id": R, "label": "", "after": C, "op": { "type": "remove", "project_id": A, "slot": "expense", "eid": SERVED, "row": 41, "base_rev": 1, "base": original } });
        let arrive = json!({ "id": C, "label": "", "op": { "type": "arrive", "project_id": B, "slot": "expense", "eid": C, "intent": taxi(&b, C), "of": R } });
        assert!(in_one_step(|store| write_change_as(Build::V350, store, &[remove, arrive])).unwrap());
        let world = Rc::new(std::cell::RefCell::new(World { original: Some(original), ..Default::default() }));
        Move { a, b, state, world, refused_now: HashSet::new(), undone_now: HashSet::new(), waited: false, now_ms: shared::time::DateTime::now_utc().unix_millis() }
    }

    /// One step of the drain as it runs (`drain`): read and tidy, look at a copy left behind not yet
    /// looked at in this replay through `undo_step`, else pick with `next_to_send`, attempt an
    /// `arrive` through `arrive_step` and anything else through `send`, then settle. The id
    /// attempted, `None` once nothing may be sent.
    fn drained(m: &mut Move) -> Option<Uuid> {
        let (snap, left) = in_one_step(|store| {
            let snap = Snapshot::read_as(Build::V350, store);
            tidy(store, &snap);
            let left = snap.left_behind_after_tidy(store);
            (snap, left)
        })
        .unwrap();
        if let Some(left) = left.into_iter().find(|left| !m.undone_now.contains(&left.copy)) {
            m.undone_now.insert(left.copy);
            let (a, b, world) = (m.a, m.b, m.world.clone());
            now(undo_step(Build::V350, &left, &m.state, move |key| Fake { world: world.clone(), key, a, b }, m.now_ms)).expect("storage takes it");
            return Some(left.copy);
        }
        let queue = snap.queue();
        let (state, refused_now) = (&m.state, &m.refused_now);
        let next = next_to_send(&queue, |e| e.id.is_some_and(|id| refused_now.contains(&id)) || prepare(e, state).is_err())?;
        let entry = &queue[next];
        let id = entry.id?;
        let (sealed, key) = prepare(entry, &m.state).ok()?;
        let (a, b, world) = (m.a, m.b, m.world.clone());
        let server = move |key| Fake { world: world.clone(), key, a, b };
        let mut refetch = false;
        let step = match (&sealed.op, entry.moving) {
            (OpKind::Arrive(_), Some(moving)) => {
                now(arrive_step(Build::V350, &snap, &m.state, entry, id, &sealed, key, moving, server, &mut refetch, &mut m.refused_now, &mut m.waited, Signal::new(None))).expect("storage takes it")
            }
            _ => {
                let history = History { actor: None, summary: worded };
                let recheck = || in_one_step(|store| before_attempt(store, Build::V350, entry)).unwrap_or(Recheck::Moot);
                now(send(&mut server(key), &KeySealer(&key), Build::V350, entry, &sealed, &history, recheck))
            }
        };
        in_one_step(|store| settle(store, Build::V350, entry, &step, Uuid::new_v4())).unwrap();
        Some(id)
    }

    fn in_a_scope<T>(name: &str, test: impl FnOnce() -> T) -> T {
        let mut dom = VirtualDom::new(|| {
            crate::i18n::use_test_i18n();
            rsx! {}
        });
        dom.rebuild_in_place();
        crate::common::test_fixtures::with_data_dir(name, |_| dom.in_scope(ScopeId::APP, test))
    }

    /// F3: a whole move through the drain's own wiring: the look on R under A's key, the commit,
    /// C sent under B's key and landed, then R sent under A's key; both end.
    #[test]
    fn a_whole_move_drains_end_to_end_under_each_project_s_key() {
        in_a_scope("w3_drain_whole", || {
            let mut m = moved();
            assert_eq!(drained(&mut m), Some(C));
            assert!(in_one_step(|store| store.get(&arrived_key(C)).is_some()).unwrap(), "committed before the request");
            assert_eq!(drained(&mut m), Some(R));
            assert_eq!(drained(&mut m), None);
            let world = m.world.borrow();
            assert_eq!(world.calls, vec![("read", m.a), ("create", m.b), ("read", m.a), ("delete", m.a)]);
            assert_eq!((world.created.len(), world.original.is_none()), (1, true), "in B only");
            assert!(in_one_step(|store| Snapshot::read_as(Build::V350, store).queue().is_empty()).unwrap());
        });
    }

    /// F3: a refused look on R lists R, not C, and C is not tried again in that replay.
    #[test]
    fn a_refused_look_lists_the_remove_not_the_copy() {
        in_a_scope("w3_drain_refused", || {
            let mut m = moved();
            m.world.borrow_mut().refuse_read = true;
            assert_eq!(drained(&mut m), Some(C));
            assert_eq!(drained(&mut m), None, "C skipped: R explains it");
            let refused = REFUSED.peek().clone();
            assert!(refused.contains_key(&R) && !refused.contains_key(&C));
            let queue = in_one_step(|store| Snapshot::read_as(Build::V350, store).queue()).unwrap();
            let listed: Vec<Option<Uuid>> = unsent(&queue, &m.state, &refused).into_iter().map(|(e, _)| e.id).collect();
            assert_eq!(listed, vec![Some(R)]);
            let world = m.world.borrow();
            assert!(world.created.is_empty() && world.calls == vec![("read", m.a)]);
        });
    }

    /// F3: a look in B that cannot tell (a row served without `rev`) asks B's list once in a replay.
    #[test]
    fn a_look_in_b_that_cannot_tell_asks_once_per_replay() {
        in_a_scope("w3_drain_unknown", || {
            let mut m = moved();
            assert!(in_one_step(|store| store.set(&arrived_key(C), &json!({ "seq": 3, "project": B }).to_string())).unwrap());
            {
                let mut world = m.world.borrow_mut();
                world.original = None;
                world.listed = Some(Listed::Rows(vec![shared::Expense { chain: None, id: 7, author_id: None, project_id: B, created_at: shared::time::DateTime::from_unix_millis(0).unwrap(), payload: taxi(&m.b, SERVED), eid: None, rev: None }]));
            }
            for _ in 0..5 {
                if drained(&mut m).is_none() {
                    break;
                }
            }
            assert_eq!(m.world.borrow().lists, 1);
            assert!(m.waited, "a later replay is asked for");
            assert!(m.world.borrow().created.is_empty());
        });
    }

    fn copy_row(m: &Move, rev: i64) -> shared::Expense {
        shared::Expense { chain: None, id: 100, author_id: None, project_id: B, created_at: shared::time::DateTime::from_unix_millis(0).unwrap(), payload: taxi(&m.b, C), eid: Some(C), rev: Some(rev) }
    }

    fn entries(store: &mut dyn Store) -> Vec<Entry> {
        Snapshot::read_as(Build::V350, store).entries()
    }

    /// The move committed through `commit` (U1); then, when `landed`, the copy stored in B as row 100
    /// and C landed as it; else C's request stored in B with its answer lost.
    fn committed_move(landed: bool) -> Move {
        let m = moved();
        in_one_step(|store| {
            let now = entries(store);
            let (c, r) = (now.iter().find(|e| e.id == Some(C)).unwrap(), now.iter().find(|e| e.id == Some(R)).unwrap());
            assert_eq!(crate::common::queue_store::commit(store, Build::V350, c, r), Committed::Done);
            if landed {
                let snap = Snapshot::read_as(Build::V350, store);
                assert!(land(store, &snap, c, Some(100)));
            }
        })
        .unwrap();
        m.world.borrow_mut().created.push(copy_row(&m, 1));
        m
    }

    /// A copy left behind: the move committed, the copy in B, C landed, then R discarded by a 3.4.1
    /// tab (U2's base case).
    fn left_behind_move() -> Move {
        let m = committed_move(true);
        assert!(in_one_step(|store| crate::common::queue_store::discard_live(store, Build::V341, R)).unwrap());
        m
    }

    /// C ended by its `x` at `at` (a discard) instead of landing; R then leaves by Q3.
    fn left_by_x_move(at: i64) -> Move {
        let m = committed_move(false);
        in_one_step(|store| {
            assert!(store.set(&format!("counted_q.x.{C}.0"), &json!({ "seq": at }).to_string()));
            let snap = Snapshot::read_as(Build::V350, store);
            tidy(store, &snap);
        })
        .unwrap();
        m
    }

    fn undo_once(m: &mut Move) {
        let left = in_one_step(|store| Snapshot::read_as(Build::V350, store).left_behind()).unwrap();
        assert_eq!(left.len(), 1, "{left:?}");
        let (a, b, world) = (m.a, m.b, m.world.clone());
        now(undo_step(Build::V350, &left[0], &m.state, move |key| Fake { world: world.clone(), key, a, b }, m.now_ms)).expect("storage takes it");
    }

    fn committed_now() -> bool {
        in_one_step(|store| store.get(&arrived_key(C)).is_some()).unwrap()
    }

    fn copy_removals() -> Vec<Entry> {
        in_one_step(|store| entries(store)).unwrap().into_iter().filter(|e| e.project == Some(B) && matches!(e.op.as_ref().map(|q| &q.op), Some(OpKind::Remove(_)))).collect()
    }

    fn drained_all(m: &mut Move) {
        for _ in 0..12 {
            if drained(m).is_none() {
                return;
            }
        }
        panic!("the drain never ends");
    }

    /// U3, the read of the original: served goes on (the tests below); gone removes the key and
    /// nothing else (case (a)'s end); refused for good removes the key too, as no access (U4);
    /// anything else writes nothing.
    #[test]
    fn u3_the_read_of_the_original_decides_first() {
        in_a_scope("w3_undo_read", || {
            let mut m = left_behind_move();
            m.world.borrow_mut().original = None;
            undo_once(&mut m);
            assert!(!committed_now() && copy_removals().is_empty() && m.world.borrow().created.len() == 1);
            assert_eq!(m.world.borrow().lists, 0, "B is not listed");
        });
        for (name, refuse, later) in [("refused", true, false), ("later", false, true)] {
            in_a_scope(&format!("w3_undo_read_{name}"), || {
                let mut m = left_behind_move();
                m.world.borrow_mut().refuse_read = refuse;
                m.world.borrow_mut().read_later = later;
                undo_once(&mut m);
                assert_eq!(committed_now(), later, "{name}");
                assert!(copy_removals().is_empty() && m.world.borrow().created.len() == 1, "{name}: the copy stays");
            });
        }
    }

    /// U3, the list of B, every row of its table.
    #[test]
    fn u3_the_list_of_the_copy_s_project_decides_next() {
        in_a_scope("w3_undo_found", || {
            let mut m = left_behind_move();
            undo_once(&mut m);
            assert!(!committed_now(), "the key goes with R'");
            let removals = copy_removals();
            assert_eq!(removals.len(), 1);
            let OpKind::Remove(r) = &removals[0].op.as_ref().unwrap().op else { panic!() };
            assert_eq!((r.project_id, r.row, r.eid, r.base_rev, r.base.as_ref()), (B, Some(100), Some(C), Some(1), Some(&taxi_pair(&m))));
            let sealed = removals[0].raw()["sealed_label"].clone();
            let name: String = decrypt_json(&m.b, &serde_json::from_value(sealed).unwrap()).unwrap();
            assert_eq!(name, "Taxi", "the copy's name as listed, under B's key");
        });
        in_a_scope("w3_undo_rev2", || {
            let mut m = left_behind_move();
            m.world.borrow_mut().created[0].rev = Some(2);
            undo_once(&mut m);
            assert!(!committed_now() && copy_removals().is_empty(), "changed in B: theirs now");
        });
        in_a_scope("w3_undo_gone_after_landing", || {
            let mut m = left_behind_move();
            m.world.borrow_mut().created.clear();
            undo_once(&mut m);
            assert!(!committed_now() && copy_removals().is_empty());
        });
        let refused = |status: u16| Listed::Refused { status, code: "x".into() };
        let later = [("unknown", None), ("5xx", Some(refused(503))), ("426", Some(refused(426))), ("429", Some(refused(429))), ("rotating", Some(Listed::Rotating)), ("unreachable", Some(Listed::Unreachable))];
        for (name, listed) in later {
            in_a_scope(&format!("w3_undo_{name}"), || {
                let mut m = left_behind_move();
                let row = shared::Expense { eid: None, rev: None, ..copy_row(&m, 1) };
                m.world.borrow_mut().listed = Some(listed.clone().unwrap_or(Listed::Rows(vec![row])));
                undo_once(&mut m);
                assert!(committed_now() && copy_removals().is_empty(), "{name}: later");
            });
        }
        in_a_scope("w3_undo_list_refused", || {
            let mut m = left_behind_move();
            m.world.borrow_mut().listed = Some(refused(403));
            undo_once(&mut m);
            assert!(!committed_now() && copy_removals().is_empty(), "refused for good: no access, the key goes");
        });
    }

    fn taxi_pair(m: &Move) -> EncryptedPair {
        m.world.borrow().created[0].payload.clone()
    }

    /// U3: not found after C's `x` is believed only once that `x` is as old as a request can take
    /// to land (`SETTLED_AFTER_MS`, the two minutes of a project creation).
    #[test]
    fn u3_not_found_after_an_x_waits_for_the_bound() {
        use crate::common::project_create::SETTLED_AFTER_MS;
        in_a_scope("w3_undo_bound", || {
            let at = shared::time::DateTime::now_utc().unix_millis();
            let mut m = left_by_x_move(at);
            m.world.borrow_mut().created.clear();
            m.now_ms = at + SETTLED_AFTER_MS - 1;
            undo_once(&mut m);
            assert!(committed_now(), "inside the bound: a request in flight may still land");
            m.now_ms = at + SETTLED_AFTER_MS;
            undo_once(&mut m);
            assert!(!committed_now() && copy_removals().is_empty());
        });
    }

    /// One replay through `drain` itself, with the key-checking fake as its server.
    fn drain_replay(m: &mut Move) -> &'static str {
        let (a, b, world) = (m.a, m.b, m.world.clone());
        let server = move |key| Fake { world: world.clone(), key, a, b };
        m.refused_now.clear();
        m.undone_now.clear();
        let (mut refetch, mut waited) = (false, false);
        let end = now(drain(Build::V350, Signal::new(Vec::new()), Signal::new(None), Callback::new(|_: Landed| {}), &DrainLock, &mut refetch, &mut m.refused_now, &mut m.undone_now, &mut waited, &server));
        match end {
            Session::Done(Some(_)) => "done, entries left",
            Session::Done(None) => "done, queue empty",
            Session::Failed(_) => "failed",
            Session::RateLimited(_) => "rate limited",
            Session::Yielded => "yielded",
        }
    }

    /// SPEC 15.9.5 Q4 (backlog 0.562, 0.566 (a')): a write refused 409 `FORMAT_NEWER` is held,
    /// kept, listed as any refusal for good while the device's own read shows no newer format, and
    /// sent again at each replay until it lands; the device never drops it.
    #[test]
    fn a_write_refused_format_newer_is_held_listed_and_sent_again() {
        in_a_scope("w3_format_newer", || {
            let (a, b) = (generate_key(), generate_key());
            let state = LocalStorageState { projects: vec![LocalStorageProject { project_id: B, encryption_key: Some(key_to_fragment(&b)), ..Default::default() }], ..Default::default() };
            assert!(crate::common::local_storage::write_to_ls(&state));
            assert!(!crate::common::local_storage::reads_newer_format(&state, B), "this device keeps no manifest pin or floor here");
            let creation = json!({ "id": C, "label": "", "op": { "type": "write", "project_id": B, "slot": "expense", "eid": C, "row": null, "base_rev": null, "base": null, "intent": taxi(&b, C) } });
            assert!(in_one_step(|store| write_change_as(Build::V350, store, &[creation])).unwrap());
            let world = World { refuse_creations: Some((409, shared::errors::FORMAT_NEWER.into())), ..Default::default() };
            let world = Rc::new(std::cell::RefCell::new(world));
            let mut m = Move { a, b, state, world, refused_now: HashSet::new(), undone_now: HashSet::new(), waited: false, now_ms: 0 };
            let creates = |m: &Move| m.world.borrow().calls.iter().filter(|(call, _)| *call == "create").count();
            for replay in 1..=2 {
                assert_eq!(drain_replay(&mut m), "done, entries left", "replay {replay}");
                assert_eq!(creates(&m), replay, "sent again at each replay");
                assert!(m.refused_now.contains(&C));
                assert_eq!(REFUSED.peek().get(&C), Some(&crate::tid!("error-generic")), "never \"update the app\" on the server's answer alone");
                let queue = in_one_step(|store| Snapshot::read_as(Build::V350, store).queue()).unwrap();
                assert_eq!(queue.iter().map(|e| e.id).collect::<Vec<_>>(), vec![Some(C)], "held, never dropped");
            }
            m.world.borrow_mut().refuse_creations = None;
            assert_eq!(drain_replay(&mut m), "done, queue empty");
            assert_eq!(m.world.borrow().created.len(), 1);
            assert!(!REFUSED.peek().contains_key(&C));
        });
    }

    fn ends_undone(m: &mut Move) {
        assert_eq!(drain_replay(m), "done, queue empty", "one replay of the drain itself");
        let world = m.world.borrow();
        assert!(world.created.is_empty(), "the copy is removed from B");
        assert!(world.original.is_some(), "the original stays in A");
        assert!(!committed_now());
        assert!(in_one_step(|store| Snapshot::read_as(Build::V350, store).queue()).unwrap().is_empty());
    }

    /// Timeline 1: a 3.4.x discard writes C's `x` while its request is in flight, a drain then ends R
    /// by Q3, and the landing writes C's `l`.
    #[test]
    fn timeline_1_a_discard_during_the_request_is_undone() {
        in_a_scope("w3_undo_t1", || {
            let at = shared::time::DateTime::now_utc().unix_millis();
            let mut m = left_by_x_move(at);
            assert!(in_one_step(|store| store.set(&format!("counted_q.l.{C}.0"), &json!({ "seq": at + 1, "row": 100 }).to_string())).unwrap());
            ends_undone(&mut m);
        });
    }

    /// Timeline 2: C landed, R parked on a changed original, and a 3.4.1 tab discards R.
    #[test]
    fn timeline_2_a_3_4_1_discard_of_the_parked_remove_is_undone() {
        in_a_scope("w3_undo_t2", || {
            let mut m = moved();
            assert_eq!(drained(&mut m), Some(C));
            m.world.borrow_mut().original = Some(taxi_named(&m.a, "Cab"));
            assert_eq!(drained(&mut m), Some(R));
            let parked = in_one_step(|store| entries(store)).unwrap().into_iter().find(|e| e.id == Some(R)).unwrap();
            assert_eq!(parked.status, Status::Parked);
            assert!(in_one_step(|store| crate::common::queue_store::discard_live(store, Build::V341, R)).unwrap());
            ends_undone(&mut m);
        });
    }

    fn taxi_named(key: &[u8; 32], name: &str) -> EncryptedPair {
        let payload = json!({
            "name": name, "amount": 30.0, "expenseType": "expense", "date": "2026-11-23",
            "shares": [{"userId": 1, "amount": 30.0, "isDebt": false}, {"userId": 2, "amount": 30.0, "isDebt": true}],
            "eid": SERVED, "slot": "expense"
        });
        crate::crypto::encrypt_padded_json(key, &payload).unwrap()
    }

    /// Timeline 3: v4's M5: R discarded by a 3.4.1 tab while C was committed and its answer lost; the
    /// look in B lands C, and the undo follows.
    #[test]
    fn timeline_3_m5_landing_after_the_remove_ended_is_undone() {
        in_a_scope("w3_undo_t3", || {
            let mut m = committed_move(false);
            assert!(in_one_step(|store| crate::common::queue_store::discard_live(store, Build::V341, R)).unwrap());
            ends_undone(&mut m);
        });
    }

    /// Timeline 4: "Cancel the move" written in a view that had not yet seen another tab's commit and
    /// landing; their keys arrive after it.
    #[test]
    fn timeline_4_a_cancel_beside_a_landing_is_undone() {
        in_a_scope("w3_undo_t4", || {
            let mut m = moved();
            in_one_step(|store| {
                assert_eq!(crate::common::queue_store::discard_move(store, Build::V350, R), crate::common::queue_store::MoveDiscard::CopyLeft);
                let snap = Snapshot::read_as(Build::V350, store);
                tidy(store, &snap);
                let commit = json!({ "seq": store.now_ms() + 5, "project": B, "of": R, "from": A, "row": 41 });
                assert!(store.set(&arrived_key(C), &commit.to_string()));
                assert!(store.set(&format!("counted_q.l.{C}.0"), &json!({ "seq": store.now_ms() + 6, "row": 100 }).to_string()));
            })
            .unwrap();
            m.world.borrow_mut().created.push(copy_row(&m, 1));
            ends_undone(&mut m);
        });
    }

    /// Case (a): R's delete landed with its answer lost, then R was discarded. The original is gone,
    /// so the copy, the expense's one instance, stays; the key goes.
    #[test]
    fn case_a_the_original_deleted_by_this_move_keeps_the_copy() {
        in_a_scope("w3_undo_case_a", || {
            let mut m = left_behind_move();
            m.world.borrow_mut().original = None;
            drained_all(&mut m);
            assert_eq!(m.world.borrow().created.len(), 1);
            assert!(!committed_now() && copy_removals().is_empty());
        });
    }

    /// Two replays: the undo is written once, and an R' its user discards is not queued again.
    #[test]
    fn the_undo_is_written_once_and_a_discarded_copy_remove_stays_discarded() {
        in_a_scope("w3_undo_twice", || {
            let mut m = left_behind_move();
            undo_once(&mut m);
            let removal = copy_removals().remove(0).id.unwrap();
            m.undone_now.clear();
            assert!(in_one_step(|store| Snapshot::read_as(Build::V350, store).left_behind()).unwrap().is_empty());
            assert!(in_one_step(|store| crate::common::queue_store::discard_live(store, Build::V350, removal)).unwrap());
            m.undone_now.clear();
            drained_all(&mut m);
            assert!(copy_removals().is_empty());
            assert_eq!(m.world.borrow().created.len(), 1, "the user kept the copy");
        });
    }

    /// U4: sheet 14's cancel removes the key with R'; cut after R's `x`, the next replay queues R'.
    #[test]
    fn sheet_14_s_cancel_removes_the_key_and_a_cut_one_is_finished_by_the_undo() {
        use crate::common::queue_choice::{cancel_after_copy, copy_removal, Discarded};
        use crate::common::write_fresh::Seen;
        for cut in [false, true] {
            in_a_scope(&format!("w3_undo_sheet14_{cut}"), || {
                let mut m = committed_move(true);
                let parked = in_one_step(|store| {
                    let r = entries(store).into_iter().find(|e| e.id == Some(R)).unwrap();
                    let own = r.op.as_ref().unwrap().op.clone();
                    assert_eq!(crate::common::queue_send::park(store, Build::V350, &r, &own, Uuid::new_v4()), Settled::Parked);
                    entries(store).into_iter().find(|e| e.id == Some(R)).unwrap()
                })
                .unwrap();
                let copy = copy_row(&m, 1);
                let seen = Seen { pair: copy.payload.clone(), payload: Default::default(), rev: copy.rev, eid: copy.eid };
                let mut raw = serde_json::to_value(QueuedOp { id: Uuid::new_v4(), label: String::new(), sealed_label: None, op: copy_removal(B, 100, &seen), after: None, queued_at: None }).unwrap();
                if cut {
                    raw["after"] = json!(Uuid::new_v4());
                }
                let discarded = in_one_step(|store| cancel_after_copy(store, Build::V350, &parked, &raw)).unwrap();
                assert_eq!(discarded, if cut { Discarded::Moved } else { Discarded::Done });
                assert_eq!(committed_now(), cut, "the key goes only with R'");
                drained_all(&mut m);
                assert!(m.world.borrow().created.is_empty() && m.world.borrow().original.is_some(), "cut {cut}: the copy removed, the original kept");
            });
        }
    }

    /// U5: the 3.5.0 discard of a listed committed C (its list path, `discard_live`) ends in the
    /// undo when the copy reached B.
    #[test]
    fn u5_a_discard_of_a_listed_committed_copy_ends_in_the_undo() {
        use crate::common::project_create::SETTLED_AFTER_MS;
        in_a_scope("w3_undo_u5", || {
            let mut m = committed_move(false);
            assert!(in_one_step(|store| crate::common::queue_store::discard_live(store, Build::V350, C)).unwrap());
            m.now_ms += SETTLED_AFTER_MS;
            ends_undone(&mut m);
        });
    }

    fn left_behind_now() -> Vec<crate::common::queue_store::LeftBehind> {
        in_one_step(|store| Snapshot::read_as(Build::V350, store).left_behind()).unwrap()
    }

    /// U1 of the review: the user's queued edit of the copy stops the undo, nothing is written and
    /// the key stays; once that edit has landed the copy is at rev 2, the change of a member of B,
    /// so the key goes and the copy stays (X3).
    #[test]
    fn a_queued_edit_of_the_copy_stops_the_undo_then_the_copy_is_theirs() {
        in_a_scope("w3_undo_edit_of_copy", || {
            let mut m = left_behind_move();
            let edit = json!({ "id": W_COPY, "label": "", "op": { "type": "write", "project_id": B, "slot": "expense", "eid": C, "row": 100, "base_rev": 1, "base": taxi_pair(&m), "intent": taxi(&m.b, C) } });
            assert!(in_one_step(|store| write_entries(store, &[edit])).unwrap());
            assert!(left_behind_now().is_empty());
            assert_eq!(m.world.borrow().lists, 0);
            assert!(committed_now() && copy_removals().iter().all(|e| e.id == Some(W_COPY)));
            in_one_step(|store| {
                let snap = Snapshot::read_as(Build::V350, store);
                let edit = snap.queue().into_iter().find(|e| e.id == Some(W_COPY)).unwrap();
                assert!(land(store, &snap, &edit, None));
            })
            .unwrap();
            m.world.borrow_mut().created[0].rev = Some(2);
            undo_once(&mut m);
            assert!(!committed_now() && copy_removals().is_empty() && m.world.borrow().created.len() == 1);
        });
    }

    const W_COPY: Uuid = Uuid::from_u128(0x9a2b0000_0000_4000_8000_0000000000f7);

    /// U4: an x with no seq counts as past the bound; not found then removes the key at once.
    #[test]
    fn an_x_with_no_seq_is_past_the_bound() {
        in_a_scope("w3_undo_no_seq", || {
            let mut m = committed_move(false);
            in_one_step(|store| {
                assert!(store.set(&format!("counted_q.x.{C}.0"), "{}"));
                let snap = Snapshot::read_as(Build::V350, store);
                tidy(store, &snap);
            })
            .unwrap();
            m.world.borrow_mut().created.clear();
            undo_once(&mut m);
            assert!(!committed_now() && copy_removals().is_empty());
        });
    }

    /// U4: an x stamped ahead of the clock ages from when this process first saw it so, as a project
    /// creation's send time ahead of the clock is reset to the time of the read.
    #[test]
    fn an_x_ahead_of_the_clock_ages_from_when_it_is_first_seen() {
        use crate::common::project_create::SETTLED_AFTER_MS;
        in_a_scope("w3_undo_ahead", || {
            X_SEEN_AHEAD.with_borrow_mut(|seen| seen.clear());
            let now_ms = shared::time::DateTime::now_utc().unix_millis();
            let mut m = left_by_x_move(now_ms + 10 * 3_600_000);
            m.world.borrow_mut().created.clear();
            m.now_ms = now_ms;
            undo_once(&mut m);
            assert!(committed_now(), "first seen now: inside the bound");
            m.now_ms = now_ms + SETTLED_AFTER_MS - 1;
            undo_once(&mut m);
            assert!(committed_now());
            m.now_ms = now_ms + SETTLED_AFTER_MS;
            undo_once(&mut m);
            assert!(!committed_now(), "aged from when it was first seen, not from its seq");
        });
    }

    /// The bound's order: a copy that lands inside the bound and is found at a later replay is
    /// undone, as B is listed before the age is judged.
    #[test]
    fn a_copy_landing_inside_the_bound_is_found_and_undone_later() {
        use crate::common::project_create::SETTLED_AFTER_MS;
        in_a_scope("w3_undo_late_landing", || {
            let at = shared::time::DateTime::now_utc().unix_millis();
            let mut m = left_by_x_move(at);
            let copy = m.world.borrow_mut().created.remove(0);
            m.now_ms = at + 1_000;
            undo_once(&mut m);
            assert!(committed_now() && copy_removals().is_empty());
            m.world.borrow_mut().created.push(copy);
            m.now_ms = at + SETTLED_AFTER_MS + 1;
            undo_once(&mut m);
            assert!(!committed_now());
            assert_eq!(copy_removals().len(), 1, "found past the bound: undone, not dropped");
        });
    }

    /// A cut between R' and the removal of the key: while R' is live nothing more is written; once
    /// it landed the copy is not found and the key goes; only an R' its user discarded (after a
    /// refusal) lets a second R' be queued, the copy still at rev 1.
    #[test]
    fn a_cut_between_r_prime_and_the_key_queues_a_second_one_only_after_a_discard() {
        use crate::common::queue_store::{discard_live, write_change_as};
        let r_prime = |m: &Move| {
            let copy = copy_row(m, 1);
            let seen = crate::common::write_fresh::Seen { pair: copy.payload.clone(), payload: Default::default(), rev: copy.rev, eid: copy.eid };
            let op = crate::common::queue_choice::copy_removal(B, 100, &seen);
            serde_json::to_value(QueuedOp { id: R_PRIME, label: String::new(), sealed_label: None, op, after: None, queued_at: None }).unwrap()
        };
        for end in ["live", "landed", "discarded"] {
            in_a_scope(&format!("w3_undo_cut_{end}"), || {
                let mut m = left_behind_move();
                let raw = r_prime(&m);
                assert!(in_one_step(|store| write_change_as(Build::V350, store, &[raw])).unwrap());
                assert!(committed_now(), "cut: the key was not removed");
                match end {
                    "live" => assert!(left_behind_now().is_empty()),
                    "landed" => {
                        in_one_step(|store| {
                            let snap = Snapshot::read_as(Build::V350, store);
                            let r = snap.queue().into_iter().find(|e| e.id == Some(R_PRIME)).unwrap();
                            assert!(land(store, &snap, &r, None));
                        })
                        .unwrap();
                        m.world.borrow_mut().created.clear();
                        undo_once(&mut m);
                        assert!(!committed_now() && copy_removals().is_empty());
                    }
                    _ => {
                        assert!(in_one_step(|store| discard_live(store, Build::V350, R_PRIME)).unwrap());
                        undo_once(&mut m);
                        assert!(!committed_now());
                        assert_eq!(copy_removals().len(), 1, "a second R', the copy still at rev 1");
                    }
                }
            });
        }
    }

    const R_PRIME: Uuid = Uuid::from_u128(0x9a2b0000_0000_4000_8000_0000000000d9);

    /// UNDO_TRIED: a copy left on "keep" starts one replay of its own, then no more in this process.
    #[test]
    fn a_copy_kept_for_later_starts_one_replay_of_its_own() {
        in_a_scope("w3_undo_tried", || {
            UNDO_TRIED.with_borrow_mut(|tried| tried.clear());
            let at = shared::time::DateTime::now_utc().unix_millis();
            let mut m = left_by_x_move(at);
            m.world.borrow_mut().created.clear();
            assert!(undo_waiting_as(Build::V350) && !undo_waiting_as(Build::V341));
            assert_eq!(drain_replay(&mut m), "done, queue empty");
            assert!(committed_now(), "inside the bound: kept");
            assert!(!undo_waiting_as(Build::V350), "no replay of its own again");
            assert_eq!(m.world.borrow().lists, 1);
        });
    }

    /// The drain itself, in one replay: a remove that leaves by Q3 in the step that reads (U5's
    /// path) is seen left behind in that very step, through the read after tidy.
    #[test]
    fn the_drain_sees_a_remove_ended_by_its_own_tidy_in_the_same_replay() {
        in_a_scope("w3_undo_same_replay", || {
            let mut m = committed_move(false);
            assert!(in_one_step(|store| crate::common::queue_store::discard_live(store, Build::V350, C)).unwrap());
            m.world.borrow_mut().calls.clear();
            assert_eq!(drain_replay(&mut m), "done, queue empty");
            let world = m.world.borrow();
            assert!(world.calls.contains(&("list", m.b)), "looked at in this replay");
            assert!(!committed_now());
        });
    }

    /// S1 through `drain` itself: R parked, its sheet open, a stale discard of R at the generation
    /// a lagging tab shows, then "Move anyway" from the sheet's read. R is overtaken and waits on
    /// its uncommitted C, which M2 skips; the replay parks R again on a read holding that key, lists
    /// it, and sends nothing.
    #[test]
    fn the_drain_parks_an_overtaken_move_again() {
        use crate::common::queue_choice::{opened_on, write_choice, Written};
        use crate::common::queue_send::Settled;
        in_a_scope("w3_drain_overtaken", || {
            let mut m = moved();
            let stale = format!("x.{R}.0");
            let shown = || in_one_step(|store| entries(store)).unwrap().into_iter().find(|e| e.id == Some(R)).unwrap();
            let waiting = shown();
            assert_eq!(in_one_step(|store| park_move(store, Build::V350, &waiting, Uuid::new_v4())), Some(Settled::Parked));
            let parked = shown();
            let read = in_one_step(|store| opened_on(store, Build::V350, &parked)).unwrap();
            assert!(in_one_step(|store| store.set(&format!("{}{stale}", crate::common::queue_store::PREFIX), r#"{"seq":1}"#)).unwrap());
            let anyway = parked.op.as_ref().unwrap().op.clone();
            assert_eq!(in_one_step(|store| write_choice(store, Build::V350, &parked, &anyway, read.as_ref(), Uuid::new_v4())), Some(Written::Done));
            let overtaken = shown();
            assert_eq!((overtaken.gen, overtaken.status, overtaken.overtaken), (2, Status::Waits, true));

            assert_eq!(drain_replay(&mut m), "done, entries left");
            let again = shown();
            assert_eq!((again.gen, again.parked()), (3, true), "parked again by the drain");
            assert!(again.ends().is_some_and(|ends| ends.contains(&stale)), "on a read that holds {stale}");
            assert!(!committed_now(), "the copy is not committed");
            assert!(m.world.borrow().calls.is_empty(), "nothing is sent");
        });
    }
}
