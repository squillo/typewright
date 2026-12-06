//! `oracle_corpus`: the private corpus snapshot the oracle gate is judged against, regenerated from the UNMUTATED generator.
//!
//! The oracle's tests read two directories the root crate's tests write (`TYPEWRIGHT_CORPUS`,
//! `TYPEWRIGHT_HTML_CORPUS`). Four other gates run those same root-crate tests with a MUTANT compiled in, so while
//! they run the live directories hold mutated output; the oracle lane (which runs beside them) therefore reads a
//! COPY, taken here from a run of the unmutated generator and held under the output directory. The old LIVE
//! directories are removed first, and `snapshot_tree` replaces each snapshot whole, so no stale pair survives (a mutated
//! printer once left a pair of the wrong kind, which failed an oracle baseline). If the unmutated generator's tests fail there is no trustworthy corpus,
//! and the run is refused; so it is if the generator wrote nothing.
//!
//! Returns the variables to give the oracle judge, each pointing at its snapshot.
//!
//! Revision History
//! - 2026-11-28T01:06:53Z @AI(typewright-v1 gate speed SPD-2, on the owner's ruling "dom-gen to lane A"): `snapshot_tree` takes the names to copy; each corpus passes the empty name, its whole directory, so the snapshot is the same.
//! - 2026-10-28T18:20:00Z @AI(typewright-v1 P14 phase 4): the removal of the old SNAPSHOT directories before the run is gone: `snapshot_tree` already replaces its destination whole, so the line was dead (its mutant `OCP03` survived for exactly that reason); when the generator fails the old snapshot is not read by anything, because the run is refused.
//! - 2026-10-28T13:30:00Z @AI(typewright-v1 P14 phase 4): NEW. The shipped `mutate-all.sh` gave a red generator exit 4; this refuses (exit 2), the one exit-code difference, because the corpus step is not a gate's baseline.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// For each corpus: the environment variable, where the generator writes it (relative to the repository), and the snapshot's name under the output directory.
pub const CORPORA: [(&str, &str, &str); 2] = [
  (
    "TYPEWRIGHT_CORPUS",
    "target/tmp/typewright-corpus",
    "oracle-corpus",
  ),
  (
    "TYPEWRIGHT_HTML_CORPUS",
    "target/tmp/typewright-html-corpus",
    "oracle-html-corpus",
  ),
];

/// Regenerates the corpora and snapshots them; the variables for the oracle judge.
pub fn oracle_corpus(
  settings: &crate::run_settings::RunSettings,
) -> std::result::Result<
  std::vec::Vec<(std::string::String, std::string::String)>,
  crate::mutate_error::MutateError,
> {
  let refused = |reason: std::string::String| crate::mutate_error::MutateError::Refused {
    path: std::string::String::from("the oracle corpus"),
    reason,
  };
  for (_, source, _) in CORPORA {
    let _ = std::fs::remove_dir_all(settings.repository.join(source));
  }
  let flags: std::vec::Vec<std::string::String> =
    ["--locked", "--no-fail-fast", "--", "--test-threads", "1"]
      .iter()
      .map(|flag| flag.to_string())
      .collect();
  if let std::option::Option::Some(tail) =
    crate::baseline::baseline(&settings.repository, &flags, &[], settings.timeout)?
  {
    return std::result::Result::Err(refused(std::format!(
      "the UNMUTATED generator's tests fail, so there is no trustworthy corpus: {}",
      tail.join(" | ")
    )));
  }
  CORPORA
    .iter()
    .map(|(variable, source, snapshot)| {
      let target = settings.output.join(snapshot);
      if !settings.repository.join(source).is_dir() {
        return std::result::Result::Err(refused(std::format!("the generator wrote no {source}")));
      }
      match crate::snapshot_tree::snapshot_tree(&settings.repository.join(source), &target, &[""]) {
        std::result::Result::Ok(0) => std::result::Result::Err(refused(std::format!(
          "the generator wrote no files in {source}"
        ))),
        std::result::Result::Ok(_) => {
          std::result::Result::Ok((variable.to_string(), target.display().to_string()))
        }
        std::result::Result::Err(error) => std::result::Result::Err(error),
      }
    })
    .collect()
}

