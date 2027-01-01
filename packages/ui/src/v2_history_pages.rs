//! The `history` read in pages (SPEC 15.8.2 "History in pages", "The pages' order, bound and code"
//! and "The read on the wire", backlog 0.174 (d)), the library pager: every page names the `mepoch`
//! p of the manifest the device accepted with the rows and the `before` cursor, the smallest id of
//! the page before, none on the first; the pager is done once it holds a row for every `history` key
//! of the list at p, and a 409 `HISTORY_MOVED` sends the device to read the project again, then
//! `history` from the first page. Comparing each row with its entry once the last page is in is the
//! kept list's (backlog 0.745); no server serves the pages yet (backlog 0.563).

use dioxus::prelude::ServerFnError;
use shared::HistoryEntry;
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

use crate::v2_manifest::{key, Entry, Id, Manifest};

pub const PAGE_ROWS: usize = 500;
pub const HISTORY_MOVED: &str = "HISTORY_MOVED";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ask {
    pub mepoch: u64,
    pub before: Option<i64>,
}

#[derive(Debug, Clone)]
pub enum Page {
    Rows(Vec<HistoryEntry>),
    Moved,
}

impl Page {
    /// A page's answer, the 409 `HISTORY_MOVED` as [`Page::Moved`], any other error as it came.
    pub fn of(answer: Result<Vec<HistoryEntry>, ServerFnError>) -> Result<Page, ServerFnError> {
        match answer {
            Ok(rows) => Ok(Page::Rows(rows)),
            Err(ServerFnError::ServerError { message, code: 409, .. }) if message == HISTORY_MOVED => Ok(Page::Moved),
            Err(e) => Err(e),
        }
    }
}

/// `Reread`: the project read again, then [`Pager::reread`] with the manifest then accepted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Next {
    Page(Ask),
    Reread,
    Done,
}

/// Each the server fault of SPEC 15.8.2 "Rows against entries". `Empty`: a page with no row before
/// every key is held. `NoEntry`: a row with no `history` entry at p, another project's included.
/// `Twice`: a row whose key is held, or whose id is not below the one before it. `Over`: a page of
/// more than [`PAGE_ROWS`]. `Unmoved`: a `HISTORY_MOVED` after which the manifest the device accepts
/// has the s of the one at p (A5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    Empty,
    NoEntry,
    Twice,
    Over,
    Unmoved,
}

pub struct Pager {
    project: Uuid,
    mepoch: u64,
    s: u32,
    wanted: BTreeSet<[u8; 32]>,
    held: BTreeMap<[u8; 32], HistoryEntry>,
    before: Option<i64>,
    moved: bool,
}

impl Pager {
    /// `entries`: the list at `manifest`'s p, as `read_list` or the kept `Tree` gives it.
    pub fn new(manifest: &Manifest, entries: &[Entry]) -> Pager {
        Pager {
            project: manifest.project,
            mepoch: manifest.mepoch,
            s: manifest.s,
            wanted: entries.iter().filter(|entry| entry.slot == "history").map(Entry::key).collect(),
            held: BTreeMap::new(),
            before: None,
            moved: false,
        }
    }

    pub fn next(&self) -> Next {
        if self.moved {
            Next::Reread
        } else if self.held.len() == self.wanted.len() {
            Next::Done
        } else {
            Next::Page(Ask { mepoch: self.mepoch, before: self.before })
        }
    }

    pub fn take(&mut self, page: Page) -> Result<(), Fault> {
        let rows = match page {
            Page::Moved => {
                self.moved = true;
                return Ok(());
            }
            Page::Rows(rows) if rows.is_empty() => return Err(Fault::Empty),
            Page::Rows(rows) if rows.len() > PAGE_ROWS => return Err(Fault::Over),
            Page::Rows(rows) => rows,
        };
        for row in rows {
            if row.id < 1 || self.before.is_some_and(|before| row.id >= before) {
                return Err(Fault::Twice);
            }
            let key = row.eid.filter(|_| row.project_id == self.project).map(|eid| key("history", Some(Id::Entity(eid))));
            let Some(key) = key.filter(|key| self.wanted.contains(key)) else { return Err(Fault::NoEntry) };
            if self.held.contains_key(&key) {
                return Err(Fault::Twice);
            }
            self.before = Some(row.id);
            self.held.insert(key, row);
        }
        Ok(())
    }

    /// The pager from the first page at the manifest the device accepted on reading the project again.
    pub fn reread(self, accepted: &Manifest, entries: &[Entry]) -> Result<Pager, Fault> {
        if self.moved && accepted.s == self.s {
            return Err(Fault::Unmoved);
        }
        Ok(Pager::new(accepted, entries))
    }

    /// The rows held, newest first.
    pub fn rows(self) -> Vec<HistoryEntry> {
        let mut rows: Vec<HistoryEntry> = self.held.into_values().collect();
        rows.sort_by_key(|row| std::cmp::Reverse(row.id));
        rows
    }
}

#[cfg(test)]
#[path = "v2_history_pages_tests.rs"]
mod tests;
