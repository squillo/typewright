//! END TO END on the fixture crate: `run_gate` serves what the ledger knows, runs what it does not, records only named
//! kills, refuses to believe a damaged record, stops when the tree moves under it, and catches a false claim.
//!
//! The fixture (`tests/fixture`) is a real cargo crate (one function, one honest test); a tracked copy of it is
//! `fixture/` of the small tracked REPOSITORY `tests/fixtures/runner`, whose `scripts/fixture.tsv` each test writes. All
//! cargo runs are real. The expectations are written by hand; none is read back from a run.
//!
//! The four mutants of the list (all edit the third `x * 2` of the fixture's source, the code one):
//! `K1` to `x * 3` and `K2` to `x - 2` are killed by `doubles_two`; `S1` to `x + 2` SURVIVES (at 2 the two are equal);
//! `C1` to `std::process::abort()` makes the test process abort, which the judge reports as a crash, never a kill.
//!
//! IT EDITS ITS OWN TRACKED COPY, NEVER `tests/fixture` (as `fixture_verdicts` does), one test at a time and under a
//! `FixtureGuard` that writes the kept bytes back itself: this test judges the very code that restores files, so a
//! mutant that breaks the restore must not be able to corrupt the next baseline.
//!
//! Revision History
//! - 2026-10-28T12:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-10-28T15:20:00Z @AI(typewright-v1 P14 phase 4): the gate reports `GateEvent`s; the helpers render them with `render_event` and every assertion on the text is unchanged.
//! - 2026-11-28T01:24:59Z @AI(typewright-v1 SPD-3, on the owner's ruling "Two-stage judge"): `GATE` has no first stage; one test, appended last, of a gate with one.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-07T16:47:07Z @AI(typewright-v1 REFUSED record, on the owner's ruling "Add refusal record (Recommended)"): one test, appended last: a refused row leaves a refusal record (gate, label, code, file, base, evidence) under its own ledger key, and runs again on the next run while the kill beside it is served.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): runs in place in the tracked `tests/fixtures/runner`, one test at a time, under a guard that puts it back, even when a test fails.

extern crate hexser as _;
extern crate sha2 as _;
extern crate thiserror as _;

#[path = "support/fixture_guard.rs"]
mod fixture_guard;

type Failure = std::boxed::Box<dyn std::error::Error>;
type Exit = typewright_mutate::gate_exit::GateExit;

const GATE: typewright_mutate::gate::Gate = typewright_mutate::gate::Gate {
  name: "fixture",
  list: "fixture.tsv",
  root: "fixture",
  flags: &[],
  lane: typewright_mutate::lane::Lane::B,
  compiles: &["fixture"],
  reads: &[],
  first: &[],
};

/// One list row: all four edit the code occurrence (the third) of `x * 2`.
fn row(label: &str, new: &str) -> String {
  format!("{label}\tfixture/src/lib.rs\tx * 2\t{new}\t3\t-\n")
}

fn all_four() -> String {
  [
    row("K1-killed", "x * 3"),
    row("S1-survives", "x + 2"),
    row("K2-killed", "x - 2"),
    row("C1-aborts", "std::process::abort()"),
  ]
  .concat()
}

/// One test at a time on `tests/fixtures/runner`, which every test runs the gate in, in place.
static FIXTURE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Holds the runner repository for one test.
fn lock() -> std::sync::MutexGuard<'static, ()> {
  FIXTURE
    .lock()
    .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The tracked repository `tests/fixtures/runner` (the fixture crate and `scripts/fixture.tsv`) under a guard that puts
/// it back, with the list holding `rows`; the settings to run in it.
fn setup(
  rows: &str,
) -> Result<
  (
    fixture_guard::FixtureGuard,
    std::path::PathBuf,
    typewright_mutate::run_settings::RunSettings,
  ),
  Failure,
> {
  let repository =
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/runner");
  let restored = fixture_guard::FixtureGuard::new(&repository);
  std::fs::write(repository.join("scripts/fixture.tsv"), rows)?;
  let settings = typewright_mutate::settings_for::settings_for(
    &typewright_mutate::options::Options::default(),
    &repository,
    typewright_mutate::key::Key::of(b"runner fixture"),
    Vec::new(),
    1_800_000_000,
  );
  Ok((
    restored,
    repository,
    typewright_mutate::run_settings::RunSettings {
      timeout: std::time::Duration::from_secs(120),
      ..settings
    },
  ))
}

