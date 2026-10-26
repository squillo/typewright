//! `Position`: where one occurrence of a fragment sits in a file.
//!
//! Revision History
//! - 2026-10-26T04:50:00Z @AI(PRD-875-EXT P14 phase 1): NEW.

/// A place in a text. `line` and `column` are 1-based; `column` counts BYTES in the line, as the file is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
  /// The line, counted from 1 and split on `\n` only (a `\r` stays part of its line, as the awk tool read it).
  pub line: usize,
  /// The byte column within the line, counted from 1.
  pub column: usize,
  /// The byte offset from the start of the whole text, counted from 0.
  pub offset: usize,
}
