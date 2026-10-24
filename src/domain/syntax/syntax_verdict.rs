//! `SyntaxVerdict`: whether a script parses, and if not, why.
//!
//! Closed and two-valued: a script parses or it does not. There is no "unknown": a check that could not
//! run to a decision reports `Invalid`, never `Valid`, so a verdict of `Valid` always means the parser
//! accepted the whole text.
//!
//! Revision History
//! - 2026-10-23T20:50:00Z @AI(PRD-875-EXT P4): NEW.

/// The parse-only check's answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyntaxVerdict {
  /// The whole text parsed under the requested grammar, early errors included.
  Valid,
  /// The text does not parse under the requested grammar.
  Invalid(crate::domain::syntax::syntax_fault::SyntaxFault),
}

impl SyntaxVerdict {
  /// Whether the script parsed.
  pub fn is_valid(&self) -> bool {
    std::matches!(self, SyntaxVerdict::Valid)
  }
}
