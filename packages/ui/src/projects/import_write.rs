//! The write half shared by the Tricount and the JSON imports: participants paired back to their
//! rows, every expense sealed before the first one is sent, batches bounded by count and size.

use api::account_projects::account_projects_controller::upsert_account_project;
use api::expenses::expenses_controller::batch_add_expenses;
use api::payments::payments_controller::sync_project_data;
use dioxus::fullstack::Json;
use dioxus::prelude::*;
use shared::{
    CreatableExpense, CreatableProject, EditableProject, ExpensePayload, ProjectPayload,
    UpsertAccountProject, NO_CACHED_VERSION,
};
use uuid::Uuid;

use crate::common::creator_proof::new_creator_proof;
use crate::common::{
    add_project_fresh, error_message, is_rate_limited, sleep, update_ls, update_project_fresh_under, within, ImportResume,
    LocalStorageState, RATE_LIMIT_RETRY_MS,
};
use crate::expenses::helpers::my_spending::cache_sync;
use crate::crypto::{claim_token, claim_verifier, decrypt_json, encrypt_padded_json, generate_key};
use crate::entity_ids::{add_participants, landed_participants, new_expense, new_participant_with};
use crate::expenses::helpers::expense_modal_helpers::with_shares;
use crate::projects::import_json::ImportPlan;

/// The D8 marker: set in the project payload at creation, cleared once the last entry is stored.
/// Its 7 days count from the project's server `created_at`, rounded up to the day: 7 to 8 days.
pub const IMPORTING: &str = "importing";

#[derive(Debug, Clone, PartialEq)]
pub enum ImportFailure {
    /// Nothing exists on the server.
    NotCreated(String),
    /// The project exists, still marked as importing.
    Unfinished { project_id: Uuid, message: String },
}

const MAX_BATCH_ROWS: usize = 500;
/// An upload has 75 s in all (docs/dioxus-overrides.md §21): this one lands from 28 kbit/s. Far under
/// nginx's `client_max_body_size 1m`.
const BATCH_BODY_BUDGET: usize = 256 * 1024;
const WIDEST_ID: i32 = i32::MAX;
const PARTICIPANT_IDS: u8 = 0;
const ENTRY_IDS: u8 = 1;

/// The SHA-256 of an import's source, hex: what a resume checks it is reading the same one.
pub fn source_digest(bytes: &[u8]) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// Random to anyone without `seed`, the same on every try.
fn derived_id(seed: &[u8; 32], kind: u8, index: usize) -> Uuid {
    use sha2::Digest;
    let mut hasher = sha2::Sha256::new();
    hasher.update(seed);
    hasher.update([kind]);
    hasher.update((index as u64).to_le_bytes());
    let digest = hasher.finalize();
    let mut bytes = [0u8; 16];
    bytes.copy_from_slice(&digest[..16]);
    uuid::Builder::from_random_bytes(bytes).into_uuid()
}

/// The record of an import about to start: a fresh seed, the source's digest and kind.
pub fn new_resume(digest: String, clipboard: bool) -> ImportResume {
    use base64::Engine;
    ImportResume { seed: base64::engine::general_purpose::STANDARD.encode(generate_key()), digest, clipboard, tricount: None }
}

fn seed_of(record: &ImportResume) -> Option<[u8; 32]> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.decode(&record.seed).ok()?.try_into().ok()
}

pub fn expense_batches(rows: Vec<CreatableExpense>) -> Vec<Vec<CreatableExpense>> {
    let mut batches = Vec::new();
    let mut batch: Vec<CreatableExpense> = Vec::new();
    let mut bytes = 0;
    for row in rows {
        let size = row.payload.ct.len() + row.payload.iv.len() + 256;
        if !batch.is_empty() && (bytes + size > BATCH_BODY_BUDGET || batch.len() == MAX_BATCH_ROWS) {
            batches.push(std::mem::take(&mut batch));
            bytes = 0;
        }
        bytes += size;
        batch.push(row);
    }
    if !batch.is_empty() {
        batches.push(batch);
    }
    batches
}

