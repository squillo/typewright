//! `receipt_write_command`: writes the mutation receipt for THIS tree, from the ledger and the bash gate's output.
//!
//! The verb behind `typewright-mutate receipt write`, run by the operator after the Rust gates have filled the
//! ledger and the bash tool has judged `mutate`. In order: refuse while a mutation may be live
//! (`receipt_gate_clear`, which also holds the run lock to the end of the verb); measure the tree
//! (`measure_receipt_facts`); ONLY if the table holds the bash-judged gate, read the bash tool's output (a regular
//! file of at most 1 MiB) and reduce it to evidence (`bash_summary`, which is told the list's row count, so a list
//! edited after the bash run is refused); look every noteless row up in the ledger (`ledger_get`) and build the
//! receipt (`receipt_build`: ALL the problems, or the receipt); encode it (`receipt_encode`) and put it down whole
//! (`receipt_put`: one rename, so a refused write leaves an existing receipt as it was and a partial one never
//! exists).
//!
//! It never runs a judge: the only processes it starts are `rustc -vV` and `cargo -V`, inside the measurement. The
//! bash output is an input anything may have written (the design book ch15 §235), so it is size-limited before it is
//! read and never trusted past what `bash_summary` accepts. Every exit comes from `GateExit` through `receipt_exit`.
//!
//! Revision History
//! - 2026-11-06T19:49:13Z @AI(typewright-v1 P14 phase 5): NEW (lane L6).
//! - 2026-11-06T20:49:30Z @AI(typewright-v1 P14 phase 5, lane L11-T): two tests no row could be killed by before: a symbolic link to a clean bash output is refused and never followed, and a receipt path in a missing directory is refused naming the path with nothing created.
//! - 2026-11-06T20:53:01Z @AI(typewright-v1 P14 phase 5, orchestrator): a directory as the bash output is refused with the words 'not a regular file' (it was refused only with the generic words, so `is_file` to `is_symlink` survived).
//! - 2026-11-28T01:24:59Z @AI(typewright-v1 SPD-3, on the owner's ruling "Two-stage judge"): the test gates have no first stage (`first`).
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): reads the bash output, measures and writes the receipt through the file port; its tests read the tracked `tests/fixtures/receipt` into memory at its own path, where the processes run.

/// The most bytes of the bash tool's output this command reads (the ledger's own limit for one file).
const OUTPUT_LIMIT: u64 = 1024 * 1024;

/// The refusal for a bash output that cannot be used.
fn unusable(reason: std::string::String) -> crate::receipt_problem::ReceiptProblem {
  crate::receipt_problem::ReceiptProblem::BashSummary { reason }
}

/// The text of the bash output at `path`, or why it cannot be used: not a regular file, over the limit, not UTF-8.
fn read_output(
  files: &dyn crate::files_port::FilesPort,
  path: &std::path::Path,
) -> std::result::Result<std::string::String, std::string::String> {
  let shown = path.display();
  let kind = files
    .kind(path)
    .map_err(|error| std::format!("cannot read {shown}: {error}"))?;
  let crate::file_kind::FileKind::File { len } = kind else {
    return std::result::Result::Err(std::format!("{shown} is not a regular file"));
  };
  let oversize = || {
    std::format!(
      "{shown} is larger than {OUTPUT_LIMIT} bytes: it is not the output of the bash gate"
    )
  };
  if len > OUTPUT_LIMIT {
    return std::result::Result::Err(oversize());
  }
  let bytes = files
    .read_at_most(path, OUTPUT_LIMIT + 1)
    .map_err(|error| std::format!("cannot read {shown}: {error}"))?;
  if bytes.len() as u64 > OUTPUT_LIMIT {
    return std::result::Result::Err(oversize());
  }
  std::string::String::from_utf8(bytes).map_err(|error| {
    std::format!(
      "{shown} is not UTF-8 (valid up to byte {})",
      error.utf8_error().valid_up_to()
    )
  })
}

/// The bash gate's evidence, or `None` when the table has no bash-judged gate (the output is then never read).
fn evidence_of(
  files: &dyn crate::files_port::FilesPort,
  facts: &crate::receipt_facts::Facts,
  gates: &[crate::gate::Gate],
  output: std::option::Option<&std::path::Path>,
) -> std::result::Result<
  std::option::Option<crate::bash_evidence::BashEvidence>,
  crate::receipt_problem::ReceiptProblem,
