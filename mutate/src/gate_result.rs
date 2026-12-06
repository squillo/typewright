//! `GateResult`: how one gate of a run ended, for the run's closing summary.
//!
//! Revision History
//! - 2026-10-28T13:30:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One gate's outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateResult {
  /// The gate's name.
  pub name: std::string::String,
  /// How it ended.
  pub exit: crate::gate_exit::GateExit,
  /// The `== N mutants: ...` line it printed, if it got that far.
  pub summary: std::option::Option<std::string::String>,
}
