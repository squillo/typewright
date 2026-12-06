//! `has_failed_result`: does a `cargo test` log carry libtest's own `test result: FAILED.` summary?
//!
//! Revision History
//! - 2026-10-26T05:00:00Z @AI(typewright-v1 P14 phase 1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Whether `log` has a line that starts with `test result: FAILED.`
pub fn has_failed_result(log: &str) -> bool {
  log
    .lines()
    .any(|line| line.starts_with("test result: FAILED."))
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_the_failed_summary_line_counts() {
    // Test: `test result: FAILED. 1 passed; 1 failed` matches; `test result: ok.` and an indented copy do not.
    // Justification: a run that ended in a crash prints no summary at all, so this line is half the evidence
    // that a failure was a failure and not a crash.
    std::assert!(super::has_failed_result(
      "test result: FAILED. 1 passed; 1 failed; 0 ignored"
    ));
    std::assert!(!super::has_failed_result("test result: ok. 1 passed"));
    std::assert!(!super::has_failed_result("  test result: FAILED. indented"));
  }
}
