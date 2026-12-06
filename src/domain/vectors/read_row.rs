//! `ReadRow`: one requested read and the value it found.
//!
//! An outcome's values are rows in the order the session's `reads` asked for them, each carrying
//! its own path, so a missing or reordered read is visible in a comparison rather than shifting
//! every later value by one.
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(typewright-v1 W0-A): NEW. `path`, `value`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One read: the path asked for and the value found there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadRow {
  /// The path that was read.
  pub path: crate::domain::vectors::global_path::GlobalPath,
  /// What it held when the session ended.
  pub value: crate::domain::vectors::read_value::ReadValue,
}