> {
  let name = crate::select_gates::BASH_ONLY_GATE;
  if !gates.iter().any(|gate| gate.name == name) {
    return std::result::Result::Ok(std::option::Option::None);
  }
  let rows = facts
    .gates
    .iter()
    .find(|gate| gate.name == name)
    .map(|gate| gate.rows.len())
    .ok_or_else(|| unusable(std::format!("the measured facts hold no `{name}` gate")))?;
  let path = output.ok_or_else(|| {
    unusable(std::format!(
      "the table holds the `{name}` gate, which the bash tool judges, and no --bash-output FILE was given: run `scripts/mutate-all.sh --only {name}` and pass the `{name}.out` it writes"
    ))
  })?;
  let text = read_output(files, path).map_err(unusable)?;
  crate::bash_summary::bash_summary(&text, rows).map(std::option::Option::Some)
}

/// The refusal for `problems`: the largest exit among them, and each problem's own words.
fn refuse(
  problems: &[crate::receipt_problem::ReceiptProblem],
) -> (
  crate::gate_exit::GateExit,
  std::vec::Vec<std::string::String>,
) {
  (
    crate::receipt_exit::receipt_exit(problems),
    problems.iter().map(|problem| problem.to_string()).collect(),
  )
}

/// Writes the receipt for the tree under `settings` and the gate table `gates` to `receipt`; `bash_output` is the
/// bash tool's output file for the `mutate` gate (read only if the table has that gate).
pub fn receipt_write_command(
  files: &dyn crate::files_port::FilesPort,
  settings: &crate::run_settings::RunSettings,
  gates: &[crate::gate::Gate],
  receipt: &std::path::Path,
  bash_output: std::option::Option<&std::path::Path>,
) -> (
  crate::gate_exit::GateExit,
  std::vec::Vec<std::string::String>,
) {
  let _clear = match crate::receipt_gate_clear::receipt_gate_clear(files, settings) {
    std::result::Result::Ok(lock) => lock,
    std::result::Result::Err(problem) => return refuse(&[problem]),
  };
  let (facts, _roots) =
    match crate::measure_receipt_facts::measure_receipt_facts(files, settings, gates) {
      std::result::Result::Ok(measured) => measured,
      std::result::Result::Err(problem) => return refuse(&[problem]),
    };
  let evidence = match evidence_of(files, &facts, gates, bash_output) {
    std::result::Result::Ok(evidence) => evidence,
    std::result::Result::Err(problem) => return refuse(&[problem]),
  };
  let lookup = |key: &crate::key::Key| crate::ledger_get::ledger_get(files, &settings.ledger, key);
  let built = match crate::receipt_build::receipt_build(&facts, &lookup, evidence.as_ref()) {
    std::result::Result::Ok(built) => built,
    std::result::Result::Err(problems) => return refuse(&problems),
  };
  let text = match crate::receipt_encode::receipt_encode(&built, gates) {
    std::result::Result::Ok(text) => text,
    std::result::Result::Err(problem) => return refuse(&[problem]),
  };
  if let std::result::Result::Err(problem) = crate::receipt_put::receipt_put(files, receipt, &text)
  {
    return refuse(&[problem]);
  }
  (
    crate::gate_exit::GateExit::Ok,
    std::vec![
      crate::render_receipt_summary::render_receipt_summary(&built),
      std::format!("wrote {}", receipt.display()),
    ],
  )
}

#[cfg(test)]
mod tests {
  const ONE_ROW: &str =
    "# the fixture gate's list\nK1-killed\tfixture/src/lib.rs\tx * 2\tx * 3\t3\t-\n";
  const TWO_ROWS: &str = "# the fixture gate's list\nK1-killed\tfixture/src/lib.rs\tx * 2\tx * 3\t3\t-\nK2-killed\tfixture/src/lib.rs\tx * 2\tx - 2\t3\t-\n";
  const BASH_ROW: &str = "# the bash gate's list\nMR1-x\tmutate/src/lib.rs\tx * 2\tx * 3\t3\t-\n";
  const BASH_CLEAN: &str = "KILLED       MR1-x  by: tests::doubles_two \n\n== 1 mutants: 1 KILLED, 0 SURVIVED, 0 EXPECTED, 0 INVALID, 0 NOT APPLIED, 0 stale note(s)\n== kill rate over the mutants that count (killed / (killed + survived)): 1 of 1\nMUTATION GATE OK\n";
  const BASH_STALE: &str = "== 2 mutants: 2 KILLED, 0 SURVIVED, 0 EXPECTED, 0 INVALID, 0 NOT APPLIED, 0 stale note(s)\nMUTATION GATE OK\n";
  const BASH_FAILED: &str = "SURVIVED     MR1-x   <- the tests did not notice\n\n== 1 mutants: 0 KILLED, 1 SURVIVED, 0 EXPECTED, 0 INVALID, 0 NOT APPLIED, 0 stale note(s)\n== kill rate over the mutants that count (killed / (killed + survived)): 0 of 1\n== SURVIVORS: MR1-x\nMUTATION GATE FAILED\n";