/// Runs the gate once, returning how it ended and every line it printed.
fn run(
  settings: &typewright_mutate::run_settings::RunSettings,
  gate: &typewright_mutate::gate::Gate,
) -> Result<(Exit, Vec<String>), Failure> {
  let mut lines = Vec::new();
  let exit = typewright_mutate::run_gate::run_gate(
    &typewright_mutate::disk_files::DiskFiles,
    settings,
    gate,
    &[],
    &mut |event| lines.extend(typewright_mutate::render_event::render_event(event)),
  )?;
  Ok((exit, lines))
}

fn has(lines: &[String], prefix: &str) -> bool {
  lines.iter().any(|line| line.starts_with(prefix))
}

fn keys(settings: &typewright_mutate::run_settings::RunSettings) -> Result<usize, Failure> {
  Ok(
    typewright_mutate::ledger_keys::ledger_keys(
      &typewright_mutate::disk_files::DiskFiles,
      &settings.ledger,
    )?
    .len(),
  )
}

/// The fixture is byte-identical to the tracked one and no journal entry is left.
fn untouched(
  repository: &std::path::Path,
  settings: &typewright_mutate::run_settings::RunSettings,
) -> Result<(), Failure> {
  let tracked =
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixture/src/lib.rs");
  std::assert_eq!(
    std::fs::read(repository.join("fixture/src/lib.rs"))?,
    std::fs::read(tracked)?,
    "the fixture was not restored"
  );
  std::assert_eq!(
    typewright_mutate::journal_pending::journal_pending(
      &typewright_mutate::disk_files::DiskFiles,
      &settings.journal
    )?
    .len(),
    0,
    "a journal entry is left"
  );
  Ok(())
}

