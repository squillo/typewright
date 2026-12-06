//! `classify_judge`: what one judge run amounted to, from its exit status and its log. A PURE function.
//!
//! THE RULE, and the reason this exists. A mutant is KILLED only when the tests NOTICED it: the run compiled and
//! the log NAMES a failing test (libtest's `failures:` list and its `test result: FAILED.` summary). A run that
//! merely ends badly is not that. The shipped bash tool called every non-zero exit after a successful compile a
//! kill, so a test process that aborted, overflowed its stack or was killed read as the tests catching a bug.
//! (Cargo exits 101 for BOTH a failed assertion and a dead test process; only the log tells them apart.)
//!
//! Order matters, and each step is a claim the next relies on:
//! 1. a run the caller had to stop is `Crashed`, whatever the log says;
//! 2. exit 0 is `Passed`;
//! 3. a compile error with NO test having started is `DidNotCompile`;
//! 4. a named failing test AND libtest's own FAILED summary is `Failed`;
//! 5. anything else that exited badly is `Crashed`, with what cargo said about the death if it said.
//!
//! Step 3 differs from the bash regex on purpose: error-looking text in a log where tests DID start came from a
//! test's own output (a compile-fail test prints rustc diagnostics), and calling that INVALID would hide a kill.
//!
//! Revision History
//! - 2026-10-26T05:05:00Z @AI(typewright-v1 P14 phase 1): NEW.
//! - 2026-10-26T06:20:00Z @AI(typewright-v1 P14 phase 1): a test that a FAILED summary naming no test is a crash (gate finding CJ06).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Classifies one judge run. `exit_code` is `None` when the process was ended by a signal; `timed_out` is true
/// when the caller stopped it for running too long.
pub fn classify_judge(
  exit_code: std::option::Option<i32>,
  timed_out: bool,
  log: &str,
) -> crate::judged::Judged {
  if timed_out {
    return crate::judged::Judged::Crashed {
      reason: std::string::String::from("the judge ran past its time limit and was stopped"),
    };
  }
  if exit_code == std::option::Option::Some(0) {
    return crate::judged::Judged::Passed;
  }
  if crate::compile_failed::compile_failed(log) && !crate::tests_ran::tests_ran(log) {
    return crate::judged::Judged::DidNotCompile;
  }
  let tests = crate::failing_tests::failing_tests(log);
  if !tests.is_empty() && crate::has_failed_result::has_failed_result(log) {
    return crate::judged::Judged::Failed { tests };
  }
  let how = match exit_code {
    std::option::Option::None => std::string::String::from("the judge was terminated by a signal"),
    std::option::Option::Some(status) => {
      std::format!("the judge exited with status {status} but the log names no failing test")
    }
  };
  let reason = match crate::crash_hint::crash_hint(log) {
    std::option::Option::Some(hint) => std::format!("{how} ({hint})"),
    std::option::Option::None => how,
  };
  crate::judged::Judged::Crashed { reason }
}

#[cfg(test)]
mod tests {
  type Judged = crate::judged::Judged;

  const PASSED: &str = include_str!("../tests/logs/passed.log");
  const FAILED: &str = include_str!("../tests/logs/failed.log");
  const ABORTED: &str = include_str!("../tests/logs/aborted.log");
  const NOCOMPILE: &str = include_str!("../tests/logs/nocompile.log");

  #[test]
  fn the_four_real_logs_classify_as_what_actually_happened() {
    // Test: with the exit codes cargo gave (0, 101, 101, 101), the passed log is Passed, the failed log is
    // Failed naming `tests::fails_on_purpose`, the aborted log is Crashed, the nocompile log is DidNotCompile.
    // Justification: these are real outputs of `cargo test --quiet` on the fixture crate. The aborted run and
    // the failed run have the SAME exit code, 101; the whole value of this function is that it tells them
    // apart, which `exit != 0` (the shipped rule) cannot.
    std::assert_eq!(
      super::classify_judge(std::option::Option::Some(0), false, PASSED),
      Judged::Passed
    );
    std::assert_eq!(
      super::classify_judge(std::option::Option::Some(101), false, FAILED),
      Judged::Failed {
        tests: std::vec!["tests::fails_on_purpose".to_string()]
      }
    );
    std::assert_eq!(
      super::classify_judge(std::option::Option::Some(101), false, NOCOMPILE),
      Judged::DidNotCompile
    );
    match super::classify_judge(std::option::Option::Some(101), false, ABORTED) {
      Judged::Crashed { reason } => {
        std::assert!(reason.contains("status 101"), "{reason}");
        std::assert!(reason.contains("SIGABRT"), "{reason}");
      }
      other => std::panic!("an aborted test process must be Crashed, got {other:?}"),
    }
  }

