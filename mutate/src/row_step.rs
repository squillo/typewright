//! `RowStep`: what one mutant's turn decided: carry on with this outcome, or stop the gate.
//!
//! Revision History
//! - 2026-10-28T11:30:00Z @AI(PRD-875-EXT P14 phase 4): NEW.

/// The result of running one row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowStep {
  /// The row has an outcome; the gate continues.
  Done(crate::row_outcome::RowOutcome),
  /// The gate stops here with this exit, and nothing more is recorded.
  Stop(crate::gate_exit::GateExit),
}
