//! `Gate`: one mutation gate's definition.
//!
//! Revision History
//! - 2026-10-26T05:05:00Z @AI(typewright-v1 P14 phase 1): NEW.
//! - 2026-10-28T00:10:00Z @AI(typewright-v1 P14 phase 3): `reads`, the data directories a judge reads (the oracle's corpora), which `compiles` cannot cover.
//! - 2026-11-28T01:24:59Z @AI(typewright-v1 SPD-3, on the owner's ruling "Two-stage judge"): `first`, the judge's first stage (`staged_judge`), appended last.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A gate: a mutant list, the cargo root it is judged in, and the judge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gate {
  /// The gate's name (`--only` selects by it).
  pub name: &'static str,
  /// The mutant list's file name, in `scripts/`.
  pub list: &'static str,
  /// The cargo root the judge runs in, relative to the repository root (`.` is the crate itself).
  pub root: &'static str,
  /// The extra arguments to `cargo test` (the judge's test targets and features); empty means every test.
  pub flags: &'static [&'static str],
  /// The scheduling lane.
  pub lane: crate::lane::Lane,
  /// The cargo roots whose sources the judge BUILDS, relative to the repository root. This is the gate's input
  /// tree: a verdict is only about the tree it was measured on (the design book ch15 §119, §320, §329), so a cache
  /// key must cover every one of these and nothing narrower. The harness builds the crate by path.
  pub compiles: &'static [&'static str],
  /// The environment variables whose VALUE is a directory of data the judge reads (not source: a corpus the tests
  /// are given). The key covers what those directories hold, because a tree hash over `compiles` cannot see it.
  /// A scan test (`tests/parity_reads.rs`) fails if a judged source reads a variable that is not declared here.
  pub reads: &'static [&'static str],
  /// The judge's FIRST STAGE: the complete arguments to `cargo test` of a run made before `flags`; empty means the
  /// judge has one stage. When that run names a failing test it is the row's verdict and `flags` never runs; anything
  /// else (a pass, a crash, a time-out, a compile error) hands the row to `flags`, unchanged (`staged_judge`). A first
  /// stage is its judge's flags with every `--test NAME` pair taken out (its `--lib` under the judge's own features and
  /// test arguments; a test in `gates.rs` checks), which `flags` builds the same way and runs first, stopping after it
  /// when it fails, so a kill here names exactly the tests `flags` would. The bash tool judges in one stage, and
  /// `--list` does not show this.
  pub first: &'static [&'static str],
}
