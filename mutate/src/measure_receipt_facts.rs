//! `measure_receipt_facts`: measures THIS tree for a receipt: the orchestrator, the toolchain and, per gate, its list
//! and its base. The one edge of the receipt's read side.
//!
//! For each gate it reads the list ONCE, with at most 1 MiB taken from the file (a list that grows between a stat and
//! a read cannot allocate without limit, and one over the cap is refused, not truncated), then `measure_gate` (the
//! very measurement the runner keys its kills with) and `gate_facts_of`, which takes the digest and the rows from the
//! same bytes. The corpus environment (`oracle_corpus::CORPORA`: where the generator writes, joined to the
//! repository) goes ONLY to a gate that declares data it reads, as `run_lane` does: `measure_gate` keys an
//! undeclared variable BY VALUE, so giving the corpus paths to any other gate would change its base with the path of
//! the checkout. The corpus is the one found on disk: nothing is regenerated here (a regeneration step would
//! replace `corpus_environment` below with the variables `oracle_corpus` returns). No judge is ever run; the only
//! processes started are `rustc -vV` and `cargo -V`, by `read_toolchain`.
//!
//! The toolchain is the key of the repository root's toolchain text; each gate's own toolchain stays inside its
//! base. Also returned: the cargo roots seen (each gate's, an identical pair once), which the caller compares with a
//! second measurement through `receipt_tree_moved`.
//!
//! Revision History
//! - 2026-11-06T19:49:36Z @AI(PRD-875-EXT P14 phase 5, lane L3): NEW.
//! - 2026-11-06T20:49:58Z @AI(PRD-875-EXT P14 phase 5, lane L11-U): test that a toolchain that cannot be read is a Measure problem naming the toolchain.

/// The directory below the repository that holds the mutant lists.
const SCRIPTS: &str = "scripts";

/// The most bytes of one list that are read (1 MiB); the largest real list is about 70 KB.
const MAX_LIST_BYTES: usize = 1_048_576;

/// What a failure to read the toolchain is reported as being about (it belongs to no gate).
const TOOLCHAIN_SUBJECT: &str = "toolchain";

