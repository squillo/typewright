//! `measure_receipt_facts`: measures THIS tree for a receipt: the orchestrator, the toolchain and, per gate, its list
//! and its base. The one edge of the receipt's read side.
//!
//! For each gate it reads the list ONCE, with at most 1 MiB taken from the file (a list that grows between a stat and
//! a read cannot allocate without limit, and one over the cap is refused, not truncated), then `measure_gate` (the
//! very measurement the runner keys its kills with) and `gate_facts_of`, which takes the digest and the rows from the
//! same bytes. The data environment is the corpora (`oracle_corpus::CORPORA`: where the generator writes, joined to
//! the repository) and the crate root (`dom_gen_root::DOM_GEN_ROOT`: a snapshot of the crate files the `dom-gen` gate reads,
//! taken here from the tree into `receipt-dom-gen-root` under the output directory, never into the runner's own
//! snapshot, so a check can never rewrite a running judge's input). Each gate is given ONLY the variables it declares,
//! as `run_lane` does: `measure_gate` keys an undeclared variable BY VALUE, so giving a data path to any other gate
//! would change its base with the path of the checkout. The corpus is the one found on disk: nothing is regenerated
//! here (a regeneration step would replace `corpus_environment` below with the variables `oracle_corpus` returns).
//! No judge is ever run; the only processes started are `rustc -vV` and `cargo -V`, by `read_toolchain`, and the one
//! write is that snapshot.
//!
//! The toolchain is the key of the repository root's toolchain text; each gate's own toolchain stays inside its
//! base. Also returned: the cargo roots seen (each gate's, an identical pair once), which the caller compares with a
//! second measurement through `receipt_tree_moved`.
//!
//! Revision History
//! - 2026-11-06T19:49:36Z @AI(typewright-v1 P14 phase 5, lane L3): NEW.
//! - 2026-11-06T20:49:58Z @AI(typewright-v1 P14 phase 5, lane L11-U): test that a toolchain that cannot be read is a Measure problem naming the toolchain.
//! - 2026-11-28T01:06:53Z @AI(typewright-v1 gate speed SPD-2, on the owner's ruling "dom-gen to lane A"): a gate that reads `TYPEWRIGHT_ROOT` is measured on the receipt's own snapshot of `DOM_GEN_ROOT`'s paths (its content hash equals the runner's), each gate gets only the variables it declares, and a failed snapshot is a `Measure` problem naming the gate that reads it; a test, appended LAST.
//! - 2026-11-28T01:24:59Z @AI(typewright-v1 SPD-3, on the owner's ruling "Two-stage judge"): the test gates have no first stage (`first`).
//! - 2026-12-01T04:14:25Z @AI(typewright-v1 SPD-1 step R10, on the owner's ruling "Add the path and entry (Recommended)"): the dom-gen data's spelled-out paths gain the scanner excerpt, appended LAST (fourteen), as `DOM_GEN_ROOT` does; the test's assertions are unchanged.
//! - 2026-12-01T15:49:38Z @AI(typewright-v1 tour gap G4 take-in, on the owner's rulings "Check against lib.dom (Recommended)" and "Add the 15th path (Recommended)"): the dom-gen data's spelled-out paths gain the harness's reflected ARIA list, appended LAST (fifteen), as `DOM_GEN_ROOT` does; the test's assertions are unchanged.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-30T21:37:45Z @AI(typewright-v1 0.2.0 gate fix, on the owner's ruling "Add the 16th path (Recommended)"): the dom-gen data's spelled-out paths gain `src/domain/ts_module/host_member.rs`, appended LAST (sixteen), as `DOM_GEN_ROOT` does; the test's assertions are unchanged.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): measures through the file port; its tests read the tracked `tests/fixtures/measure` into memory at its own path, where the toolchain processes run.

/// The directory below the repository that holds the mutant lists.
const SCRIPTS: &str = "scripts";

