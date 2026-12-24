//! Retain original byte offsets even when matching across multibyte characters.
use crate::Match;
use regex::{Regex, RegexBuilder};
use std::ops::Range;

/// Return the subsequence cost, ignoring ASCII case.
pub fn fuzzy_cost(needle: &str, row: &str) -> Option<usize> {
    fuzzy_match(needle, row).map(|(cost, _)| cost)
}

/// Match a nonempty ordered subsequence. Return cost and starting byte.
/// Prefer a contiguous run even when a scattered match starts earlier.
pub fn fuzzy_match(needle: &str, row: &str) -> Option<(usize, usize)> {
    if needle.is_empty() {
        return None;
    }
    let mut chars = row.char_indices().enumerate();
    let mut first = None;
    let mut last = 0;
    let mut count = 0;
    for c in needle.chars() {
        let (i, (byte, _)) = chars.find(|(_, (_, h))| h.eq_ignore_ascii_case(&c))?;
        first.get_or_insert((i, byte));
        last = i;
        count += 1;
    }
    let (start, byte) = first?;
    let gaps = last + 1 - start - count;
    if gaps > 0
        && let Some(pos) = substring(&row[byte..], needle)
    {
        return Some((start + row[byte..byte + pos].chars().count(), byte + pos));
    }
    Some((start + gaps * 3, byte))
}

fn substring(row: &str, term: &str) -> Option<usize> {
    if term.is_empty() {
        return None;
    }
    row.as_bytes()
        .windows(term.len())
        .position(|s| s.eq_ignore_ascii_case(term.as_bytes()))
}

#[derive(Debug)]
pub(super) enum Pattern {
    Fuzzy(nucleo_matcher::pattern::Atom),
    Literal(String),
    Prefix(String),
    Suffix(String),
    Whole(String),
    Regex(Regex),
    Similar(String, u8),
}

impl Pattern {
    pub fn parse(input: &str, threshold: Option<u8>) -> Result<Self, &'static str> {
        if let Some(percent) = threshold {
            if input.is_empty()
                || input.len() > 64
                || !input.chars().all(|c| c.is_alphanumeric() || c == '_')
            {
                return Err("expected one word of at most 64 bytes after ~PERCENT");
            }
            return Ok(Self::Similar(input.to_ascii_lowercase(), percent));
        }
        let bare = |s: &str| {
            if s.is_empty() {
                Err("missing search term")
            } else {
                Ok(s.to_owned())
            }
        };
        if let Some(term) = input.strip_prefix("re:") {
            return RegexBuilder::new(&bare(term)?)
                .size_limit(256 * 1024)
                .dfa_size_limit(256 * 1024)
                .build()
                .map(Self::Regex)
                .map_err(|_| "invalid or oversized regex");
        }
        if let Some(term) = input.strip_prefix('\'') {
            return Ok(Self::Literal(bare(term)?));
        }
        if let Some(term) = input.strip_prefix('^') {
            return if let Some(word) = term.strip_suffix('$') {
                Ok(Self::Whole(bare(word)?))
            } else {
                Ok(Self::Prefix(bare(term)?))
            };
        }
        if let Some(term) = input.strip_suffix('$') {
            return Ok(Self::Suffix(bare(term)?));
        }
        Ok(Self::Fuzzy(crate::fuzzy::compile(&bare(input)?)))
    }

    pub fn find(
        &self,
        scratch: &std::cell::LazyCell<std::cell::RefCell<crate::fuzzy::Scratch>>,
        row: &str,
        mut highlights: Option<&mut Vec<Range<usize>>>,
    ) -> Option<Match> {
        let mut result = Match::default();
        let span = match self {
            Self::Fuzzy(term) => return scratch.borrow_mut().find(term, row, highlights),
            Self::Literal(term) => {
                let i = substring(row, term)?;
                i..i + term.len()
            }
            Self::Prefix(term) => row
                .get(..term.len())?
                .eq_ignore_ascii_case(term)
                .then_some(0..term.len())?,
            Self::Suffix(term) => {
                let i = row.len().checked_sub(term.len())?;
                row.get(i..)?
                    .eq_ignore_ascii_case(term)
                    .then_some(i..row.len())?
            }
            Self::Whole(term) => row.eq_ignore_ascii_case(term).then_some(0..row.len())?,
            Self::Regex(regex) => regex.find(row)?.range(),
            Self::Similar(term, threshold) => {
                let (percent, span) = closest(term, row, *threshold)?;
                result.similarity = Some(percent);
                result.cost = usize::from(100 - percent) * 65537;
                span
            }
        };
        result.anchor = span.start;
        result.cost += span.start;
        if let Some(ranges) = highlights.take() {
            ranges.push(span)
        }
        Some(result)
    }
}

// Compare whole words only. Skip lengths that cannot reach the threshold
// even if every character of the shorter word matched.
fn closest(term: &str, row: &str, minimum: u8) -> Option<(u8, Range<usize>)> {
    let mut best = None;
    let mut floor = minimum;
    let n = term.chars().count();
    let mut offset = 0;
    for word in row.split_inclusive(|c: char| !c.is_alphanumeric() && c != '_') {
        let start = offset;
        offset += word.len();
        let word = word.trim_end_matches(|c: char| !c.is_alphanumeric() && c != '_');
        let m = word.chars().count();
        if m == 0 || m.min(n) * 100 < usize::from(floor) * m.max(n) {
            continue;
        }
        let diff = strsim::levenshtein(term, &word.to_ascii_lowercase());
        let score = ((m.max(n) - diff) * 100 / m.max(n)) as u8;
        if score >= floor {
            best = Some((score, start..start + word.len()));
            if score == 100 {
                break;
            }
            floor = score + 1;
        }
    }
    best
}
