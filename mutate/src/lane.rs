//! `Lane`: which of the two scheduling lanes a gate belongs to.
//!
//! Revision History
//! - 2026-10-26T05:05:00Z @AI(PRD-875-EXT P14 phase 1): NEW.

/// A scheduling lane (see `mutate-all.sh`: only gates in different lanes may overlap).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lane {
  /// A gate with its own cargo tree, lock and target directory (the oracle): it edits only its own sources, so
  /// it can run beside a lane-B gate.
  A,
  /// Every other gate: they edit the generator's or the harness's sources, which the harness builds from, so two
  /// at once would judge one mutant against another's edit. Strictly one at a time.
  B,
}