/// Sends the batches in order, each with its project key, retrying a refused-for-rate batch once.
/// `sent` hears the number of rows stored so far.
pub async fn send_expense_batches(
    key: &[u8; 32],
    batches: Vec<Vec<CreatableExpense>>,
    mut sent: impl FnMut(usize),
) -> Result<(), ServerFnError> {
    let mut done = 0;
    for batch in batches {
        let rows = batch.len();
        crate::common::project_token::scope_key(Some(key));
        if let Err(e) = batch_add_expenses(Json(batch.clone())).await {
            if !is_rate_limited(&e) {
                return Err(e);
            }
            sleep(RATE_LIMIT_RETRY_MS).await;
            crate::common::project_token::scope_key(Some(key));
            batch_add_expenses(Json(batch)).await?;
        }
        done += rows;
        sent(done);
    }
    Ok(())
}

fn payload_of(entry: &crate::projects::import_json::PlannedEntry, ids: &[i32]) -> Option<ExpensePayload> {
    let cents = |c: i64| c as f64 / 100.0;
    let side = |list: &[(usize, i64)]| list.iter().map(|(who, c)| Some((*ids.get(*who)?, cents(*c)))).collect::<Option<Vec<_>>>();
    let payload = ExpensePayload {
        name: entry.name.clone(),
        amount: cents(entry.total_cents),
        expense_type: entry.kind.as_str().to_string(),
        date: entry.date.clone(),
        description: entry.description.clone(),
        category: entry.category.map(str::to_string),
        source_currency: entry.conversion.as_ref().map(|c| c.source_currency.clone()),
        source_amount: entry.conversion.as_ref().map(|c| c.source_amount),
        rate: entry.conversion.as_ref().map(|c| c.rate),
        recurring_id: None,
        estimate: entry.estimate,
        author_id: None,
        shares: None,
        extra: Default::default(),
    };
    Some(with_shares(payload, None, &side(&entry.payers)?, &side(&entry.debtors)?))
}

/// Every entry of the plan sealed for the project, `ids` being the server ids of the participants
/// in plan order, each under the id `seed` gives it. All or nothing: one row that does not seal
/// refuses the lot.
pub fn sealed_expenses(key: &[u8; 32], project_id: Uuid, plan: &ImportPlan, ids: &[i32], seed: &[u8; 32]) -> Result<Vec<CreatableExpense>, String> {
    plan.entries
        .iter()
        .enumerate()
        .map(|(i, entry)| {
            let payload = payload_of(entry, ids).ok_or_else(|| crate::tid!("error-generic"))?;
            new_expense(key, project_id, derived_id(seed, ENTRY_IDS, i), payload, None)
        })
        .collect()
}

/// Whether every entry, sealed with the widest ids, stays under the server's payload cap: checked
/// before the project exists, so a refusal leaves nothing behind.
pub fn payloads_fit(plan: &ImportPlan) -> bool {
    let key = crate::crypto::generate_key();
    let ids = vec![WIDEST_ID; plan.participants.len()];
    match sealed_expenses(&key, Uuid::nil(), plan, &ids, &key) {
        Ok(rows) => rows.iter().all(|r| r.payload.ct.len() / 4 * 3 <= shared::MAX_PAYLOAD_LENGTH),
        Err(_) => false,
    }
}

pub fn importing_payload(plan: &ImportPlan) -> ProjectPayload {
    let mut payload = ProjectPayload::new_project(plan.name.clone(), plan.currency.clone(), plan.description.clone());
    payload.extra.insert(IMPORTING.to_string(), serde_json::Value::Bool(true));
    payload
}

pub fn is_importing(payload: &ProjectPayload) -> bool {
    payload.extra.get(IMPORTING) == Some(&serde_json::Value::Bool(true))
}

/// After 7 days any member may clear a marker the importing device never cleared.
pub fn can_finish_anyway(since: shared::time::DateTime, now: shared::time::DateTime) -> bool {
    now.unix_secs() - since.unix_secs() >= 7 * 24 * 3600
}

pub async fn clear_importing(project_id: Uuid, key: [u8; 32]) -> Result<(), ServerFnError> {
    update_project_fresh_under(project_id, key, |stored| {
        let mut payload: ProjectPayload = decrypt_json(&key, &stored.payload)?;
        payload.extra.remove(IMPORTING);
        Ok(EditableProject {
            claim_secret_hash: None,
            id: project_id,
            payload: Some(encrypt_padded_json(&key, &payload)?),
            status: None,
            history: None,
            expected_iv: None,
            notify_closed: false,
            expected_rev: None,
        })
    })
    .await
    .map(|_| ())
}