  fn runner_gate() -> crate::gate::Gate {
    crate::gate::Gate {
      name: "fixture",
      list: "fixture.tsv",
      root: "fixture",
      flags: &[],
      lane: crate::lane::Lane::B,
      compiles: &["fixture"],
      reads: &[],
      first: &[],
    }
  }

  fn bash_gate() -> crate::gate::Gate {
    crate::gate::Gate {
      name: "mutate",
      list: "mutate.tsv",
      root: "mutate",
      flags: &[],
      lane: crate::lane::Lane::B,
      compiles: &["mutate"],
      reads: &[],
      first: &[],
    }
  }

  /// The tracked repository `tests/fixtures/receipt` read into memory at its own path: the fixture crate as both cargo
  /// roots (`fixture/` and `mutate/`), the fixture gate's list holding `fixture_list` and a one-row bash list. `rustc`
  /// and `cargo` are asked for the toolchain in the real directories, and the tests change the copy.
  fn fixture_repository(
    fixture_list: &str,
  ) -> (
    crate::memory_files::MemoryFiles,
    std::path::PathBuf,
    crate::run_settings::RunSettings,
  ) {
    let (files, repository) = crate::memory_fixture::memory_fixture("receipt");
    files.put_file(repository.join("scripts/fixture.tsv"), fixture_list);
    files.put_file(repository.join("scripts/mutate.tsv"), BASH_ROW);
    let settings = crate::settings_for::settings_for(
      &crate::options::Options::default(),
      &repository,
      crate::key::Key::of(b"receipt command fixture"),
      std::vec::Vec::new(),
      1_800_000_000,
    );
    (files, repository, settings)
  }

  /// A hand-made ledger: one record per noteless row of `gate`, under the gate's measured base; the keys, in order.
  fn record_kills(
    files: &dyn crate::files_port::FilesPort,
    settings: &crate::run_settings::RunSettings,
    gate: &crate::gate::Gate,
  ) -> std::vec::Vec<crate::key::Key> {
    let base = crate::measure_gate::measure_gate(files, settings, gate, &[])
      .unwrap_or_else(|error| std::panic!("{error}"))
      .base;
    let rows = crate::gate_rows::gate_rows(files, settings, gate)
      .unwrap_or_else(|error| std::panic!("{error}"));
    let mut keys = std::vec::Vec::new();
    for row in rows.iter().filter(|row| row.note.is_none()) {
      let record = crate::ledger_record::LedgerRecord {
        key: crate::mutant_key::mutant_key(&base, row),
        base: base.clone(),
        label: row.label.clone(),
        tests: std::vec!["tests::doubles_two".to_string()],
        unix_seconds: settings.now_seconds,
      };
      std::assert!(crate::ledger_put::ledger_put(files, &settings.ledger, &record).is_ok());
      keys.push(record.key);
    }
    keys
  }

  /// Every file under `root` with its bytes, by path relative to `root` (directories are not listed).
  fn snapshot(
    files: &dyn crate::files_port::FilesPort,
    root: &std::path::Path,
  ) -> std::collections::BTreeMap<std::string::String, std::vec::Vec<u8>> {
    fn walk(
      files: &dyn crate::files_port::FilesPort,
      directory: &std::path::Path,
      root: &std::path::Path,
      found: &mut std::collections::BTreeMap<std::string::String, std::vec::Vec<u8>>,
    ) {
      for name in files.names(directory).unwrap_or_default() {
        let path = directory.join(name);
        if files.kind(&path).ok()
          == std::option::Option::Some(crate::file_kind::FileKind::Directory)
        {
          walk(files, &path, root, found);
        } else {
          let name = path
            .strip_prefix(root)
            .map(|relative| relative.display().to_string())
            .unwrap_or_default();
          found.insert(name, files.read(&path).unwrap_or_default());
        }
      }
    }
    let mut found = std::collections::BTreeMap::new();
    walk(files, root, root, &mut found);
    found
  }

