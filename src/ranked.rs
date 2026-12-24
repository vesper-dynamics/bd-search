//! Stable bounded selection. Callers own the source, clock and cancellation.
use crate::Match;

/// Keep at most N best row IDs with insertion-order ties, without copying rows.
#[derive(Debug, Default)]
pub struct Ranked<const N: usize> {
    hits: Vec<(usize, Match)>,
    total: usize,
}
impl<const N: usize> Ranked<N> {
    /// Offer one matching row. Use a fresh accumulator for each query.
    pub fn offer(&mut self, id: usize, hit: Match) {
        self.total += 1;
        let at = self.hits.partition_point(|(_, m)| m.cost <= hit.cost);
        if at < N {
            self.hits.insert(at, (id, hit));
            self.hits.truncate(N);
        }
    }
    /// All observed matches including those outside the retained window.
    pub fn total(&self) -> usize {
        self.total
    }
    /// Best rows seen so far, in presentation order.
    pub fn hits(&self) -> &[(usize, Match)] {
        &self.hits
    }
}
