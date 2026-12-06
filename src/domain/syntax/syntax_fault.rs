//! `SyntaxFault`: why a script does not parse, for a human to read.
//!
//! The `message` is the parser's own wording, so it is a DIAGNOSTIC and not a contract: it may change
//! with the parser's version, and no consumer may match on its text (the design book ch15 §1, data contracts
//! over string-matching). A consumer that needs to branch uses `SyntaxVerdict` alone.
//!
//! Revision History
//! - 2026-10-23T20:50:00Z @AI(typewright-v1 P4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A script that does not parse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxFault {
  /// Where the parser stopped, when it says (an abrupt end of input has no position).
  pub position: std::option::Option<crate::domain::syntax::source_position::SourcePosition>,
  /// The parser's description of the fault.
  pub message: std::string::String,
}