  #[test]
  fn a_timeout_is_a_crash_whatever_the_log_looks_like() {
    // Test: a run the caller stopped is Crashed even when its log is a clean failure, a pass or a compile error.
    // Justification: we ended it; nothing it printed is the tests' verdict.
    for log in [PASSED, FAILED, NOCOMPILE, ""] {
      match super::classify_judge(std::option::Option::None, true, log) {
        Judged::Crashed { reason } => std::assert!(reason.contains("time limit"), "{reason}"),
        other => std::panic!("a timed-out run must be Crashed, got {other:?}"),
      }
    }
  }

  #[test]
  fn a_run_ended_by_a_signal_with_no_failing_test_is_a_crash() {
    // Test: exit None (killed by a signal) with an empty log, and with the passed log, is Crashed and says so.
    // Justification: an out-of-memory kill gives no exit code; the shipped tool read `status != 0` and counted
    // it as a kill.
    for log in ["", PASSED] {
      match super::classify_judge(std::option::Option::None, false, log) {
        Judged::Crashed { reason } => std::assert!(reason.contains("signal"), "{reason}"),
        other => std::panic!("a signalled run must be Crashed, got {other:?}"),
      }
    }
  }

  #[test]
  fn a_failure_list_without_libtests_failed_summary_is_not_trusted() {
    // Test: the failed log with its `test result: FAILED.` line removed, exit 101, is Crashed.
    // Justification: a failure needs both pieces of evidence (a named test AND the summary), because a test can
    // print text; a log that has the list but not the summary is not libtest's own failure report.
    let forged: std::string::String = FAILED
      .lines()
      .filter(|line| !line.starts_with("test result: FAILED."))
      .collect::<std::vec::Vec<&str>>()
      .join("\n");
    match super::classify_judge(std::option::Option::Some(101), false, &forged) {
      Judged::Crashed { .. } => {}
      other => std::panic!("expected Crashed, got {other:?}"),
    }
  }

  #[test]
  fn compile_error_text_in_a_log_where_tests_ran_is_a_failure_not_an_invalid_mutant() {
    // Test: a log with `running 2 tests`, a failing test list, the FAILED summary AND a line that looks like a
    // compile error (printed by a compile-fail test) is Failed.
    // Justification: the shipped regex would have called this INVALID and hidden a real kill. Tests having
    // started proves the code compiled.
    let log = "running 2 tests\nerror[E0308]: mismatched types (printed by a trybuild test)\n\nfailures:\n    ui::bad\n\ntest result: FAILED. 1 passed; 1 failed\n";
    std::assert_eq!(
      super::classify_judge(std::option::Option::Some(101), false, log),
      Judged::Failed {
        tests: std::vec!["ui::bad".to_string()]
      }
    );
  }

  #[test]
  fn a_failed_summary_with_no_test_named_is_a_crash_not_a_kill_of_nothing() {
    // Test: a log that has libtest's `test result: FAILED.` line but lists no failing test, exit 101, is Crashed.
    // Justification: a failure needs BOTH a named test and the summary. The summary alone names nothing the tests
    // noticed, and a `Failed` with an empty list would be a kill with no evidence. (Found by the gate: dropping
    // the named-test requirement passed every other test.)
    let log = "running 1 test\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored\n";
    match super::classify_judge(std::option::Option::Some(101), false, log) {
      Judged::Crashed { .. } => {}
      other => std::panic!("expected Crashed, got {other:?}"),
    }
  }

  #[test]
  fn exit_zero_is_passed_even_if_the_log_mentions_failures() {
    // Test: exit 0 with a log that prints the words `test result: FAILED.` (a test's own output) is Passed.
    // Justification: the exit status is the first, authoritative fact; a successful exit cannot be a failure.
    std::assert_eq!(
      super::classify_judge(
        std::option::Option::Some(0),
        false,
        "test result: FAILED. printed by a test\n"
      ),
      Judged::Passed
    );
  }
}