#[cfg(test)]
mod tests {
  /// A scratch repository that is a tiny crate whose one test writes the two corpus directories the way the real
  /// generator does (under the build's `tmp` directory), unless told not to or told to fail.
  fn generator(name: &str, test_body: &str) -> crate::run_settings::RunSettings {
    let dir = crate::checkout_temp_dir::checkout_temp_dir()
      .join(std::format!("typewright-mutate-oracle-corpus-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::assert!(std::fs::create_dir_all(dir.join("tests")).is_ok());
    std::assert!(
      std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"gen\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n"
      )
      .is_ok()
    );
    std::assert!(std::fs::write(dir.join("Cargo.lock"), "# This file is automatically @generated by Cargo.\n# It is not intended for manual editing.\nversion = 4\n\n[[package]]\nname = \"gen\"\nversion = \"0.1.0\"\n").is_ok());
    std::assert!(
      std::fs::write(
        dir.join("tests/gen.rs"),
        std::format!("#[test]\nfn writes() {{\n{test_body}\n}}\n")
      )
      .is_ok()
    );
    let settings = crate::settings_for::settings_for(
      &crate::options::Options::default(),
      &dir,
      crate::key::Key::of(b"i"),
      std::vec::Vec::new(),
      0,
    );
    crate::run_settings::RunSettings {
      timeout: std::time::Duration::from_secs(120),
      ..settings
    }
  }

  const WRITES: &str = "let tmp = std::path::Path::new(env!(\"CARGO_TARGET_TMPDIR\"));\n  std::fs::create_dir_all(tmp.join(\"typewright-corpus\")).unwrap();\n  std::fs::write(tmp.join(\"typewright-corpus/a.ts\"), \"let a = 1;\").unwrap();\n  std::fs::create_dir_all(tmp.join(\"typewright-html-corpus\")).unwrap();\n  std::fs::write(tmp.join(\"typewright-html-corpus/b.html\"), \"<p>b</p>\").unwrap();";

  #[test]
  fn the_snapshots_hold_what_the_generator_wrote_and_the_variables_point_at_them() {
    // Test: a generator that writes one file in each corpus directory gives two variables, `TYPEWRIGHT_CORPUS` and
    // `TYPEWRIGHT_HTML_CORPUS`, pointing at `oracle-corpus` and `oracle-html-corpus` under the output directory,
    // each holding the written file; a stale file left in a snapshot from an earlier run is gone.
    // Justification: this is the oracle lane's private input; a stale pair or a wrong variable fails the baseline.
    let settings = generator("ok", WRITES);
    let stale = settings.output.join("oracle-corpus/stale.ts");
    std::assert!(std::fs::create_dir_all(stale.parent().unwrap_or(&settings.output)).is_ok());
    std::assert!(std::fs::write(&stale, "old").is_ok());
    let environment =
      super::oracle_corpus(&settings).unwrap_or_else(|error| std::panic!("{error}"));
    let names: std::vec::Vec<&str> = environment.iter().map(|(name, _)| name.as_str()).collect();
    std::assert_eq!(names, ["TYPEWRIGHT_CORPUS", "TYPEWRIGHT_HTML_CORPUS"]);
    std::assert_eq!(
      std::fs::read_to_string(settings.output.join("oracle-corpus/a.ts")).unwrap_or_default(),
      "let a = 1;"
    );
    std::assert_eq!(
      std::fs::read_to_string(settings.output.join("oracle-html-corpus/b.html"))
        .unwrap_or_default(),
      "<p>b</p>"
    );
    std::assert!(!stale.exists());
    std::assert_eq!(
      environment[0].1,
      settings.output.join("oracle-corpus").display().to_string()
    );
  }

  #[test]
  fn a_generator_whose_tests_fail_or_that_writes_nothing_is_refused() {
    // Test: a generator whose test panics is `Refused` ("tests fail ... no trustworthy corpus"); one whose test
    // passes but writes no corpus is `Refused` ("wrote no files").
    // Justification: an oracle gate judged against a corpus from a broken generator, or against nothing, proves nothing.
    match super::oracle_corpus(&generator("red", "panic!(\"the generator is broken\");")) {
      std::result::Result::Err(crate::mutate_error::MutateError::Refused { reason, .. }) => {
        std::assert!(reason.contains("no trustworthy corpus"), "{reason}");
      }
      other => std::panic!("expected Refused, got {other:?}"),
    }
    for (name, body) in [
      ("absent", "let _ = 1;"),
      (
        "hollow",
        "let tmp = std::path::Path::new(env!(\"CARGO_TARGET_TMPDIR\"));\n  std::fs::create_dir_all(tmp.join(\"typewright-corpus\")).unwrap();\n  std::fs::create_dir_all(tmp.join(\"typewright-html-corpus\")).unwrap();",
      ),
    ] {
      match super::oracle_corpus(&generator(name, body)) {
        std::result::Result::Err(crate::mutate_error::MutateError::Refused { reason, .. }) => {
          std::assert!(
            reason.contains("the generator wrote no"),
            "{name}: {reason}"
          );
        }
        other => std::panic!("{name}: expected Refused, got {other:?}"),
      }
    }
  }
}
