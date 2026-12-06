//! `Lane`: which of the two scheduling lanes a gate belongs to.
//!
//! Revision History
//! - 2026-10-26T05:05:00Z @AI(typewright-v1 P14 phase 1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