#[test]
fn a_run_records_only_named_kills_and_the_next_run_serves_them_until_the_tree_changes()
-> Result<(), Failure> {
  // Test: RUN 1 (cold) prints the hit-rate line `0 served, 4 run (0%)`, runs the baseline, and gives K1 and K2
  // KILLED, S1 SURVIVED and C1 CRASHED (SIGABRT); the gate FAILS; the ledger holds exactly 2 records (the two
  // kills: the survivor and the crash are not recorded). RUN 2, same tree: K1 and K2 are `(served from ledger)`
  // with no test run, S1 and C1 run again, the line says `2 served, 2 run (50%)`. RUN 3 on a list of just K1 and K2:
  // everything is served, the baseline is `not needed`, the gate PASSES. RUN 4 after the fixture's source changes
  // by a comment: `0 served, 2 run (0%)`, the baseline runs, both are killed again, and the ledger has 4 records.
  // After each run the fixture is byte-identical to the tracked one (restored) and no journal entry is left.
  // Justification: this is the plan's phase 4 check in miniature: resume, a fully served tree, a changed tree, and
  // the two soundness rules (a crash and a survivor are never cached) on a real cargo run.
  let _held = lock();
  let (_restored, repository, settings) = setup(&all_four())?;

  let (exit, first) = run(&settings, &GATE)?;
  std::assert_eq!(exit, Exit::Failed, "{first:#?}");
  std::assert!(
    has(&first, "ledger: 0 served, 4 run (0%), 0 unreadable"),
    "{first:#?}"
  );
  std::assert!(
    has(&first, "baseline: the unmutated tree passes its judge"),
    "{first:#?}"
  );
  std::assert!(
    has(&first, "KILLED       K1-killed  by: tests::doubles_two "),
    "{first:#?}"
  );
  std::assert!(
    has(&first, "KILLED       K2-killed  by: tests::doubles_two "),
    "{first:#?}"
  );
  std::assert!(has(&first, "SURVIVED     S1-survives"), "{first:#?}");
  std::assert!(
    first
      .iter()
      .any(|line| line.starts_with("CRASHED      C1-aborts: ") && line.contains("SIGABRT")),
    "{first:#?}"
  );
  std::assert!(has(&first, "MUTATION GATE FAILED"), "{first:#?}");
  std::assert_eq!(
    keys(&settings)?,
    2,
    "only the two named kills may be recorded"
  );
  untouched(&repository, &settings)?;
  // What a record CLAIMS, field by field: its key, the gate's base, the label, the named test, and the run's clock.
  let measured = typewright_mutate::measure_gate::measure_gate(
    &typewright_mutate::disk_files::DiskFiles,
    &settings,
    &GATE,
    &[],
  )?;
  let listed = typewright_mutate::gate_rows::gate_rows(
    &typewright_mutate::disk_files::DiskFiles,
    &settings,
    &GATE,
  )?;
  let k1_key = typewright_mutate::mutant_key::mutant_key(&measured.base, &listed[0]);
  match typewright_mutate::ledger_get::ledger_get(
    &typewright_mutate::disk_files::DiskFiles,
    &settings.ledger,
    &k1_key,
  ) {
    typewright_mutate::lookup::Lookup::Hit(record) => {
      std::assert_eq!(record.key, k1_key);
      std::assert_eq!(record.base, measured.base);
      std::assert_eq!(record.label, "K1-killed");
      std::assert_eq!(record.tests, ["tests::doubles_two"]);
      std::assert_eq!(record.unix_seconds, 1_800_000_000);
    }
    other => std::panic!("K1 has no record: {other:?}"),
  }

  let (exit, second) = run(&settings, &GATE)?;
  std::assert_eq!(exit, Exit::Failed, "{second:#?}");
  std::assert!(
    has(&second, "ledger: 2 served, 2 run (50%), 0 unreadable"),
    "{second:#?}"
  );
  // Something must run, so the baseline runs even though two kills are served.
  std::assert!(
    has(&second, "baseline: the unmutated tree passes its judge"),
    "{second:#?}"
  );
  std::assert!(
    has(
      &second,
      "KILLED       K1-killed  by: tests::doubles_two (served from ledger)"
    ),
    "{second:#?}"
  );
  std::assert!(
    has(
      &second,
      "KILLED       K2-killed  by: tests::doubles_two (served from ledger)"
    ),
    "{second:#?}"
  );
  std::assert!(has(&second, "SURVIVED     S1-survives"), "{second:#?}");
  std::assert_eq!(keys(&settings)?, 2);
  untouched(&repository, &settings)?;

  std::fs::write(
    repository.join("scripts/fixture.tsv"),
    [row("K1-killed", "x * 3"), row("K2-killed", "x - 2")].concat(),
  )?;
  let (exit, third) = run(&settings, &GATE)?;
  std::assert_eq!(exit, Exit::Ok, "{third:#?}");
  std::assert!(
    has(&third, "ledger: 2 served, 0 run (100%), 0 unreadable"),
    "{third:#?}"
  );
  std::assert!(
    has(
      &third,
      "baseline: not needed (every kill is served from the ledger)"
    ),
    "{third:#?}"
  );
  std::assert!(
    has(
      &third,
      "== 2 mutants: 2 KILLED, 0 SURVIVED, 0 EXPECTED, 0 INVALID, 0 NOT APPLIED, 0 stale note(s)"
    ),
    "{third:#?}"
  );
  std::assert!(has(&third, "MUTATION GATE OK"), "{third:#?}");

  // RE-VERIFICATION, the happy path: with `reverify` 1, exactly the one kill the day's pick names is run again (and
  // dies again: `(re-verified)`), the other is still served, and the baseline now runs because something must.
  let rows = typewright_mutate::gate_rows::gate_rows(
    &typewright_mutate::disk_files::DiskFiles,
    &settings,
    &GATE,
  )?;
  let candidates: Vec<(String, typewright_mutate::key::Key)> = rows
    .iter()
    .map(|each| {
      (
        each.label.clone(),
        typewright_mutate::mutant_key::mutant_key(&measured.base, each),
      )
    })
    .collect();
  // The clock is chosen so that the pick on this day and on the day BEFORE it differ (a day number computed as
  // `seconds / 86_401` would land one day early and pick the other kill).
  let day = (20_000_u64..)
    .find(|day| {
      typewright_mutate::reverify_pick::reverify_pick(&candidates, 1, *day)
        != typewright_mutate::reverify_pick::reverify_pick(&candidates, 1, *day - 1)
    })
    .unwrap_or(20_000);
  let picked = typewright_mutate::reverify_pick::reverify_pick(&candidates, 1, day);
  std::assert_eq!(picked.len(), 1);
  let other = candidates
    .iter()
    .map(|(label, _)| label)
    .find(|label| **label != picked[0])
    .cloned()
    .unwrap_or_default();
  let checking = typewright_mutate::run_settings::RunSettings {
    reverify: 1,
    now_seconds: day * 86_400,
    ..settings.clone()
  };
  let (exit, fifth) = run(&checking, &GATE)?;
  std::assert_eq!(exit, Exit::Ok, "{fifth:#?}");
  std::assert!(
    has(&fifth, "ledger: 2 served, 0 run (100%), 0 unreadable"),
    "{fifth:#?}"
  );
  std::assert!(
    has(&fifth, "baseline: the unmutated tree passes its judge"),
    "{fifth:#?}"
  );
  std::assert!(
    has(
      &fifth,
      &format!(
        "KILLED       {}  by: tests::doubles_two (re-verified)",
        picked[0]
      )
    ),
    "{fifth:#?}"
  );
  std::assert!(
    has(
      &fifth,
      &format!("KILLED       {other}  by: tests::doubles_two (served from ledger)")
    ),
    "{fifth:#?}"
  );

  let mut source = std::fs::read_to_string(repository.join("fixture/src/lib.rs"))?;
  source.push_str("\n// edited after the kills were recorded\n");
  std::fs::write(repository.join("fixture/src/lib.rs"), source)?;
  let (exit, fourth) = run(&settings, &GATE)?;
  std::assert_eq!(exit, Exit::Ok, "{fourth:#?}");
  std::assert!(
    has(&fourth, "ledger: 0 served, 2 run (0%), 0 unreadable"),
    "{fourth:#?}"
  );
  std::assert!(
    has(&fourth, "baseline: the unmutated tree passes its judge"),
    "{fourth:#?}"
  );
  std::assert!(
    !fourth
      .iter()
      .any(|line| line.contains("served from ledger")),
    "{fourth:#?}"
  );
  std::assert_eq!(
    keys(&settings)?,
    4,
    "the changed tree has its own keys; the old records stay until pruned"
  );
  Ok(())
}

