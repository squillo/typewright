//! `SourcePosition`: a line and column in a script's text, as the parser counts them.
//!
//! Both are 1-based, the parser's own numbering, so a verdict's position can be read against an editor.
//! A position is a diagnostic for a human; no consumer should branch on its value.
//!
//! Revision History
//! - 2026-10-23T20:50:00Z @AI(PRD-875-EXT P4): NEW.

/// Where in a script's text a fault was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourcePosition {
  /// The line, counting from 1.
  pub line: u32,
  /// The column, counting from 1.
  pub column: u32,
}
