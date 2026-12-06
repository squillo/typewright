//! `Options`: the flags of the command line, with their defaults.
//!
//! Which flags a command accepts is decided in `parse_arguments`; this is only where they land.
//!
//! Revision History
//! - 2026-10-28T09:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-11-06T19:44:36Z @AI(typewright-v1 P14 phase 5, lane L5): ADDED `receipt` and `bash_output` (LAST fields, after `older_than_days`), for `receipt write|verify`; both default to none.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
  /// The mutation receipt file (`--receipt`); `receipt::FILE` at the repository root when absent.
  pub receipt: std::option::Option<std::path::PathBuf>,
  /// The bash tool's output file for the gate it judges (`--bash-output`); NO default (a defaulted file could be a
  /// stale one left by an earlier run), so `receipt write` without it refuses.
  pub bash_output: std::option::Option<std::path::PathBuf>,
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
      receipt: std::option::Option::None,
      bash_output: std::option::Option::None,
    }
  }
}
