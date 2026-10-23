//! `ReadRow`: one requested read and the value it found.
//!
//! An outcome's values are rows in the order the session's `reads` asked for them, each carrying
//! its own path, so a missing or reordered read is visible in a comparison rather than shifting
//! every later value by one.
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(PRD-875 W0-A): NEW. `path`, `value`.

/// One read: the path asked for and the value found there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadRow {
  /// The path that was read.
  pub path: crate::domain::vectors::global_path::GlobalPath,
  /// What it held when the session ended.
  pub value: crate::domain::vectors::read_value::ReadValue,
}
