//! `GateEntry`: one gate's line in the receipt.
//!
//! The field order is the column order of the receipt's `gate` line, so the encoder and the decoder read it the same
//! way, and a new column is a new field appended LAST (the design book ch15 §172).
//!
//! Revision History
//! - 2026-11-06T19:42:55Z @AI(typewright-v1 P14 phase 5): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// What the receipt says about one gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateEntry {
  /// The gate's name, exactly as in the gate table.
  pub name: std::string::String,
  /// The gate's mutant list file name, exactly as in the gate table.
  pub list: std::string::String,
  /// The SHA-256 of the raw bytes of the list file, comments and notes included.
  pub list_digest: crate::key::Key,
  /// The gate's base key: the digest of everything its verdicts depend on besides the row.
  pub base: crate::key::Key,
  /// How many mutants the list holds.
  pub rows: usize,
  /// How many of them the list says the suite kills (rows with no note).
  pub killed: usize,
  /// How many of them the list says are expected to survive (rows with a note).
  pub expected: usize,
  /// Who judged the gate.
  pub judged_by: crate::judged_by::JudgedBy,
  /// The digest of the gate's rows, in list order (`row_digest`).
  pub row_digest: crate::key::Key,
}