  /// The write command on the runner gate alone, with no bash output.
  fn write_runner(
    files: &dyn crate::files_port::FilesPort,
    settings: &crate::run_settings::RunSettings,
    receipt: &std::path::Path,
  ) -> (
    crate::gate_exit::GateExit,
    std::vec::Vec<std::string::String>,
  ) {
    super::receipt_write_command(
      files,
      settings,
      &[runner_gate()],
      receipt,
      std::option::Option::None,
    )
  }

  /// The write command on a one-gate table holding only the bash gate, with the bash output `prepare` makes (or
  /// not) in the repository; asserts the write was refused with exit 2, wrote nothing, and returns the lines.
  fn refused_bash(
    prepare: &dyn Fn(
      &crate::memory_files::MemoryFiles,
      &std::path::Path,
    ) -> std::option::Option<std::path::PathBuf>,
  ) -> std::vec::Vec<std::string::String> {
    let (files, repository, settings) = fixture_repository(ONE_ROW);
    let output = prepare(&files, &repository);
    let before = snapshot(&files, &repository);
    let receipt = repository.join("mutation-receipt.txt");
    let (exit, lines) = super::receipt_write_command(
      &files,
      &settings,
      &[bash_gate()],
      &receipt,
      output.as_deref(),
    );
    std::assert_eq!(exit, crate::gate_exit::GateExit::Refused, "{lines:?}");
    std::assert!(
      lines.iter().any(|line| line.contains("bash gate's output")),
      "{lines:?}"
    );
    std::assert!(crate::files_port::FilesPort::kind(&files, &receipt).is_err());
    std::assert_eq!(snapshot(&files, &repository), before);
    lines
  }

  #[test]
  fn with_a_complete_ledger_the_receipt_is_written_and_verify_then_exits_0() {
    // Test: a repository with a record for every noteless row of the runner gate and a clean bash output
    // for the `mutate` gate: the write exits 0 and creates the receipt, and the verify command then exits 0 on it
    // with `receipt: 2 gate(s), 2 row(s)`.
    // Justification: the whole path in one run (clear, measure, evidence, ledger, build, encode, put), and the
    // proof that what `write` wrote is what `verify` accepts.
    let (files, repository, settings) = fixture_repository(ONE_ROW);
    record_kills(&files, &settings, &runner_gate());
    let bash = repository.join("bash.out");
    files.put_file(&bash, BASH_CLEAN);
    let receipt = repository.join("mutation-receipt.txt");
    let table = [runner_gate(), bash_gate()];
    let (exit, lines) = super::receipt_write_command(
      &files,
      &settings,
      &table,
      &receipt,
      std::option::Option::Some(bash.as_path()),
    );
    std::assert_eq!(exit, crate::gate_exit::GateExit::Ok, "{lines:?}");
    std::assert!(std::matches!(
      crate::files_port::FilesPort::kind(&files, &receipt),
      std::result::Result::Ok(crate::file_kind::FileKind::File { .. })
    ));
    let (exit, lines) =
      crate::receipt_verify_command::receipt_verify_command(&files, &settings, &table, &receipt);
    std::assert_eq!(exit, crate::gate_exit::GateExit::Ok, "{lines:?}");
    std::assert_eq!(
      lines.last().map(std::string::String::as_str),
      std::option::Option::Some("receipt: 2 gate(s), 2 row(s)")
    );
  }

