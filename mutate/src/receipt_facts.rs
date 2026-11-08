//! `Facts`: what the whole tree measures as, one `GateFacts` per gate.
//!
//! The input of `receipt_verify` and `receipt_build`: the receipt is written from these and checked against them.
//!
//! Revision History
//! - 2026-11-06T19:42:55Z @AI(PRD-875-EXT P14 phase 5): NEW.

/// The measured facts of a tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts {
  /// The orchestrator's own identity, as `instrument_for` gives it now.
  pub instrument: crate::key::Key,
  /// The digest of the repository root's toolchain text, as measured now.
  pub toolchain: crate::key::Key,
  /// One entry per gate, in the gate table's order.
  pub gates: std::vec::Vec<crate::gate_facts::GateFacts>,
}
