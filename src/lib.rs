//! Match borrowed text without choosing a source or authorizing a read.
//! Costs order matches within one query. Only similarity has percentage units.
#![deny(missing_docs)]
mod fuzzy;
mod matcher;
mod query;
mod ranked;
mod scan;

pub use scan::Scan;

pub use matcher::{fuzzy_cost, fuzzy_match};
pub use query::Query;
pub use ranked::Ranked;

/// Location and rank of the best matching alternative.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Match {
    /// Smaller means a tighter, earlier match.
    pub cost: usize,
    /// Byte offset for positioning a local excerpt.
    pub anchor: usize,
    /// Lowest word similarity among explicit threshold terms.
    pub similarity: Option<u8>,
}

mod find;
pub use find::{Find, Progress};
