//! `JournalEntry`: one file that is currently mutated, and the bytes to put back.
//!
//! The journal exists because no in-process mechanism survives every way a run can end. A `Drop` guard covers a
//! normal return and a panic; a signal handler would cover Ctrl-C; NOTHING in the process covers `kill -9`, an
//! out-of-memory kill or a power cut, and those are exactly the ways an hours-long run on a shared machine ends.
//! The journal is written BEFORE the file is touched, so whatever ends the run, the next start finds the original
//! bytes and puts them back.
//!
//! Revision History
//! - 2026-10-26T08:30:00Z @AI(typewright-v1 P14 phase 2): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A pending (not yet restored) mutation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalEntry {
  /// The entry's id (the stem of its two files).
  pub id: std::string::String,
  /// The file that was mutated.
  pub target: std::path::PathBuf,
  /// The file's bytes before the mutation, exactly.
  pub original: std::vec::Vec<u8>,
}
