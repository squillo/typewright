//! `Position`: where one occurrence of a fragment sits in a file.
//!
//! Revision History
//! - 2026-10-26T04:50:00Z @AI(typewright-v1 P14 phase 1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
