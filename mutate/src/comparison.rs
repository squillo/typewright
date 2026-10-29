//! `Comparison`: the result of comparing two gate outputs mutant by mutant.
//!
//! Revision History
//! - 2026-10-28T10:10:00Z @AI(PRD-875-EXT P14 phase 4): NEW.

/// How many mutants were compared and which ones differ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comparison {
  /// Mutants named in either output.
  pub compared: usize,
  /// Those the outputs disagree about, in the order they appear (the first output's, then the second's extras).
  pub differences: std::vec::Vec<crate::difference::Difference>,
}
