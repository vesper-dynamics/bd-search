//! Cooperative, forward document search over virtual rows. No snapshot ownership.
use std::ops::Range;
/// One bounded search turn.
#[derive(Debug, PartialEq, Eq)]
pub enum Progress {
    /// Resume on a later turn.
    Pending,
    /// Match in original line and UTF-8 byte columns.
    Found(usize, Range<usize>),
    /// No remaining matches.
    End,
    /// The supplied revision changed. Discard the search.
    Stale,
}
/// Literal or query-based line search. A new request replaces the old cursor.
pub struct Find {
    revision: u64,
    row: usize,
    col: usize,
    len: usize,
    pattern: Pattern,
}
enum Pattern {
    Literal(String),
    Query(crate::Query),
}
impl Find {
    /// Start from a logical line and byte column. Whitespace remains literal.
    pub fn literal(
        revision: u64,
        len: usize,
        start: (usize, usize),
        needle: &str,
    ) -> Result<Self, &'static str> {
        if needle.is_empty() || needle.len() > 1024 || needle.contains(['\r', '\n']) {
            return Err("expected 1–1024 bytes on one line");
        }
        Ok(Self {
            revision,
            row: start.0,
            col: start.1,
            len,
            pattern: Pattern::Literal(needle.into()),
        })
    }
    /// Visit matching rows once, using the first highlight or a zero-width anchor.
    pub fn query(revision: u64, len: usize, row: usize, query: crate::Query) -> Self {
        Self {
            revision,
            len,
            row,
            col: 0,
            pattern: Pattern::Query(query),
        }
    }
    /// Examine at most limit rows. Drop the cursor to cancel. The host bounds line length.
    pub fn advance<'a>(
        &mut self,
        revision: u64,
        limit: usize,
        mut line: impl FnMut(usize) -> Option<&'a str>,
    ) -> Progress {
        if self.revision != revision {
            return Progress::Stale;
        }
        for _ in 0..limit {
            if self.row >= self.len {
                return Progress::End;
            }
            let row = self.row;
            let Some(s) = line(row) else {
                return Progress::Stale;
            };
            match &self.pattern {
                Pattern::Literal(needle) => {
                    if let Some(i) = s.get(self.col..).and_then(|tail| tail.find(needle)) {
                        let start = self.col + i;
                        self.col = start + needle.len();
                        return Progress::Found(row, start..self.col);
                    }
                }
                Pattern::Query(q) => {
                    if let Some(hit) = q.find(s) {
                        self.row += 1;
                        return Progress::Found(
                            row,
                            q.highlights(s)
                                .into_iter()
                                .next()
                                .unwrap_or(hit.anchor..hit.anchor),
                        );
                    }
                }
            }
            self.row += 1;
            self.col = 0;
        }
        if self.row >= self.len {
            Progress::End
        } else {
            Progress::Pending
        }
    }
}