/// The most bytes of one list that are read (1 MiB); the largest real list is about 70 KB.
const MAX_LIST_BYTES: usize = 1_048_576;

/// What a failure to read the toolchain is reported as being about (it belongs to no gate).
const TOOLCHAIN_SUBJECT: &str = "toolchain";

/// The receipt's own snapshot of the crate files the `dom-gen` gate reads, under the output directory (the runner's is
/// `dom_gen_root::DOM_GEN_ROOT.1`, which a running judge may be reading).
const RECEIPT_SNAPSHOT: &str = "receipt-dom-gen-root";

/// The facts of `gates` (in the order given) under `settings`, and the cargo roots measured on the way.
pub fn measure_receipt_facts(
  files: &dyn crate::files_port::FilesPort,
  settings: &crate::run_settings::RunSettings,
  gates: &[crate::gate::Gate],
) -> std::result::Result<
  (
    crate::receipt_facts::Facts,
    std::vec::Vec<(std::string::String, crate::key::Key)>,
  ),
  crate::receipt_problem::ReceiptProblem,
> {
  let toolchain = crate::read_toolchain::read_toolchain(&settings.repository)
    .map(|text| crate::key::Key::of(text.as_bytes()))
    .map_err(|error| crate::receipt_problem::ReceiptProblem::Measure {
      gate: TOOLCHAIN_SUBJECT.to_string(),
      error,
    })?;
  let corpus = corpus_environment(&settings.repository, &settings.output);
  let reader = gates
    .iter()
    .find(|gate| gate.reads.contains(&crate::dom_gen_root::DOM_GEN_ROOT.0));
  if let std::option::Option::Some(reader) = reader {
    crate::snapshot_tree::snapshot_tree(
      files,
      &settings.repository,
      &settings.output.join(RECEIPT_SNAPSHOT),
      &crate::dom_gen_root::DOM_GEN_ROOT.2,
    )
    .map_err(|error| crate::receipt_problem::ReceiptProblem::Measure {
      gate: reader.name.to_string(),
      error,
    })?;
  }
  let mut measured = std::vec::Vec::new();
  let mut roots: std::vec::Vec<(std::string::String, crate::key::Key)> = std::vec::Vec::new();
  for gate in gates {
    let (facts, seen) = measure_one(files, settings, gate, &corpus)?;
    for pair in seen {
      if !roots.contains(&pair) {
        roots.push(pair);
      }
    }
    measured.push(facts);
  }
  std::result::Result::Ok((
    crate::receipt_facts::Facts {
      instrument: settings.instrument.clone(),
      toolchain,
      gates: measured,
    },
    roots,
  ))
}

/// The variables that give the judge its data: each corpus variable and where the generator writes it below
/// `repository`, then the crate-root variable and the receipt's snapshot of the crate below `output`.
fn corpus_environment(
  repository: &std::path::Path,
  output: &std::path::Path,
) -> std::vec::Vec<(std::string::String, std::string::String)> {
  crate::oracle_corpus::CORPORA
    .iter()
    .map(|(variable, source, _)| {
      (
        variable.to_string(),
        repository.join(source).display().to_string(),
      )
    })
    .chain(std::iter::once((
      crate::dom_gen_root::DOM_GEN_ROOT.0.to_string(),
      output.join(RECEIPT_SNAPSHOT).display().to_string(),
    )))
    .collect()
}

/// One gate: its list read once, its measurement, and its facts, with the roots the measurement saw.
fn measure_one(
  files: &dyn crate::files_port::FilesPort,
  settings: &crate::run_settings::RunSettings,
  gate: &crate::gate::Gate,
  corpus: &[(std::string::String, std::string::String)],
) -> std::result::Result<
  (
    crate::gate_facts::GateFacts,
    std::vec::Vec<(std::string::String, crate::key::Key)>,
  ),
  crate::receipt_problem::ReceiptProblem,
