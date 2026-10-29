//! `GateRun`: what `run_row` needs to run one mutant of one gate, gathered once per gate.
//!
//! Revision History
//! - 2026-10-28T11:30:00Z @AI(PRD-875-EXT P14 phase 4): NEW.

/// The fixed part of running a gate's mutants.
#[derive(Debug, Clone, Copy)]
pub struct GateRun<'a> {
  /// The run's settings.
  pub settings: &'a crate::run_settings::RunSettings,
  /// The gate.
  pub gate: &'a crate::gate::Gate,
  /// The gate's inputs as measured before its first mutant.
  pub measured: &'a crate::measured_gate::MeasuredGate,
  /// How a single mutant is run.
  pub context: crate::mutant_context::MutantContext<'a>,
}
