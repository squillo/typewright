//! `gate_rows`: the mutants of a gate, from its list in `scripts/`.
//!
//! A list that cannot be read or parsed is a REFUSAL naming the file and the line, not an empty gate: an empty gate
//! would "pass" having judged nothing.
//!
//! Revision History
//! - 2026-10-28T11:30:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-11-28T01:24:59Z @AI(typewright-v1 SPD-3, on the owner's ruling "Two-stage judge"): the test gates have no first stage (`first`).
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): reads the gate's list through the file port; its tests run on `MemoryFiles`.

/// The rows of `gate`'s list.
pub fn gate_rows(
  files: &dyn crate::files_port::FilesPort,
  settings: &crate::run_settings::RunSettings,
  gate: &crate::gate::Gate,
) -> std::result::Result<
  std::vec::Vec<crate::mutant_row::MutantRow>,
  crate::mutate_error::MutateError,
> {
  let path = settings.repository.join("scripts").join(gate.list);
  crate::read_list::read_list(files, &path).map_err(|error| {
    crate::mutate_error::MutateError::Refused {
      path: path.display().to_string(),
      reason: error.to_string(),
    }
  })
}

#[cfg(test)]
mod tests {
  fn settings(repository: &std::path::Path) -> crate::run_settings::RunSettings {
    crate::settings_for::settings_for(
      &crate::options::Options::default(),
      repository,
      crate::key::Key::of(b"i"),
      std::vec::Vec::new(),
      0,
    )
  }

  fn gate() -> crate::gate::Gate {
    crate::gate::Gate {
      name: "t",
      list: "t.tsv",
      root: "r",
      flags: &[],
      lane: crate::lane::Lane::B,
      compiles: &["r"],
      reads: &[],
      first: &[],
    }
  }

  #[test]
  fn the_rows_come_from_the_gates_list_below_scripts() {
    // Test: a `scripts/t.tsv` with a comment and two rows gives the two rows in order.
    // Justification: the gate table names a list file; this is where it is found.
    let files = crate::memory_files::MemoryFiles::new();
    let dir = std::path::Path::new("/r");
    files.put_file(
      dir.join("scripts/t.tsv"),
      "# c\nA\tf\ta\tb\t1\t-\nB\tf\tc\td\t2\t-\n",
    );
    let rows = super::gate_rows(&files, &settings(dir), &gate()).unwrap_or_default();
    std::assert_eq!(
      rows
        .iter()
        .map(|row| row.label.as_str())
        .collect::<std::vec::Vec<_>>(),
      ["A", "B"]
    );
  }

  #[test]
  fn a_missing_or_malformed_list_is_a_refusal_naming_the_file_and_never_an_empty_gate() {
    // Test: no list file is `Refused` naming `t.tsv`; a row with too few columns is `Refused` mentioning the line.
    // Justification: an empty gate would pass having judged nothing.
    let files = crate::memory_files::MemoryFiles::new();
    let dir = std::path::Path::new("/r");
    files.put_dir(dir.join("scripts"));
    match super::gate_rows(&files, &settings(dir), &gate()) {
      std::result::Result::Err(crate::mutate_error::MutateError::Refused { path, .. }) => {
        std::assert!(path.ends_with("t.tsv"), "{path}");
      }
      other => std::panic!("expected Refused, got {other:?}"),
    }
    files.put_file(dir.join("scripts/t.tsv"), "A\tf\ta\n");
    match super::gate_rows(&files, &settings(dir), &gate()) {
      std::result::Result::Err(crate::mutate_error::MutateError::Refused { reason, .. }) => {
        std::assert!(reason.contains("line 1"), "{reason}");
      }
      other => std::panic!("expected Refused, got {other:?}"),
    }
  }
}
