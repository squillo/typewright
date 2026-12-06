//! `SelectorError`: a selector the harness's DOM host does not implement.
//!
//! The host implements a small, exact grammar (tag, `*`, `[attr]`, `[attr=value]`, and the descendant
//! combinator). Anything else is REFUSED with its position, never matched loosely: a selector that
//! silently matched nothing (or too much) would turn a missing feature into a wrong answer.
//!
//! Revision History
//! - 2026-10-23T15:32:06Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