  #[test]
  fn a_missing_record_is_exit_2_names_the_row_and_no_receipt_file_appears() {
    // Test: of two noteless rows only the first has a ledger record: the write exits 2, prints exactly one line,
    // which names the second row and not the first, and no file appears anywhere in the repository.
    // Justification: a row with no recorded kill may have survived, not compiled or never run (the ledger does not
    // say which), so no receipt may be written, and the refusal must name the row that is missing.
    let (files, repository, settings) = fixture_repository(TWO_ROWS);
    let keys = record_kills(&files, &settings, &runner_gate());
    let second = crate::ledger_path::ledger_path(&settings.ledger, &keys[1]);
    std::assert!(crate::files_port::FilesPort::remove_file(&files, &second).is_ok());
    let before = snapshot(&files, &repository);
    let receipt = repository.join("mutation-receipt.txt");
    let (exit, lines) = write_runner(&files, &settings, &receipt);
    std::assert_eq!(exit, crate::gate_exit::GateExit::Refused, "{lines:?}");
    std::assert_eq!(lines.len(), 1, "{lines:?}");
    std::assert!(
      lines[0].contains("K2-killed") && !lines[0].contains("K1-killed"),
      "{lines:?}"
    );
    std::assert!(crate::files_port::FilesPort::kind(&files, &receipt).is_err());
    std::assert_eq!(snapshot(&files, &repository), before);
  }

  #[test]
  fn a_bash_output_that_is_absent_oversize_or_unusable_is_refused_and_nothing_is_written() {
    // Test: with only the bash gate in the table, each of these is exit 2 naming the bash gate's output and writes
    // nothing: no output file given, a path that is absent, a directory, bytes that are not UTF-8, one byte over
    // 1 MiB (which says it is larger), exactly 1 MiB (read, and refused only for having no summary, so NOT said to
    // be larger), and a clean output whose total differs from the list's row count.
    // Justification: the bash output is an input anything may have written; the size is checked before the read, at
    // the boundary, and a stale total means the list was edited after the bash run.
    let big =
      |files: &crate::memory_files::MemoryFiles, repository: &std::path::Path, length: usize| {
        files.put_file(repository.join("big.out"), "x".repeat(length));
        std::option::Option::Some(repository.join("big.out"))
      };
    refused_bash(&|_, _| std::option::Option::None);
    refused_bash(&|_, repository| std::option::Option::Some(repository.join("missing.out")));
    refused_bash(&|files, repository| {
      files.put_dir(repository.join("dir.out"));
      std::option::Option::Some(repository.join("dir.out"))
    });
    let lines = refused_bash(&|files, repository| {
      files.put_file(repository.join("bad.out"), [0xff, 0xfe]);
      std::option::Option::Some(repository.join("bad.out"))
    });
    std::assert!(lines.iter().any(|line| line.contains("UTF-8")), "{lines:?}");
    let lines = refused_bash(&|files, repository| big(files, repository, 1_048_577));
    std::assert!(
      lines.iter().any(|line| line.contains("larger than")),
      "{lines:?}"
    );
    let lines = refused_bash(&|files, repository| big(files, repository, 1_048_576));
    std::assert!(
      lines.iter().all(|line| !line.contains("larger than")),
      "{lines:?}"
    );
    refused_bash(&|files, repository| {
      files.put_file(repository.join("stale.out"), BASH_STALE);
      std::option::Option::Some(repository.join("stale.out"))
    });
  }

  #[test]
  fn an_existing_receipt_survives_a_refused_write_byte_for_byte() {
    // Test: a receipt is written, then one ledger record is removed and the write is run again: it exits 2, the
    // receipt file holds exactly the bytes it held, and nothing else in the repository changed.
    // Justification: the receipt is tracked evidence; a refused write must leave the previous one as it was, never
    // truncated, never half replaced (the write is one rename, and nothing is written when any problem exists).
    let (files, repository, settings) = fixture_repository(TWO_ROWS);
    let keys = record_kills(&files, &settings, &runner_gate());
    let receipt = repository.join("mutation-receipt.txt");
    let (exit, lines) = write_runner(&files, &settings, &receipt);
    std::assert_eq!(exit, crate::gate_exit::GateExit::Ok, "{lines:?}");
    let kept = crate::files_port::FilesPort::read(&files, &receipt)
      .unwrap_or_else(|error| std::panic!("{error}"));
    std::assert!(
      crate::files_port::FilesPort::remove_file(
        &files,
        &crate::ledger_path::ledger_path(&settings.ledger, &keys[0])
      )
      .is_ok()
    );
    let before = snapshot(&files, &repository);
    let (exit, lines) = write_runner(&files, &settings, &receipt);
    std::assert_eq!(exit, crate::gate_exit::GateExit::Refused, "{lines:?}");
    std::assert_eq!(
      crate::files_port::FilesPort::read(&files, &receipt).ok(),
      std::option::Option::Some(kept)
    );
    std::assert_eq!(snapshot(&files, &repository), before);
  }

