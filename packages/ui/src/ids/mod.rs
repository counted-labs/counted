//! Typed ids for decrypted rows (docs/plans/format-v2-f2a.md §3.3). A participant and an expense
//! cannot be mixed up, and neither is an `i32` a caller can do arithmetic on or sort by accident:
//! no `Ord`, `Display`, `Serialize` or `From`. Only [`Directory`] makes one. Server row ids stay
//! `i32` on the wire, in the cache and in the queue; the number leaves an id only through
//! `legacy_row()`, where it is written, sent or shown.

use std::cmp::Ordering;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Inner {
    Row(i32),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ParticipantId(Inner);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ExpenseId(Inner);

impl ParticipantId {
    /// The server row the id was read from, while one names it.
    pub fn legacy_row(self) -> Option<i32> {
        match self.0 {
            Inner::Row(row) => Some(row),
        }
    }

    #[cfg(test)]
    pub(crate) fn from_row(row: i32) -> Self {
        Self(Inner::Row(row))
    }
}

impl ExpenseId {
    /// The server row the id was read from, while one names it.
    pub fn legacy_row(self) -> Option<i32> {
        match self.0 {
            Inner::Row(row) => Some(row),
        }
    }

    #[cfg(test)]
    pub(crate) fn from_row(row: i32) -> Self {
        Self(Inner::Row(row))
    }
}

/// Where a project's ids are made, once per decryption pass. Every id is a row id in this stage.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Directory;

impl Directory {
    pub fn build() -> Self {
        Directory
    }

    pub fn participant(&self, row: i32) -> ParticipantId {
        ParticipantId(Inner::Row(row))
    }

    pub fn expense(&self, row: i32) -> ExpenseId {
        ExpenseId(Inner::Row(row))
    }
}

/// The order settlement breaks ties on: the participant row id in this stage.
pub fn canonical_cmp(a: &ParticipantId, b: &ParticipantId) -> Ordering {
    match (a.0, b.0) {
        (Inner::Row(a), Inner::Row(b)) => a.cmp(&b),
    }
}

/// `ids` once each, in [`canonical_cmp`] order: an id's index is its settlement rank.
pub fn canonical_order(ids: impl IntoIterator<Item = ParticipantId>) -> Vec<ParticipantId> {
    let mut ordered: Vec<ParticipantId> = ids.into_iter().collect();
    ordered.sort_by(canonical_cmp);
    ordered.dedup();
    ordered
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet};

    const ROWS: [i32; 7] = [i32::MIN, -5, -1, 0, 1, 7, i32::MAX];

    #[test]
    fn a_directory_id_gives_back_the_row_it_was_made_from() {
        let directory = Directory::build();
        for row in ROWS {
            assert_eq!(directory.participant(row).legacy_row(), Some(row));
            assert_eq!(directory.expense(row).legacy_row(), Some(row));
            assert_eq!(directory.participant(row), ParticipantId::from_row(row));
            assert_eq!(directory.expense(row), ExpenseId::from_row(row));
        }
    }

    #[test]
    fn ids_are_equal_exactly_when_their_rows_are() {
        let directory = Directory::build();
        for a in ROWS {
            for b in ROWS {
                assert_eq!(directory.participant(a) == directory.participant(b), a == b);
                assert_eq!(directory.expense(a) == directory.expense(b), a == b);
            }
        }
    }

    #[test]
    fn ids_key_a_map_by_row() {
        let directory = Directory::build();
        let mut balances: HashMap<ParticipantId, f64> = HashMap::new();
        for row in [1, 0, 1, i32::MIN] {
            *balances.entry(directory.participant(row)).or_default() += 1.0;
        }
        assert_eq!(balances.len(), 3);
        assert_eq!(balances[&ParticipantId::from_row(1)], 2.0);
        let expenses: HashSet<ExpenseId> = [-1, -1, 4].into_iter().map(|row| directory.expense(row)).collect();
        assert_eq!(expenses.len(), 2);
    }

    #[test]
    fn the_canonical_order_is_the_row_order_with_each_id_once() {
        let directory = Directory::build();
        let shuffled = [7, i32::MAX, -1, 0, i32::MIN, 7, -5, 1, -1].map(|row| directory.participant(row));
        let rows: Vec<i32> = canonical_order(shuffled).into_iter().map(|id| id.legacy_row().unwrap()).collect();
        assert_eq!(rows, ROWS);
        assert!(canonical_order([]).is_empty());
    }

    #[test]
    fn the_canonical_comparison_agrees_with_the_rows() {
        let directory = Directory::build();
        for a in ROWS {
            for b in ROWS {
                assert_eq!(canonical_cmp(&directory.participant(a), &directory.participant(b)), a.cmp(&b));
            }
        }
    }
}
