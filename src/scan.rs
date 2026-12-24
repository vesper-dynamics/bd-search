//! Cooperative, bounded ranking over an immutable row snapshot.
//! The owner decides when to yield and can discard the scan on query changes.
use crate::{Match, Query, Ranked};

/// A borrowed, resumable scan. Only the best N row indices and scores are retained.
pub struct Scan<'a, T, const N: usize> {
    query: &'a Query,
    rows: &'a [T],
    next: usize,
    ranked: Ranked<N>,
}

impl<'a, T: AsRef<str>, const N: usize> Scan<'a, T, N> {
    /// Bind a compiled filter to a fixed snapshot. A new query needs a fresh scan.
    pub fn new(query: &'a Query, rows: &'a [T]) -> Self {
        Self {
            query,
            rows,
            next: 0,
            ranked: Ranked::default(),
        }
    }

    /// Visit at most `limit` rows, checking cancellation before each row.
    /// Returns true only after processing the entire snapshot. A cancelled
    /// scan can be resumed without duplicating results or skipping an input.
    pub fn advance(&mut self, limit: usize, mut cancelled: impl FnMut() -> bool) -> bool {
        let end = self.next.saturating_add(limit).min(self.rows.len());
        while self.next < end && !cancelled() {
            if let Some(found) = self.query.find(self.rows[self.next].as_ref()) {
                self.ranked.offer(self.next, found);
            }
            self.next += 1;
        }
        self.next == self.rows.len()
    }

    /// Number of rows examined, including nonmatches.
    pub fn examined(&self) -> usize {
        self.next
    }

    /// All matches encountered so far, including those outside the retained window.
    pub fn matched(&self) -> usize {
        self.ranked.total()
    }

    /// Best rows so far. A later chunk may displace a result.
    pub fn hits(&self) -> &[(usize, Match)] {
        self.ranked.hits()
    }
}
