//! One reusable Nucleo scratch space per compiled query. Disable optional
//! grapheme folding so returned indices name Unicode scalars consistently.
//! The display layer paints whole graphemes around those byte positions.
use crate::Match;
use nucleo_matcher::{
    Matcher, Utf32Str,
    pattern::{Atom, AtomKind, CaseMatching, Normalization},
};
use std::ops::Range;

#[derive(Default)]
pub(super) struct Scratch {
    matcher: Matcher,
    chars: Vec<char>,
    positions: Vec<u32>,
}

pub(super) fn compile(text: &str) -> Atom {
    Atom::new(
        text,
        CaseMatching::Ignore,
        Normalization::Never,
        AtomKind::Fuzzy,
        false,
    )
}

impl Scratch {
    pub fn find(
        &mut self,
        atom: &Atom,
        row: &str,
        ranges: Option<&mut Vec<Range<usize>>>,
    ) -> Option<Match> {
        if row.len() > u32::MAX as usize {
            return None;
        }
        self.positions.clear();
        let text = Utf32Str::new(row, &mut self.chars);
        let score = atom.indices(text, &mut self.matcher, &mut self.positions)?;
        let first = *self.positions.first()? as usize;
        let anchor = if row.is_ascii() {
            first
        } else {
            row.char_indices().nth(first)?.0
        };
        if let Some(out) = ranges {
            let mut pending = self.positions.iter().copied().peekable();
            for (i, (byte, g)) in row.char_indices().enumerate() {
                if pending.peek() == Some(&(i as u32)) {
                    out.push(byte..byte + g.len_utf8());
                    pending.next();
                    if pending.peek().is_none() {
                        break;
                    }
                }
            }
        }
        // Normalize by the number of matched scalars before comparing OR
        // alternatives, so longer query words get no automatic advantage.
        let per_char = usize::from(score) * 64 / self.positions.len();
        // A delimiter bonus alone can rank "d---k---r" above "docker".
        // Limit that effect when letters are spread across a long span.
        let span = *self.positions.last()? as usize + 1 - first;
        let gaps = span.saturating_sub(self.positions.len());
        let cost = (4096usize.saturating_sub(per_char) + gaps.min(128) * 128) * 16 + anchor.min(15);
        Some(Match {
            cost,
            anchor,
            similarity: None,
        })
    }
}
