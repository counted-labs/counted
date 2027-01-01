use super::*;
use crate::v2_claims::{k_entry, manifest_secret};
use crate::v2_manifest::{check_manifest, m_u, read_list, root, version_hash, Checked, Pin};
use crate::v2_pair::{Field, Slot};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use shared::time::DateTime;
use shared::{EncryptedPair, HistoryAction, HistoryEntity};

const P: Uuid = Uuid::from_u128(0x0174_0000_0000_4000_8000_0000_0000_0001);
const KEY: [u8; 32] = [0x17; 32];
const KEY_3: [u8; 32] = [0x18; 32];

fn row(id: i64, eid: u128) -> HistoryEntry {
    HistoryEntry { chain: None,
        id,
        project_id: P,
        actor_user_id: None,
        actor_account_id: None,
        action: HistoryAction::Created,
        entity: HistoryEntity::Expense,
        entity_id: None,
        payload: EncryptedPair { ct: STANDARD.encode([id as u8; 24]), iv: STANDARD.encode([0x0c; 12]) },
        created_at: DateTime::default(),
        eid: Some(Uuid::from_u128(eid)),
    }
}

fn history_entry(k: &[u8; 32], row: &HistoryEntry) -> Entry {
    let eid = row.eid.unwrap();
    let ids = [Field::Id(eid)];
    let payload = STANDARD.decode(&row.payload.ct).unwrap();
    let hash = version_hash(&m_u(P, &Slot { name: "history", ids: &ids, rev: None }, &payload));
    Entry::new(k, "history", Some(eid.into()), None, &hash, 1).unwrap()
}

/// The manifest at `mepoch` listing `rows`, a project and an expense, accepted under its real MAC
/// after `pin`, and its list as `read_list` gives it.
fn accepted(epoch: u32, key: &[u8; 32], mepoch: u64, rows: &[HistoryEntry], pin: Option<Pin>) -> (Manifest, Vec<Entry>, Pin) {
    let k = k_entry(&manifest_secret(key));
    let mut list: Vec<Entry> = rows.iter().map(|row| history_entry(&k, row)).collect();
    list.push(Entry::new(&k, "project", None, Some(1), &[1; 32], 2).unwrap());
    list.push(Entry::new(&k, "expense", Some(Uuid::from_u128(0xa).into()), Some(3), &[3; 32], 2).unwrap());
    list.sort_by_key(Entry::key);
    let manifest = Manifest { project: P, epoch, s: epoch, mepoch, count: list.len() as u64, root: root(&list).unwrap(), ext: vec![] };
    let mac = manifest.mac(key);
    let Ok(Checked::Pin(moved)) = check_manifest(pin, None, P, epoch, key, &manifest, &mac) else { panic!("the fixture's manifest holds") };
    let served: Vec<Vec<u8>> = list.iter().map(Entry::bytes).collect();
    let entries = read_list(&manifest, &served).unwrap();
    (manifest, entries, moved)
}

fn three() -> Vec<HistoryEntry> {
    vec![row(30, 0x31), row(20, 0x21), row(10, 0x11)]
}

fn pager(rows: &[HistoryEntry]) -> Pager {
    let (manifest, entries, _) = accepted(2, &KEY, 7, rows, None);
    Pager::new(&manifest, &entries)
}

fn ask(before: Option<i64>) -> Next {
    Next::Page(Ask { mepoch: 7, before })
}

/// SPEC 15.8.2 "The pages' order, bound and code": every page names p, the first no `before`, each
/// next the smallest id of the page before; a short page is no end; ids strictly descending, each
/// below `before`, at most 500 a page.
#[test]
fn pages_run_newest_first_under_the_before_cursor() {
    let rows = three();
    let mut pages = pager(&rows);
    assert_eq!(pages.next(), ask(None));
    pages.take(Page::Rows(vec![rows[0].clone()])).unwrap();
    assert_eq!(pages.next(), ask(Some(30)), "a short page is no end");
    pages.take(Page::Rows(vec![rows[1].clone()])).unwrap();
    assert_eq!(pages.next(), ask(Some(20)));

    let mut pages = pager(&rows);
    pages.take(Page::Rows(vec![rows[1].clone()])).unwrap();
    assert_eq!(pages.take(Page::Rows(vec![rows[0].clone()])), Err(Fault::Twice), "an id at or above before");
    let mut pages = pager(&rows);
    assert_eq!(pages.take(Page::Rows(vec![rows[2].clone(), rows[0].clone()])), Err(Fault::Twice), "ascending in a page");

    let many: Vec<HistoryEntry> = (0..=PAGE_ROWS as i64).map(|at| row(2_000 - at, 0x1000 + at as u128)).collect();
    let mut pages = pager(&many);
    assert_eq!(pages.take(Page::Rows(many.clone())), Err(Fault::Over));
    let mut pages = pager(&many);
    pages.take(Page::Rows(many[..PAGE_ROWS].to_vec())).unwrap();
    pages.take(Page::Rows(many[PAGE_ROWS..].to_vec())).unwrap();
    assert_eq!(pages.next(), Next::Done);
}

