//! `SelectorError`: a selector the harness's DOM host does not implement.
//!
//! The host implements a small, exact grammar (tag, `*`, `[attr]`, `[attr=value]`, and the descendant
//! combinator). Anything else is REFUSED with its position, never matched loosely: a selector that
//! silently matched nothing (or too much) would turn a missing feature into a wrong answer.
//!
//! Revision History
//! - 2026-10-23T15:32:06Z @AI(PRD-875-EXT P1): NEW.

/// A selector outside the implemented grammar.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SelectorError {
  /// The selector is empty or only whitespace.
  #[error("the selector is empty")]
  Empty,
  /// A character or construct the grammar does not implement.
  #[error("unsupported selector {selector:?} at byte {at}: {what}")]
  Unsupported {
    /// The whole selector as written.
    selector: std::string::String,
    /// The byte offset of the construct.
    at: usize,
    /// What was found there.
    what: std::string::String,
  },
}
