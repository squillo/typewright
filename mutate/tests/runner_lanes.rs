//! END TO END on two fixture crates: `run_gates` takes the lock, refuses what must be refused, runs lane A beside
//! lane B, leaves each gate's `.out` and `.exit` where the M1 driver reads them, and stops a lane at an outcome that
//! ends the run.
//!
//! Two tracked copies of the fixture crate, `fixture` (gate in lane B) and `fixture2` (gate in lane A), in the tracked
//! repository `tests/fixtures/lanes`, each with a one-row list (`K1` to `x * 3`, killed by `doubles_two`). The tests run
//! in it in place, one at a time, under a `FixtureGuard` that puts back what a run or a test wrote. Every cargo run is real; expectations are by hand.
//!
//! Revision History
//! - 2026-10-28T16:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-11-28T01:06:53Z @AI(typewright-v1 gate speed SPD-2, on the owner's ruling "dom-gen to lane A"): two tests, appended LAST, of a lane-A gate that reads the crate root (`TYPEWRIGHT_ROOT`): it is given a snapshot of exactly the dom-gen paths and no other gate's variable, and a run of it alone regenerates no corpus. No existing test changed.
//! - 2026-11-28T01:24:59Z @AI(typewright-v1 SPD-3, on the owner's ruling "Two-stage judge"): the test gates have no first stage (`first`).
//! - 2026-12-01T13:31:38Z @AI(typewright-v1 SPD-1 step R10, on the owner's rulings "Add the path and entry (Recommended)" and "Add it there too (Recommended)"): the dom-gen snapshot's spelled-out paths gain the TypeScript scanner excerpt, appended LAST, as `DOM_GEN_ROOT` does (fourteen with `Cargo.toml`); the snapshot the two tests count is 14 files, the rest of their assertions unchanged.
//! - 2026-12-01T15:49:38Z @AI(typewright-v1 tour gap G4 take-in, on the owner's rulings "Check against lib.dom (Recommended)" and "Add the 15th path (Recommended)"): the dom-gen snapshot's spelled-out paths gain the harness's reflected ARIA list, appended LAST (fifteen with `Cargo.toml`); the snapshot the two tests count is 15 files, the rest of their assertions unchanged.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-30T23:01:03Z @AI(typewright-v1 0.2.0 gate fix, on the owner's rulings "Add the 16th path (Recommended)" and "Add it there too (Recommended)"): the dom-gen snapshot's spelled-out paths gain `src/domain/ts_module/host_member.rs`, appended LAST (sixteen with `Cargo.toml`); the snapshot the two tests count is 16 files, the rest of their assertions unchanged.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): runs in place in the tracked `tests/fixtures/lanes`, one test at a time, under a guard that puts it back, even when a test fails.

extern crate hexser as _;
extern crate sha2 as _;
extern crate thiserror as _;

#[path = "support/fixture_guard.rs"]
mod fixture_guard;

type Failure = std::boxed::Box<dyn std::error::Error>;
type Exit = typewright_mutate::gate_exit::GateExit;

const B: typewright_mutate::gate::Gate = typewright_mutate::gate::Gate {
  name: "fixture",
  list: "fixture.tsv",
  root: "fixture",
  flags: &[],
  lane: typewright_mutate::lane::Lane::B,
  compiles: &["fixture"],
  reads: &[],
  first: &[],
};
const A: typewright_mutate::gate::Gate = typewright_mutate::gate::Gate {
  name: "fixture2",
  list: "fixture2.tsv",
  root: "fixture2",
  flags: &[],
  lane: typewright_mutate::lane::Lane::A,
  compiles: &["fixture2"],
  reads: &[],
  first: &[],
};
const B2: typewright_mutate::gate::Gate = typewright_mutate::gate::Gate {
  lane: typewright_mutate::lane::Lane::B,
  ..A
};

fn row(label: &str, new: &str) -> String {
  format!("{label}\t{{root}}/src/lib.rs\tx * 2\t{new}\t3\t-\n")
}

