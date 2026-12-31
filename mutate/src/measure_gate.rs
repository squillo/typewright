//! `measure_gate`: reads every input of a gate's judge and turns them into its base key.
//!
//! The roots it compiles (`measure_roots`), the data directories it reads (the environment variables `Gate.reads`
//! names, each hashed by CONTENT, never by path, so a corpus copied elsewhere is the same input), the orchestrator's
//! identity, the toolchain as seen from the gate's root, the judge's flags and its first stage, and the ambient
//! `CARGO*`/`RUST*` environment. A gate that declares a data directory the run did not give is a refusal: hashing
//! "nothing" for it would key the gate as if the data did not matter.
//!
//! Revision History
//! - 2026-10-28T11:30:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-10-28T18:10:00Z @AI(typewright-v1 P14 phase 4): an explicit judge variable that is not a declared data directory is now part of the key BY VALUE (found while writing the test for an `EXPECTED` mutant: the runner never put such a variable in the key, so a caller giving one would have keyed the gate as if it did not matter; `run_gates` only ever passes data directories, so no stored key changes).
//! - 2026-11-28T01:24:59Z @AI(typewright-v1 SPD-3, on the owner's ruling "Two-stage judge"): the judge's first stage (`Gate.first`) is part of the base.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): measures through the file port; its tests read the tracked `tests/fixtures/measure` into memory at its own path, where the toolchain processes run.

/// Measures `gate` under `settings`, with `judge_environment` the variables the judge will be given.
pub fn measure_gate(
  files: &dyn crate::files_port::FilesPort,
  settings: &crate::run_settings::RunSettings,
  gate: &crate::gate::Gate,
  judge_environment: &[(std::string::String, std::string::String)],
) -> std::result::Result<crate::measured_gate::MeasuredGate, crate::mutate_error::MutateError> {
  let roots = crate::measure_roots::measure_roots(files, &settings.repository, gate.compiles)?;
  let data = gate
    .reads
    .iter()
    .map(|variable| {
      let value = judge_environment
        .iter()
        .find(|(name, _)| name == variable)
        .map(|(_, value)| value)
        .ok_or_else(|| crate::mutate_error::MutateError::Refused {
          path: gate.name.to_string(),
          reason: std::format!("the gate reads `{variable}` but no directory was given for it"),
        })?;
      crate::path_files::path_files(files, std::path::Path::new(value), "")
        .map(|files| (variable.to_string(), crate::tree_hash::tree_hash(&files)))
    })
    .collect::<std::result::Result<std::vec::Vec<_>, _>>()?;
  let toolchain = crate::read_toolchain::read_toolchain(&settings.repository.join(gate.root))?;
  let flags: std::vec::Vec<std::string::String> =
    gate.flags.iter().map(|flag| flag.to_string()).collect();
  let first: std::vec::Vec<std::string::String> =
    gate.first.iter().map(|flag| flag.to_string()).collect();
  // The ambient `CARGO*`/`RUST*` variables, plus every explicit judge variable that is NOT a declared data directory
  // (those are keyed by content above, never by their machine-specific path): an explicit variable can change what
  // the judge runs, so it is part of the question by value.
  let environment: std::vec::Vec<(std::string::String, std::string::String)> = settings
    .environment
    .iter()
    .cloned()
    .chain(
      judge_environment
        .iter()
        .filter(|(name, _)| !gate.reads.contains(&name.as_str()))
        .cloned(),
    )
    .collect();
  let base = crate::gate_base::gate_base(&crate::gate_inputs::GateInputs {
    roots: &roots,
    data: &data,
    instrument: &settings.instrument,
    toolchain: &toolchain,
    flags: &flags,
    environment: &environment,
    first: &first,
  });
  std::result::Result::Ok(crate::measured_gate::MeasuredGate { roots, base })
}

#[cfg(test)]
mod tests {
  /// The tracked repository `tests/fixtures/measure` (a cargo root `r`), read into memory at its own path with a
  /// directory `corpus` beside the root holding one file; `rustc` and `cargo` are asked for the toolchain in the real
  /// directory, and the tests change the copy.
  fn repository() -> (crate::memory_files::MemoryFiles, std::path::PathBuf) {
    let (files, dir) = crate::memory_fixture::memory_fixture("measure");
    files.put_file(dir.join("corpus/a.ts"), b"let a = 1;");
    (files, dir)
  }