> {
  let list = read_list_bytes(
    files,
    &settings.repository.join(SCRIPTS).join(gate.list),
    gate.name,
  )?;
  let environment: std::vec::Vec<(std::string::String, std::string::String)> = corpus
    .iter()
    .filter(|(name, _)| gate.reads.contains(&name.as_str()))
    .cloned()
    .collect();
  let measured =
    crate::measure_gate::measure_gate(files, settings, gate, &environment).map_err(|error| {
      crate::receipt_problem::ReceiptProblem::Measure {
        gate: gate.name.to_string(),
        error,
      }
    })?;
  let facts = crate::gate_facts_of::gate_facts_of(gate, &list, &measured)?;
  std::result::Result::Ok((facts, measured.roots))
}

/// The bytes of the list at `path`, at most `MAX_LIST_BYTES` of them, or why `gate`'s list cannot be used.
fn read_list_bytes(
  files: &dyn crate::files_port::FilesPort,
  path: &std::path::Path,
  gate: &str,
) -> std::result::Result<std::vec::Vec<u8>, crate::receipt_problem::ReceiptProblem> {
  let unreadable =
    |reason: std::string::String| crate::receipt_problem::ReceiptProblem::ListUnreadable {
      gate: gate.to_string(),
      reason,
    };
  let bytes = files
    .read_at_most(path, MAX_LIST_BYTES as u64 + 1)
    .map_err(|error| unreadable(std::format!("cannot read {}: {error}", path.display())))?;
  if bytes.len() > MAX_LIST_BYTES {
    return std::result::Result::Err(unreadable(std::format!(
      "{} is larger than {} bytes",
      path.display(),
      MAX_LIST_BYTES
    )));
  }
  std::result::Result::Ok(bytes)
}

#[cfg(test)]
mod tests {
  type Measured = std::result::Result<
    (
      crate::receipt_facts::Facts,
      std::vec::Vec<(std::string::String, crate::key::Key)>,
    ),
    crate::receipt_problem::ReceiptProblem,
  >;

  const ALPHA: &str =
    "A01\tr/src/lib.rs\tfn f\tfn g\t1\t-\nA02\tr/src/lib.rs\tfn f\tfn h\t1\tnote\n";
  const CORPUS: &str = "target/tmp/typewright-corpus";
  const HTML_CORPUS: &str = "target/tmp/typewright-html-corpus";

  /// The tracked repository `tests/fixtures/measure` (a cargo root `r`) read into memory at its own path, with two
  /// lists in `scripts/` and an empty directory `nope`; `rustc` and `cargo` are asked for the toolchain in the real
  /// directory, and the tests change the copy.
  fn repository() -> (crate::memory_files::MemoryFiles, std::path::PathBuf) {
    let (files, dir) = crate::memory_fixture::memory_fixture("measure");
    files.put_dir(dir.join("nope"));
    files.put_file(dir.join("scripts/alpha.tsv"), ALPHA);
    files.put_file(
      dir.join("scripts/beta.tsv"),
      "B01\tr/src/lib.rs\tfn f\tfn g\t1\t-\n",
    );
    (files, dir)
  }

  fn corpora(files: &crate::memory_files::MemoryFiles, dir: &std::path::Path) {
    for (path, file) in [(CORPUS, "a.ts"), (HTML_CORPUS, "b.html")] {
      files.put_file(dir.join(path).join(file), b"one");
    }
  }

