//! `RunSettings`: everything a run needs that is not the gate itself, resolved once.
//!
//! Paths are ABSOLUTE (`settings_for` is given an absolute repository): the journal records the path of every file it
//! protects, and a relative one would restore the wrong file if `recover` ran from another directory.
//!
//! Revision History
//! - 2026-10-28T11:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The resolved settings of one run.
#[derive(Debug, Clone)]
pub struct RunSettings {
  /// The repository root (absolute).
  pub repository: std::path::PathBuf,
  /// The ledger directory.
  pub ledger: std::path::PathBuf,
  /// The recovery journal's directory.
  pub journal: std::path::PathBuf,
  /// Where each gate's `.out` and `.exit` go.
  pub output: std::path::PathBuf,
  /// The run lock file.
  pub lock: std::path::PathBuf,
  /// How long one mutant (or baseline) may take.
  pub timeout: std::time::Duration,
  /// How many served kills to run again.
  pub reverify: usize,
  /// The orchestrator's own identity (`instrument_identity`).
  pub instrument: crate::key::Key,
  /// The relevant ambient environment (`ambient_environment`), already filtered.
  pub environment: std::vec::Vec<(std::string::String, std::string::String)>,
  /// The time of the run, in seconds since the Unix epoch.
  pub now_seconds: u64,
}