#[test]
fn a_tree_that_changes_while_the_gate_runs_stops_it_and_records_nothing_more() -> Result<(), Failure>
{
  // Test: with rows K1 then K2, an edit to the fixture's `Cargo.toml` made right after K1's line is printed (as a
  // sister's edit would be) is caught after K2 runs: the gate ends `TreeChanged`, prints a TREE CHANGED line naming
  // `fixture`, prints no line for K2, and the ledger holds K1's record only (it was written before the change).
  // Justification: the design book ch15 §320: a verdict measured across a write is torn. K2's kill, if recorded, would
  // be a claim about a tree that was never the one in the key.
  let _held = lock();
  let (_restored, repository, settings) =
    setup(&[row("K1-killed", "x * 3"), row("K2-killed", "x - 2")].concat())?;
  let manifest = repository.join("fixture/Cargo.toml");
  let mut lines = Vec::new();
  let exit = typewright_mutate::run_gate::run_gate(
    &typewright_mutate::disk_files::DiskFiles,
    &settings,
    &GATE,
    &[],
    &mut |event| {
      for line in typewright_mutate::render_event::render_event(event) {
        if line.starts_with("KILLED       K1-killed") {
          let mut text = std::fs::read_to_string(&manifest).unwrap_or_default();
          text.push_str("\n# touched by a sister lane\n");
          let _ = std::fs::write(&manifest, text);
        }
        lines.push(line);
      }
    },
  )?;
  std::assert_eq!(exit, Exit::TreeChanged, "{lines:#?}");
  std::assert!(
    lines
      .iter()
      .any(|line| line.starts_with("TREE CHANGED: fixture changed")),
    "{lines:#?}"
  );
  std::assert!(!has(&lines, "KILLED       K2-killed"), "{lines:#?}");
  std::assert!(
    !has(&lines, "MUTATION GATE"),
    "a stopped gate prints no verdict: {lines:#?}"
  );
  std::assert_eq!(
    keys(&settings)?,
    1,
    "only K1, recorded before the tree moved"
  );
  untouched(&repository, &settings)?;
  Ok(())
}

