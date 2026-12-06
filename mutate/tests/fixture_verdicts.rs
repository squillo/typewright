//! END TO END on the fixture crate: one mutant of every kind a gate can meet, each required to get exactly its
//! verdict, and the fixture required to be byte-identical afterwards, every time.
//!
//! The fixture (`tests/fixture`) is a real cargo crate with one function and one test, built and run by the real
//! `cargo`. The list (`tests/fixture_mutants.tsv`) has eleven rows: killed, survived, expected, invalid, a test
//! process that ABORTS, a test that HANGS (stopped by the time limit), an occurrence in a comment, one in the test
//! module, a fragment that is not there, a file that is not there, and a killed mutant that carries a stale note.
//! The expectations below are written by hand; none is read back from a run.
//!
//! IT EDITS A COPY, NEVER THE TRACKED FIXTURE. The test copies `tests/fixture` into the build's scratch directory
//! and mutates that. This matters beyond tidiness: this test is the judge of the very code that restores files
//! (`applied_edit`, `run_mutant`), so under a mutation gate a mutant that breaks the restore would otherwise leave
//! the tracked fixture mutated, and every later mutant would be judged against a corrupted baseline and "killed"
//! for the wrong reason. On a copy, the damage ends with the test.
//!
//! WHY THIS IS A SEPARATE TARGET. It runs cargo about ten times, so it takes seconds, not milliseconds. It is the
//! judge of the phase 2 files (`run_mutant`, `applied_edit`, `run_command`) in the `mutate` gate. It FAILS, never
//! skips, if the unmutated fixture does not pass first: a kill measured against a broken baseline means nothing.
//!
//! Revision History
//! - 2026-10-26T09:10:00Z @AI(typewright-v1 P14 phase 2): NEW.
//! - 2026-10-26T09:30:00Z @AI(typewright-v1 P14 phase 2): runs on a COPY of the fixture, never the tracked one (found while planning the mutation gate: a mutant that breaks the restore would have corrupted the baseline of every later mutant).
//! - 2026-10-26T10:15:00Z @AI(typewright-v1 P14 phase 2): the environment row (the judge's environment reaches the tests through `run_mutant`).
//! - 2026-10-26T12:35:00Z @AI(typewright-v1 P14 phase 2): the leftover-process check matches this run's scratch path, not the bare name `mutate_fixture`.
//! - 2026-11-28T01:24:59Z @AI(typewright-v1 SPD-3, on the owner's ruling "Two-stage judge"): the two contexts have no first stage (`first`); every expectation is unchanged.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

extern crate sha2 as _;
extern crate thiserror as _;

type Failure = std::boxed::Box<dyn std::error::Error>;
type Verdict = typewright_mutate::verdict::Verdict;

/// How long an ordinary mutant may take: it must rebuild the fixture and run one test, which is seconds, but a
/// shared machine can be slow, so this is generous. Only the hanging row uses the short limit.
const ORDINARY: std::time::Duration = std::time::Duration::from_secs(90);
/// The limit for the row that hangs: long enough to compile the mutated fixture, short enough to keep the test short.
const HANGING: std::time::Duration = std::time::Duration::from_secs(12);

fn repository() -> Result<std::path::PathBuf, Failure> {
  std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .parent()
    .map(std::path::Path::to_path_buf)
    .ok_or_else(|| Failure::from("mutate/ has no parent directory"))
}

