//! `Options`: the flags of the command line, with their defaults.
//!
//! Which flags a command accepts is decided in `parse_arguments`; this is only where they land.
//!
//! Revision History
//! - 2026-10-28T09:00:00Z @AI(PRD-875-EXT P14 phase 4): NEW.

/// How long one mutant (and one baseline) may take before it is stopped, unless `--timeout` says otherwise.
pub const DEFAULT_TIMEOUT_SECONDS: u64 = 1800;
/// How old a record must be for `prune` to remove it, unless `--older-than` says otherwise.
pub const DEFAULT_OLDER_THAN_DAYS: u64 = 30;

/// The flags given, or their defaults.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
  /// The repository root (`--repository`); the current directory by default.
  pub repository: std::path::PathBuf,
  /// The ledger directory (`--ledger`); `<repository>/.gate/ledger` by default.
  pub ledger: std::option::Option<std::path::PathBuf>,
  /// Where each gate's `.out` and `.exit` go (`--output`); `<repository>/target/mutation` by default.
  pub output: std::option::Option<std::path::PathBuf>,
  /// The gate names asked for (`--only`); empty means every gate this tool runs.
  pub only: std::vec::Vec<std::string::String>,
  /// How many served kills to run again (`--reverify`).
  pub reverify: usize,
  /// The per-mutant time limit in seconds (`--timeout`).
  pub timeout_seconds: u64,
  /// Whether `prune` deletes (`--yes`) or only reports.
  pub yes: bool,
  /// The age in days at which `prune` removes a record (`--older-than`).
  pub older_than_days: u64,
}

impl std::default::Default for Options {
  fn default() -> Options {
    Options {
      repository: std::path::PathBuf::from("."),
      ledger: std::option::Option::None,
      output: std::option::Option::None,
      only: std::vec::Vec::new(),
      reverify: 0,
      timeout_seconds: DEFAULT_TIMEOUT_SECONDS,
      yes: false,
      older_than_days: DEFAULT_OLDER_THAN_DAYS,
    }
  }
}