#[test]
fn a_false_record_is_caught_by_reverify_removed_and_the_gate_stops() -> Result<(), Failure> {
  // Test: a planted record claims S1 (which really survives) is killed by `tests::doubles_two`, under S1's real key.
  // With `reverify` at 10 the record is chosen, S1 is run, it SURVIVES, the gate ends `ReverifyFailed`, a REVERIFY
  // FAILED line names S1, the record is gone from the ledger, and K1 (after S1 in the list) never ran.
  // Justification: the ledger is a claim, not proof (§401). `--reverify` is the way a false claim is found, and a
  // false claim that stayed would be served as a kill on every later run.
  let _held = lock();
  let (_restored, repository, settings) =
    setup(&[row("S1-survives", "x + 2"), row("K1-killed", "x * 3")].concat())?;
  let measured = typewright_mutate::measure_gate::measure_gate(
    &typewright_mutate::disk_files::DiskFiles,
    &settings,
    &GATE,
    &[],
  )?;
  let rows = typewright_mutate::gate_rows::gate_rows(
    &typewright_mutate::disk_files::DiskFiles,
    &settings,
    &GATE,
  )?;
  let key = typewright_mutate::mutant_key::mutant_key(&measured.base, &rows[0]);
  let false_record = typewright_mutate::ledger_record::LedgerRecord {
    key: key.clone(),
    base: measured.base.clone(),
    label: "S1-survives".to_string(),
    tests: vec!["tests::doubles_two".to_string()],
    unix_seconds: 1,
  };
  typewright_mutate::ledger_put::ledger_put(
    &typewright_mutate::disk_files::DiskFiles,
    &settings.ledger,
    &false_record,
  )?;
  std::assert_eq!(keys(&settings)?, 1);

  let settings = typewright_mutate::run_settings::RunSettings {
    reverify: 10,
    ..settings
  };
  let (exit, lines) = run(&settings, &GATE)?;
  std::assert_eq!(exit, Exit::ReverifyFailed, "{lines:#?}");
  std::assert!(
    has(&lines, "ledger: 1 served, 1 run (50%), 0 unreadable"),
    "{lines:#?}"
  );
  std::assert!(
    lines
      .iter()
      .any(|line| line.starts_with("REVERIFY FAILED: S1-survives")),
    "{lines:#?}"
  );
  std::assert_eq!(
    typewright_mutate::ledger_get::ledger_get(
      &typewright_mutate::disk_files::DiskFiles,
      &settings.ledger,
      &key
    ),
    typewright_mutate::lookup::Lookup::Miss
  );
  std::assert!(!has(&lines, "KILLED       K1-killed"), "{lines:#?}");
  untouched(&repository, &settings)?;

  let honest = typewright_mutate::run_settings::RunSettings {
    reverify: 0,
    ..settings
  };
  typewright_mutate::ledger_put::ledger_put(
    &typewright_mutate::disk_files::DiskFiles,
    &honest.ledger,
    &false_record,
  )?;
  let (exit, lines) = run(&honest, &GATE)?;
  // The hazard, pinned: S1 really survives, yet with the false record served the gate PASSES. Nothing but
  // re-deriving the claim (`--reverify`) can tell, which is exactly what it exists for.
  std::assert_eq!(exit, Exit::Ok, "{lines:#?}");
  std::assert!(
    has(
      &lines,
      "KILLED       S1-survives  by: tests::doubles_two (served from ledger)"
    ),
    "{lines:#?}"
  );
  Ok(())
}

#[test]
fn a_damaged_record_is_reported_and_its_mutant_runs_and_replaces_it() -> Result<(), Failure> {
  // Test: with garbage written where K1's record belongs, the run prints `1 unreadable` in the hit-rate line and a
  // `cannot be believed` line, K1 runs (baseline included) and is KILLED, and the record is now a valid hit.
  // Justification: a damaged ledger must cost a re-run and be visible; it must never be believed and never abort.
  let _held = lock();
  let (_restored, _, settings) = setup(&row("K1-killed", "x * 3"))?;
  let measured = typewright_mutate::measure_gate::measure_gate(
    &typewright_mutate::disk_files::DiskFiles,
    &settings,
    &GATE,
    &[],
  )?;
  let rows = typewright_mutate::gate_rows::gate_rows(
    &typewright_mutate::disk_files::DiskFiles,
    &settings,
    &GATE,
  )?;
  let key = typewright_mutate::mutant_key::mutant_key(&measured.base, &rows[0]);
  let path = typewright_mutate::ledger_path::ledger_path(&settings.ledger, &key);
  std::fs::create_dir_all(path.parent().ok_or_else(|| Failure::from("no parent"))?)?;
  std::fs::write(&path, "not a record")?;

  let (exit, lines) = run(&settings, &GATE)?;
  std::assert_eq!(exit, Exit::Ok, "{lines:#?}");
  std::assert!(
    has(&lines, "ledger: 0 served, 1 run (0%), 1 unreadable"),
    "{lines:#?}"
  );
  std::assert!(
    lines
      .iter()
      .any(|line| line.starts_with("ledger: the record for K1-killed cannot be believed")),
    "{lines:#?}"
  );
  std::assert!(
    has(&lines, "KILLED       K1-killed  by: tests::doubles_two "),
    "{lines:#?}"
  );
  std::assert!(matches!(
    typewright_mutate::ledger_get::ledger_get(
      &typewright_mutate::disk_files::DiskFiles,
      &settings.ledger,
      &key
    ),
    typewright_mutate::lookup::Lookup::Hit(_)
  ));
  Ok(())
}

#[test]
fn a_baseline_that_fails_stops_the_gate_before_anything_is_mutated_or_recorded()
-> Result<(), Failure> {
  // Test: a gate whose judge turns on the fixture's `fail` feature (one test fails on the UNMUTATED tree) ends
  // `BaselineRed`, prints a line starting `BASELINE RED` and part of the log naming `fails_on_purpose`, records
  // nothing, and leaves the fixture untouched.
  // Justification: with a red baseline every mutant would read as killed. This is the precondition of every
  // verdict, and `BASELINE RED` is a line the M1 driver looks for.
  let red = typewright_mutate::gate::Gate {
    flags: &["--features", "fail"],
    ..GATE
  };
  let _held = lock();
  let (_restored, repository, settings) = setup(&row("K1-killed", "x * 3"))?;
  let (exit, lines) = run(&settings, &red)?;
  std::assert_eq!(exit, Exit::BaselineRed, "{lines:#?}");
  std::assert!(has(&lines, "BASELINE RED"), "{lines:#?}");
  std::assert!(
    lines.iter().any(|line| line.contains("fails_on_purpose")),
    "{lines:#?}"
  );
  std::assert!(!has(&lines, "KILLED"), "{lines:#?}");
  std::assert_eq!(keys(&settings)?, 0);
  untouched(&repository, &settings)?;
  Ok(())
}

