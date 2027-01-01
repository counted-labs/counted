use super::*;
use crate::common::test_fixtures::{make_expense, make_project};
use crate::v2_manifest::{entry_mac, root};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use shared::{Expense, ExpenseType, ProjectDto};

const P: Uuid = Uuid::from_u128(0x0580_0000_0000_4000_8000_0000_0000_0001);
const EXPENSE: Uuid = Uuid::from_u128(0xe);
const KEY: [u8; 32] = [0x58; 32];
const OLD: [u8; 32] = [0x57; 32];

fn sync() -> ProjectSync {
    let project = ProjectDto { rev: Some(1), key_epoch: 2, ..make_project(&KEY, P, "Voyage", "EUR") };
    let expense = Expense { eid: Some(EXPENSE), rev: Some(2), project_id: P, ..make_expense(&KEY, 1, "Train", 40.0, ExpenseType::Expense, "2026-12-20") };
    ProjectSync {
        data_version: 3,
        project: Some(project),
        users: Some(vec![]),
        expenses: Some(vec![expense]),
        payments: Some(vec![]),
        recurring: Some(vec![]),
        server_date: None,
        server_time: None,
        rotated: None,
        claims: None,
        claim_secret_hash: None,
        reminder_handle_kid: None,
        manifest: None,
        list: None,
        delta: None,
    }
}

fn hash(slot: &str, id: Option<Uuid>, rev: u64, payload: &EncryptedPair) -> [u8; 32] {
    let ids: Vec<Field> = id.into_iter().map(Field::Id).collect();
    version_hash(&m_u(P, &Slot { name: slot, ids: &ids, rev: Some(rev) }, decrypt(&KEY, payload).unwrap().as_bytes()))
}

fn k(key: &[u8; 32]) -> [u8; 32] {
    k_entry(&manifest_secret(key))
}

/// The project row's entry at s 2, and the expense written at s 1 then carried by a rebuild at 2,
/// which could not open it (SPEC 15.8.2 "A row it cannot open is carried").
fn carried(sync: &ProjectSync) -> (Manifest, Vec<Entry>, Entry) {
    let expense = &sync.expenses.as_ref().unwrap()[0];
    let written = Entry::new(&k(&OLD), "expense", Some(EXPENSE.into()), Some(2), &hash("expense", Some(EXPENSE), 2, &expense.payload), 1).unwrap();
    let project = Entry::new(&k(&KEY), "project", None, Some(1), &hash("project", None, 1, &sync.project.as_ref().unwrap().payload), 1).unwrap();
    let mut entries = vec![project, Entry::carried(&k(&KEY), &written.bytes()).unwrap()];
    entries.sort_by_key(Entry::key);
    let manifest = Manifest { project: P, epoch: 2, s: 2, mepoch: 4, count: 2, root: root(&entries).unwrap(), ext: vec![] };
    (manifest, entries, written)
}

fn keys(previous: Vec<(u32, [u8; 32])>) -> Keys {
    Keys { epoch: 2, key: KEY, previous }
}

fn with_chain(chain: Option<Vec<ServedLink>>) -> ProjectSync {
    let mut sync = sync();
    sync.expenses.as_mut().unwrap()[0].chain = chain;
    sync
}

#[test]
fn a_carried_row_reads_through_its_served_chain_under_a_previous_key() {
    let (manifest, entries, written) = carried(&sync());
    let link = ServedLink { s: 1, entry: STANDARD.encode(written.bytes()) };
    let expense_key = key("expense", Some(EXPENSE.into()));
    let served = with_chain(Some(vec![link.clone()]));
    assert_eq!(check(&manifest, &entries, &served, &keys(vec![(1, OLD)])), Ok(vec![]));
    assert_eq!(check(&manifest, &entries, &served, &keys(vec![])), Ok(vec![expense_key]), "the link's secret not held: unreadable");
    for (chain, why) in [
        (None, "no chain served (backlog 0.589 (a))"),
        (Some(vec![]), "an empty chain is malformed"),
        (Some(vec![ServedLink { entry: STANDARD.encode(written.bytes()).trim_end_matches('=').to_string(), ..link.clone() }]), "a b64 that is not canonical"),
        (Some(vec![ServedLink { s: 3, ..link.clone() }]), "under another s"),
        (Some(vec![ServedLink { s: i64::from(u32::MAX) + 1, ..link.clone() }]), "an s out of range"),
        (Some(vec![link.clone(), link.clone()]), "a link added"),
    ] {
        assert_eq!(check(&manifest, &entries, &with_chain(chain), &keys(vec![(1, OLD)])), Ok(vec![expense_key]), "{why}");
    }
    let mut moved = with_chain(Some(vec![link]));
    moved.expenses.as_mut().unwrap()[0].rev = Some(3);
    assert_eq!(check(&manifest, &entries, &moved, &keys(vec![(1, OLD)])), Err(Refused::Row), "another rev is the fault whatever chain is served");
}

