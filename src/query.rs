//! Compile each term once. A failed edit must never broaden a query silently.
use super::{Match, matcher::Pattern};
use std::ops::Range;

#[derive(Debug)]
struct Term {
    exclude: bool,
    pattern: Pattern,
}

/// Space-separated terms within alternatives separated by a standalone pipe.
pub struct Query {
    groups: Vec<Vec<Term>>,
    scratch: std::cell::LazyCell<std::cell::RefCell<crate::fuzzy::Scratch>>,
}

impl Query {
    /// Parse a bounded expression. An empty filter lists everything.
    /// Use an apostrophe for a substring, ! to exclude, ^ or $ to anchor,
    /// re: for a regex or ~80 followed by a word for edit similarity.
    pub fn parse(input: &str) -> Result<Self, &'static str> {
        if input.len() > 1024 {
            return Err("filter exceeds 1024 bytes");
        }
        let mut groups = Vec::new();
        let mut group = Vec::new();
        let mut words = input.split_whitespace();
        while let Some(word) = words.next() {
            if word == "|" {
                if group.is_empty() {
                    return Err("missing alternative");
                }
                groups.push(std::mem::take(&mut group));
                if groups.len() == 8 {
                    return Err("at most eight alternatives");
                }
                continue;
            }
            if group.len() == 16 {
                return Err("at most 16 terms per alternative");
            }
            let exclude = word.starts_with('!');
            let mut term = word.strip_prefix('!').unwrap_or(word);
            let mut percent = None;
            if let Some(raw) = term.strip_prefix('~') {
                percent = Some(
                    raw.parse::<u8>()
                        .ok()
                        .filter(|v| (1..=100).contains(v))
                        .ok_or("expected ~1 through ~100")?,
                );
                term = words.next().ok_or("missing similarity word")?;
            }
            group.push(Term {
                exclude,
                pattern: Pattern::parse(term, percent)?,
            });
        }
        if !groups.is_empty() && group.is_empty() {
            return Err("missing alternative");
        }
        groups.push(group);
        Ok(Self {
            groups,
            scratch: Default::default(),
        })
    }

    /// Best qualifying alternative, without allocating highlight ranges.
    pub fn find(&self, row: &str) -> Option<Match> {
        // As the user starts typing, one positive term is the whole
        // expression. Its score, anchor and similarity are already final.
        if let [group] = self.groups.as_slice()
            && let [
                Term {
                    exclude: false,
                    pattern,
                },
            ] = group.as_slice()
        {
            return pattern.find(&self.scratch, row, None);
        }
        self.best(row).map(|(m, _)| m)
    }

    /// Positive matches in original UTF-8 byte coordinates, sorted by start.
    /// Only call for visible rows. Ranges can overlap.
    pub fn highlights(&self, row: &str) -> Vec<Range<usize>> {
        let mut ranges = Vec::new();
        if let Some((_, terms)) = self.best(row) {
            for term in terms.iter().filter(|t| !t.exclude) {
                term.pattern.find(&self.scratch, row, Some(&mut ranges));
            }
        }
        ranges.sort_by_key(|r| r.start);
        ranges
    }

    fn best(&self, row: &str) -> Option<(Match, &[Term])> {
        self.groups
            .iter()
            .filter_map(|terms| {
                let mut hit = Match::default();
                let mut first = None;
                for term in terms {
                    let found = term.pattern.find(&self.scratch, row, None);
                    if term.exclude {
                        if found.is_some() {
                            return None;
                        }
                        continue;
                    }
                    let m = found?;
                    first.get_or_insert(m.anchor);
                    hit.cost = hit.cost.saturating_add(m.cost);
                    if let Some(n) = m.similarity {
                        hit.similarity = Some(hit.similarity.unwrap_or(100).min(n));
                    }
                }
                hit.anchor = first.unwrap_or_default();
                Some((hit, terms.as_slice()))
            })
            .min_by_key(|(m, _)| m.cost)
    }
}
