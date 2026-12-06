//! `preflight_problems`: every mutant fragment that is stale, or that edits nothing a test runs, found in seconds.
//!
//! Before a gate that can take hours, check every row of every selected list: the file must be a plain path below the
//! repository, it must be readable text, the fragment must occur at least `occurrence` times, and that occurrence
//! must be CODE (not a comment, not inside the file's test module: `check_fragment`). A stale fragment would otherwise
//! stop its gate as NOT APPLIED after hours (the harness list lost `D01` this way), and a no-op mutant would
//! "survive" for no reason (`TB03` did). The lines keep the shipped tool's `STALE` and `NOOP` shapes.
//!
//! Revision History
//! - 2026-10-28T13:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-11-28T01:24:59Z @AI(typewright-v1 SPD-3, on the owner's ruling "Two-stage judge"): the test gates have no first stage (`first`).
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The problem lines for the rows of `gates`' lists.
pub fn preflight_problems(
  settings: &crate::run_settings::RunSettings,
  gates: &[crate::gate::Gate],
) -> std::result::Result<std::vec::Vec<std::string::String>, crate::mutate_error::MutateError> {
  let mut problems = std::vec::Vec::new();
  for gate in gates {
    for row in crate::gate_rows::gate_rows(settings, gate)? {
      let text = crate::list_file_path::list_file_path(&settings.repository, &row.file)
        .and_then(|path| std::fs::read_to_string(path).ok());
      let Some(text) = text else {
        problems.push(std::format!(
          "STALE {} {}: {} is not a readable text file below the repository",
          gate.list,
          row.label,
          row.file
        ));
        continue;
      };
      match crate::fragment_check::check_fragment(&text, &row.old, row.occurrence) {
        crate::fragment_check::FragmentCheck::Stale { found } => problems.push(std::format!(
          "STALE {} {}: {found} occurrence(s) in {}, wanted {}",
          gate.list, row.label, row.file, row.occurrence
        )),
        crate::fragment_check::FragmentCheck::NoOp { position } => problems.push(std::format!(
          "NOOP {} {}: occurrence {} of the fragment in {} is in {position:?}, so the mutant changes nothing the tests run",
          gate.list, row.label, row.occurrence, row.file
        )),
        crate::fragment_check::FragmentCheck::Sound => {}
      }
    }
  }
  std::result::Result::Ok(problems)
}

#[cfg(test)]
mod tests {
  fn gate() -> crate::gate::Gate {
    crate::gate::Gate {
      name: "t",
      list: "t.tsv",
      root: ".",
      flags: &[],
      lane: crate::lane::Lane::B,
      compiles: &["."],
      reads: &[],
      first: &[],
    }
  }

  fn repository(name: &str, rows: &str) -> crate::run_settings::RunSettings {
    let dir = crate::checkout_temp_dir::checkout_temp_dir()
      .join(std::format!("typewright-mutate-preflight-problems-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::assert!(std::fs::create_dir_all(dir.join("scripts")).is_ok());
    std::assert!(std::fs::create_dir_all(dir.join("src")).is_ok());
    std::assert!(std::fs::write(dir.join("scripts/t.tsv"), rows).is_ok());
    std::assert!(std::fs::write(
      dir.join("src/a.rs"),
      "// a + b in a comment\nfn f(a: i32, b: i32) -> i32 {\n  a + b\n}\n\nmod tests {\n  fn t() { let _ = 1 + 2; }\n}\n"
    )
    .is_ok());
    crate::settings_for::settings_for(
      &crate::options::Options::default(),
      &dir,
      crate::key::Key::of(b"i"),
      std::vec::Vec::new(),
      0,
    )
  }

  #[test]
  fn a_sound_row_is_silent_and_each_kind_of_bad_row_has_its_shipped_line() {
    // Test: a row on the code `a + b` (occurrence 2) is silent; wanting occurrence 3 is STALE with the count 2; the
    // comment occurrence (1) is NOOP "a comment"; `1 + 2` in the test module is NOOP "TestModule"; a missing file
    // and a `..` path are STALE "not a readable text file".
    // Justification: these are the pre-flight's four findings, in the shapes the shipped tool printed.
    let rows = "OK\tsrc/a.rs\ta + b\ta - b\t2\t-\nSTALE\tsrc/a.rs\ta + b\ta - b\t3\t-\nCOMMENT\tsrc/a.rs\ta + b\ta - b\t1\t-\nTESTS\tsrc/a.rs\t1 + 2\t1 - 2\t1\t-\nGONE\tsrc/none.rs\tx\ty\t1\t-\nUP\t../x.rs\tx\ty\t1\t-\n";
    let problems =
      super::preflight_problems(&repository("rows", rows), &[gate()]).unwrap_or_default();
    std::assert_eq!(problems.len(), 5, "{problems:#?}");
    std::assert!(
      problems.iter().all(|line| !line.contains(" OK:")),
      "{problems:#?}"
    );
    std::assert!(
      problems[0].starts_with("STALE t.tsv STALE: 2 occurrence(s) in src/a.rs, wanted 3"),
      "{problems:#?}"
    );
    std::assert!(
      problems[1].starts_with("NOOP t.tsv COMMENT:") && problems[1].contains("Comment"),
      "{problems:#?}"
    );
    std::assert!(
      problems[2].starts_with("NOOP t.tsv TESTS:") && problems[2].contains("TestModule"),
      "{problems:#?}"
    );
    std::assert!(
      problems[3].starts_with("STALE t.tsv GONE:")
        && problems[3].contains("not a readable text file"),
      "{problems:#?}"
    );
    std::assert!(
      problems[4].starts_with("STALE t.tsv UP:")
        && problems[4].contains("not a readable text file"),
      "{problems:#?}"
    );
  }

  #[test]
  fn an_unreadable_list_is_an_error_not_silence() {
    // Test: a gate whose list file does not exist is `Refused`.
    // Justification: a pre-flight that skipped a list it could not read would report "OK" for it.
    let settings = repository("list", "OK\tsrc/a.rs\ta + b\ta - b\t2\t-\n");
    let missing = crate::gate::Gate {
      list: "absent.tsv",
      ..gate()
    };
    std::assert!(matches!(
      super::preflight_problems(&settings, &[missing]),
      std::result::Result::Err(crate::mutate_error::MutateError::Refused { .. })
    ));
  }
}