#[test]
fn an_unreadable_row_is_blanked_alone_and_the_list_kept_only_once_taken() {
    forget();
    let served = sync();
    let (manifest, entries, _) = carried(&served);
    let at = Pin { epoch: 2, mepoch: 4, mac: manifest.mac(&KEY), ext: vec![] };
    let rows = Rows { manifest: manifest.clone(), at: at.clone(), data_version: 3, stood_on: None, unreadable: check(&manifest, &entries, &served, &keys(vec![])).unwrap(), entries };
    let mut taken = served.clone();
    blank(&rows, &mut taken);
    let shown = digest(taken.expenses.as_ref().unwrap(), taken.payments.as_ref().unwrap()).unwrap();
    let live = |version| Held { cache: None, live: Some((version, shown)) };
    assert_eq!(taken.expenses.as_ref().unwrap()[0].payload, EncryptedPair::default());
    assert_eq!(taken.project, served.project);
    assert!(!rows_held_at(P, &at, 3, live(3)), "nothing kept before the rows are stored");
    keep(&rows, rows.checked(&taken), By::Page);
    assert!(rows_held_at(P, &at, 3, live(3)));
    assert!(!rows_held_at(P, &at, 3, Held::default()), "no rows held at that version");
    assert!(!rows_held_at(P, &Pin { mepoch: 5, ..at.clone() }, 3, live(3)), "another manifest");
    assert!(!rows_held_at(P, &at, 2, live(2)), "rows checked at another data_version");
    assert!(!rows_held_at(P, &at, 3, Held { cache: None, live: Some((3, [0; 32])) }), "other rows shown at that version");
    keep(&Rows { unreadable: vec![], stood_on: rows.checked(&taken), ..rows.clone() }, None, By::Page);
    assert!(rows_held_at(P, &at, 3, live(3)), "an unchanged answer keeps the record it was taken on");
    assert_eq!(kept(P), Some((manifest.clone(), rows.entries.clone())));
    let newer = |mepoch| Rows { at: Pin { mepoch, ..at.clone() }, data_version: 4, ..rows.clone() };
    for mepoch in [5, 6] {
        keep(&newer(mepoch), newer(mepoch).checked(&taken), By::Batch);
        assert!(rows_held_at(P, &Pin { mepoch, ..at.clone() }, 4, live(4)), "the batch's record");
        assert!(rows_held_at(P, &at, 3, live(3)), "the page's record beside it (backlog 0.1043)");
    }
    assert!(!rows_held_at(P, &Pin { mepoch: 5, ..at.clone() }, 4, live(4)), "one record per reader");
    keep(&newer(7), newer(7).checked(&taken), By::Page);
    assert!(!rows_held_at(P, &at, 3, live(3)), "the page's next take replaces its own");
    assert!(rows_held_at(P, &Pin { mepoch: 6, ..at.clone() }, 4, live(4)), "and leaves the batch's");
}