#[test]
fn two_rows_with_the_same_edit_share_one_record_whatever_their_labels() -> Result<(), Failure> {
  // Test: rows `A` and `B` that make the identical edit (they differ only in label and note) share one ledger key:
  // after the first run the ledger has ONE record, and the second run serves both rows from it.
  // Justification: the key is the edit on the tree, not the label (renaming or annotating a mutant must not discard
  // a kill). The cost of that is that duplicate rows are one question; this pins both halves.
  let rows = [row("A-one", "x * 3"), row("B-two", "x * 3")].concat();
  let _held = lock();
  let (_restored, _, settings) = setup(&rows)?;
  let (exit, first) = run(&settings, &GATE)?;
  std::assert_eq!(exit, Exit::Ok, "{first:#?}");
  std::assert_eq!(keys(&settings)?, 1);
  let (exit, second) = run(&settings, &GATE)?;
  std::assert_eq!(exit, Exit::Ok, "{second:#?}");
  std::assert!(
    has(&second, "ledger: 2 served, 0 run (100%), 0 unreadable"),
    "{second:#?}"
  );
  std::assert!(has(&second, "baseline: not needed"), "{second:#?}");
  Ok(())
}

#[test]
fn a_ledger_that_cannot_be_written_is_reported_and_the_run_goes_on() -> Result<(), Failure> {
  // Test: with the ledger path occupied by a regular file (so every read says `unreadable` and every write fails),
  // the gate still ends Ok with K1 killed, the hit-rate line counts the row as unreadable, and a `could not record`
  // line names K1. Nothing is written to the file.
  // Justification: the ledger is a cache. Losing a write costs a re-run later; it must never fail or abort the gate
  // that has just produced a correct verdict.
  let _held = lock();
  let (_restored, _, settings) = setup(&row("K1-killed", "x * 3"))?;
  if let Some(parent) = settings.ledger.parent() {
    std::fs::create_dir_all(parent)?;
  }
  std::fs::write(
    &settings.ledger,
    "a file where the ledger directory belongs",
  )?;
  let (exit, lines) = run(&settings, &GATE)?;
  std::assert_eq!(exit, Exit::Ok, "{lines:#?}");
  std::assert!(
    has(&lines, "ledger: 0 served, 1 run (0%), 1 unreadable"),
    "{lines:#?}"
  );
  std::assert!(
    has(&lines, "KILLED       K1-killed  by: tests::doubles_two "),
    "{lines:#?}"
  );
  std::assert!(
    lines.iter().any(
      |line| line.starts_with("ledger: could not record K1-killed: ")
        && line.len() > "ledger: could not record K1-killed: ".len()
    ),
    "the line must carry the reason, not just the prefix: {lines:#?}"
  );
  std::assert_eq!(
    std::fs::read_to_string(&settings.ledger)?,
    "a file where the ledger directory belongs"
  );
  Ok(())
}

/// A gate that runs the fixture with its `needs_env` feature, so its judge fails unless `MUTATE_FIXTURE_NEEDS` is given.
const NEEDS: typewright_mutate::gate::Gate = typewright_mutate::gate::Gate {
  flags: &["--features", "needs_env"],
  ..GATE
};