pub fn set_resume(ls_ctx: Signal<LocalStorageState>, project_id: Uuid, record: Option<ImportResume>) {
    update_ls(ls_ctx, |s| {
        if let Some(p) = s.projects.iter_mut().find(|p| p.project_id == project_id) {
            p.import_resume = record;
        }
    });
}

/// Steps 3 to 6 of §3.4, the same on the first try and on a resume: the participants and the
/// entries go under the ids `seed` gives them, so whatever an earlier try stored is kept once.
async fn write_rows(project_id: Uuid, key: [u8; 32], plan: &ImportPlan, seed: &[u8; 32], sent: impl FnMut(usize)) -> Result<(), String> {
    let creatables = plan
        .participants
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let removed = plan.removed.get(i).copied().unwrap_or(false);
            new_participant_with(&key, project_id, name.clone(), removed, derived_id(seed, PARTICIPANT_IDS, i))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let created = add_participants(&key, creatables.clone()).await.map_err(|e| error_message(&e))?;
    let (landed, rest) = landed_participants(&key, &created, &creatables);
    if !rest.is_empty() {
        return Err(crate::tid!("error-generic"));
    }
    let ids: Vec<i32> = landed.iter().map(|u| u.id).collect();
    let rows = sealed_expenses(&key, project_id, plan, &ids, seed)?;
    send_expense_batches(&key, expense_batches(rows), sent).await.map_err(|e| error_message(&e))?;
    clear_importing(project_id, key).await.map_err(|e| error_message(&e))
}

/// "Resume" (W2): the same source read again, its rows sent again under the same ids.
pub async fn resume_import(
    ls_ctx: Signal<LocalStorageState>,
    project_id: Uuid,
    key: [u8; 32],
    plan: &ImportPlan,
    record: &ImportResume,
    sent: impl FnMut(usize),
) -> Result<(), String> {
    let seed = seed_of(record).ok_or_else(|| crate::tid!("error-generic"))?;
    write_rows(project_id, key, plan, &seed, sent).await?;
    set_resume(ls_ctx, project_id, None);
    Ok(())
}

/// docs/plans/json-import.md §3.4: the project marked as importing, its participants, every entry
/// sealed before the first batch leaves, the batches, the marker cleared, the escrow, the badge.
/// `sent` hears the number of entries stored so far.
pub async fn create_from_plan(
    ls_ctx: Signal<LocalStorageState>,
    unsent: Signal<Option<Uuid>>,
    plan: &ImportPlan,
    record: ImportResume,
    signed_in: bool,
    sent: impl FnMut(usize),
) -> Result<([u8; 32], Uuid), ImportFailure> {
    if !payloads_fit(plan) {
        return Err(ImportFailure::NotCreated(crate::tid!("error-generic")));
    }
    let demo = crate::common::persist::is_demo();
    let (creator_secret, creator_verifier) = new_creator_proof(!signed_in && !demo);
    let payload = importing_payload(plan);
    let seal = |id, key: &[u8; 32]| {
        Ok(CreatableProject {
            id: Some(id),
            payload: encrypt_padded_json(key, &payload)?,
            claim_verifier: Some(claim_verifier(key).to_vec()),
            demo,
            creator_verifier: creator_verifier.clone(), claim_secret_hash: None,
        })
    };
    let made = add_project_fresh(ls_ctx, Some(unsent), &generate_key(), creator_secret, seal)
        .await
        .map_err(|e| ImportFailure::NotCreated(e.message()))?;
    let (project_id, key) = (made.project.id, made.key);
    let seed = seed_of(&record).ok_or_else(|| ImportFailure::Unfinished { project_id, message: crate::tid!("error-generic") })?;
    set_resume(ls_ctx, project_id, Some(record));
    write_rows(project_id, key, plan, &seed, sent).await.map_err(|message| ImportFailure::Unfinished { project_id, message })?;
    set_resume(ls_ctx, project_id, None);
    Ok((key, project_id))
}

const PRIME_MS: u32 = 3_000;

/// The new project cached at its last version before its page opens: the page draws its rows at
/// once and its own sync is answered "unchanged" (docs/plans/stale-sync.md C). Best effort, and
/// skipped when the cache could not hold every entry.
pub async fn prime_cache(ls_ctx: Signal<LocalStorageState>, project_id: Uuid, key: [u8; 32], entries: usize) {
    if !crate::common::local_storage::cache_holds(entries) {
        return;
    }
    crate::common::project_token::scope_key(Some(&key));
    let Some(Ok(sync)) = within(PRIME_MS, sync_project_data(project_id, NO_CACHED_VERSION, None)).await else { return };
    if sync.project.as_ref().is_some_and(|p| p.id == project_id) && crate::manifest_read::unjudged_rows_usable(&crate::common::read_from_ls(), project_id, &sync) {
        update_ls(ls_ctx, |state| cache_sync(state, &sync));
    }
}