#[test]
fn rows_just_cached_are_stamped_only_on_a_cache_equal_to_them() {
    forget();
    let served = sync();
    let (manifest, entries, _) = carried(&served);
    let at = Pin { epoch: 2, mepoch: 4, mac: manifest.mac(&KEY), ext: vec![] };
    let rows = Rows { manifest, at, data_version: 3, stood_on: None, unreadable: vec![], entries };
    let cached = LocalStorageProject { project_id: P, cached_expenses: served.expenses.clone(), cached_payments: Some(vec![]), cached_data_version: Some(3), ..Default::default() };
    let other = Expense { eid: Some(EXPENSE), rev: Some(2), project_id: P, ..make_expense(&KEY, 1, "Bus", 9.0, ExpenseType::Expense, "2026-12-20") };
    type Change = fn(&mut LocalStorageProject, &Expense);
    let changes: [(&str, Change); 4] = [
        ("cached at another version", |e, _| e.cached_data_version = Some(2)),
        ("a cache claiming no version, as one truncated", |e, _| e.cached_data_version = None),
        ("other rows cached", |e, other| e.cached_expenses = Some(vec![other.clone()])),
        ("other payments cached", |e, _| e.cached_payments = None),
    ];
    for (why, change) in changes {
        let mut entry = cached.clone();
        change(&mut entry, &other);
        assert_eq!(rows.checked_and_stamped(&served, Some(&mut entry)), rows.checked(&served), "{why}: the record made all the same");
        assert_eq!(entry.rows_checked, None, "{why}");
    }
    let mut entry = cached.clone();
    let record = rows.checked_and_stamped(&served, Some(&mut entry));
    assert_eq!(entry.rows_checked, record);
    let mut hashed = cached.clone();
    stamp(&mut hashed, record.as_ref().unwrap());
    assert_eq!(hashed.rows_checked, entry.rows_checked, "as the cache hashed would be stamped");
}

#[test]
fn a_kept_record_is_stamped_only_on_the_cache_it_names_the_newest_first() {
    forget();
    let served = sync();
    let (manifest, entries, _) = carried(&served);
    let at = |mepoch| Pin { epoch: 2, mepoch, mac: manifest.mac(&KEY), ext: vec![] };
    let rows = |mepoch| Rows { manifest: manifest.clone(), at: at(mepoch), data_version: 3, stood_on: None, unreadable: vec![], entries: entries.clone() };
    keep(&rows(4), rows(4).checked(&served), By::Page);
    keep(&rows(5), rows(5).checked(&served), By::Batch);
    let cached = LocalStorageProject { project_id: P, cached_expenses: served.expenses.clone(), cached_payments: Some(vec![]), cached_data_version: Some(3), ..Default::default() };
    let other = Expense { eid: Some(EXPENSE), rev: Some(2), project_id: P, ..make_expense(&KEY, 1, "Bus", 9.0, ExpenseType::Expense, "2026-12-20") };
    let mut entry = LocalStorageProject { cached_expenses: Some(vec![other]), ..cached.clone() };
    stamp_kept(&mut entry);
    assert_eq!(entry.rows_checked, None, "no record names the rows cached");
    let mut entry = cached.clone();
    stamp_kept(&mut entry);
    assert_eq!(entry.rows_checked, rows(5).checked(&served), "the newest record naming the cache");
}

#[test]
fn a_rule_at_version_0_and_the_project_row_are_compared_as_any_row() {
    let mut served = sync();
    served.expenses = None;
    let rule = shared::RecurringExpense { id: Uuid::from_u128(0xf), project_id: P, author_id: None, payload: crate::crypto::encrypt(&KEY, "{}").unwrap(), version: 0, created_at: Default::default(), listed_participants: false, chain: None };
    served.recurring = Some(vec![rule.clone()]);
    let project = &served.project.as_ref().unwrap().payload;
    let mut entries = vec![
        Entry::new(&k(&KEY), "project", None, Some(1), &hash("project", None, 1, project), 1).unwrap(),
        Entry::new(&k(&KEY), "rule", Some(rule.id.into()), Some(0), &hash("rule", Some(rule.id), 0, &rule.payload), 1).unwrap(),
        Entry { mac: entry_mac(&k(&KEY), &[9; 32]), ..Entry::new(&k(&KEY), "expense", Some(EXPENSE.into()), Some(2), &[9; 32], 1).unwrap() },
    ];
    entries.sort_by_key(Entry::key);
    let manifest = Manifest { project: P, epoch: 2, s: 2, mepoch: 1, count: 3, root: root(&entries).unwrap(), ext: vec![] };
    assert_eq!(check(&manifest, &entries, &served, &keys(vec![])), Ok(vec![]), "expense entries wait for their rows");
    served.recurring.as_mut().unwrap()[0].version = 1;
    assert_eq!(check(&manifest, &entries, &served, &keys(vec![])), Err(Refused::Row));
}

