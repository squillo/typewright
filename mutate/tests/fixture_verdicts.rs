//! END TO END on the fixture crate: one mutant of every kind a gate can meet, each required to get exactly its
//! verdict, and the fixture required to be byte-identical afterwards, every time.
//!
//! The fixture (`tests/fixture`) is a real cargo crate with one function and one test, built and run by the real
//! `cargo`. The list (`tests/fixture_mutants.tsv`) has eleven rows: killed, survived, expected, invalid, a test
//! process that ABORTS, a test that HANGS (stopped by the time limit), an occurrence in a comment, one in the test
//! module, a fragment that is not there, a file that is not there, and a killed mutant that carries a stale note.
//! The expectations below are written by hand; none is read back from a run.
//!
//! IT EDITS ITS OWN TRACKED COPY, NEVER `tests/fixture`. Both tests run in place on `tests/fixtures/verdicts`, a
//! tracked repository holding a copy of the fixture crate at `mutate/tests/fixture` and the refusal list at
//! `scripts/refusals.tsv`, one test at a time and under a `FixtureGuard`. This matters beyond tidiness: this test is
//! the judge of the very code that restores files (`applied_edit`, `run_mutant`), so under a mutation gate a mutant
//! that breaks the restore would otherwise leave the fixture mutated, and every later mutant would be judged against
//! a corrupted baseline and "killed" for the wrong reason. The guard writes the kept bytes back itself, with
//! `std::fs`, when the test ends however it ends; and a copy that was not put back fails the first assertion, which
//! requires it to equal `tests/fixture`.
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
//! - 2026-12-07T13:21:36Z @AI(typewright-v1 REFUSED verdict, on the owner's ruling "REFUSED verdict (Recommended)"): a second test, appended last: the REFUSED verdict on `tests/fixture_refusals.tsv`, judged by `run_mutant` and by `scripts/mutate.sh` on one copy, with byte-identical row and summary lines; the first test and its expectations are unchanged.
//! - 2026-12-07T17:26:02Z @AI(typewright-v1 REFUSED record, on the owner's ruling "Add refusal record (Recommended)"): the parity test reads R1's evidence and holds both judges to the same `(evidence ...)` digest, byte for byte.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): runs in place on the tracked `tests/fixtures/verdicts`, one test at a time, under a guard that puts it back, even when a test fails.

extern crate hexser as _;
extern crate sha2 as _;
extern crate thiserror as _;

#[path = "support/fixture_guard.rs"]
mod fixture_guard;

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