  #[test]
  fn a_pending_journal_is_exit_6_and_nothing_is_written() {
    // Test: with a complete ledger (so a write would otherwise succeed) and a journal entry pending, the write
    // exits 6, writes no receipt, takes no run lock and leaves no target directory.
    // Justification: a tree that may hold a mutation must not be certified (the design book ch15 §119, §320); the
    // complete ledger shows the refusal is the journal's and not a missing record's.
    let (files, repository, settings) = fixture_repository(ONE_ROW);
    record_kills(&files, &settings, &runner_gate());
    std::assert!(
      crate::journal_write::journal_write(
        &files,
        &settings.journal,
        std::path::Path::new("/some/file.rs"),
        b"original"
      )
      .is_ok()
    );
    let receipt = repository.join("mutation-receipt.txt");
    let (exit, lines) = write_runner(&files, &settings, &receipt);
    std::assert_eq!(
      exit,
      crate::gate_exit::GateExit::JournalPending,
      "{lines:?}"
    );
    std::assert!(crate::files_port::FilesPort::kind(&files, &receipt).is_err());
    std::assert!(
      crate::files_port::FilesPort::kind(&files, &repository.join(".gate/run.lock")).is_err()
    );
    std::assert!(
      crate::files_port::FilesPort::kind(
        &crate::disk_files::DiskFiles,
        &repository.join("fixture/target")
      )
      .is_err()
    );
  }

  #[test]
  fn write_runs_no_judge_no_target_directory_no_journal_and_no_source_file_changes() {
    // Test: around a successful write, every file of the repository (sources, lists, ledger, bash output)
    // has the same bytes and the receipt is the ONE new file; no `target/` exists in either cargo root, no journal
    // exists and the run lock is released.
    // Justification: there is no judge-invocation counter in this crate, so "no judge ran" is shown by what a judge
    // leaves behind (cargo's target directory, a journal entry, an edited source) and by every byte being equal.
    let (files, repository, settings) = fixture_repository(ONE_ROW);
    record_kills(&files, &settings, &runner_gate());
    let bash = repository.join("bash.out");
    files.put_file(&bash, BASH_CLEAN);
    let mut expected = snapshot(&files, &repository);
    let receipt = repository.join("mutation-receipt.txt");
    let (exit, lines) = super::receipt_write_command(
      &files,
      &settings,
      &[runner_gate(), bash_gate()],
      &receipt,
      std::option::Option::Some(bash.as_path()),
    );
    std::assert_eq!(exit, crate::gate_exit::GateExit::Ok, "{lines:?}");
    expected.insert(
      "mutation-receipt.txt".to_string(),
      crate::files_port::FilesPort::read(&files, &receipt)
        .unwrap_or_else(|error| std::panic!("{error}")),
    );
    std::assert_eq!(snapshot(&files, &repository), expected);
    std::assert!(
      crate::files_port::FilesPort::kind(
        &crate::disk_files::DiskFiles,
        &repository.join("fixture/target")
      )
      .is_err()
    );
    std::assert!(
      crate::files_port::FilesPort::kind(
        &crate::disk_files::DiskFiles,
        &repository.join("mutate/target")
      )
      .is_err()
    );
    std::assert!(
      crate::files_port::FilesPort::kind(&files, &repository.join(".gate/journal")).is_err()
    );
    std::assert!(
      crate::files_port::FilesPort::kind(&files, &repository.join(".gate/run.lock")).is_err()
    );
  }

  #[test]
  fn the_output_lines_are_the_receipt_line_and_the_path_written() {
    // Test: a successful write prints exactly two lines: `receipt: 1 gate(s), 1 row(s)` and `wrote <path>` with
    // the path it was given.
    // Justification: the operator and the push script read these two lines; the first is the same line `verify`
    // prints, the second says where the file went.
    let (files, repository, settings) = fixture_repository(ONE_ROW);
    record_kills(&files, &settings, &runner_gate());
    let receipt = repository.join("mutation-receipt.txt");
    let (exit, lines) = write_runner(&files, &settings, &receipt);
    std::assert_eq!(exit, crate::gate_exit::GateExit::Ok, "{lines:?}");
    std::assert_eq!(
      lines,
      std::vec![
        "receipt: 1 gate(s), 1 row(s)".to_string(),
        std::format!("wrote {}", receipt.display()),
      ]
    );
  }

