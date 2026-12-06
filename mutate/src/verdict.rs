//! `Verdict`: what a gate says about one mutant.
//!
//! Six outcomes, where the shipped tool had five and folded the sixth into the first. `Crashed` is the new one:
//! the judge's run ended without the tests naming a failure, so the gate could not measure the mutant. It is not
//! a kill (nothing noticed anything) and not a survivor (nothing passed); a gate with a `Crashed` mutant has not
//! passed.
//!
//! Revision History
//! - 2026-10-26T08:30:00Z @AI(typewright-v1 P14 phase 2): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The verdict on one mutant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
  /// The tests failed, and the log names which. The suite noticed.
  Killed {
    /// The failing tests' names.
    tests: std::vec::Vec<std::string::String>,
    /// The row's note when it had one: a note on a KILLED mutant is stale (it said the mutant survives).
    stale_note: std::option::Option<std::string::String>,
  },
  /// The tests passed on broken code: a gap, and the gate fails.
  Survived,
  /// The tests passed, and the row's note says why that is fine.
  Expected {
    /// The note.
    note: std::string::String,
  },
  /// The mutated code did not compile, so the mutant tested nothing.
  Invalid,
  /// The mutant could not be applied (the file is missing, the fragment is not there, or the occurrence is not
  /// code), so no judge was run.
  NotApplied {
    /// Why.
    reason: std::string::String,
  },
  /// The judge ended without a failing test being named (an abort, a signal, a time-out): not measured.
  Crashed {
    /// What is known.
    reason: std::string::String,
  },
}
