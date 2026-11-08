//! `Command`: what the command line asks the tool to do.
//!
//! Revision History
//! - 2026-10-28T09:00:00Z @AI(PRD-875-EXT P14 phase 4): NEW.
//! - 2026-11-06T19:44:36Z @AI(PRD-875-EXT P14 phase 5, lane L5): ADDED `ReceiptWrite` and `ReceiptVerify` (LAST, after `Compare`), the two verbs of the mutation receipt; no existing variant moved.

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
  /// Write the mutation receipt (`receipt write`): measure the tree, take every kill from the ledger and the bash
  /// output, and put the sealed file where `--receipt` says (`receipt::FILE` at the repository root by default).
  ReceiptWrite,
  /// Check the mutation receipt against the tree (`receipt verify`) without running any judge; exit 0 only when the
  /// receipt is exactly what `receipt write` would produce for this tree.
  ReceiptVerify,
}