/// Done once a row is held for every `history` key of the list at p, the other slots' entries not
/// waited on; a list with no `history` entry asks for no page.
#[test]
fn done_once_every_listed_history_key_is_held() {
    assert_eq!(pager(&[]).next(), Next::Done);
    let rows = three();
    let mut pages = pager(&rows);
    pages.take(Page::Rows(rows[..2].to_vec())).unwrap();
    assert_eq!(pages.next(), ask(Some(20)));
    pages.take(Page::Rows(rows[2..].to_vec())).unwrap();
    assert_eq!(pages.next(), Next::Done);
    assert_eq!(pages.rows().iter().map(|row| row.id).collect::<Vec<_>>(), vec![30, 20, 10], "newest first");
}

#[test]
fn an_empty_page_before_every_key_is_held_is_a_server_fault() {
    let rows = three();
    let mut pages = pager(&rows);
    assert_eq!(pages.take(Page::Rows(vec![])), Err(Fault::Empty), "on the first page");
    let mut pages = pager(&rows);
    pages.take(Page::Rows(rows[..2].to_vec())).unwrap();
    assert_eq!(pages.take(Page::Rows(vec![])), Err(Fault::Empty), "one key left");
}

#[test]
fn a_row_with_no_entry_or_a_row_twice_is_a_server_fault() {
    let rows = three();
    let no_eid = HistoryEntry { eid: None, ..row(25, 0x99) };
    let other_project = HistoryEntry { project_id: Uuid::from_u128(2), ..rows[0].clone() };
    for stray in [no_eid, row(25, 0x99), other_project] {
        let mut pages = pager(&rows);
        assert_eq!(pages.take(Page::Rows(vec![stray.clone()])), Err(Fault::NoEntry), "{stray:?}");
    }
    let mut pages = pager(&rows);
    pages.take(Page::Rows(vec![rows[0].clone()])).unwrap();
    assert_eq!(pages.take(Page::Rows(vec![HistoryEntry { id: 15, ..rows[0].clone() }])), Err(Fault::Twice), "a held key on a later page");
    let mut pages = pager(&rows);
    assert_eq!(pages.take(Page::Rows(vec![rows[0].clone(), HistoryEntry { id: 15, ..rows[0].clone() }])), Err(Fault::Twice), "twice in a page");
}

/// SPEC 15.8.2 "The read on the wire": a 409 `HISTORY_MOVED` sends the device to read the project
/// again, then `history` from the first page at the p it then accepts; every rebuild moves s, so a
/// manifest then accepted with the s of the one at p is the A5 fault.
#[test]
fn history_moved_restarts_from_the_first_page() {
    let moved = ServerFnError::ServerError { message: HISTORY_MOVED.into(), code: 409, details: None };
    assert!(matches!(Page::of(Err(moved)), Ok(Page::Moved)));
    let stale = ServerFnError::ServerError { message: shared::errors::STALE_REV.into(), code: 409, details: None };
    assert!(matches!(Page::of(Err(stale)), Err(ServerFnError::ServerError { code: 409, .. })));
    let other = ServerFnError::ServerError { message: HISTORY_MOVED.into(), code: 400, details: None };
    assert!(matches!(Page::of(Err(other)), Err(ServerFnError::ServerError { code: 400, .. })));

    let rows = three();
    let (manifest, entries, pin) = accepted(2, &KEY, 7, &rows, None);
    let mut pages = Pager::new(&manifest, &entries);
    pages.take(Page::Rows(rows[..1].to_vec())).unwrap();
    pages.take(Page::Moved).unwrap();
    assert_eq!(pages.next(), Next::Reread);

    let (rebuilt, rebuilt_entries, _) = accepted(3, &KEY_3, 9, &rows, Some(pin.clone()));
    let mut pages = pages.reread(&rebuilt, &rebuilt_entries).unwrap();
    assert_eq!(pages.next(), Next::Page(Ask { mepoch: 9, before: None }), "from the first page at the p accepted");
    pages.take(Page::Rows(rows.clone())).unwrap();
    assert_eq!(pages.next(), Next::Done);

    let mut pages = Pager::new(&manifest, &entries);
    pages.take(Page::Moved).unwrap();
    let (written, written_entries, _) = accepted(2, &KEY, 8, &rows, Some(pin));
    assert_eq!(pages.reread(&written, &written_entries).err(), Some(Fault::Unmoved), "s unmoved after HISTORY_MOVED");
}
