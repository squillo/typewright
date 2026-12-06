//! `RowStep`: what one mutant's turn decided: carry on with this outcome, or stop the gate.
//!
//! Revision History
//! - 2026-10-28T11:30:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The result of running one row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowStep {
  /// The row has an outcome; the gate continues.
  Done(crate::row_outcome::RowOutcome),
  /// The gate stops here with this exit, and nothing more is recorded.
  Stop(crate::gate_exit::GateExit),
}
