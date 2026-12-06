//! `staged_judge`: one judge run of a mutant in at most two stages: the gate's FIRST STAGE, then the full judge only
//! when the first stage did not name a failing test (the owner's ruling "Two-stage judge", 2026-11-27; audit SPD-3).
//!
//! WHY. cargo builds and links every target a judge selects before it runs any test, so a row the library's own tests
//! kill still pays for every integration binary (and, on a host that checks each new executable, for each check). In
//! the last local runs a library test was the first killer of 122 of 143 printer rows, 373 of 380 dom-gen rows and
//! every sink and syntax row. The first stage is the judge's flags less its `--test` pairs (its `--lib` under the judge's
//! own features and test arguments), so such a row builds one test binary instead of up to ten.
//!
//! WHY THE VERDICT IS THE ONE-STAGE JUDGE'S. Only a first stage that NAMES a failing test (`Judged::Failed`) settles
//! the row. Every other outcome, a pass, a crash, a time-out or a compile error, runs the full judge unchanged, and that
//! run is the answer. Three facts about cargo make this sound: it builds every selected target before it runs any; it
//! runs the library's tests before any other binary's; and with no `--no-fail-fast` (no judge has one) it stops after
//! the first binary that fails. The library-test binary is the same build in both stages (same unit, same features).
//! So:
//! - a row the full judge lets SURVIVE passes the first stage (its tests are the ones the full judge ran first and saw
//!   pass) and then the full judge, so it survives here too;
//! - a row the full judge KILLS is killed here by the same tests: the library's in the first stage (the full judge
//!   would have stopped after them), or the full judge's own after a first-stage pass;
//! - a crash, a time-out or a compile error of the first stage is never the answer, so it cannot hide a kill or make
//!   one.
//!
//! ONE DIFFERENCE, stated where it lives: a mutant whose library tests compile and fail, but which breaks the build of
//! another target of the judge, was INVALID under one stage (which fails the gate) and is KILLED here, by the library
//! tests that failed on it. And a flaky library test runs twice for a row the first stage passes, so it has two chances
//! to read as a kill instead of one; it has none to read as a survivor.
//!
//! The runner is a parameter so the stages can be tested without cargo; `run_mutant` gives it `run_command`. The
//! baseline runs only the full judge, so a first stage that is not part of it could fail on the unmutated tree and kill
//! every row unseen: that is why a test in `gates.rs` requires each first stage to be its judge's flags less its
//! `--test` pairs.
//!
//! Revision History
//! - 2026-11-28T01:24:59Z @AI(typewright-v1 SPD-3, on the owner's ruling "Two-stage judge"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Runs the judge through `run`, which is given each command line after `cargo`: `first` when it is not empty, then
/// `flags` unless that run named a failing test. Returns the run whose log is the verdict. A run that cannot be started
/// is the tool's error, never a verdict, and nothing more is run.
pub fn staged_judge(
  first: &[std::string::String],
  flags: &[std::string::String],
  mut run: impl FnMut(
    &[std::string::String],
  ) -> std::result::Result<
    crate::command_run::CommandRun,
    crate::mutate_error::MutateError,
  >,
) -> std::result::Result<crate::command_run::CommandRun, crate::mutate_error::MutateError> {
  if !first.is_empty() {
    let stage = run(&crate::judge_arguments::judge_arguments(first))?;
    if let crate::judged::Judged::Failed { .. } =
      crate::classify_judge::classify_judge(stage.exit_code, stage.timed_out, &stage.output)
    {
      return std::result::Result::Ok(stage);
    }
  }
  run(&crate::judge_arguments::judge_arguments(flags))
}

#[cfg(test)]
mod tests {
  type Run = crate::command_run::CommandRun;
  type Outcome = std::result::Result<Run, crate::mutate_error::MutateError>;
  type Calls = std::vec::Vec<std::vec::Vec<std::string::String>>;

  const PASSED: &str = include_str!("../tests/logs/passed.log");
  const FAILED: &str = include_str!("../tests/logs/failed.log");
  const ABORTED: &str = include_str!("../tests/logs/aborted.log");
  const NOCOMPILE: &str = include_str!("../tests/logs/nocompile.log");
  /// libtest's report of a failure in a binary other than the library's: it names `integration_kill`.
  const LATER: &str = "running 1 test\nF\nfailures:\n\n---- integration_kill stdout ----\n\nfailures:\n    integration_kill\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";

