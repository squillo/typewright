//! `Command`: what the command line asks the tool to do.
//!
//! Revision History
//! - 2026-10-28T09:00:00Z @AI(PRD-875-EXT P14 phase 4): NEW.

/// One command of `typewright-mutate`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
  /// Print the gate table (the same text as `mutate-all.sh --list`).
  List,
  /// Check every selected mutant's fragment, run nothing.
  Preflight,
  /// Run the selected gates, serving what the ledger already knows.
  Run,
  /// Say whether a mutation may still be live (a journal entry is pending); exit 6 if so.
  Pending,
  /// Put every file back from the journal.
  Recover,
  /// Remove old or unreadable ledger records (a dry run unless told otherwise).
  Prune,
  /// Compare the verdicts in two gate output files, mutant by mutant.
  Compare(std::path::PathBuf, std::path::PathBuf),
}
