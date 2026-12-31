//! `receipt_verify_command`: does the tracked mutation receipt describe THIS tree?
//!
//! The verb behind `typewright-mutate receipt verify`, and the check the push script makes in the author's tree
//! and again in the fresh clone. In order: refuse while a mutation may be live (`receipt_gate_clear`, which also
//! holds the run lock to the end of the verb, so no run can start under the check); read and strictly decode the
//! receipt against the gate table (`receipt_read`); measure the tree (`measure_receipt_facts`); compare
//! (`receipt_verify`, every difference at once); measure the roots AGAIN and refuse if any moved
//! (`receipt_tree_moved`: a verdict about a tree that changed since it was measured is about nothing, the design book
//! ch15 §320). A moved tree WITHHOLDS the verdict: only the tree-moved line is printed, exit 5.
//!
//! It runs no judge and edits no file: the only processes it starts are `rustc -vV` and `cargo -V`, inside the
//! measurement. Every exit comes from `GateExit` through `receipt_exit` (the largest code among the problems found)
//! and success prints the one line the push gate requires: `receipt: N gate(s), M row(s)`.
//!
//! `verify_with` is the test seam: the second measurement is a parameter, so a test can make the tree "move".
//!
//! Revision History
//! - 2026-11-06T19:47:18Z @AI(typewright-v1 P14 phase 5): NEW (lane L6).
//! - 2026-11-06T20:49:41Z @AI(typewright-v1 P14 phase 5, lane L11-T): one test no row could be killed by before: a second measurement that fails ends the verb with that failure's own exit and words and no receipt line.
//! - 2026-11-28T01:24:59Z @AI(typewright-v1 SPD-3, on the owner's ruling "Two-stage judge"): the test gates have no first stage (`first`).
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): reads the receipt and measures through the file port; its tests read the tracked `tests/fixtures/receipt` into memory at its own path, where the processes run.

/// Said after a base mismatch: a base also covers the ambient environment, which no edit explains.
const AMBIENT_HINT: &str = "a gate's base also covers the ambient CARGO* and RUST* environment variables (RUSTFLAGS and the like, by value): if no source changed, run the check under the same variables the receipt was written under";

/// What one measurement of the tree answers: the facts, and the roots it saw.
type Measured = std::result::Result<
  (
    crate::receipt_facts::Facts,
    std::vec::Vec<(std::string::String, crate::key::Key)>,
  ),
  crate::receipt_problem::ReceiptProblem,
>;

/// The lines for `problems`: each problem's own words, then the ambient hint if a base differed.
fn lines_of(
  problems: &[crate::receipt_problem::ReceiptProblem],
) -> std::vec::Vec<std::string::String> {
  let base_differed = problems.iter().any(|problem| {
    std::matches!(
      problem,
      crate::receipt_problem::ReceiptProblem::BaseMismatch { .. }
    )
  });
  problems
    .iter()
    .map(|problem| problem.to_string())
    .chain(base_differed.then(|| AMBIENT_HINT.to_string()))
    .collect()
}

/// The refusal for `problems`: the largest exit among them, and their lines.
fn refuse(
  problems: &[crate::receipt_problem::ReceiptProblem],
) -> (
  crate::gate_exit::GateExit,
  std::vec::Vec<std::string::String>,
) {
  (
    crate::receipt_exit::receipt_exit(problems),
    lines_of(problems),
  )
}

/// The whole verb, with the re-measurement of the roots given by `remeasure`.
fn verify_with(
  files: &dyn crate::files_port::FilesPort,
  settings: &crate::run_settings::RunSettings,
  gates: &[crate::gate::Gate],
  receipt: &std::path::Path,
  remeasure: &dyn Fn(&crate::run_settings::RunSettings, &[crate::gate::Gate]) -> Measured,
) -> (
  crate::gate_exit::GateExit,
  std::vec::Vec<std::string::String>,
) {
  let _clear = match crate::receipt_gate_clear::receipt_gate_clear(files, settings) {
    std::result::Result::Ok(lock) => lock,
    std::result::Result::Err(problem) => return refuse(&[problem]),
  };
  let decoded = match crate::receipt_read::receipt_read(files, receipt, gates) {
    std::result::Result::Ok(decoded) => decoded,
    std::result::Result::Err(problem) => return refuse(&[problem]),
  };
  let (facts, before) =
    match crate::measure_receipt_facts::measure_receipt_facts(files, settings, gates) {
      std::result::Result::Ok(measured) => measured,
      std::result::Result::Err(problem) => return refuse(&[problem]),
    };
  let problems = crate::receipt_verify::receipt_verify(&decoded, &facts);
  let after = match remeasure(settings, gates) {
    std::result::Result::Ok((_, roots)) => roots,
    std::result::Result::Err(problem) => return refuse(&[problem]),
  };
  if let std::option::Option::Some(moved) =
    crate::receipt_tree_moved::receipt_tree_moved(&before, &after)
  {
    return refuse(&[moved]);
  }
  if problems.is_empty() {
    (
      crate::gate_exit::GateExit::Ok,
      std::vec![crate::render_receipt_summary::render_receipt_summary(
        &decoded
      )],
    )
  } else {
    refuse(&problems)
  }
}