/// One test at a time on `tests/fixtures/verdicts`, which both tests mutate in place.
static FIXTURE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The tracked repository both tests run in: a copy of the fixture crate at `mutate/tests/fixture`, and the refusal
/// list at `scripts/refusals.tsv`.
fn verdicts() -> std::path::PathBuf {
  std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/verdicts")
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
  let _held = FIXTURE
    .lock()
    .unwrap_or_else(std::sync::PoisonError::into_inner);
  // `root` mirrors the repository's layout, so the list's `mutate/tests/fixture/src/lib.rs` resolves inside the copy.
  let root = verdicts();
  let _restored = fixture_guard::FixtureGuard::new(&root);
  let directory = root.join("mutate/tests/fixture");
  let tracked = repository()?.join("mutate/tests/fixture");
  let file = directory.join("src/lib.rs");
  let journal = root.join(".gate/journal");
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
    &typewright_mutate::disk_files::DiskFiles,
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
    let verdict = typewright_mutate::run_mutant::run_mutant(
      &typewright_mutate::disk_files::DiskFiles,
      &context,
      row,
    )?;
    // The property that matters most, checked after EVERY row, passing or not.
    std::assert_eq!(
      std::fs::read(&file)?,
      original,
      "{}: the fixture was not restored",
      row.label
    );
    std::assert_eq!(
      typewright_mutate::journal_pending::journal_pending(
        &typewright_mutate::disk_files::DiskFiles,
        &journal
      )?
      .len(),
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
    typewright_mutate::run_mutant::run_mutant(
      &typewright_mutate::disk_files::DiskFiles,
      &context,
      survivor
    )?,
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

  // The hanging mutant's whole process tree must be gone, not just cargo. The pattern is this test's own fixture
  // repository, which is on the command line of the fixture's test binary and of nothing else, so another process
  // on a busy machine cannot satisfy it (a bare `mutate_fixture` could, and a spurious failure here reads as a
  // killed mutant under a mutation gate).
  let leftover = std::process::Command::new("pgrep")
    .arg("-f")
    .arg(root.display().to_string())
    .output()?;
  std::assert!(
    leftover.stdout.is_empty(),
    "a fixture test process survived the time limit: {}",
    String::from_utf8_lossy(&leftover.stdout)
  );
  Ok(())
}

/// The repository for the refusal rows, `tests/fixtures/verdicts`: the fixture crate at its tracked path and the
/// refusal list at `scripts/refusals.tsv`, each required to equal its tracked original (`tests/fixture` and
/// `tests/fixture_refusals.tsv`). Returns the repository and the fixture's bytes.
fn refusal_repository() -> Result<(std::path::PathBuf, Vec<u8>), Failure> {
  let root = verdicts();
  let tracked = repository()?;
  std::assert_eq!(
    std::fs::read(root.join("scripts/refusals.tsv"))?,
    std::fs::read(tracked.join("mutate/tests/fixture_refusals.tsv"))?,
    "the refusal list differs from `tests/fixture_refusals.tsv`"
  );
  let original = std::fs::read(root.join("mutate/tests/fixture/src/lib.rs"))?;
  std::assert_eq!(
    original,
    std::fs::read(tracked.join("mutate/tests/fixture/src/lib.rs"))?,
    "the copy differs from the tracked fixture"
  );
  Ok((root, original))
}

#[test]
fn a_declared_refusal_gets_the_same_verdict_from_the_bash_tool_and_the_orchestrator()
-> Result<(), Failure> {
  // Test: the five rows of `tests/fixture_refusals.tsv`, run by `run_mutant`, give Refused (E0277 at src/lib.rs) for
  // the row whose build fails as it declares; INVALID (`RefusalUnmet`) for the same failed build declared with another
  // code and with another file; and INVALID calling the refusal stale for a mutant that compiles and is killed, and
  // for one that compiles and survives. The fixture is restored after each. Then `scripts/mutate.sh` judges the same
  // list on the same copy and prints, byte for byte, the orchestrator's row lines (`render_row`) and summary
  // (`render_summary`: `1 KILLED`, `4 INVALID`, the `1 REFUSED` line, `MUTATION GATE FAILED`), exiting 1.
  // Justification: the ruling's three cases (code and file match; code or file differ; the stale-declaration rule)
  // on a real cargo build, and the parity of the two judges, the bash tool being the independent instrument.
  let _held = FIXTURE
    .lock()
    .unwrap_or_else(std::sync::PoisonError::into_inner);
  let _restored = fixture_guard::FixtureGuard::new(&verdicts());
  let (root, original) = refusal_repository()?;
  let directory = root.join("mutate/tests/fixture");
  let journal = root.join(".gate/journal");
  let rows = typewright_mutate::read_list::read_list(
    &typewright_mutate::disk_files::DiskFiles,
    &root.join("scripts/refusals.tsv"),
  )?;
  let context = typewright_mutate::mutant_context::MutantContext {
    repository: &root,
    directory: &directory,
    flags: &[],
    environment: &[],
    timeout: ORDINARY,
    journal: &journal,
    first: &[],
  };
  let mut outcomes = Vec::new();
  for row in &rows {
    let verdict = typewright_mutate::run_mutant::run_mutant(
      &typewright_mutate::disk_files::DiskFiles,
      &context,
      row,
    )?;
    std::assert_eq!(
      std::fs::read(directory.join("src/lib.rs"))?,
      original,
      "{}: the fixture was not restored",
      row.label
    );
    outcomes.push((
      row.label.clone(),
      typewright_mutate::row_outcome::RowOutcome::Ran(verdict),
    ));
  }
  let unmet = |reason: &str, tests: &[&str]| Verdict::RefusalUnmet {
    reason: reason.to_string(),
    tests: tests.iter().map(|name| name.to_string()).collect(),
  };
  // The evidence is the digest of the compiler's two lines; its value is checked against the bash tool's, which
  // extracts the lines with awk and hashes them with `shasum`, by the byte-for-byte comparison below.
  let evidence = match outcomes.first() {
    Some((
      _,
      typewright_mutate::row_outcome::RowOutcome::Ran(Verdict::Refused { evidence, .. }),
    )) => evidence.clone(),
    other => {
      return Err(Failure::from(format!(
        "R1-refused was not refused: {other:?}"
      )));
    }
  };
  std::assert_eq!(
    outcomes
      .iter()
      .map(|(label, outcome)| (label.as_str(), outcome.clone()))
      .collect::<Vec<_>>(),
    [
      ("R1-refused", Verdict::Refused { code: "E0277".to_string(), file: "src/lib.rs".to_string(), evidence }),
      ("R2-another-code", unmet("did not compile, but not with E0308 at src/lib.rs as `refuses E0308 src/lib.rs` says (it tested nothing)", &[])),
      ("R3-another-file", unmet("did not compile, but not with E0277 at src/main.rs as `refuses E0277 src/main.rs` says (it tested nothing)", &[])),
      ("R4-stale-and-killed", unmet("compiled, so `refuses E0277 src/lib.rs` is a stale refusal; the tests killed it", &["tests::doubles_two"])),
      ("R5-stale-and-survived", unmet("compiled, so `refuses E0277 src/lib.rs` is a stale refusal; the tests passed", &[])),
    ]
    .map(|(label, verdict)| (label, typewright_mutate::row_outcome::RowOutcome::Ran(verdict)))
  );
  let expected: String = std::iter::once(String::from(
    "mutation gate: scripts/refusals.tsv, tests run in mutate/tests/fixture/",
  ))
  .chain(std::iter::once(String::from(
    "baseline: the unmutated tree passes its judge",
  )))
  .chain(
    outcomes
      .iter()
      .map(|(label, outcome)| typewright_mutate::render_row::render_row(label, outcome)),
  )
  .chain(typewright_mutate::render_summary::render_summary(&outcomes))
  .map(|line| line + "\n")
  .collect();
  std::assert!(
    expected.contains("== of the 1 kills, 1 REFUSED: "),
    "{expected}"
  );
  // The bash tool finds its repository from its own path (`cd "$(dirname "$0")/.."`), so its tracked text is run
  // with `$0` naming where it would sit in this repository.
  let tool = std::fs::read_to_string(repository()?.join("scripts/mutate.sh"))?;
  let bash = std::process::Command::new("bash")
    .arg("-c")
    .arg(&tool)
    .arg(root.join("scripts/mutate.sh"))
    .args(["scripts/refusals.tsv", "mutate/tests/fixture"])
    .current_dir(&root)
    .output()?;
  std::assert_eq!(String::from_utf8(bash.stdout)?, expected);
  std::assert_eq!(bash.status.code(), Some(1));
  std::assert_eq!(std::fs::read(directory.join("src/lib.rs"))?, original);
  Ok(())
}