  #[test]
  fn a_survivor_in_the_bash_output_is_exit_1_not_exit_2() {
    // Test: the bash tool's output of a gate with one survivor (it ends `MUTATION GATE FAILED`) gives exit 1, a
    // line saying `1 survived`, and no receipt.
    // Justification: a gate that did not hold is a difference (exit 1), not an input the tool could not read
    // (exit 2): the push script and the person reading it must be able to tell the two apart.
    let (files, repository, settings) = fixture_repository(ONE_ROW);
    let bash = repository.join("bash.out");
    files.put_file(&bash, BASH_FAILED);
    let receipt = repository.join("mutation-receipt.txt");
    let (exit, lines) = super::receipt_write_command(
      &files,
      &settings,
      &[bash_gate()],
      &receipt,
      std::option::Option::Some(bash.as_path()),
    );
    std::assert_eq!(exit, crate::gate_exit::GateExit::Failed, "{lines:?}");
    std::assert!(
      lines.iter().any(|line| line.contains("1 survived")),
      "{lines:?}"
    );
    std::assert!(crate::files_port::FilesPort::kind(&files, &receipt).is_err());
  }

  #[cfg(unix)]
  #[test]
  fn a_symlink_to_a_clean_bash_output_is_refused_not_followed_and_nothing_is_written() {
    // Test: the bash output given is a symbolic link to a regular file that holds a clean summary of the right
    // total (which a followed link would accept): the write exits 2, a line says the path is not a regular file,
    // and no file appears; the link and its target are as they were.
    // Justification: the output is an input anything may have written (the design book ch15 §235) and the kind of the
    // file is read from the link itself, so a link planted in its place cannot point the tool at another file;
    // before this only a directory was shown to be refused.
    let lines = refused_bash(&|files, repository| {
      let target = repository.join("clean.out");
      files.put_file(&target, BASH_CLEAN);
      let link = repository.join("link.out");
      files.put_link(&link, &target);
      std::option::Option::Some(link)
    });
    std::assert!(
      lines.iter().any(|line| line.contains("not a regular file")),
      "{lines:?}"
    );
  }

  #[test]
  fn a_receipt_path_in_a_missing_directory_is_refused_naming_the_path_and_nothing_is_created() {
    // Test: with a complete ledger (so every step before the put succeeds) and a receipt path inside a directory
    // that does not exist, the write exits 2 and prints exactly one line, which says the receipt cannot be written
    // and names the path; no `wrote` line is printed, and neither the directory nor any file appears.
    // Justification: `receipt_put` makes no directory, so the failure is the operator's to see in the words of
    // the refusal: a silent success, or a receipt "written" nowhere, would let a push go out with no receipt.
    let (files, repository, settings) = fixture_repository(ONE_ROW);
    record_kills(&files, &settings, &runner_gate());
    let before = snapshot(&files, &repository);
    let receipt = repository.join("no-such-directory/mutation-receipt.txt");
    let (exit, lines) = write_runner(&files, &settings, &receipt);
    std::assert_eq!(exit, crate::gate_exit::GateExit::Refused, "{lines:?}");
    std::assert_eq!(lines.len(), 1, "{lines:?}");
    std::assert!(
      lines[0].contains("cannot write the receipt")
        && lines[0].contains(&receipt.display().to_string()),
      "{lines:?}"
    );
    std::assert!(
      crate::files_port::FilesPort::kind(&files, &repository.join("no-such-directory")).is_err()
    );
    std::assert_eq!(snapshot(&files, &repository), before);
  }

  #[test]
  fn a_directory_as_the_bash_output_is_refused_as_not_a_regular_file() {
    // Test: the bash output given is a directory: the write exits 2, a line says the path is not a regular file,
    // and no file appears.
    // Justification: the other refusals of the bash output share the generic words, so only this wording shows
    // that the kind of the file was read and refused before any open: a check that refused only links would
    // let a directory fail later, in an open, with different words.
    let lines = refused_bash(&|files, repository| {
      let directory = repository.join("dir-output.out");
      files.put_dir(&directory);
      std::option::Option::Some(directory)
    });
    std::assert!(
      lines.iter().any(|line| line.contains("not a regular file")),
      "{lines:?}"
    );
  }
}
