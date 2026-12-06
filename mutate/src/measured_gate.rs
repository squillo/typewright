//! `MeasuredGate`: what is known about a gate's inputs before its first mutant.
//!
//! Revision History
//! - 2026-10-28T11:30:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A gate's measured inputs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeasuredGate {
  /// The hash of each cargo root the judge compiles, as measured before the first mutant. The torn-tree guard compares against it.
  pub roots: std::vec::Vec<(std::string::String, crate::key::Key)>,
  /// The gate's base key (`gate_base`): every mutant's key is this plus its edit.
  pub base: crate::key::Key,
}