/// Checks the receipt at `receipt` against the tree under `settings` and the gate table `gates`.
pub fn receipt_verify_command(
  files: &dyn crate::files_port::FilesPort,
  settings: &crate::run_settings::RunSettings,
  gates: &[crate::gate::Gate],
  receipt: &std::path::Path,
) -> (
  crate::gate_exit::GateExit,
  std::vec::Vec<std::string::String>,
) {
  verify_with(files, settings, gates, receipt, &|settings, gates| {
    crate::measure_receipt_facts::measure_receipt_facts(files, settings, gates)
  })
}

#[cfg(test)]
mod tests {
  const ONE_ROW: &str =
    "# the fixture gate's list\nK1-killed\tfixture/src/lib.rs\tx * 2\tx * 3\t3\t-\n";
  const BASH_ROW: &str = "# the bash gate's list\nMR1-x\tmutate/src/lib.rs\tx * 2\tx * 3\t3\t-\n";
  const BASH_CLEAN: &str = "KILLED       MR1-x  by: tests::doubles_two \n\n== 1 mutants: 1 KILLED, 0 SURVIVED, 0 EXPECTED, 0 INVALID, 0 NOT APPLIED, 0 stale note(s)\n== kill rate over the mutants that count (killed / (killed + survived)): 1 of 1\nMUTATION GATE OK\n";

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
  /// roots (`fixture/` and `mutate/`) and one-row lists. `rustc` and `cargo` are asked for the toolchain in the real
  /// directories, and the tests change the copy.
  fn fixture_repository() -> (
    crate::memory_files::MemoryFiles,
    std::path::PathBuf,
    crate::run_settings::RunSettings,
  ) {
    let (files, repository) = crate::memory_fixture::memory_fixture("receipt");
    files.put_file(repository.join("scripts/fixture.tsv"), ONE_ROW);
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

  /// A hand-made ledger: one record per noteless row of `gate`, under the gate's measured base.
  fn record_kills(
    files: &dyn crate::files_port::FilesPort,
    settings: &crate::run_settings::RunSettings,
    gate: &crate::gate::Gate,
  ) {
    let base = crate::measure_gate::measure_gate(files, settings, gate, &[])
      .unwrap_or_else(|error| std::panic!("{error}"))
      .base;
    let rows = crate::gate_rows::gate_rows(files, settings, gate)
      .unwrap_or_else(|error| std::panic!("{error}"));
    for row in rows.iter().filter(|row| row.note.is_none()) {
      let record = crate::ledger_record::LedgerRecord {
        key: crate::mutant_key::mutant_key(&base, row),
        base: base.clone(),
        label: row.label.clone(),
        tests: std::vec!["tests::doubles_two".to_string()],
        unix_seconds: settings.now_seconds,
      };
      std::assert!(crate::ledger_put::ledger_put(files, &settings.ledger, &record).is_ok());
    }
  }

  /// The repository with a complete ledger and a receipt written for `gates` through the write command.
  fn written(
    gates: &[crate::gate::Gate],
  ) -> (
    crate::memory_files::MemoryFiles,
    std::path::PathBuf,
    crate::run_settings::RunSettings,
    std::path::PathBuf,
  ) {
    let (files, repository, settings) = fixture_repository();
    for gate in gates.iter().filter(|gate| gate.name != "mutate") {
      record_kills(&files, &settings, gate);
    }
    let bash = repository.join("bash.out");
    files.put_file(&bash, BASH_CLEAN);
    let receipt = repository.join("mutation-receipt.txt");
    let (exit, lines) = crate::receipt_write_command::receipt_write_command(
      &files,
      &settings,
      gates,
      &receipt,
      std::option::Option::Some(bash.as_path()),
    );
    std::assert_eq!(exit, crate::gate_exit::GateExit::Ok, "{lines:?}");
    (files, repository, settings, receipt)
  }

  fn append(files: &crate::memory_files::MemoryFiles, path: &std::path::Path, text: &str) {
    let mut bytes = crate::files_port::FilesPort::read(files, path)
      .unwrap_or_else(|error| std::panic!("{error}"));
    bytes.extend_from_slice(text.as_bytes());
    files.put_file(path, bytes);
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

  /// The receipt text with the first digit of the first gate's `base` changed to another hex digit.
  fn flip_base(text: &str) -> std::string::String {
    text
      .split_inclusive('\n')
      .map(|line| {
        let mut columns: std::vec::Vec<std::string::String> = line
          .trim_end_matches('\n')
          .split('\t')
          .map(|column| column.to_string())
          .collect();
        if columns.first().map(std::string::String::as_str) != std::option::Option::Some("gate") {
          return line.to_string();
        }
        let digit = if columns[4].starts_with('0') {
          '1'
        } else {
          '0'
        };
        columns[4] = std::format!("{digit}{}", &columns[4][1..]);
        std::format!("{}\n", columns.join("\t"))
      })
      .collect()
  }

  #[test]
  fn a_receipt_written_for_the_tree_verifies_exit_0_and_prints_the_receipt_line() {
    // Test: a receipt written by the write command (hand-made ledger, one gate, one row) verifies against the same
    // tree: exit 0, and the last line is exactly `receipt: 1 gate(s), 1 row(s)`.
    // Justification: this is the line the push gate requires with a count above zero, so a verify that exits 0
    // without printing it, or prints it for a tree it did not check, defeats the gate.
    let (files, _repository, settings, receipt) = written(&[runner_gate()]);
    let (exit, lines) =
      super::receipt_verify_command(&files, &settings, &[runner_gate()], &receipt);
    std::assert_eq!(exit, crate::gate_exit::GateExit::Ok, "{lines:?}");
    std::assert_eq!(
      lines.last().map(std::string::String::as_str),
      std::option::Option::Some("receipt: 1 gate(s), 1 row(s)")
    );
  }

  #[test]
  fn a_missing_receipt_is_exit_2_and_says_how_to_write_one() {
    // Test: with no receipt file the verb exits 2 (it could not do its job, which is not "the tree differs") and a
    // line says to run `receipt write`; it creates no receipt.
    // Justification: a push with no receipt must stop, and the person who hits it needs the next step in the words
    // of the refusal, not an I/O error.
    let (files, repository, settings) = fixture_repository();
    let receipt = repository.join("mutation-receipt.txt");
    let (exit, lines) =
      super::receipt_verify_command(&files, &settings, &[runner_gate()], &receipt);
    std::assert_eq!(exit, crate::gate_exit::GateExit::Refused, "{lines:?}");
    std::assert!(
      lines.iter().any(|line| line.contains("receipt write")),
      "{lines:?}"
    );
    std::assert!(crate::files_port::FilesPort::kind(&files, &receipt).is_err());
  }

  #[test]
  fn a_judged_source_edited_after_the_write_is_exit_1_naming_the_gate_and_the_ambient_variables() {
    // Test: after the write, a line is appended to the judged crate's source: exit 1, a line names the gate and its
    // `base`, and a line says the base covers the ambient `CARGO*` and `RUST*` variables.
    // Justification: an edit and a different RUSTFLAGS both show as a changed base; the message must not let a
    // person who only changed their environment believe a source was edited (P1 section 5).
    let (files, repository, settings, receipt) = written(&[runner_gate()]);
    append(
      &files,
      &repository.join("fixture/src/lib.rs"),
      "\n// edited after the write\n",
    );
    let (exit, lines) =
      super::receipt_verify_command(&files, &settings, &[runner_gate()], &receipt);
    std::assert_eq!(exit, crate::gate_exit::GateExit::Failed, "{lines:?}");
    std::assert!(
      lines
        .iter()
        .any(|line| line.contains("fixture") && line.contains("base")),
      "{lines:?}"
    );
    std::assert!(
      lines
        .iter()
        .any(|line| line.contains("CARGO*") && line.contains("RUST*")),
      "{lines:?}"
    );
  }

  #[test]
  fn a_list_edited_after_the_write_is_exit_1_naming_the_list() {
    // Test: after the write, a COMMENT line is appended to the gate's list: exit 1 and exactly one line, which says
    // the mutant list changed and names the gate.
    // Justification: the list digest is over the raw bytes, comments and notes included, so a note edited to say a
    // mutant survives cannot slip past; and nothing else differs here, so the one cause must be the only one named.
    let (files, repository, settings, receipt) = written(&[runner_gate()]);
    append(
      &files,
      &repository.join("scripts/fixture.tsv"),
      "# edited after the write\n",
    );
    let (exit, lines) =
      super::receipt_verify_command(&files, &settings, &[runner_gate()], &receipt);
    std::assert_eq!(exit, crate::gate_exit::GateExit::Failed, "{lines:?}");
    std::assert_eq!(lines.len(), 1, "{lines:?}");
    std::assert!(
      lines[0].contains("mutant list") && lines[0].contains("fixture"),
      "{lines:?}"
    );
  }

  #[test]
  fn a_receipt_edited_by_hand_is_exit_2_for_its_check() {
    // Test: one hex digit of a gate's `base` is changed in the receipt file and nothing else: exit 2 and one line
    // that says the check line does not match.
    // Justification: an edited receipt is a receipt that cannot be read as itself (exit 2), not a tree that differs
    // (exit 1); the seal is what tells a hand edit from an honest mismatch.
    let (files, _repository, settings, receipt) = written(&[runner_gate()]);
    let text = crate::files_port::FilesPort::read_text(&files, &receipt)
      .unwrap_or_else(|error| std::panic!("{error}"));
    let edited = flip_base(&text);
    std::assert_ne!(edited, text);
    files.put_file(&receipt, edited);
    let (exit, lines) =
      super::receipt_verify_command(&files, &settings, &[runner_gate()], &receipt);
    std::assert_eq!(exit, crate::gate_exit::GateExit::Refused, "{lines:?}");
    std::assert_eq!(lines.len(), 1, "{lines:?}");
    std::assert!(lines[0].contains("check"), "{lines:?}");
  }

  #[test]
  fn a_pending_journal_is_exit_6_and_nothing_is_read_or_measured() {
    // Test: with a journal entry pending and NO receipt file, the verb exits 6 (not 2: the receipt is never looked
    // for), names the pending file, and leaves no run lock and no target directory behind.
    // Justification: a tree that may hold a mutation cannot be verified or pushed (the design book ch15 §119, §320),
    // and the refusal must come first, before anything is read or measured.
    let (files, repository, settings) = fixture_repository();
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
    let (exit, lines) =
      super::receipt_verify_command(&files, &settings, &[runner_gate()], &receipt);
    std::assert_eq!(
      exit,
      crate::gate_exit::GateExit::JournalPending,
      "{lines:?}"
    );
    std::assert!(
      lines.iter().any(|line| line.contains("/some/file.rs")),
      "{lines:?}"
    );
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
  fn a_gate_missing_from_the_receipt_is_exit_1() {
    // Test: a receipt written for a one-gate table is verified against a two-gate table: exit 1 and one line that
    // names the gate the receipt lacks.
    // Justification: a gate added to the table after the receipt was written has not been judged; the receipt
    // predates it, which is a difference (exit 1), not an unreadable file.
    let (files, _repository, settings, receipt) = written(&[runner_gate()]);
    let table = [runner_gate(), bash_gate()];
    let (exit, lines) = super::receipt_verify_command(&files, &settings, &table, &receipt);
    std::assert_eq!(exit, crate::gate_exit::GateExit::Failed, "{lines:?}");
    std::assert_eq!(lines.len(), 1, "{lines:?}");
    std::assert!(
      lines[0].contains("mutate") && lines[0].contains("receipt"),
      "{lines:?}"
    );
  }

  #[test]
  fn verify_runs_no_judge_and_changes_no_file_no_target_directory_no_journal() {
    // Test: around a passing verify, every file of the repository (sources, lists, ledger, receipt) has the
    // same bytes and no file appears; no `target/` exists in the cargo root, no journal exists, and the run lock is
    // released.
    // Justification: there is no judge-invocation counter in this crate, so "no judge ran" is shown by what a judge
    // leaves behind (cargo's target directory, a journal entry, an edited source) and by every byte being equal.
    let (files, repository, settings, receipt) = written(&[runner_gate()]);
    let before = snapshot(&files, &repository);
    let (exit, lines) =
      super::receipt_verify_command(&files, &settings, &[runner_gate()], &receipt);
    std::assert_eq!(exit, crate::gate_exit::GateExit::Ok, "{lines:?}");
    std::assert_eq!(snapshot(&files, &repository), before);
    std::assert!(
      crate::files_port::FilesPort::kind(
        &crate::disk_files::DiskFiles,
        &repository.join("fixture/target")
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
  fn a_tree_that_moves_between_the_two_measurements_is_exit_5_and_the_verdict_is_withheld() {
    // Test: with a re-measurement that reports different roots, the verb exits 5 and prints only the tree-moved
    // line, with no receipt line; the same holds when an ordinary difference (an edited list) also exists, whose
    // line is then NOT printed.
    // Justification: a verdict about a tree that changed while it was measured is about a tree that no longer
    // exists (the design book ch15 §320), so it is withheld, whether it would have been a pass or a refusal.
    let (files, repository, settings, receipt) = written(&[runner_gate()]);
    let moved = |settings: &crate::run_settings::RunSettings,
                 gates: &[crate::gate::Gate]|
     -> super::Measured {
      let (facts, roots) =
        crate::measure_receipt_facts::measure_receipt_facts(&files, settings, gates)?;
      std::result::Result::Ok((
        facts,
        roots
          .into_iter()
          .map(|(name, _)| (name, crate::key::Key::of(b"the tree moved")))
          .collect(),
      ))
    };
    let (exit, lines) = super::verify_with(&files, &settings, &[runner_gate()], &receipt, &moved);
    std::assert_eq!(exit, crate::gate_exit::GateExit::TreeChanged, "{lines:?}");
    std::assert!(lines.iter().all(|line| !line.starts_with("receipt:")));
    append(
      &files,
      &repository.join("scripts/fixture.tsv"),
      "# edited after the write\n",
    );
    let (exit, lines) = super::verify_with(&files, &settings, &[runner_gate()], &receipt, &moved);
    std::assert_eq!(exit, crate::gate_exit::GateExit::TreeChanged, "{lines:?}");
    std::assert_eq!(lines.len(), 1, "{lines:?}");
    std::assert!(lines[0].contains("changed while"), "{lines:?}");
  }

  #[test]
  fn a_second_measurement_that_fails_is_refused_with_its_own_exit_and_words_and_no_receipt_line() {
    // Test: a receipt that would verify, with a re-measurement that FAILS (a source unreadable the second time,
    // then a failed restore): the verb exits with that failure's own code (2, then 3), prints exactly one line,
    // which says the gate could not be measured and carries the path and the reason, and prints no receipt line.
    // Justification: when the second measurement cannot be made there is no proof the tree held still, so the
    // answer must be the failure and never a pass; and the exit is the problem's own (a failed restore stops
    // everything with 3), not one fixed refusal.
    let (files, _repository, settings, receipt) = written(&[runner_gate()]);
    for (restore, want) in [
      (false, crate::gate_exit::GateExit::Refused),
      (true, crate::gate_exit::GateExit::RestoreFailed),
    ] {
      let failing = move |_settings: &crate::run_settings::RunSettings,
                          _gates: &[crate::gate::Gate]|
            -> super::Measured {
        let path = "fixture/src/lib.rs".to_string();
        let reason = "vanished between the two measurements".to_string();
        let error = if restore {
          crate::mutate_error::MutateError::RestoreFailed { path, reason }
        } else {
          crate::mutate_error::MutateError::Read { path, reason }
        };
        std::result::Result::Err(crate::receipt_problem::ReceiptProblem::Measure {
          gate: "fixture".to_string(),
          error,
        })
      };
      let (exit, lines) =
        super::verify_with(&files, &settings, &[runner_gate()], &receipt, &failing);
      std::assert_eq!(exit, want, "{lines:?}");
      std::assert_eq!(lines.len(), 1, "{lines:?}");
      std::assert!(
        lines[0].contains("could not measure")
          && lines[0].contains("fixture/src/lib.rs")
          && lines[0].contains("vanished between the two measurements"),
        "{lines:?}"
      );
    }
  }
}