  fn gate(
    name: &'static str,
    list: &'static str,
    compiles: &'static [&'static str],
    reads: &'static [&'static str],
  ) -> crate::gate::Gate {
    crate::gate::Gate {
      name,
      list,
      root: "r",
      flags: &["--lib"],
      lane: crate::lane::Lane::B,
      compiles,
      reads,
      first: &[],
    }
  }

  fn settings(dir: &std::path::Path) -> crate::run_settings::RunSettings {
    crate::settings_for::settings_for(
      &crate::options::Options::default(),
      dir,
      crate::key::Key::of(b"identity"),
      std::vec::Vec::new(),
      0,
    )
  }

  fn measured(
    files: &dyn crate::files_port::FilesPort,
    dir: &std::path::Path,
    gates: &[crate::gate::Gate],
  ) -> Measured {
    super::measure_receipt_facts(files, &settings(dir), gates)
  }

  fn good(
    files: &dyn crate::files_port::FilesPort,
    dir: &std::path::Path,
    gates: &[crate::gate::Gate],
  ) -> (
    crate::receipt_facts::Facts,
    std::vec::Vec<(std::string::String, crate::key::Key)>,
  ) {
    measured(files, dir, gates).unwrap_or_else(|problem| std::panic!("{problem}"))
  }

  fn base_of(
    files: &dyn crate::files_port::FilesPort,
    dir: &std::path::Path,
    gate: &crate::gate::Gate,
    environment: &[(std::string::String, std::string::String)],
  ) -> crate::key::Key {
    crate::measure_gate::measure_gate(files, &settings(dir), gate, environment)
      .unwrap_or_else(|error| std::panic!("{error}"))
      .base
  }

  fn corpus_variables(
    dir: &std::path::Path,
  ) -> std::vec::Vec<(std::string::String, std::string::String)> {
    std::vec![
      (
        "TYPEWRIGHT_CORPUS".to_string(),
        dir.join(CORPUS).display().to_string()
      ),
      (
        "TYPEWRIGHT_HTML_CORPUS".to_string(),
        dir.join(HTML_CORPUS).display().to_string()
      ),
    ]
  }

  fn unreadable_gate(result: Measured) -> std::string::String {
    match result {
      std::result::Result::Err(crate::receipt_problem::ReceiptProblem::ListUnreadable {
        gate,
        ..
      }) => gate,
      other => std::panic!("expected ListUnreadable, got {other:?}"),
    }
  }

  #[test]
  fn a_scratch_repository_gives_one_entry_per_gate_in_table_order_with_the_orchestrators_identity()
  {
    // Test: two gates given as `beta` then `alpha` come back as two entries in that order (not alphabetical), each
    // with the name and list it was given, the rows of ITS list read from `scripts/` (alpha: A01 killed, A02
    // expected; beta: B01 killed) and `list_digest` the key of the list's bytes; the facts' instrument is exactly the
    // settings' instrument; the roots seen are the one root `r`, once, with the hash `measure_roots` gives it.
    // Justification: the receipt is compared gate by gate in the table's order, so the order given is the order
    // kept; a list read from the wrong directory, or an identity replaced by a constant, would make a receipt that
    // verifies against nothing real.
    let (files, dir) = repository();
    let gates = [
      gate("beta", "beta.tsv", &["r"], &[]),
      gate("alpha", "alpha.tsv", &["r"], &[]),
    ];
    let (facts, roots) = good(&files, &dir, &gates);
    std::assert_eq!(facts.instrument, crate::key::Key::of(b"identity"));
    let names: std::vec::Vec<&str> = facts.gates.iter().map(|gate| gate.name.as_str()).collect();
    std::assert_eq!(names, ["beta", "alpha"]);
    std::assert_eq!(
      (facts.gates[1].list.as_str(), facts.gates[0].list.as_str()),
      ("alpha.tsv", "beta.tsv")
    );
    let labels = |index: usize| {
      facts.gates[index]
        .rows
        .iter()
        .map(|(label, _, verdict)| (label.as_str(), *verdict))
        .collect::<std::vec::Vec<_>>()
    };
    std::assert_eq!(
      labels(1),
      [
        ("A01", crate::row_verdict::RowVerdict::Killed),
        ("A02", crate::row_verdict::RowVerdict::Expected)
      ]
    );
    std::assert_eq!(labels(0), [("B01", crate::row_verdict::RowVerdict::Killed)]);
    std::assert_eq!(
      facts.gates[1].list_digest,
      crate::key::Key::of(ALPHA.as_bytes())
    );
    let expected_roots =
      crate::measure_roots::measure_roots(&files, &dir, &["r"]).unwrap_or_default();
    std::assert_eq!(expected_roots.len(), 1);
    std::assert_eq!(roots, expected_roots);
  }

  #[test]
  fn a_gate_without_data_is_measured_with_no_judge_environment_so_its_base_equals_measure_gate_with_none()
   {
    // Test: with the two corpus directories present below the repository, a gate that declares no data has the
    // base `measure_gate` gives it with NO judge environment; giving it the corpus variables instead is another base
    // (they would be keyed by value), so the two are told apart.
    // Justification: `measure_gate` keys an undeclared variable by its value, and the value is a path that differs
    // per checkout; if the corpus reached every gate, every base would change with where the repository sits, and
    // a receipt written on one machine would never verify on another.
    let (files, dir) = repository();
    corpora(&files, &dir);
    let gate = gate("alpha", "alpha.tsv", &["r"], &[]);
    let (facts, _) = good(&files, &dir, &[gate]);
    let alone = base_of(&files, &dir, &gate, &[]);
    std::assert_eq!(facts.gates[0].base, alone);
    std::assert_ne!(alone, base_of(&files, &dir, &gate, &corpus_variables(&dir)));
  }

  #[test]
  fn the_corpus_directories_below_the_repository_reach_a_gate_that_reads_them_and_a_changed_file_changes_its_base()
   {
    // Test: a gate declaring `TYPEWRIGHT_CORPUS` and `TYPEWRIGHT_HTML_CORPUS` has the base `measure_gate` gives it
    // when handed those two variables pointing at `target/tmp/typewright-corpus` and
    // `target/tmp/typewright-html-corpus` below the repository (spelled out here, not read from the code); editing
    // a file in either directory changes the base, and the new base is again the one `measure_gate` gives.
    // Justification: the oracle's kills depend on the content of its corpora, and the receipt must move when they
    // do; a wrong join for either directory would leave one corpus out of the base (or fail to measure it).
    let (files, dir) = repository();
    corpora(&files, &dir);
    let gate = gate(
      "alpha",
      "alpha.tsv",
      &["r"],
      &["TYPEWRIGHT_CORPUS", "TYPEWRIGHT_HTML_CORPUS"],
    );
    let first = base_of(&files, &dir, &gate, &corpus_variables(&dir));
    let (facts, _) = good(&files, &dir, &[gate]);
    std::assert_eq!(facts.gates[0].base, first);
    for (path, file) in [(CORPUS, "a.ts"), (HTML_CORPUS, "b.html")] {
      let before = base_of(&files, &dir, &gate, &corpus_variables(&dir));
      files.put_file(dir.join(path).join(file), b"two");
      let (changed, _) = good(&files, &dir, &[gate]);
      std::assert_ne!(changed.gates[0].base, before, "{path}");
      std::assert_eq!(
        changed.gates[0].base,
        base_of(&files, &dir, &gate, &corpus_variables(&dir))
      );
    }
  }

  #[test]
  fn a_missing_list_and_a_list_over_one_mebibyte_are_unreadable_naming_the_gate() {
    // Test: a list of exactly 1,048,576 bytes (a comment line) is read and gives no rows and the key of its bytes;
    // one byte more is `ListUnreadable` naming `alpha`; a list that is not there is `ListUnreadable` naming `alpha`.
    // Justification: the cap is on what is read, and it is a refusal, not a truncation (a truncated list would be
    // digested and parsed as another list); the boundary pins `>` against `>=`, and a missing list must never read
    // as an empty one.
    let (files, dir) = repository();
    let gates = [gate("alpha", "alpha.tsv", &["r"], &[])];
    let exact = std::format!("#{}", "x".repeat(1_048_575));
    files.put_file(dir.join("scripts/alpha.tsv"), &exact);
    let (facts, _) = good(&files, &dir, &gates);
    std::assert!(facts.gates[0].rows.is_empty());
    std::assert_eq!(
      facts.gates[0].list_digest,
      crate::key::Key::of(exact.as_bytes())
    );
    let over = std::format!("{exact}x");
    files.put_file(dir.join("scripts/alpha.tsv"), &over);
    std::assert_eq!(unreadable_gate(measured(&files, &dir, &gates)), "alpha");
    std::assert!(
      crate::files_port::FilesPort::remove_file(&files, &dir.join("scripts/alpha.tsv")).is_ok()
    );
    std::assert_eq!(unreadable_gate(measured(&files, &dir, &gates)), "alpha");
  }

  #[test]
  fn a_root_that_cannot_be_measured_is_a_measure_problem_naming_the_gate() {
    // Test: with `alpha` measurable and `bad` compiling the directory `nope` (it has no `Cargo.toml`), the result
    // is `Measure` naming `bad` (not `alpha`), whose error is the tool's own `Refused` saying there is no
    // `Cargo.toml`.
    // Justification: a mistyped or missing root must not hash to nothing and match forever; and the exit-2 message
    // has to name the gate whose inputs could not be read, not the one measured before it.
    let (files, dir) = repository();
    let gates = [
      gate("alpha", "alpha.tsv", &["r"], &[]),
      gate("bad", "beta.tsv", &["nope"], &[]),
    ];
    match measured(&files, &dir, &gates) {
      std::result::Result::Err(crate::receipt_problem::ReceiptProblem::Measure { gate, error }) => {
        std::assert_eq!(gate, "bad");
        match error {
          crate::mutate_error::MutateError::Refused { reason, .. } => {
            std::assert!(reason.contains("Cargo.toml"), "{reason}");
          }
          other => std::panic!("expected Refused, got {other:?}"),
        }
      }
      other => std::panic!("expected Measure, got {other:?}"),
    }
  }

  #[test]
  fn measuring_twice_without_touching_anything_gives_equal_facts_and_the_toolchain_is_the_key_of_the_repository_toolchain_text()
   {
    // Test: two measurements of an untouched repository give equal facts and equal roots; the facts'
    // toolchain is `Key::of` of the text `read_toolchain` gives for the repository root.
    // Justification: a receipt can only verify if measuring is repeatable; and the receipt's single toolchain is
    // defined as the key of the repository's toolchain text (each gate's own stays inside its base), so a wiring
    // that hashed something else, or read it from another directory, would differ.
    let (files, dir) = repository();
    let gates = [
      gate("alpha", "alpha.tsv", &["r"], &[]),
      gate("beta", "beta.tsv", &["r"], &[]),
    ];
    let (first, first_roots) = good(&files, &dir, &gates);
    let (second, second_roots) = good(&files, &dir, &gates);
    std::assert_eq!(first, second);
    std::assert_eq!(first_roots, second_roots);
    let text =
      crate::read_toolchain::read_toolchain(&dir).unwrap_or_else(|error| std::panic!("{error}"));
    std::assert_eq!(first.toolchain, crate::key::Key::of(text.as_bytes()));
  }

  #[test]
  fn a_toolchain_that_cannot_be_read_is_a_measure_problem_naming_the_toolchain() {
    // Test: with the repository set to a directory that is not there (named below the fixture, and never created on the
    // disk, where the toolchain is asked for) and one gate given, the result is `Measure` naming `toolchain` (not `alpha`),
    // whose error is `Spawn` and is the very error `read_toolchain` gives for that directory.
    // Justification: an identity that cannot be read must stop the measurement, and the exit-2 message has to say
    // it was the toolchain (it belongs to no gate); the toolchain is read from the repository the settings name,
    // and before any list, so a read from another directory, or a list error that came first, would show here.
    let (files, dir) = repository();
    let absent = dir.join("absent");
    std::assert!(
      crate::files_port::FilesPort::kind(&crate::disk_files::DiskFiles, &absent).is_err()
    );
    let gates = [gate("alpha", "alpha.tsv", &["r"], &[])];
    match measured(&files, &absent, &gates) {
      std::result::Result::Err(crate::receipt_problem::ReceiptProblem::Measure { gate, error }) => {
        std::assert_eq!(gate, "toolchain");
        std::assert!(
          matches!(error, crate::mutate_error::MutateError::Spawn { .. }),
          "{error:?}"
        );
        std::assert_eq!(
          std::option::Option::Some(error),
          crate::read_toolchain::read_toolchain(&absent).err()
        );
      }
      other => std::panic!("expected Measure, got {other:?}"),
    }
    std::assert!(
      crate::files_port::FilesPort::kind(&crate::disk_files::DiskFiles, &absent).is_err()
    );
  }

  /// The paths the dom-gen gate's data holds below a checkout, with the bytes the repository in memory gives them; spelled
  /// out here, not read from `dom_gen_root::DOM_GEN_ROOT`, so a path wrong there is seen.
  const CRATE_FILES: [(&str, &str); 16] = [
    (".rustfmt.toml", "tab_spaces = 2\n"),
    ("Cargo.toml", "[package]\n"),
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

  #[test]
  fn a_gate_that_reads_the_crate_root_is_measured_on_a_snapshot_of_its_paths_alone() {
    // Test: in a repository holding the sixteen paths the dom-gen gate reads, plus a `src/lib.rs` it does not,
    // a gate declaring `TYPEWRIGHT_ROOT` has the base `measure_gate` gives it with the variable pointing at a directory
    // built here holding the sixteen alone; rewriting `src/lib.rs` leaves that base, editing `.rustfmt.toml` moves it;
    // a gate declaring the two corpus variables, measured beside it, has the base it has with the corpora alone; and
    // with `dom-gen/keys.toml` gone the result is `Measure` naming the gate that reads the crate root.
    // Justification: the runner keys the dom-gen gate on its private snapshot, and the receipt must give the same base
    // from the tree alone; a file outside the paths in the base would re-judge every dom-gen row on any crate edit,
    // one missing would leave an input out of the key, and the variable reaching the oracle would key it by a path.
    let (files, dir) = repository();
    corpora(&files, &dir);
    let expected = dir.join("expected-root");
    for (path, bytes) in CRATE_FILES {
      for base in [&dir, &expected] {
        files.put_file(base.join(path), bytes);
      }
    }
    files.put_file(dir.join("src/lib.rs"), b"outside");
    let reading = gate("alpha", "alpha.tsv", &["r"], &["TYPEWRIGHT_ROOT"]);
    let root = std::vec![(
      "TYPEWRIGHT_ROOT".to_string(),
      expected.display().to_string()
    )];
    let first = good(&files, &dir, &[reading]).0.gates[0].base.clone();
    std::assert_eq!(first, base_of(&files, &dir, &reading, &root));
    files.put_file(dir.join("src/lib.rs"), b"changed");
    std::assert_eq!(good(&files, &dir, &[reading]).0.gates[0].base, first);
    files.put_file(dir.join(".rustfmt.toml"), b"tab_spaces = 4\n");
    std::assert_ne!(good(&files, &dir, &[reading]).0.gates[0].base, first);
    let corpus = gate(
      "beta",
      "beta.tsv",
      &["r"],
      &["TYPEWRIGHT_CORPUS", "TYPEWRIGHT_HTML_CORPUS"],
    );
    std::assert_eq!(
      good(&files, &dir, &[reading, corpus]).0.gates[1].base,
      base_of(&files, &dir, &corpus, &corpus_variables(&dir))
    );
    std::assert!(
      crate::files_port::FilesPort::remove_file(&files, &dir.join("dom-gen/keys.toml")).is_ok()
    );
    match measured(&files, &dir, &[corpus, reading]) {
      std::result::Result::Err(crate::receipt_problem::ReceiptProblem::Measure {
        gate, ..
      }) => {
        std::assert_eq!(gate, "alpha");
      }
      other => std::panic!("expected Measure naming alpha, got {other:?}"),
    }
  }
}