/// Step 7, after the first try or a resume: the escrow for an account, the badge.
pub async fn finish_import(project_id: Uuid, key: [u8; 32], signed_in: bool, account_key: Option<[u8; 32]>) {
    if signed_in {
        let (escrow, amk_epoch, amk_account) = crate::auth::account_key::escrow(&crate::common::read_from_ls(), account_key.as_ref(), project_id, &key);
        let escrowed = upsert_account_project(Json(UpsertAccountProject {
            claim_tag: None,
            key: escrow,
            project_id,
            user_id: None,
            claim_label: None,
            claim_token: Some(claim_token(&key).to_vec()),
            amk_epoch,
            amk_account,
        }))
        .await;
        crate::auth::account_key::note(&escrowed);
    }
    crate::badges::award(crate::badges::DEMENAGEMENT);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_fixtures::TEST_KEY;
    use crate::projects::import_json::plan;

    const GROUP: &str = include_str!("import_json/fixtures/export_group.json");

    #[test]
    fn a_real_export_seals_every_entry_with_its_shares() {
        let p = plan(GROUP.as_bytes()).unwrap();
        let ids: Vec<i32> = (100..113).collect();
        let rows = sealed_expenses(&TEST_KEY, Uuid::nil(), &p, &ids, &TEST_KEY).unwrap();
        assert_eq!(rows.len(), 6);
        let first: ExpensePayload = decrypt_json(&TEST_KEY, &rows[0].payload).unwrap();
        assert_eq!(first.name, "Acompte");
        let shares = first.shares.unwrap();
        assert_eq!(shares.iter().filter(|s| !s.is_debt).count(), 11);
        assert!(shares.iter().any(|s| s.is_debt && s.user_id == 100 && s.amount == 300.0));
        assert!(rows.iter().all(|r| r.client_op_id.is_some()));
        assert!(payloads_fit(&p));
    }

    #[test]
    fn the_widest_entry_the_rules_allow_still_fits_under_the_payload_cap() {
        let mut p = plan(GROUP.as_bytes()).unwrap();
        p.participants = (0..100).map(|i| format!("p{i}")).collect();
        let everyone: Vec<(usize, i64)> = (0..100).map(|i| (i, 99_999_999_999_999)).collect();
        let entry = &mut p.entries[0];
        entry.name = "􏿿".repeat(200);
        entry.description = Some("\"".repeat(2000));
        entry.payers = everyone.clone();
        entry.debtors = everyone;
        p.entries.truncate(1);
        assert!(payloads_fit(&p));
        let mut over = p.clone();
        over.entries[0].description = Some("x".repeat(70_000));
        assert!(!payloads_fit(&over));
    }

    #[test]
    fn the_marker_is_sealed_with_the_project_and_read_back() {
        let p = plan(GROUP.as_bytes()).unwrap();
        let payload = importing_payload(&p);
        let sealed = encrypt_padded_json(&TEST_KEY, &payload).unwrap();
        let mut opened: ProjectPayload = decrypt_json(&TEST_KEY, &sealed).unwrap();
        assert!(is_importing(&opened));
        assert!(opened.gains_debit_receiver() && !opened.predates_gain_rule());
        assert_eq!(opened.currency, p.currency);
        opened.extra.remove(IMPORTING);
        assert!(!is_importing(&opened));
    }

    /// Backlog 25.18 S1: an import is a new project with a secret of its own, never the one of the
    /// project its file was exported from, which the export does not carry.
    #[test]
    fn an_import_does_not_carry_the_source_projects_secret() {
        use crate::common::test_fixtures::make_user;
        let source = ProjectPayload::new_project("Trip".into(), "EUR".into(), None);
        let secret = source.claim_tag_secret().unwrap();
        let row = shared::ProjectDto {
            payload: encrypt_padded_json(&TEST_KEY, &source).unwrap(),
            ..crate::common::test_fixtures::make_project(&TEST_KEY, Uuid::from_u128(1), "Trip", "EUR")
        };
        let exported = crate::expenses::helpers::export::to_json(&TEST_KEY, &row, &[make_user(&TEST_KEY, 1, "Ann")], &[], &[]);
        let written = source.extra[shared::CLAIM_TAG_SECRET].as_str().unwrap();
        assert!(!exported.contains(written), "{exported}");
        let imported = importing_payload(&plan(exported.as_bytes()).unwrap());
        assert!(imported.claim_tag_secret().is_some_and(|s| s != secret));
        assert_ne!(importing_payload(&plan(exported.as_bytes()).unwrap()).claim_tag_secret(), imported.claim_tag_secret(), "each import draws its own");
    }

    #[test]
    fn a_resume_seals_every_entry_under_the_ids_of_the_first_try() {
        let p = plan(GROUP.as_bytes()).unwrap();
        let ids: Vec<i32> = (100..113).collect();
        let record = new_resume(source_digest(GROUP.as_bytes()), false);
        let seed = seed_of(&record).unwrap();
        let op_ids = |seed: &[u8; 32]| sealed_expenses(&TEST_KEY, Uuid::nil(), &p, &ids, seed).unwrap().into_iter().map(|r| r.client_op_id.unwrap()).collect::<Vec<_>>();
        let first = op_ids(&seed);
        assert_eq!(op_ids(&seed), first, "the same ids on every try");
        assert_eq!(first.iter().collect::<std::collections::HashSet<_>>().len(), first.len(), "one id per entry");
        assert!(first.iter().all(|id| id.get_version_num() == 4 && !id.is_nil()));
        assert_ne!(op_ids(&generate_key()), first, "another import draws other ids");
        assert_ne!(derived_id(&seed, PARTICIPANT_IDS, 0), derived_id(&seed, ENTRY_IDS, 0));
    }

    #[test]
    fn the_record_keeps_its_seed_and_reads_back_from_an_older_store() {
        let record = new_resume("ab".into(), true);
        assert_eq!(seed_of(&record).map(|s| s.len()), Some(32));
        assert_ne!(new_resume("ab".into(), true).seed, record.seed);
        let stored: crate::common::LocalStorageProject = serde_json::from_str(r#"{"project_id":"00000000-0000-4000-8000-000000000001","user_id":null}"#).unwrap();
        assert_eq!(stored.import_resume, None);
        let with = crate::common::LocalStorageProject { import_resume: Some(record.clone()), ..stored };
        let back: crate::common::LocalStorageProject = serde_json::from_str(&serde_json::to_string(&with).unwrap()).unwrap();
        assert_eq!(back.import_resume, Some(record.clone()));
        let tricount = ImportResume { tricount: Some("https://tricount.com/AbCdEf123".into()), ..record };
        let with = crate::common::LocalStorageProject { import_resume: Some(tricount.clone()), ..back };
        let back: crate::common::LocalStorageProject = serde_json::from_str(&serde_json::to_string(&with).unwrap()).unwrap();
        assert_eq!(back.import_resume, Some(tricount));
        assert_eq!(source_digest(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[test]
    fn finishing_anyway_waits_seven_days() {
        let since = shared::time::DateTime::now_utc();
        assert!(!can_finish_anyway(since, since));
        let later = shared::time::DateTime::from_unix_millis(since.unix_millis() + 7 * 24 * 3600 * 1000).unwrap();
        assert!(can_finish_anyway(since, later));
    }

    #[test]
    fn batches_respect_the_row_count_and_the_body_budget() {
        let p = plan(GROUP.as_bytes()).unwrap();
        let one = sealed_expenses(&TEST_KEY, Uuid::nil(), &p, &(100..113).collect::<Vec<_>>(), &TEST_KEY).unwrap().remove(0);
        let rows = vec![one.clone(); 1200];
        let batches = expense_batches(rows);
        assert!(batches.iter().all(|b| b.len() <= MAX_BATCH_ROWS));
        assert_eq!(batches.iter().map(Vec::len).sum::<usize>(), 1200);
        let mut wide = one;
        wide.payload.ct = "x".repeat(8 * 1024);
        let batches = expense_batches(vec![wide; 500]);
        assert!(batches.len() >= 6, "500 rows of 8 KiB must not travel in one request");
        assert!(batches.iter().all(|b| b.iter().map(|r| r.payload.ct.len() + r.payload.iv.len() + 256).sum::<usize>() <= BATCH_BODY_BUDGET));
    }
}
