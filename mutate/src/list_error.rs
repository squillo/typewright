//! `ListError`: every way a mutant list can be wrong, as a value the caller can print or test.
//!
//! The bash tool silently tolerated several of these (a row with an empty column shifted its fields, an
//! occurrence of 0 applied nothing, a repeated label was run twice). Each is a refusal here, because a mutant
//! that tests nothing is a gate that reports on nothing.
//!
//! Revision History
//! - 2026-10-26T04:40:00Z @AI(typewright-v1 P14 phase 1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A mutant list that cannot be used as written.
#[derive(thiserror::Error, Debug, Clone, PartialEq, Eq)]
pub enum ListError {
  /// A row has fewer than the six tab-separated columns.
  #[error(
    "line {line}: a mutant row has {found} tab-separated column(s), wanted 6 (label, file, old, new, occurrence, note)"
  )]
  TooFewColumns {
    /// The 1-based line number.
    line: usize,
    /// How many columns the row has.
    found: usize,
  },
  /// A column is empty (use `1` for the occurrence and `-` for no note).
  #[error(
    "line {line}: column {column} ({name}) is empty; use `1` for the occurrence and `-` for no note"
  )]
  EmptyColumn {
    /// The 1-based line number.
    line: usize,
    /// The 1-based column number.
    column: usize,
    /// The column's name.
    name: &'static str,
  },
  /// The occurrence is not a whole number of at least 1.
  #[error("line {line}: the occurrence `{text}` is not a whole number of at least 1")]
  BadOccurrence {
    /// The 1-based line number.
    line: usize,
    /// The text that was given.
    text: std::string::String,
  },
  /// Two rows share a label.
  #[error("line {line}: the label `{label}` is already used on line {first}")]
  DuplicateLabel {
    /// The 1-based line number of the repeat.
    line: usize,
    /// The label.
    label: std::string::String,
    /// The 1-based line number of the first use.
    first: usize,
  },
  /// The list file could not be read.
  #[error("cannot read {path}: {reason}")]
  Unreadable {
    /// The path.
    path: std::string::String,
    /// Why.
    reason: std::string::String,
  },
}
