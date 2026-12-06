//! `RowOutcome`: what happened to one row of a gate: it was run, it was served from the ledger, or a served kill was run again.
//!
//! Revision History
//! - 2026-10-28T10:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