  fn run(exit_code: std::option::Option<i32>, timed_out: bool, output: &str) -> Run {
    crate::command_run::CommandRun {
      exit_code,
      timed_out,
      output: output.to_string(),
      leader: 0,
    }
  }

  fn strings(items: &[&str]) -> std::vec::Vec<std::string::String> {
    items.iter().map(|item| item.to_string()).collect()
  }

  /// `staged_judge` with the full judge `--lib --test t` over a fake runner that answers the full judge (the line with
  /// `--test`) with `full_run` and any other line with `first_run`: what it returned, and every line it was asked to run.
  fn judge(first: &[&str], first_run: &Run, full_run: &Run) -> (Outcome, Calls) {
    let mut calls: Calls = std::vec::Vec::new();
    let given = super::staged_judge(
      &strings(first),
      &strings(&["--lib", "--test", "t"]),
      |arguments| {
        calls.push(arguments.to_vec());
        std::result::Result::Ok(if arguments.iter().any(|argument| argument == "--test") {
          full_run.clone()
        } else {
          first_run.clone()
        })
      },
    );
    (given, calls)
  }

  #[test]
  fn with_no_first_stage_the_full_judge_runs_once_and_is_the_answer() {
    // Test: with no first stage there is exactly one run, `test --quiet --lib --test t`, and its result is returned as
    // it is.
    // Justification: every gate without a first stage must judge exactly as it did before stages existed.
    let full = run(std::option::Option::Some(0), false, PASSED);
    let (given, calls) = judge(
      &[],
      &run(std::option::Option::Some(101), false, FAILED),
      &full,
    );
    std::assert_eq!(given.ok(), std::option::Option::Some(full));
    std::assert_eq!(
      calls,
      std::vec![strings(&["test", "--quiet", "--lib", "--test", "t"])]
    );
  }

  #[test]
  fn a_first_stage_that_names_a_failing_test_is_the_answer_and_the_full_judge_never_runs() {
    // Test: a first stage `--lib` whose run is the captured failed log (exit 101, `tests::fails_on_purpose`) is returned
    // as it is, after ONE run, `test --quiet --lib`.
    // Justification: this is the whole saving: a row the library's tests kill builds nothing else.
    let killed = run(std::option::Option::Some(101), false, FAILED);
    let (given, calls) = judge(
      &["--lib"],
      &killed,
      &run(std::option::Option::Some(0), false, PASSED),
    );
    std::assert_eq!(given.ok(), std::option::Option::Some(killed));
    std::assert_eq!(calls, std::vec![strings(&["test", "--quiet", "--lib"])]);
  }

  #[test]
  fn any_other_first_stage_hands_the_row_to_the_full_judge_unchanged() {
    // Test: a first stage that passes, aborts (SIGABRT), does not compile, is ended by a signal with nothing in its log,
    // or is stopped at the time limit with a log that DOES name a failing test, gives two runs, `test --quiet --lib` and
    // then `test --quiet --lib --test t`, and the second run's result.
    // Justification: only a named kill may settle a row early. A time-out, a crash or a compile error of the first stage
    // is never the answer, so none of them can hide a kill or invent one: the row gets the one-stage verdict.
    let full = run(std::option::Option::Some(101), false, LATER);
    for first in [
      run(std::option::Option::Some(0), false, PASSED),
      run(std::option::Option::Some(101), false, ABORTED),
      run(std::option::Option::Some(101), false, NOCOMPILE),
      run(std::option::Option::None, false, ""),
      run(std::option::Option::None, true, FAILED),
    ] {
      let (given, calls) = judge(&["--lib"], &first, &full);
      std::assert_eq!(
        given.ok(),
        std::option::Option::Some(full.clone()),
        "{first:?}"
      );
      std::assert_eq!(
        calls,
        std::vec![
          strings(&["test", "--quiet", "--lib"]),
          strings(&["test", "--quiet", "--lib", "--test", "t"])
        ],
        "{first:?}"
      );
    }
  }

