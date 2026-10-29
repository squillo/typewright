//! `MeasuredGate`: what is known about a gate's inputs before its first mutant.
//!
//! Revision History
//! - 2026-10-28T11:30:00Z @AI(PRD-875-EXT P14 phase 4): NEW.

/// A gate's measured inputs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeasuredGate {
  /// The hash of each cargo root the judge compiles, as measured before the first mutant. The torn-tree guard compares against it.
  pub roots: std::vec::Vec<(std::string::String, crate::key::Key)>,
  /// The gate's base key (`gate_base`): every mutant's key is this plus its edit.
  pub base: crate::key::Key,
}
