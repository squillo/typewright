//! `baseline`: does the UNMUTATED tree pass the judge?
//!
//! If it already fails (a broken copy, a missing corpus, a toolchain that differs), every mutant would read as
//! killed and the gate would "pass" having proved nothing, so this runs once, before the first mutant that has to
//! run, and a red baseline stops the gate (exit 4). `None` is green; `Some(lines)` is red, with the last 25 lines of
//! the log. Judged by `classify_judge`, the same classifier as a mutant: a baseline that crashes is red too.
//!
//! Revision History
//! - 2026-10-28T11:30:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): takes the file port and passes it on; its tests run in place on the tracked `tests/fixture`, one at a time.
//! - 2026-12-31T14:56:36Z @AI(typewright-v1 0.2.0 no scratch trees, the gate on 35f1fe5): the time-out test clears the fixture's build output before its 1 ms run: in place, cargo passed the built fixture before the first 25 ms look on the Linux VM gate (Ok(None)), and failed the test under 865 of 878 mutants. The function takes no file port; the line above says it does in error.
//! - 2026-12-31T16:11:06Z @AI(typewright-v1 0.2.0 no scratch trees, the gate on 4f66d45): the time-out test no longer removes the fixture's build output, which could take `CACHEDIR.TAG` away while the identity test walks `tests/`; its cargo builds into `target/time-out` under this crate's own build output, where every run is stopped at the 1 ms limit.

/// How many log lines a red baseline shows.
const SHOWN: usize = 25;

/// Runs the judge in `directory` on the unmutated tree.
pub fn baseline(
  directory: &std::path::Path,
  flags: &[std::string::String],
  environment: &[(std::string::String, std::string::String)],
  timeout: std::time::Duration,
) -> std::result::Result<
  std::option::Option<std::vec::Vec<std::string::String>>,
  crate::mutate_error::MutateError,
> {
  let run = crate::run_command::run_command(
    "cargo",
    &crate::judge_arguments::judge_arguments(flags),
    directory,
    environment,
    timeout,
  )?;
  std::result::Result::Ok(
    match crate::classify_judge::classify_judge(run.exit_code, run.timed_out, &run.output) {
      crate::judged::Judged::Passed => std::option::Option::None,
      _ => std::option::Option::Some(
        crate::tail_lines::tail_lines(&run.output, SHOWN)
          .into_iter()
          .map(std::string::String::from)
          .collect(),
      ),
    },
  )
}

#[cfg(test)]
mod tests {
  /// One test at a time on the tracked fixture crate: cargo runs in it where it lives, and its `target/` is build
  /// output (the owner's ruling "Tracked fixture in place").
  static FIXTURE: std::sync::Mutex<()> = std::sync::Mutex::new(());

  /// The tracked fixture crate, and the guard that holds it for this test.
  fn fixture() -> (std::path::PathBuf, std::sync::MutexGuard<'static, ()>) {
    (
      std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixture"),
      FIXTURE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner),
    )
  }

  #[test]
  fn a_passing_tree_is_green_and_a_failing_one_is_red_with_its_log_tail() {
    // Test: the fixture crate passes (None); with its `fail` feature on, one test fails and the baseline is red
    // with a non-empty tail of at most 25 lines that mentions the failing test.
    // Justification: both directions of the gate's precondition, on a real cargo run.
    let (dir, _held) = fixture();
    let limit = std::time::Duration::from_secs(120);
    std::assert_eq!(
      super::baseline(&dir, &[], &[], limit),
      std::result::Result::Ok(std::option::Option::None)
    );
    let flags = std::vec!["--features".to_string(), "fail".to_string()];
    match super::baseline(&dir, &flags, &[], limit) {
      std::result::Result::Ok(std::option::Option::Some(tail)) => {
        std::assert!(!tail.is_empty() && tail.len() <= 25, "{}", tail.len());
        std::assert!(
          tail.iter().any(|line| line.contains("fails_on_purpose")),
          "{tail:?}"
        );
      }
      other => std::panic!("expected a red baseline, got {other:?}"),
    }
  }

  #[test]
  fn a_time_out_is_red_not_green() {
    // Test: a limit too short for cargo to finish makes the baseline red (not an error, not green).
    // Justification: a baseline that did not finish has not passed.
    let (dir, _held) = fixture();
    // Cargo builds into a directory of its own under this crate's build output, where every run is stopped at this
    // limit, so it always has a crate to build: on the Linux VM gate, cargo passed the already-built fixture in under
    // 0.1 s, before the run's first look at it, and a run that has ended is not one that ran past its limit. Nothing
    // below `tests/` is removed, so the orchestrator's identity, which hashes `tests/`, never reads a file mid-delete.
    let target = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/time-out");
    let environment = [(
      std::string::String::from("CARGO_TARGET_DIR"),
      target.display().to_string(),
    )];
    match super::baseline(&dir, &[], &environment, std::time::Duration::from_millis(1)) {
      std::result::Result::Ok(std::option::Option::Some(_)) => {}
      other => std::panic!("expected red, got {other:?}"),
    }
  }
}
