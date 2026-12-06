//! `Judged`: what one run of a gate's judge (`cargo test`) amounted to, as far as a mutant is concerned.
//!
//! This is the value the bash tool did not have. It decided with one test, `exit status != 0`, after a compile
//! check, so a crash read as a kill. A crash is a different thing: nothing was noticed, the run just ended, and
//! a gate that counts it as a kill reports that its tests caught something they never saw. (Observed, not
//! guessed: see `tests/logs/aborted.log`, a test that aborts its process; cargo exits 101, exactly as for a
//! failed assertion.)
//!
//! Revision History
//! - 2026-10-26T05:00:00Z @AI(typewright-v1 P14 phase 1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The outcome of one judge run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Judged {
  /// Every test passed. For a mutant: the tests did not notice.
  Passed,
  /// The mutated code did not compile, so no test ran. For a mutant: it tested nothing (INVALID).
  DidNotCompile,
  /// At least one test failed and the log NAMES it. For a mutant: the tests noticed (KILLED).
  Failed {
    /// The names of the failing tests, in the order the log lists them.
    tests: std::vec::Vec<std::string::String>,
  },
  /// The run ended without a failing test being named: a signal, an abort, a stack overflow, an out-of-memory
  /// kill, a time-out. NOT a kill, and not a survivor either: the gate could not measure this mutant.
  Crashed {
    /// What is known about how it ended.
    reason: std::string::String,
  },
}
