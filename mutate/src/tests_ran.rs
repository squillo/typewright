//! `tests_ran`: does a `cargo test` log show that test code actually ran?
//!
//! libtest prints `running N tests` (or `running 1 test`) when it starts a binary. If that line is present, the
//! code compiled: a compile error cannot coexist with a test run in one cargo invocation (cargo builds every
//! target before running any), so error-looking text in such a log came from a test's own output.
//!
//! Revision History
//! - 2026-10-26T05:00:00Z @AI(typewright-v1 P14 phase 1): NEW.
//! - 2026-10-26T06:20:00Z @AI(typewright-v1 P14 phase 1): two more negative cases (`running2 tests`, `running attest`); the
//!   gate found a missing space after `running` and a bare `test` suffix could each pass unseen.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Whether `log` has a `running N test(s)` line.
pub fn tests_ran(log: &str) -> bool {
  log.lines().any(|line| {
    line
      .strip_prefix("running ")
      .is_some_and(|rest| rest.ends_with(" tests") || rest.ends_with(" test"))
  })
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_libtest_start_line_is_recognised_in_both_its_spellings() {
    // Test: `running 2 tests`, `running 1 test` and `running 0 tests` match; `running` alone, `running fast`,
    // `running2 tests` (no space), `running attest` (a word that merely ends in "test") and a line that only
    // contains the phrase do not.
    // Justification: this line is the proof the code compiled; a loose match would let a test's printed text
    // masquerade as one.
    for yes in ["running 2 tests", "running 1 test", "running 0 tests"] {
      std::assert!(super::tests_ran(yes), "{yes}");
    }
    for no in [
      "running",
      "running fast",
      "running2 tests",
      "running attest",
      "now running 2 tests",
      "  running 2 tests",
      "",
    ] {
      std::assert!(!super::tests_ran(no), "{no}");
    }
  }
}
