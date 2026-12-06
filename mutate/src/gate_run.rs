//! `GateRun`: what `run_row` needs to run one mutant of one gate, gathered once per gate.
//!
//! Revision History
//! - 2026-10-28T11:30:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