#[test]
fn every_kind_of_mutant_gets_its_verdict_and_the_fixture_is_restored_after_each()
-> Result<(), Failure> {
  // Test: the eleven rows give, in order (and the survivor row, run again with MUTATE_FIXTURE_FAIL set, is Killed by `tests::environment_gate`): Killed naming `tests::doubles_two`; Survived; Expected with its note;
  // Invalid; Crashed (SIGABRT); Crashed (time limit); NotApplied (comment); NotApplied (test module); NotApplied
  // (fragment absent); NotApplied (no such file); Killed carrying the stale note. After EACH, the fixture's bytes
  // equal the original and the journal has nothing pending.
  // Justification: this is the plan's phase 2 check. The abort row is the proof of the new soundness rule (cargo
  // exits 101 for it exactly as for a failed assertion, and the shipped tool called it a kill); the hang row
  // proves the time limit ends a real cargo run; the restore assertions after every row are the property the
  // whole edit machinery exists for.
  let scratch = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("fixture-copy");
  let _ = std::fs::remove_dir_all(&scratch);
  // `root` mirrors the repository's layout, so the list's `mutate/tests/fixture/src/lib.rs` resolves inside the copy.
  let root = scratch.join("repository");
  let directory = root.join("mutate/tests/fixture");
  std::fs::create_dir_all(directory.join("src"))?;
  let tracked = repository()?.join("mutate/tests/fixture");
  for name in ["Cargo.toml", "Cargo.lock", "src/lib.rs"] {
    std::fs::copy(tracked.join(name), directory.join(name))?;
  }
  let file = directory.join("src/lib.rs");
  let journal = scratch.join("journal");
  let original = std::fs::read(&file)?;
  std::assert_eq!(
    original,
    std::fs::read(tracked.join("src/lib.rs"))?,
    "the copy differs from the tracked fixture"
  );

  // The baseline: the unmutated fixture must pass, or every verdict below is meaningless.
  let baseline = typewright_mutate::run_command::run_command(
    "cargo",
    &typewright_mutate::judge_arguments::judge_arguments(&[]),
    &directory,
    &[],
    ORDINARY,
  )?;
  std::assert_eq!(
    typewright_mutate::classify_judge::classify_judge(
      baseline.exit_code,
      baseline.timed_out,
      &baseline.output
    ),
    typewright_mutate::judged::Judged::Passed,
    "the unmutated fixture does not pass:\n{}",
    baseline.output
  );

  let rows = typewright_mutate::read_list::read_list(
    &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixture_mutants.tsv"),
  )?;
  std::assert_eq!(rows.len(), 11);
  let mut seen = 0;
  for row in &rows {
    let timeout = if row.label == "F06-hangs" {
      HANGING
    } else {
      ORDINARY
    };
    let context = typewright_mutate::mutant_context::MutantContext {
      repository: &root,
      directory: &directory,
      flags: &[],
      environment: &[],
      timeout,
      journal: &journal,
      first: &[],
    };
    let verdict = typewright_mutate::run_mutant::run_mutant(&context, row)?;
    // The property that matters most, checked after EVERY row, passing or not.
    std::assert_eq!(
      std::fs::read(&file)?,
      original,
      "{}: the fixture was not restored",
      row.label
    );
    std::assert_eq!(
      typewright_mutate::journal_pending::journal_pending(&journal)?.len(),
      0,
      "{}: a journal entry is left",
      row.label
    );
    match (row.label.as_str(), &verdict) {
      ("F01-killed", Verdict::Killed { tests, stale_note }) => {
        std::assert_eq!(tests, &std::vec!["tests::doubles_two".to_string()]);
        std::assert_eq!(stale_note, &std::option::Option::None);
      }
      ("F02-survived", Verdict::Survived) => {}
      ("F03-expected", Verdict::Expected { note }) => std::assert_eq!(note, "equal at 2"),
      ("F04-invalid", Verdict::Invalid) => {}
      ("F05-aborts", Verdict::Crashed { reason }) => {
        std::assert!(reason.contains("SIGABRT"), "{reason}")
      }
      ("F06-hangs", Verdict::Crashed { reason }) => {
        std::assert!(reason.contains("time limit"), "{reason}")
      }
      ("F07-comment", Verdict::NotApplied { reason }) => {
        std::assert!(reason.contains("Comment"), "{reason}")
      }
      ("F08-test-code", Verdict::NotApplied { reason }) => {
        std::assert!(reason.contains("TestModule"), "{reason}")
      }
      ("F09-stale", Verdict::NotApplied { reason }) => {
        std::assert!(reason.contains("occurs 0"), "{reason}")
      }
      ("F10-no-file", Verdict::NotApplied { reason }) => {
        std::assert!(reason.contains("cannot read"), "{reason}")
      }
      ("F11-killed-with-a-stale-note", Verdict::Killed { tests, stale_note }) => {
        std::assert_eq!(tests, &std::vec!["tests::doubles_two".to_string()]);
        std::assert_eq!(
          stale_note,
          &std::option::Option::Some("says it survives".to_string())
        );
      }
      (label, other) => std::panic!("{label}: unexpected verdict {other:?}"),
    }
    seen += 1;
  }
  std::assert_eq!(seen, 11);

  // The environment given to the judge must reach the tests: the survivor row, which no mutation can make fail,
  // is KILLED by `environment_gate` as soon as the variable is set, and by nothing else.
  let survivor = rows
    .iter()
    .find(|row| row.label == "F02-survived")
    .ok_or_else(|| Failure::from("the list has no F02-survived row"))?;
  let environment = [("MUTATE_FIXTURE_FAIL".to_string(), "1".to_string())];
  let context = typewright_mutate::mutant_context::MutantContext {
    repository: &root,
    directory: &directory,
    flags: &[],
    environment: &environment,
    timeout: ORDINARY,
    journal: &journal,
    first: &[],
  };
  std::assert_eq!(
    typewright_mutate::run_mutant::run_mutant(&context, survivor)?,
    Verdict::Killed {
      tests: std::vec!["tests::environment_gate".to_string()],
      stale_note: std::option::Option::None
    }
  );
  std::assert_eq!(
    std::fs::read(&file)?,
    original,
    "the fixture was not restored after the environment row"
  );

  // The hanging mutant's whole process tree must be gone, not just cargo. The pattern is this run's own scratch
  // directory, which is on the command line of the fixture's test binary and of nothing else, so another process
  // on a busy machine cannot satisfy it (a bare `mutate_fixture` could, and a spurious failure here reads as a
  // killed mutant under a mutation gate).
  let leftover = std::process::Command::new("pgrep")
    .arg("-f")
    .arg(scratch.display().to_string())
    .output()?;
  std::assert!(
    leftover.stdout.is_empty(),
    "a fixture test process survived the time limit: {}",
    String::from_utf8_lossy(&leftover.stdout)
  );
  Ok(())
}
