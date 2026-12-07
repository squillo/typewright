//! `GateFacts`: what one gate measures as, on the tree in front of us.
//!
//! The receipt is checked against facts, never against the file system: `measure_receipt_facts` is the one edge
//! that reads the tree and the list, and everything after it is a pure comparison. `rows` is built once per gate, in
//! list order, as `(label, mutant_key(base, row), RowVerdict::of(row))`.
//!
//! Revision History
//! - 2026-11-06T19:42:55Z @AI(typewright-v1 P14 phase 5): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-07T16:34:41Z @AI(typewright-v1 REFUSED record, on the owner's ruling "Add refusal record (Recommended)"): `refusals`, appended last: the declared refusals a receipt must name evidence for.

/// The measured facts of one gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateFacts {
  /// The gate's name.
  pub name: std::string::String,
  /// The gate's list file name.
  pub list: std::string::String,
  /// The SHA-256 of the raw bytes of the list file.
  pub list_digest: crate::key::Key,
  /// The gate's base key, as `measure_gate` computed it.
  pub base: crate::key::Key,
  /// Every row of the list in order: label, key under `base`, and the verdict the list gives it.
  pub rows: std::vec::Vec<(
    std::string::String,
    crate::key::Key,
    crate::row_verdict::RowVerdict,
  )>,
  /// The hash of the single measured root, for the bash-judged gate only; `None` for every other gate.
  pub tree: std::option::Option<crate::key::Key>,
  /// The rows whose note declares a refusal, in list order: label, key under `base`, and the declared refusal.
  pub refusals: std::vec::Vec<(
    std::string::String,
    crate::key::Key,
    crate::refusal::Refusal,
  )>,
}