#[test]
fn a_record_is_stamped_only_on_a_cache_holding_exactly_its_rows() {
    forget();
    let served = sync();
    let (manifest, entries, _) = carried(&served);
    let at = Pin { epoch: 2, mepoch: 4, mac: manifest.mac(&KEY), ext: vec![] };
    let rows = Rows { manifest: manifest.clone(), at: at.clone(), data_version: 3, stood_on: None, unreadable: vec![], entries };
    assert_eq!(rows.checked(&ProjectSync { payments: None, ..served.clone() }), None, "no record of rows not served");
    let record = rows.checked(&served).unwrap();
    let cached = LocalStorageProject { project_id: P, cached_expenses: served.expenses.clone(), cached_payments: Some(vec![]), cached_data_version: Some(3), ..Default::default() };
    let other = Expense { eid: Some(EXPENSE), rev: Some(2), project_id: P, ..make_expense(&KEY, 1, "Bus", 9.0, ExpenseType::Expense, "2026-12-20") };
    type Change = fn(&mut LocalStorageProject, &Expense);
    let changes: [(&str, Change); 3] = [
        ("cached at another version", |e, _| e.cached_data_version = Some(2)),
        ("a cache claiming no version, as one truncated", |e, _| e.cached_data_version = None),
        ("other rows cached", |e, other| e.cached_expenses = Some(vec![other.clone()])),
    ];
    for (why, change) in changes {
        let mut entry = cached.clone();
        change(&mut entry, &other);
        stamp(&mut entry, &record);
        assert_eq!(entry.rows_checked, None, "{why}");
    }
    let mut entry = cached.clone();
    stamp(&mut entry, &record);
    assert_eq!(entry.rows_checked, Some(record.clone()));
    assert!(rows_held_at(P, &at, 3, Held { cache: Some(&entry), live: None }), "held with nothing in memory");
    assert!(!rows_held_at(P, &Pin { mepoch: 5, ..at.clone() }, 3, Held { cache: Some(&entry), live: None }), "another manifest");
    let page = Some((3, record.rows));
    entry.cached_expenses = Some(vec![other.clone()]);
    assert!(rows_held_at(P, &at, 3, Held { cache: Some(&entry), live: page }), "the page's own rows are the ones shown, whatever the cache holds");
    let mut stamped = cached.clone();
    stamp(&mut stamped, &record);
    let other_rows = digest(&[other], &[]).unwrap();
    assert!(!rows_held_at(P, &at, 3, Held { cache: Some(&stamped), live: Some((3, other_rows)) }), "other rows on the page are not taken on the cache's record");
}

/// Backlog 0.863: `digest` over a 2,000-expense project, each with an entity id, a revision and a
/// payer and four debtors, as served; the re-measure of backlog 0.1044.
/// `cargo test -p ui --lib digest_of_2000 -- --ignored --nocapture`.
#[test]
#[ignore]
fn digest_of_2000_expenses_timed() {
    use crate::common::test_fixtures::make_payment;
    let names = ["Courses Carrefour", "Restaurant du port", "Essence autoroute A7", "Location appartement", "Billets de train Paris-Lyon"];
    let mut expenses = Vec::with_capacity(2_000);
    let mut payments = Vec::with_capacity(10_000);
    for e in 1..=2_000 {
        let date = format!("2026-{:02}-{:02}", 1 + e % 12, 1 + e % 28);
        let name = names[e as usize % names.len()];
        expenses.push(Expense { eid: Some(Uuid::from_u128(e as u128)), rev: Some(1 + i64::from(e % 3)), project_id: P, ..make_expense(&KEY, e, name, 12.5 + f64::from(e), ExpenseType::Expense, &date) });
        payments.push(make_payment(&KEY, e * 5, e, 1 + e % 6, false, 12.5 + f64::from(e)));
        for d in 1..5 {
            payments.push(make_payment(&KEY, e * 5 + d, e, 1 + (e + d) % 6, true, (12.5 + f64::from(e)) / 4.0));
        }
    }
    let bytes = serde_json::to_vec(&(&expenses, &payments)).unwrap().len();
    const RUNS: u32 = 20;
    let started = std::time::Instant::now();
    for _ in 0..RUNS {
        std::hint::black_box(digest(&expenses, &payments));
    }
    let hashed = started.elapsed() / RUNS;
    let copy = (expenses.clone(), payments.clone());
    let started = std::time::Instant::now();
    for _ in 0..RUNS {
        std::hint::black_box(copy.0 == expenses && copy.1 == payments);
    }
    let compared = started.elapsed() / RUNS;
    println!("2,000 expenses, {} payments, {bytes} bytes serialised: digest {hashed:?}, rows compared {compared:?}", payments.len());
}