/// The facts of `gates` (in the order given) under `settings`, and the cargo roots measured on the way.
pub fn measure_receipt_facts(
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
  let corpus = corpus_environment(&settings.repository);
  let mut measured = std::vec::Vec::new();
  let mut roots: std::vec::Vec<(std::string::String, crate::key::Key)> = std::vec::Vec::new();
  for gate in gates {
    let (facts, seen) = measure_one(settings, gate, &corpus)?;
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

/// The variables that give the judge its corpora: each variable, and where the generator writes it below `repository`.
fn corpus_environment(
  repository: &std::path::Path,
) -> std::vec::Vec<(std::string::String, std::string::String)> {
  crate::oracle_corpus::CORPORA
    .iter()
    .map(|(variable, source, _)| {
      (
        variable.to_string(),
        repository.join(source).display().to_string(),
      )
    })
    .collect()
}

/// One gate: its list read once, its measurement, and its facts, with the roots the measurement saw.
fn measure_one(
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
    &settings.repository.join(SCRIPTS).join(gate.list),
    gate.name,
  )?;
  let environment = if gate.reads.is_empty() {
    &[][..]
  } else {
    corpus
  };
  let measured =
    crate::measure_gate::measure_gate(settings, gate, environment).map_err(|error| {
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
  path: &std::path::Path,
  gate: &str,
) -> std::result::Result<std::vec::Vec<u8>, crate::receipt_problem::ReceiptProblem> {
  let unreadable =
    |reason: std::string::String| crate::receipt_problem::ReceiptProblem::ListUnreadable {
      gate: gate.to_string(),
      reason,
    };
  let file = std::fs::File::open(path)
    .map_err(|error| unreadable(std::format!("cannot read {}: {error}", path.display())))?;
  let mut bytes = std::vec::Vec::new();
  std::io::Read::read_to_end(
    &mut std::io::Read::take(file, MAX_LIST_BYTES as u64 + 1),
    &mut bytes,
  )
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

  /// A scratch repository: a cargo root `r`, two lists in `scripts/`, an empty directory `nope`.
  fn repository(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(std::format!(
      "typewright-mutate-measure-receipt-facts-{name}"
    ));
    let _ = std::fs::remove_dir_all(&dir);
    for path in ["r/src", "scripts", "nope"] {
      std::assert!(std::fs::create_dir_all(dir.join(path)).is_ok());
    }
    std::assert!(std::fs::write(dir.join("r/Cargo.toml"), b"[package]").is_ok());
    std::assert!(std::fs::write(dir.join("r/src/lib.rs"), b"fn f() {}").is_ok());
    std::assert!(std::fs::write(dir.join("scripts/alpha.tsv"), ALPHA).is_ok());
    std::assert!(
      std::fs::write(
        dir.join("scripts/beta.tsv"),
        "B01\tr/src/lib.rs\tfn f\tfn g\t1\t-\n"
      )
      .is_ok()
    );
    dir
  }

  fn corpora(dir: &std::path::Path) {
    for (path, file) in [(CORPUS, "a.ts"), (HTML_CORPUS, "b.html")] {
      std::assert!(std::fs::create_dir_all(dir.join(path)).is_ok());
      std::assert!(std::fs::write(dir.join(path).join(file), b"one").is_ok());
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

  fn measured(dir: &std::path::Path, gates: &[crate::gate::Gate]) -> Measured {
    super::measure_receipt_facts(&settings(dir), gates)
  }

  fn good(
    dir: &std::path::Path,
    gates: &[crate::gate::Gate],
  ) -> (
    crate::receipt_facts::Facts,
    std::vec::Vec<(std::string::String, crate::key::Key)>,
  ) {
    measured(dir, gates).unwrap_or_else(|problem| std::panic!("{problem}"))
  }

  fn base_of(
    dir: &std::path::Path,
    gate: &crate::gate::Gate,
    environment: &[(std::string::String, std::string::String)],
  ) -> crate::key::Key {
    crate::measure_gate::measure_gate(&settings(dir), gate, environment)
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
    let dir = repository("table-order");
    let gates = [
      gate("beta", "beta.tsv", &["r"], &[]),
      gate("alpha", "alpha.tsv", &["r"], &[]),
    ];
    let (facts, roots) = good(&dir, &gates);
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
    let expected_roots = crate::measure_roots::measure_roots(&dir, &["r"]).unwrap_or_default();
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
    let dir = repository("no-data");
    corpora(&dir);
    let gate = gate("alpha", "alpha.tsv", &["r"], &[]);
    let (facts, _) = good(&dir, &[gate]);
    let alone = base_of(&dir, &gate, &[]);
    std::assert_eq!(facts.gates[0].base, alone);
    std::assert_ne!(alone, base_of(&dir, &gate, &corpus_variables(&dir)));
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
    let dir = repository("corpus");
    corpora(&dir);
    let gate = gate(
      "alpha",
      "alpha.tsv",
      &["r"],
      &["TYPEWRIGHT_CORPUS", "TYPEWRIGHT_HTML_CORPUS"],
    );
    let first = base_of(&dir, &gate, &corpus_variables(&dir));
    let (facts, _) = good(&dir, &[gate]);
    std::assert_eq!(facts.gates[0].base, first);
    for (path, file) in [(CORPUS, "a.ts"), (HTML_CORPUS, "b.html")] {
      let before = base_of(&dir, &gate, &corpus_variables(&dir));
      std::assert!(std::fs::write(dir.join(path).join(file), b"two").is_ok());
      let (changed, _) = good(&dir, &[gate]);
      std::assert_ne!(changed.gates[0].base, before, "{path}");
      std::assert_eq!(
        changed.gates[0].base,
        base_of(&dir, &gate, &corpus_variables(&dir))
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
    let dir = repository("cap");
    let gates = [gate("alpha", "alpha.tsv", &["r"], &[])];
    let exact = std::format!("#{}", "x".repeat(1_048_575));
    std::assert!(std::fs::write(dir.join("scripts/alpha.tsv"), &exact).is_ok());
    let (facts, _) = good(&dir, &gates);
    std::assert!(facts.gates[0].rows.is_empty());
    std::assert_eq!(
      facts.gates[0].list_digest,
      crate::key::Key::of(exact.as_bytes())
    );
    let over = std::format!("{exact}x");
    std::assert!(std::fs::write(dir.join("scripts/alpha.tsv"), &over).is_ok());
    std::assert_eq!(unreadable_gate(measured(&dir, &gates)), "alpha");
    std::assert!(std::fs::remove_file(dir.join("scripts/alpha.tsv")).is_ok());
    std::assert_eq!(unreadable_gate(measured(&dir, &gates)), "alpha");
  }

  #[test]
  fn a_root_that_cannot_be_measured_is_a_measure_problem_naming_the_gate() {
    // Test: with `alpha` measurable and `bad` compiling the directory `nope` (it has no `Cargo.toml`), the result
    // is `Measure` naming `bad` (not `alpha`), whose error is the tool's own `Refused` saying there is no
    // `Cargo.toml`.
    // Justification: a mistyped or missing root must not hash to nothing and match forever; and the exit-2 message
    // has to name the gate whose inputs could not be read, not the one measured before it.
    let dir = repository("unmeasurable");
    let gates = [
      gate("alpha", "alpha.tsv", &["r"], &[]),
      gate("bad", "beta.tsv", &["nope"], &[]),
    ];
    match measured(&dir, &gates) {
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
    // Test: two measurements of an untouched scratch repository give equal facts and equal roots; the facts'
    // toolchain is `Key::of` of the text `read_toolchain` gives for the repository root.
    // Justification: a receipt can only verify if measuring is repeatable; and the receipt's single toolchain is
    // defined as the key of the repository's toolchain text (each gate's own stays inside its base), so a wiring
    // that hashed something else, or read it from another directory, would differ.
    let dir = repository("twice");
    let gates = [
      gate("alpha", "alpha.tsv", &["r"], &[]),
      gate("beta", "beta.tsv", &["r"], &[]),
    ];
    let (first, first_roots) = good(&dir, &gates);
    let (second, second_roots) = good(&dir, &gates);
    std::assert_eq!(first, second);
    std::assert_eq!(first_roots, second_roots);
    let text =
      crate::read_toolchain::read_toolchain(&dir).unwrap_or_else(|error| std::panic!("{error}"));
    std::assert_eq!(first.toolchain, crate::key::Key::of(text.as_bytes()));
  }

  #[test]
  fn a_toolchain_that_cannot_be_read_is_a_measure_problem_naming_the_toolchain() {
    // Test: with the repository set to a directory that is not there (named below a scratch directory the test
    // makes, and never created) and one gate given, the result is `Measure` naming `toolchain` (not `alpha`),
    // whose error is `Spawn` and is the very error `read_toolchain` gives for that directory.
    // Justification: an identity that cannot be read must stop the measurement, and the exit-2 message has to say
    // it was the toolchain (it belongs to no gate); the toolchain is read from the repository the settings name,
    // and before any list, so a read from another directory, or a list error that came first, would show here.
    let dir = repository("no-toolchain");
    let absent = dir.join("absent");
    std::assert!(!absent.exists());
    let gates = [gate("alpha", "alpha.tsv", &["r"], &[])];
    match measured(&absent, &gates) {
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
    std::assert!(!absent.exists());
  }
}