  #[test]
  fn a_first_stage_that_cannot_start_is_the_tools_error_and_nothing_more_runs() {
    // Test: a runner that cannot start the first stage (`Spawn`) makes the answer that error, after one attempt.
    // Justification: a command that cannot start is a failure of the tool, never a verdict about the mutant; `run_mutant`
    // restores the file before it looks at the answer.
    let mut calls = 0;
    let given = super::staged_judge(
      &strings(&["--lib"]),
      &strings(&["--lib", "--test", "t"]),
      |_| {
        calls += 1;
        std::result::Result::Err(crate::mutate_error::MutateError::Spawn {
          command: "cargo".to_string(),
          reason: "cannot start".to_string(),
        })
      },
    );
    std::assert!(
      std::matches!(
        given,
        std::result::Result::Err(crate::mutate_error::MutateError::Spawn { .. })
      ),
      "{given:?}"
    );
    std::assert_eq!(calls, 1);
  }

  /// A compile error: nothing ran.
  fn broken() -> Run {
    run(std::option::Option::Some(101), false, NOCOMPILE)
  }

  /// One test binary of the model: 0 passes, 1 fails naming the test in `failure`, 2 aborts, 3 is stopped at the limit.
  fn binary(kind: usize, failure: &str) -> Run {
    match kind {
      0 => run(std::option::Option::Some(0), false, PASSED),
      1 => run(std::option::Option::Some(101), false, failure),
      2 => run(std::option::Option::Some(101), false, ABORTED),
      _ => run(std::option::Option::None, true, ""),
    }
  }

  /// cargo's ONE run of `--lib --test t` in the model: a compile error unless both targets build; else the library's
  /// run when it did not pass (cargo stops there); else the library's log followed by the other binary's run.
  fn one_stage(builds: bool, library: usize, other: usize) -> Run {
    match (builds, library) {
      (false, _) => broken(),
      (true, 0) => {
        let after = binary(other, LATER);
        run(
          after.exit_code,
          after.timed_out,
          &std::format!("{PASSED}{}", after.output),
        )
      }
      (true, _) => binary(library, FAILED),
    }
  }

  fn verdict(judged: &Run) -> crate::verdict::Verdict {
    crate::decide_verdict::decide_verdict(
      crate::classify_judge::classify_judge(judged.exit_code, judged.timed_out, &judged.output),
      std::option::Option::None,
    )
  }

  #[test]
  fn under_cargos_rules_two_stages_give_the_one_stage_verdict_but_for_a_library_kill_with_a_broken_other_target()
   {
    // Test: every case of a judge `--lib --test t` in the model above (the library's tests build or not; the other
    // target builds or not; each binary passes, fails naming its own test, aborts or is stopped at the limit: 64
    // cases), with the first stage the library alone. In every case the two-stage verdict equals the one-stage
    // verdict, killers included, except the four where the library builds and fails while the other target does not
    // build: one stage reads INVALID, two stages read KILLED by `tests::fails_on_purpose`.
    // Justification: this is the equivalence the module rests on, checked over every case instead of argued. No case
    // turns a one-stage kill into anything but the same kill, and none turns a one-stage survivor into a kill.
    let mut different = 0;
    for library_builds in [true, false] {
      for other_builds in [true, false] {
        for library in 0..4 {
          for other in 0..4 {
            let first_run = if library_builds {
              binary(library, FAILED)
            } else {
              broken()
            };
            let full_run = one_stage(library_builds && other_builds, library, other);
            let (given, _) = judge(&["--lib"], &first_run, &full_run);
            let two = verdict(&given.unwrap_or_else(|error| std::panic!("{error}")));
            let one = verdict(&full_run);
            if library_builds && !other_builds && library == 1 {
              let killed = crate::verdict::Verdict::Killed {
                tests: std::vec!["tests::fails_on_purpose".to_string()],
                stale_note: std::option::Option::None,
              };
              std::assert_eq!((one, two), (crate::verdict::Verdict::Invalid, killed));
              different += 1;
            } else {
              std::assert_eq!(
                two,
                one,
                "{library_builds} {other_builds} {library} {other}"
              );
            }
          }
        }
      }
    }
    std::assert_eq!(different, 4);
  }
}
