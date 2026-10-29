//! `RowOutcome`: what happened to one row of a gate: it was run, it was served from the ledger, or a served kill was run again.
//!
//! Revision History
//! - 2026-10-28T10:00:00Z @AI(PRD-875-EXT P14 phase 4): NEW.

/// How one mutant's verdict came to be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowOutcome {
  /// The mutant was run now.
  Ran(crate::verdict::Verdict),
  /// A kill recorded earlier was served; these are the tests it names. Nothing ran.
  Served(std::vec::Vec<std::string::String>),
  /// A served kill was chosen for re-verification, run again, and died again; these are the tests that failed now.
  Reverified(std::vec::Vec<std::string::String>),
}