/// One test at a time on `tests/fixtures/lanes`, which every test runs the gates in, in place.
static FIXTURE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Holds the lanes repository for one test.
fn lock() -> std::sync::MutexGuard<'static, ()> {
  FIXTURE
    .lock()
    .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The tracked repository `tests/fixtures/lanes` (the fixture crate as `fixture` and `fixture2`, each with its own
/// list) under a guard that puts it back; the settings to run in it.
fn setup() -> Result<
  (
    fixture_guard::FixtureGuard,
    std::path::PathBuf,
    typewright_mutate::run_settings::RunSettings,
  ),
  Failure,
> {
  let repository =
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/lanes");
  let restored = fixture_guard::FixtureGuard::new(&repository);
  let settings = typewright_mutate::settings_for::settings_for(
    &typewright_mutate::options::Options::default(),
    &repository,
    typewright_mutate::key::Key::of(b"lanes fixture"),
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

/// Runs the gates and returns the exit and every progress line.
fn run(
  settings: &typewright_mutate::run_settings::RunSettings,
  gates: &[typewright_mutate::gate::Gate],
) -> (Exit, Vec<String>) {
  let lines = std::sync::Mutex::new(Vec::new());
  let exit = typewright_mutate::run_gates::run_gates(
    &typewright_mutate::disk_files::DiskFiles,
    settings,
    gates,
    &|line: &str| {
      if let Ok(mut all) = lines.lock() {
        all.push(line.to_string());
      }
    },
  );
  (exit, lines.into_inner().unwrap_or_default())
}

fn has(lines: &[String], prefix: &str) -> bool {
  lines.iter().any(|line| line.starts_with(prefix))
}

#[test]
fn both_lanes_run_and_each_gate_leaves_its_out_and_exit_files_and_the_lock_is_released()
-> Result<(), Failure> {
  // Test: with `fixture` in lane B and `fixture2` in lane A, one run ends Ok; both gates' progress lines appear
  // (`lane B: fixture ...`, `lane A: fixture2 ...`); `fixture.out` and `fixture2.out` each hold the gate's lines
  // ending `MUTATION GATE OK`; each `.exit` holds `0` and a line break; the summary lists both as OK and ends
  // `ALL MUTATION GATES OK`; and the lock file is gone afterwards.
  // Justification: this is the contract the M1 driver and `mutate-all.sh`'s summary read, plus the thread-scope plumbing.
  let _held = lock();
  let (_restored, _, settings) = setup()?;
  let (exit, lines) = run(&settings, &[B, A]);
  std::assert_eq!(exit, Exit::Ok, "{lines:#?}");
  std::assert!(has(&lines, "lane B: fixture ..."), "{lines:#?}");
  std::assert!(has(&lines, "lane A: fixture2 ..."), "{lines:#?}");
  std::assert!(
    has(&lines, "lane B: fixture exit=0 (== 1 mutants: 1 KILLED"),
    "{lines:#?}"
  );
  std::assert!(has(&lines, "ALL MUTATION GATES OK"), "{lines:#?}");
  for name in ["fixture", "fixture2"] {
    let out = std::fs::read_to_string(settings.output.join(format!("{name}.out")))?;
    std::assert!(
      out.contains("KILLED       K1-killed  by: tests::doubles_two "),
      "{name}: {out}"
    );
    std::assert!(
      out.trim_end().ends_with("MUTATION GATE OK"),
      "{name}: {out}"
    );
    std::assert_eq!(
      std::fs::read_to_string(settings.output.join(format!("{name}.exit")))?,
      "0\n"
    );
  }
  std::assert!(
    lines
      .iter()
      .any(|line| line.starts_with("  OK      fixture ")),
    "{lines:#?}"
  );
  std::assert!(!settings.lock.exists(), "the lock was not released");
  Ok(())
}

#[test]
fn a_run_while_the_lock_is_held_is_refused_and_touches_nothing() -> Result<(), Failure> {
  // Test: with the lock held, `run_gates` returns `Refused`, says another run holds the lock, and writes no `.out`.
  // Justification: the gates edit sources in place; two runs would judge one mutant against the other's edit.
  let _held = lock();
  let (_restored, _, settings) = setup()?;
  let held = typewright_mutate::run_lock::RunLock::acquire(
    &typewright_mutate::disk_files::DiskFiles,
    &settings.lock,
  )?;
  let (exit, lines) = run(&settings, &[B]);
  std::assert_eq!(exit, Exit::Refused, "{lines:#?}");
  std::assert!(
    lines
      .iter()
      .any(|line| line.contains("another run holds the lock")),
    "{lines:#?}"
  );
  std::assert!(!settings.output.join("fixture.out").exists());
  drop(held);
  Ok(())
}

#[test]
fn a_pending_journal_entry_refuses_the_run_until_recovery_puts_the_file_back() -> Result<(), Failure>
{
  // Test: a source file left mutated with its journal entry makes `run_gates` return `JournalPending` (6) with a
  // PENDING line and no `.out`; after `recover_command` the file is the original again, and the same run is Ok.
  // Justification: this is the owner's "journal" ruling in running code: a possibly-mutated tree is never measured.
  let _held = lock();
  let (_restored, repository, settings) = setup()?;
  let file = repository.join("fixture/src/lib.rs");
  let original = std::fs::read(&file)?;
  typewright_mutate::journal_write::journal_write(
    &typewright_mutate::disk_files::DiskFiles,
    &settings.journal,
    &file,
    &original,
  )?;
  std::fs::write(&file, "pub fn double(x: i32) -> i32 { x * 99 }\n")?;
  let (exit, lines) = run(&settings, &[B]);
  std::assert_eq!(exit, Exit::JournalPending, "{lines:#?}");
  std::assert!(has(&lines, "PENDING "), "{lines:#?}");
  std::assert!(!settings.output.join("fixture.out").exists());
  let (recovered, _) = typewright_mutate::recover_command::recover_command(
    &typewright_mutate::disk_files::DiskFiles,
    &settings.journal,
  );
  std::assert_eq!(recovered, Exit::Ok);
  std::assert_eq!(std::fs::read(&file)?, original);
  let (exit, lines) = run(&settings, &[B]);
  std::assert_eq!(exit, Exit::Ok, "{lines:#?}");
  Ok(())
}

#[test]
fn a_stale_fragment_is_refused_in_the_preflight_before_any_gate_runs() -> Result<(), Failure> {
  // Test: a list whose fragment is not in its file gives `Refused`, a `STALE` line naming the list and the mutant,
  // the "retarget them first" line, and no `.out` (nothing ran, no baseline either).
  // Justification: a stale mutant would stop its gate as NOT APPLIED after hours; this catches it in seconds.
  let _held = lock();
  let (_restored, repository, settings) = setup()?;
  std::fs::write(
    repository.join("scripts/fixture.tsv"),
    "M1-gone\tfixture/src/lib.rs\tthis text is nowhere\tx\t1\t-\n",
  )?;
  let (exit, lines) = run(&settings, &[B]);
  std::assert_eq!(exit, Exit::Refused, "{lines:#?}");
  std::assert!(has(&lines, "STALE fixture.tsv M1-gone"), "{lines:#?}");
  std::assert!(
    lines
      .iter()
      .any(|line| line.contains("retarget them first")),
    "{lines:#?}"
  );
  std::assert!(!settings.output.join("fixture.out").exists());
  Ok(())
}

#[test]
fn an_outcome_that_ends_the_run_stops_its_lane_and_is_the_runs_exit() -> Result<(), Failure> {
  // Test: with two gates in lane B, the first of which finds a FALSE record under `reverify`, the run ends
  // `ReverifyFailed`, the second gate never starts (no `fixture2.out`), and the summary names the stopping outcome.
  // Justification: after a ledger has been caught lying the rest of the run's served kills are in doubt; the run
  // stops, as a restore failure or a moved tree stops it.
  let _held = lock();
  let (_restored, repository, settings) = setup()?;
  std::fs::write(
    repository.join("scripts/fixture.tsv"),
    row("S1-survives", "x + 2").replace("{root}", "fixture"),
  )?;
  let measured = typewright_mutate::measure_gate::measure_gate(
    &typewright_mutate::disk_files::DiskFiles,
    &settings,
    &B,
    &[],
  )?;
  let rows = typewright_mutate::gate_rows::gate_rows(
    &typewright_mutate::disk_files::DiskFiles,
    &settings,
    &B,
  )?;
  typewright_mutate::ledger_put::ledger_put(
    &typewright_mutate::disk_files::DiskFiles,
    &settings.ledger,
    &typewright_mutate::ledger_record::LedgerRecord {
      key: typewright_mutate::mutant_key::mutant_key(&measured.base, &rows[0]),
      base: measured.base.clone(),
      label: "S1-survives".to_string(),
      tests: vec!["tests::doubles_two".to_string()],
      unix_seconds: 1,
    },
  )?;
  let settings = typewright_mutate::run_settings::RunSettings {
    reverify: 10,
    ..settings
  };
  let (exit, lines) = run(&settings, &[B, B2]);
  std::assert_eq!(exit, Exit::ReverifyFailed, "{lines:#?}");
  std::assert!(has(&lines, "lane B: fixture exit=7"), "{lines:#?}");
  std::assert!(
    !has(&lines, "lane B: fixture2"),
    "the second gate must not start: {lines:#?}"
  );
  std::assert!(!settings.output.join("fixture2.out").exists());
  std::assert_eq!(
    std::fs::read_to_string(settings.output.join("fixture.exit"))?,
    "7\n"
  );
  std::assert!(
    lines
      .iter()
      .any(|line| line.contains("stopped by ReverifyFailed")),
    "{lines:#?}"
  );
  Ok(())
}

#[test]
fn a_gate_that_reads_a_corpus_gets_a_snapshot_regenerated_from_the_unmutated_generator()
-> Result<(), Failure> {
  // Test: the repository's ROOT is a tiny generator crate whose one test writes the two corpus directories
  // (as the real crate's tests do). A lane-A gate that declares the two corpus variables is run: the run prints the
  // corpus lines, the snapshots exist under the output directory with what the generator wrote, a stale file in the
  // live corpus is not in the snapshot, and the gate ends Ok.
  // Justification: this is the oracle lane's input in miniature, through `run_gates` rather than the unit test of
  // `oracle_corpus`: the wiring from "a gate declares data it reads" to "it is given a private snapshot".
  let _held = lock();
  let (_restored, repository, settings) = setup()?;
  std::fs::create_dir_all(repository.join("tests"))?;
  std::fs::write(
    repository.join("Cargo.toml"),
    "[package]\nname = \"gen\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n",
  )?;
  std::fs::write(
    repository.join("Cargo.lock"),
    "# This file is automatically @generated by Cargo.\n# It is not intended for manual editing.\nversion = 4\n\n[[package]]\nname = \"gen\"\nversion = \"0.1.0\"\n",
  )?;
  std::fs::write(
    repository.join("tests/gen.rs"),
    "#[test]\nfn writes() {\n  let tmp = std::path::Path::new(env!(\"CARGO_TARGET_TMPDIR\"));\n  std::fs::create_dir_all(tmp.join(\"typewright-corpus\")).unwrap();\n  std::fs::write(tmp.join(\"typewright-corpus/a.ts\"), \"let a = 1;\").unwrap();\n  std::fs::create_dir_all(tmp.join(\"typewright-html-corpus\")).unwrap();\n  std::fs::write(tmp.join(\"typewright-html-corpus/b.html\"), \"<p>b</p>\").unwrap();\n}\n",
  )?;
  std::fs::create_dir_all(repository.join("target/tmp/typewright-corpus"))?;
  std::fs::write(
    repository.join("target/tmp/typewright-corpus/stale.ts"),
    "old",
  )?;
  let reading = typewright_mutate::gate::Gate {
    reads: &["TYPEWRIGHT_CORPUS", "TYPEWRIGHT_HTML_CORPUS"],
    ..A
  };
  let (exit, lines) = run(&settings, &[reading]);
  std::assert_eq!(exit, Exit::Ok, "{lines:#?}");
  std::assert!(
    has(
      &lines,
      "corpus: regenerating from the unmutated generator ..."
    ),
    "{lines:#?}"
  );
  std::assert!(
    has(&lines, "corpus: snapshot taken (2 corpora)"),
    "{lines:#?}"
  );
  std::assert_eq!(
    std::fs::read_to_string(settings.output.join("oracle-corpus/a.ts"))?,
    "let a = 1;"
  );
  std::assert_eq!(
    std::fs::read_to_string(settings.output.join("oracle-html-corpus/b.html"))?,
    "<p>b</p>"
  );
  std::assert!(!settings.output.join("oracle-corpus/stale.ts").exists());
  Ok(())
}

#[test]
fn a_tool_failure_inside_a_gate_is_written_to_its_out_and_ends_it_refused() -> Result<(), Failure> {
  // Test: a gate whose cargo root does not exist (its list is fine, so the pre-flight passes) fails inside
  // `run_gate`; the run ends Failed (one gate did not pass), the gate's `.exit` holds `2`, and its `.out` ends with
  // the error naming the missing root.
  // Justification: a failure of the tool must be written where the driver reads, and must not look like a verdict.
  let _held = lock();
  let (_restored, _, settings) = setup()?;
  let broken = typewright_mutate::gate::Gate {
    name: "broken",
    list: "fixture.tsv",
    root: "nowhere",
    compiles: &["nowhere"],
    ..B
  };
  let (exit, lines) = run(&settings, &[broken]);
  std::assert_eq!(exit, Exit::Failed, "{lines:#?}");
  std::assert_eq!(
    std::fs::read_to_string(settings.output.join("broken.exit"))?,
    "2\n"
  );
  let out = std::fs::read_to_string(settings.output.join("broken.out"))?;
  std::assert!(
    out.contains("nowhere") && out.contains("not a cargo root"),
    "{out}"
  );
  std::assert!(has(&lines, "  FAILED  broken"), "{lines:#?}");
  Ok(())
}

/// The paths the dom-gen gate's snapshot holds below a checkout, all but `Cargo.toml` (each test writes its own), with
/// the bytes the tests write for them in the repository; spelled out here, not read from `dom_gen_root::DOM_GEN_ROOT`,
/// so a path wrong there is seen.
const CRATE_FILES: [(&str, &str); 15] = [
  (".rustfmt.toml", "tab_spaces = 2\n"),
  ("dom-gen/areas.toml", "a"),
  ("dom-gen/exclusions.toml", "e"),
  ("dom-gen/keys.toml", "k"),
  ("dom-gen/lib-names.txt", "n"),
  ("dom-gen/vendor/lib.d.ts", "v"),
  ("src/domain/ts_module/dom_interface.rs", "d"),
  ("src/domain/ts_module/html_sink_names.rs", "h"),
  ("src/domain/ts_module/lib_class.rs", "c"),
  ("src/domain/ts_module/lib_generic.rs", "g"),
  ("src/domain/ts_module/lib_type.rs", "t"),
  ("src/rust/a.rs", "r"),
  (
    "src/domain/js_literal/typescript_identifier_ranges.txt",
    "x",
  ),
  ("harness/src/dom/aria_reflected.rs", "y"),
  ("src/domain/ts_module/host_member.rs", "m"),
];

/// A lane-A gate rooted at `fixture` that declares the crate-root variable, as the `dom-gen` gate does.
const ROOTED: typewright_mutate::gate::Gate = typewright_mutate::gate::Gate {
  name: "rooted",
  lane: typewright_mutate::lane::Lane::A,
  reads: &["TYPEWRIGHT_ROOT"],
  ..B
};

/// A test appended to the `fixture` crate: its root is a snapshot holding the crate files' bytes and not the
/// repository's `src/lib.rs`, and no other gate's variable reaches it.
const ROOTED_TEST: &str = "\n#[cfg(test)]\nmod rooted {\n  #[test]\n  fn the_root_is_the_snapshot() {\n    let root = std::path::PathBuf::from(std::env::var_os(\"TYPEWRIGHT_ROOT\").expect(\"TYPEWRIGHT_ROOT\"));\n    assert_eq!(std::fs::read_to_string(root.join(\".rustfmt.toml\")).unwrap(), \"tab_spaces = 2\\n\");\n    assert_eq!(std::fs::read_to_string(root.join(\"src/rust/a.rs\")).unwrap(), \"r\");\n    assert!(!root.join(\"src/lib.rs\").exists());\n    assert!(std::env::var_os(\"TYPEWRIGHT_CORPUS\").is_none());\n  }\n}\n";

/// Writes the crate files, `manifest` as the root `Cargo.toml` and a root `src/lib.rs` the snapshot must leave out,
/// and appends `ROOTED_TEST` to the `fixture` crate.
fn write_crate_root(repository: &std::path::Path, manifest: &str) -> Result<(), Failure> {
  let mut files: Vec<(&str, &str)> = CRATE_FILES.to_vec();
  files.extend([("Cargo.toml", manifest), ("src/lib.rs", "")]);
  for (path, bytes) in files {
    let target = repository.join(path);
    std::fs::create_dir_all(target.parent().unwrap_or(repository))?;
    std::fs::write(target, bytes)?;
  }
  let lib = repository.join("fixture/src/lib.rs");
  let text = std::fs::read_to_string(&lib)?;
  std::fs::write(&lib, text + ROOTED_TEST)?;
  Ok(())
}

#[test]
fn a_gate_that_reads_the_crate_root_is_given_a_snapshot_of_its_paths_and_no_other_gates_variable()
-> Result<(), Failure> {
  // Test: the repository's root is the tiny corpus generator and also holds the sixteen paths the dom-gen gate
  // reads, plus a `src/lib.rs` it does not. One run of a lane-A gate declaring the two corpus variables and one
  // declaring `TYPEWRIGHT_ROOT` (whose judge requires its root to hold those paths' bytes and not `src/lib.rs`, and
  // `TYPEWRIGHT_CORPUS` to be unset) ends Ok and prints that the snapshot holds 16 files; `dom-gen-root` under the
  // output directory holds `.rustfmt.toml`, and a file an earlier run left there is gone.
  // Justification: the dom-gen gate runs beside lane B only because it reads this snapshot and nothing live; and a
  // variable meant for another gate would enter its key by value, a path, so each gate is given exactly what it
  // declares.
  let _held = lock();
  let (_restored, repository, settings) = setup()?;
  std::fs::create_dir_all(repository.join("tests"))?;
  std::fs::write(
    repository.join("Cargo.lock"),
    "# This file is automatically @generated by Cargo.\n# It is not intended for manual editing.\nversion = 4\n\n[[package]]\nname = \"gen\"\nversion = \"0.1.0\"\n",
  )?;
  std::fs::write(
    repository.join("tests/gen.rs"),
    "#[test]\nfn writes() {\n  let tmp = std::path::Path::new(env!(\"CARGO_TARGET_TMPDIR\"));\n  std::fs::create_dir_all(tmp.join(\"typewright-corpus\")).unwrap();\n  std::fs::write(tmp.join(\"typewright-corpus/a.ts\"), \"let a = 1;\").unwrap();\n  std::fs::create_dir_all(tmp.join(\"typewright-html-corpus\")).unwrap();\n  std::fs::write(tmp.join(\"typewright-html-corpus/b.html\"), \"<p>b</p>\").unwrap();\n}\n",
  )?;
  write_crate_root(
    &repository,
    "[package]\nname = \"gen\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n",
  )?;
  std::fs::create_dir_all(settings.output.join("dom-gen-root"))?;
  std::fs::write(settings.output.join("dom-gen-root/stale.txt"), "old")?;
  let corpus = typewright_mutate::gate::Gate {
    reads: &["TYPEWRIGHT_CORPUS", "TYPEWRIGHT_HTML_CORPUS"],
    ..A
  };
  let (exit, lines) = run(&settings, &[corpus, ROOTED]);
  std::assert_eq!(exit, Exit::Ok, "{lines:#?}");
  std::assert!(
    has(&lines, "crate: snapshot taken for dom-gen (16 files)"),
    "{lines:#?}"
  );
  std::assert_eq!(
    std::fs::read_to_string(settings.output.join("dom-gen-root/.rustfmt.toml"))?,
    "tab_spaces = 2\n"
  );
  std::assert!(!settings.output.join("dom-gen-root/stale.txt").exists());
  Ok(())
}

#[test]
fn a_run_of_only_a_gate_that_reads_the_crate_root_takes_its_snapshot_and_regenerates_no_corpus()
-> Result<(), Failure> {
  // Test: with the sixteen paths in the repository (its root `Cargo.toml` is not a package, so a corpus step
  // would fail) and only the `TYPEWRIGHT_ROOT` gate given, the run ends Ok, prints the snapshot line, and prints no
  // `corpus:` line.
  // Justification: the corpus is a full run of the root crate's tests, which dom-gen no longer builds or reads; a
  // run of `--only dom-gen` must neither wait for it nor fail with it.
  let _held = lock();
  let (_restored, repository, settings) = setup()?;
  write_crate_root(&repository, "[workspace]\n")?;
  let (exit, lines) = run(&settings, &[ROOTED]);
  std::assert_eq!(exit, Exit::Ok, "{lines:#?}");
  std::assert!(
    has(&lines, "crate: snapshot taken for dom-gen (16 files)"),
    "{lines:#?}"
  );
  std::assert!(!has(&lines, "corpus:"), "{lines:#?}");
  Ok(())
}