#[test]
fn the_judge_environment_reaches_the_baseline_and_every_mutant() -> Result<(), Failure> {
  // Test: with the feature `needs_env` on, the fixture's judge FAILS unless `MUTATE_FIXTURE_NEEDS` is set. Given the
  // variable, the baseline passes, the survivor S1 SURVIVES, and K1 is killed by `doubles_two` ALONE. (A runner that
  // gave its mutants no environment would read S1 as killed, and K1 as killed by `needs_environment` too.) Given NO
  // variable, the baseline is RED and names `needs_environment`.
  // Justification: this is what the oracle gate's corpus variables depend on. The baseline takes the same value as the
  // mutants, so dropping it for the mutants alone is invisible to any test that cannot make the two differ.
  let _held = lock();
  let (restored, _, settings) =
    setup(&[row("S1-survives", "x + 2"), row("K1-killed", "x * 3")].concat())?;
  let given = [("MUTATE_FIXTURE_NEEDS".to_string(), "1".to_string())];
  let mut lines = Vec::new();
  let exit = typewright_mutate::run_gate::run_gate(
    &typewright_mutate::disk_files::DiskFiles,
    &settings,
    &NEEDS,
    &given,
    &mut |event| lines.extend(typewright_mutate::render_event::render_event(event)),
  )?;
  std::assert_eq!(exit, Exit::Failed, "{lines:#?}");
  std::assert!(
    has(&lines, "baseline: the unmutated tree passes its judge"),
    "{lines:#?}"
  );
  std::assert!(has(&lines, "SURVIVED     S1-survives"), "{lines:#?}");
  std::assert!(
    has(&lines, "KILLED       K1-killed  by: tests::doubles_two "),
    "{lines:#?}"
  );
  std::assert!(
    !lines.iter().any(|line| line.contains("needs_environment")),
    "{lines:#?}"
  );
  // The repository is put back before the second run, as the fresh one it stood for.
  drop(restored);
  let (_restored, _, bare) = setup(&row("K1-killed", "x * 3"))?;
  let (exit, lines) = {
    let mut lines = Vec::new();
    let exit = typewright_mutate::run_gate::run_gate(
      &typewright_mutate::disk_files::DiskFiles,
      &bare,
      &NEEDS,
      &[],
      &mut |event| lines.extend(typewright_mutate::render_event::render_event(event)),
    )?;
    (exit, lines)
  };
  std::assert_eq!(exit, Exit::BaselineRed, "{lines:#?}");
  std::assert!(
    lines.iter().any(|line| line.contains("needs_environment")),
    "{lines:#?}"
  );
  Ok(())
}

#[test]
fn the_baseline_is_given_the_judge_environment_too() -> Result<(), Failure> {
  // Test: with `MUTATE_FIXTURE_FAIL` given to the judge, the fixture's `environment_gate` fails on the UNMUTATED
  // tree, so the gate ends `BaselineRed` naming `environment_gate`, before any mutant runs.
  // Justification: the opposite hazard to the test above: a baseline run without the environment would pass and the
  // mutants would then all read as killed by a test that fails for the environment, not for the mutant.
  let _held = lock();
  let (_restored, _, settings) = setup(&row("K1-killed", "x * 3"))?;
  let given = [("MUTATE_FIXTURE_FAIL".to_string(), "1".to_string())];
  let mut lines = Vec::new();
  let exit = typewright_mutate::run_gate::run_gate(
    &typewright_mutate::disk_files::DiskFiles,
    &settings,
    &GATE,
    &given,
    &mut |event| lines.extend(typewright_mutate::render_event::render_event(event)),
  )?;
  std::assert_eq!(exit, Exit::BaselineRed, "{lines:#?}");
  std::assert!(
    lines.iter().any(|line| line.contains("environment_gate")),
    "{lines:#?}"
  );
  std::assert!(!has(&lines, "KILLED"), "{lines:#?}");
  Ok(())
}

#[test]
fn the_journal_is_written_where_the_settings_say_and_a_journal_that_cannot_be_written_stops_the_gate()
-> Result<(), Failure> {
  // Test: with the journal path occupied by a regular file, the first mutant cannot journal its edit, so `run_gate`
  // returns a `Journal` error and the fixture's source is untouched. (A run that journalled somewhere else would not
  // notice and would go on.)
  // Justification: the journal is what makes an interrupted edit recoverable. If its location were wrong the edit would
  // go ahead unprotected, and nothing else observable would differ until a run was actually killed.
  let _held = lock();
  let (_restored, repository, settings) = setup(&row("K1-killed", "x * 3"))?;
  let blocked = repository.join("journal-is-a-file");
  std::fs::write(&blocked, "not a directory")?;
  let settings = typewright_mutate::run_settings::RunSettings {
    journal: blocked,
    ..settings
  };
  let outcome = typewright_mutate::run_gate::run_gate(
    &typewright_mutate::disk_files::DiskFiles,
    &settings,
    &GATE,
    &[],
    &mut |_| {},
  );
  std::assert!(
    matches!(
      outcome,
      Err(typewright_mutate::mutate_error::MutateError::Journal { .. })
    ),
    "{outcome:?}"
  );
  let tracked =
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixture/src/lib.rs");
  std::assert_eq!(
    std::fs::read(repository.join("fixture/src/lib.rs"))?,
    std::fs::read(tracked)?
  );
  Ok(())
}

