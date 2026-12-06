//! `BashEvidence`: what the bash tool's summary line says about one run of the `mutate` gate.
//!
//! The bash tool prints exactly one line `== N mutants: K KILLED, S SURVIVED, E EXPECTED, I INVALID, A NOT APPLIED,
//! F stale note(s)`. This is that line as numbers, after `bash_summary` has checked it. It is EVIDENCE that a run
//! came out clean (no survivor, none invalid, none not applied); it does not say which rows were killed, so the
//! receipt's `killed` and `expected` still come from the list.
//!
//! Revision History
//! - 2026-11-06T19:42:55Z @AI(typewright-v1 P14 phase 5): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The counts of a bash mutation run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BashEvidence {
  /// How many mutants the run judged (`N`).
  pub total: usize,
  /// How many were killed.
  pub killed: usize,
  /// How many survived without a note.
  pub survived: usize,
  /// How many survived and were expected to (rows with a note).
  pub expected: usize,
  /// How many did not compile.
  pub invalid: usize,
  /// How many could not be applied to the source.
  pub not_applied: usize,
  /// How many notes are stale: an expected survivor the suite now kills.
  pub stale_notes: usize,
}
