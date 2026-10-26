//! `Gate`: one mutation gate's definition.
//!
//! Revision History
//! - 2026-10-26T05:05:00Z @AI(PRD-875-EXT P14 phase 1): NEW.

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
  /// tree: a verdict is only about the tree it was measured on (SQUILLO_BOOK ch15 §119, §320, §329), so a cache
  /// key must cover every one of these and nothing narrower. The harness builds the crate by path.
  pub compiles: &'static [&'static str],
}
