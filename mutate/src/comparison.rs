//! `Comparison`: the result of comparing two gate outputs mutant by mutant.
//!
//! Revision History
//! - 2026-10-28T10:10:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// How many mutants were compared and which ones differ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comparison {
  /// Mutants named in either output.
  pub compared: usize,
  /// Those the outputs disagree about, in the order they appear (the first output's, then the second's extras).
  pub differences: std::vec::Vec<crate::difference::Difference>,
}