#[test]
fn every_mutant_is_judged_through_the_gates_first_stage_and_the_baseline_runs_only_the_full_judge()
-> Result<(), Failure> {
  // Test: a gate whose judge is the fixture's whole suite and whose first stage is `--lib --features fail`, a stage that
  // is NOT its judge's own (no gate in `GATES` may have one): the baseline passes, because it runs the full judge alone;
  // the survivor S1 reads KILLED by `tests::fails_on_purpose`, the first stage's own failing test; the gate passes; the
  // fixture is restored.
  // Justification: `run_gate` must hand every mutant the gate's first stage. With one stage S1 survives, so a runner that
  // dropped the stage anywhere on the way to `staged_judge` would read SURVIVED here. It also shows why `gates.rs`
  // requires a first stage to be its judge's `--lib` under the judge's features: the baseline cannot see a first stage
  // that fails on its own.
  let staged = typewright_mutate::gate::Gate {
    first: &["--lib", "--features", "fail"],
    ..GATE
  };
  let _held = lock();
  let (_restored, repository, settings) = setup(&row("S1-survives", "x + 2"))?;
  let (exit, lines) = run(&settings, &staged)?;
  std::assert_eq!(exit, Exit::Ok, "{lines:#?}");
  std::assert!(
    has(&lines, "baseline: the unmutated tree passes its judge"),
    "{lines:#?}"
  );
  std::assert!(
    lines.iter().any(|line| line.starts_with("KILLED")
      && line.contains("S1-survives")
      && line.contains("tests::fails_on_purpose")),
    "{lines:#?}"
  );
  untouched(&repository, &settings)?;
  Ok(())
}

#[test]
fn a_refused_row_leaves_a_refusal_record_and_runs_again_next_time() -> Result<(), Failure> {
  // Test: a gate of one refused row (`x * "2"`, declaring `refuses E0277 src/lib.rs`) and one killed row passes; the
  // REFUSED line ends with its evidence; the ledger holds two records: the kill under the mutant's key and, under
  // `RefusalRecord::ledger_key` of the refused row's key, a refusal record for gate `fixture`, label `R1-refused`,
  // E0277 at src/lib.rs, under the gate's base, with the same evidence. A second run serves the kill and RUNS the
  // refused row again (a refusal is never served), REFUSED with the same evidence.
  // Justification: the owner's ruling "Add refusal record": a REFUSED row must leave evidence that `receipt write`
  // can name; this is the run writing it, end to end on a real cargo build.
  let rows = format!(
    "R1-refused\tfixture/src/lib.rs\tx * 2\tx * \"2\"\t3\trefuses E0277 src/lib.rs\n{}",
    row("K1-killed", "x * 3")
  );
  let _held = lock();
  let (_restored, repository, settings) = setup(&rows)?;
  let (exit, first) = run(&settings, &GATE)?;
  std::assert_eq!(exit, Exit::Ok, "{first:#?}");
  let refused_line = first
    .iter()
    .find(|line| {
      line.starts_with("REFUSED      R1-refused  by: the compiler, E0277 at src/lib.rs (evidence ")
    })
    .ok_or_else(|| Failure::from(format!("no REFUSED line: {first:#?}")))?
    .clone();
  std::assert_eq!(keys(&settings)?, 2);
  let measured = typewright_mutate::measure_gate::measure_gate(
    &typewright_mutate::disk_files::DiskFiles,
    &settings,
    &GATE,
    &[],
  )?;
  let parsed = typewright_mutate::parse_list::parse_list(&rows)?;
  let key = typewright_mutate::mutant_key::mutant_key(&measured.base, &parsed[0]);
  let stored = match typewright_mutate::ledger_get::ledger_get(
    &typewright_mutate::disk_files::DiskFiles,
    &settings.ledger,
    &typewright_mutate::refusal_record::RefusalRecord::ledger_key(&key),
  ) {
    typewright_mutate::lookup::Lookup::Hit(record) => record,
    other => return Err(Failure::from(format!("no refusal record: {other:?}"))),
  };
  let record = typewright_mutate::refusal_record::RefusalRecord::from_ledger(&stored, &key)?;
  std::assert_eq!(
    (
      record.gate.as_str(),
      record.label.as_str(),
      record.refusal.text(),
      &record.base
    ),
    (
      "fixture",
      "R1-refused",
      "refuses E0277 src/lib.rs".to_string(),
      &measured.base
    )
  );
  std::assert!(
    refused_line.ends_with(&format!("(evidence {})", record.evidence.as_str())),
    "{refused_line}"
  );
  let (exit, second) = run(&settings, &GATE)?;
  std::assert_eq!(exit, Exit::Ok, "{second:#?}");
  std::assert!(second.contains(&refused_line), "{second:#?}");
  std::assert!(
    has(
      &second,
      "KILLED       K1-killed  by: tests::doubles_two (served from ledger)"
    ),
    "{second:#?}"
  );
  untouched(&repository, &settings)?;
  Ok(())
}
