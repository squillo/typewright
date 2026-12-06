//! `MutantContext`: where and how one mutant is run.
//!
//! Revision History
//! - 2026-10-26T08:45:00Z @AI(typewright-v1 P14 phase 2): NEW.
//! - 2026-11-28T01:24:59Z @AI(typewright-v1 SPD-3, on the owner's ruling "Two-stage judge"): `first`, the judge's first stage, appended last.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Everything `run_mutant` needs besides the row.
#[derive(Debug, Clone, Copy)]
pub struct MutantContext<'a> {
  /// The repository root: a row's `file` is relative to it.
  pub repository: &'a std::path::Path,
  /// The directory `cargo test` runs in (the gate's cargo root).
  pub directory: &'a std::path::Path,
  /// The judge's extra arguments.
  pub flags: &'a [std::string::String],
  /// Environment variables added for the judge.
  pub environment: &'a [(std::string::String, std::string::String)],
  /// How long the judge may run before it is stopped.
  pub timeout: std::time::Duration,
  /// The recovery journal's directory.
  pub journal: &'a std::path::Path,
  /// The judge's first stage (`Gate.first`), run before `flags`; empty means one stage.
  pub first: &'a [std::string::String],
}
