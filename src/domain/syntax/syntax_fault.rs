//! `SyntaxFault`: why a script does not parse, for a human to read.
//!
//! The `message` is the parser's own wording, so it is a DIAGNOSTIC and not a contract: it may change
//! with the parser's version, and no consumer may match on its text (SQUILLO_BOOK ch15 §1, data contracts
//! over string-matching). A consumer that needs to branch uses `SyntaxVerdict` alone.
//!
//! Revision History
//! - 2026-10-23T20:50:00Z @AI(PRD-875-EXT P4): NEW.

/// A script that does not parse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxFault {
  /// Where the parser stopped, when it says (an abrupt end of input has no position).
  pub position: std::option::Option<crate::domain::syntax::source_position::SourcePosition>,
  /// The parser's description of the fault.
  pub message: std::string::String,
}
