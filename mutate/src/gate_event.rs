//! `GateEvent`: what a gate tells the outside world as it runs, as DATA.
//!
//! The core (`run_gate`, `run_row`) emits these and never builds a line of text: a shell module (`render_event`)
//! turns each into the lines the drivers read. That keeps presentation out of the code that decides what is served,
//! run and recorded, so the instrument's identity (`instrument_identity`) can leave the presentation modules out
//! without any chance that one of them shapes a verdict (the owner's ruling D3, as the scan `parity_instrument` enforces).
//!
//! Revision History
//! - 2026-10-28T15:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One thing a gate reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateEvent {
  /// The gate has started: its list file and the cargo root its judge runs in.
  Header {
    /// The mutant list's file name.
    list: std::string::String,
    /// The cargo root, relative to the repository.
    root: std::string::String,
  },
  /// What the ledger answered for the gate's rows.
  Ledger {
    /// Kills served from the ledger.
    served: usize,
    /// Mutants that must run.
    run: usize,
    /// Records present and untrustworthy (among the ones that run).
    unreadable: usize,
  },
  /// One row's record was present and could not be believed.
  Unreadable {
    /// The mutant's label.
    label: std::string::String,
    /// Why.
    reason: std::string::String,
  },
  /// Every kill was served, so no baseline was run.
  BaselineSkipped,
  /// The unmutated tree passed the judge.
  BaselinePassed,
  /// The unmutated tree failed the judge; the last lines of its log.
  BaselineRed(std::vec::Vec<std::string::String>),
  /// One row finished.
  Row {
    /// The mutant's label.
    label: std::string::String,
    /// How its verdict came to be.
    outcome: crate::row_outcome::RowOutcome,
  },
  /// Every row is done: all the outcomes, for the closing lines.
  Summary(std::vec::Vec<(std::string::String, crate::row_outcome::RowOutcome)>),
  /// The tree changed while the gate ran: these roots.
  TreeChanged(std::vec::Vec<std::string::String>),
  /// A served kill, run again, did not die; the verdict it got instead.
  ReverifyFailed {
    /// The mutant's label.
    label: std::string::String,
    /// What it ran as.
    ran: crate::verdict::Verdict,
  },
  /// A record could not be written (the run goes on).
  RecordFailed {
    /// The mutant's label.
    label: std::string::String,
    /// Why.
    reason: std::string::String,
  },
}