  fn gate(reads: &'static [&'static str]) -> crate::gate::Gate {
    crate::gate::Gate {
      name: "t",
      list: "t.tsv",
      root: "r",
      flags: &["--lib"],
      lane: crate::lane::Lane::B,
      compiles: &["r"],
      reads,
      first: &[],
    }
  }

  fn settings(dir: &std::path::Path, instrument: &[u8]) -> crate::run_settings::RunSettings {
    crate::settings_for::settings_for(
      &crate::options::Options::default(),
      dir,
      crate::key::Key::of(instrument),
      std::vec::Vec::new(),
      0,
    )
  }

  fn key(seed: &str) -> crate::key::Key {
    crate::key::Key::of(seed.as_bytes())
  }

  fn strings(items: &[&str]) -> std::vec::Vec<std::string::String> {
    items.iter().map(|item| item.to_string()).collect()
  }

  fn base(
    files: &dyn crate::files_port::FilesPort,
    dir: &std::path::Path,
    instrument: &[u8],
    reads: &'static [&'static str],
    env: &[(std::string::String, std::string::String)],
  ) -> crate::key::Key {
    super::measure_gate(files, &settings(dir, instrument), &gate(reads), env)
      .unwrap_or_else(|error| std::panic!("{error}"))
      .base
  }

  #[test]
  fn the_base_is_repeatable_and_moves_with_the_root_the_instrument_and_nothing_else() {
    // Test: measuring twice gives the same base; editing a source under the root changes it (and the measured root
    // hash, by name); a different instrument changes it; touching a file OUTSIDE the root (a sibling directory)
    // does not.
    // Justification: the base is the cache key's spine. Too sensitive and nothing is ever served; too blind and a
    // stale kill is.
    let (files, dir) = repository();
    let first = base(&files, &dir, b"i", &[], &[]);
    std::assert_eq!(first, base(&files, &dir, b"i", &[], &[]));
    std::assert_ne!(first, base(&files, &dir, b"other instrument", &[], &[]));
    files.put_file(dir.join("corpus/unrelated.txt"), b"x");
    std::assert_eq!(first, base(&files, &dir, b"i", &[], &[]));
    let measured = super::measure_gate(&files, &settings(&dir, b"i"), &gate(&[]), &[])
      .unwrap_or_else(|error| std::panic!("{error}"));
    std::assert_eq!(measured.roots.len(), 1);
    std::assert_eq!(measured.roots[0].0, "r");
    files.put_file(dir.join("r/src/lib.rs"), b"fn f() { 1; }");
    std::assert_ne!(first, base(&files, &dir, b"i", &[], &[]));
  }

  #[test]
  fn a_declared_data_directory_is_hashed_by_content_not_by_path() {
    // Test: with `CORPUS` declared and pointing at a directory, changing a byte in it changes the base; pointing
    // at a COPY of the same content elsewhere gives the same base; a gate that declares `CORPUS` and is given no
    // directory is `Refused` naming the variable.
    // Justification: the oracle gate's kills depend on its corpus; the snapshot lives in a different path each run.
    let (files, dir) = repository();
    let port: &dyn crate::files_port::FilesPort = &files;
    let copy = dir.join("elsewhere");
    files.put_file(
      copy.join("a.ts"),
      port.read(&dir.join("corpus/a.ts")).unwrap_or_default(),
    );
    let given =
      |path: &std::path::Path| std::vec![("CORPUS".to_string(), path.display().to_string())];
    let original = base(port, &dir, b"i", &["CORPUS"], &given(&dir.join("corpus")));
    std::assert_eq!(original, base(port, &dir, b"i", &["CORPUS"], &given(&copy)));
    files.put_file(dir.join("corpus/a.ts"), b"let a = 2;");
    std::assert_ne!(
      original,
      base(port, &dir, b"i", &["CORPUS"], &given(&dir.join("corpus")))
    );
    match super::measure_gate(port, &settings(&dir, b"i"), &gate(&["CORPUS"]), &[]) {
      std::result::Result::Err(crate::mutate_error::MutateError::Refused { reason, .. }) => {
        std::assert!(reason.contains("CORPUS"), "{reason}");
      }
      other => std::panic!("expected Refused, got {other:?}"),
    }
  }

  #[test]
  fn the_ambient_environment_and_the_flags_are_part_of_the_base() {
    // Test: a different ambient variable set in the settings changes the base; a gate with other flags has another
    // base.
    // Justification: `RUSTFLAGS` and the judge's arguments change what is built and run.
    let (files, dir) = repository();
    let plain = base(&files, &dir, b"i", &[], &[]);
    let mut with_env = settings(&dir, b"i");
    with_env.environment = std::vec![("RUSTFLAGS".to_string(), "-C opt-level=3".to_string())];
    let changed = super::measure_gate(&files, &with_env, &gate(&[]), &[])
      .unwrap_or_else(|error| std::panic!("{error}"))
      .base;
    std::assert_ne!(plain, changed);
    let other_flags = crate::gate::Gate {
      flags: &["--lib", "--test", "x"],
      ..gate(&[])
    };
    let flagged = super::measure_gate(&files, &settings(&dir, b"i"), &other_flags, &[])
      .unwrap_or_else(|error| std::panic!("{error}"))
      .base;
    std::assert_ne!(plain, flagged);
  }

  #[test]
  fn the_base_is_exactly_gate_base_over_the_independently_measured_parts() {
    // Test: the base `measure_gate` returns equals `gate_base` built here from its parts, each obtained on its own:
    // `measure_roots` for the root, `read_toolchain` run from the gate's root, the instrument, the flags, and the
    // ambient environment of the settings. Nothing in the expectation comes from `measure_gate`.
    // Justification: the toolchain text is a real `rustc` and `cargo` query, which a test cannot change, so "the
    // toolchain is in the base" cannot be shown by changing it; it is shown by rebuilding the base from the same
    // pieces and requiring equality. A wiring that dropped any part (the toolchain included) would differ.
    let (files, dir) = repository();
    let settings = crate::run_settings::RunSettings {
      environment: std::vec![("RUSTFLAGS".to_string(), "-D warnings".to_string())],
      ..settings(&dir, b"i")
    };
    let roots = crate::measure_roots::measure_roots(&files, &dir, &["r"]).unwrap_or_default();
    let toolchain = crate::read_toolchain::read_toolchain(&dir.join("r")).unwrap_or_default();
    std::assert!(toolchain.contains("release: "), "{toolchain}");
    let flags = strings(&["--lib"]);
    let instrument = key("i");
    let expected = crate::gate_base::gate_base(&crate::gate_inputs::GateInputs {
      roots: &roots,
      data: &[],
      instrument: &instrument,
      toolchain: &toolchain,
      flags: &flags,
      environment: &settings.environment,
      first: &[],
    });
    let measured = super::measure_gate(&files, &settings, &gate(&[]), &[])
      .unwrap_or_else(|error| std::panic!("{error}"));
    std::assert_eq!(measured.base, expected);
    std::assert_eq!(measured.roots, roots);
  }

  #[test]
  fn an_explicit_judge_variable_that_is_not_data_is_part_of_the_base_by_value() {
    // Test: giving the judge `FLAG=1` changes the base against giving it nothing; `FLAG=2` differs from `FLAG=1`;
    // the same `FLAG=1` twice is the same base.
    // Justification: an explicit variable can change what the judge runs, so it is part of the question; a key that
    // ignored it would serve a kill measured under another value.
    let (files, dir) = repository();
    let given = |value: &str| std::vec![("FLAG".to_string(), value.to_string())];
    let none = base(&files, &dir, b"i", &[], &[]);
    let one = base(&files, &dir, b"i", &[], &given("1"));
    std::assert_ne!(none, one);
    std::assert_ne!(one, base(&files, &dir, b"i", &[], &given("2")));
    std::assert_eq!(one, base(&files, &dir, b"i", &[], &given("1")));
  }

  #[test]
  fn a_first_stage_is_part_of_the_base() {
    // Test: a gate with the flags `--lib --test x` and no first stage, and the same gate with the first stage `--lib`,
    // have different bases; measuring the staged gate twice gives the same base.
    // Justification: `Gate.first` reaches the key only through here; a base that left it out would serve a verdict
    // the one-stage judge gave to the two-stage one, and the reverse.
    let (files, dir) = repository();
    let one = crate::gate::Gate {
      flags: &["--lib", "--test", "x"],
      ..gate(&[])
    };
    let staged = crate::gate::Gate {
      first: &["--lib"],
      ..one
    };
    let measure = |subject: &crate::gate::Gate| {
      super::measure_gate(&files, &settings(&dir, b"i"), subject, &[])
        .unwrap_or_else(|error| std::panic!("{error}"))
        .base
    };
    std::assert_ne!(measure(&one), measure(&staged));
    std::assert_eq!(measure(&staged), measure(&staged));
  }
}
