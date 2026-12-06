//! `instrument_identity`: a hash of everything in the orchestrator that can change a verdict.
//!
//! A cached kill says "the tests failed on this mutant". It is only as good as the code that decided so, and
//! phases 1 and 2 each found a defect in that code (a crash counted as a kill, a false INVALID). So a fix to the
//! classifier must discard the kills made under the old one. The identity is a hash of the orchestrator's manifest
//! and lock (a dependency's behaviour is part of the instrument) and every file under `src/`, EXCEPT the modules in
//! `INSTRUMENT_EXCLUDED`, with `lib.rs` taken through `normalized_lib`. Tests, documentation outside `src/` and the
//! mutant lists are not part of it. A new module is part of it from the moment it exists.
//!
//! Revision History
//! - 2026-10-27T23:55:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The identity of the orchestrator whose package files are `files` (see `tree_files`), leaving out `excluded`.
pub fn instrument_identity(
  files: &[(std::string::String, std::vec::Vec<u8>)],
  excluded: &[&str],
) -> crate::key::Key {
  let kept: std::vec::Vec<(std::string::String, std::vec::Vec<u8>)> = files
    .iter()
    .filter(|(path, _)| path == "Cargo.toml" || path == "Cargo.lock" || path.starts_with("src/"))
    .filter(|(path, _)| {
      !excluded
        .iter()
        .any(|name| *path == std::format!("src/{name}.rs"))
    })
    .map(|(path, bytes)| {
      if path == "src/lib.rs"
        && let std::result::Result::Ok(text) = std::str::from_utf8(bytes)
      {
        (
          path.clone(),
          crate::normalized_lib::normalized_lib(text, excluded).into_bytes(),
        )
      } else {
        (path.clone(), bytes.clone())
      }
    })
    .collect();
  crate::tree_hash::tree_hash(&kept)
}

#[cfg(test)]
mod tests {
  fn file(path: &str, content: &str) -> (std::string::String, std::vec::Vec<u8>) {
    (path.to_string(), content.as_bytes().to_vec())
  }

  fn tree(lib: &str) -> std::vec::Vec<(std::string::String, std::vec::Vec<u8>)> {
    std::vec![
      file("Cargo.toml", "[package]"),
      file("Cargo.lock", "lock"),
      file("src/lib.rs", lib),
      file("src/classify.rs", "fn classify() {}"),
      file("src/hit_rate.rs", "fn render() {}"),
      file("tests/t.rs", "fn t() {}"),
    ]
  }

  #[test]
  fn editing_what_decides_a_verdict_changes_the_identity() {
    // Test: a change to an included module, to `Cargo.toml`, to `Cargo.lock`, to a non-documentation line of
    // `lib.rs`, and a NEW module under `src/`, each change the identity.
    // Justification: a fix to the classifier must discard the kills the old classifier made.
    let lib = "//! docs\npub mod classify;\n";
    let base = super::instrument_identity(&tree(lib), &["hit_rate"]);
    let edits: [std::vec::Vec<(std::string::String, std::vec::Vec<u8>)>; 5] = [
      {
        let mut t = tree(lib);
        t[3] = file("src/classify.rs", "fn classify() { 1; }");
        t
      },
      {
        let mut t = tree(lib);
        t[0] = file("Cargo.toml", "[package] x");
        t
      },
      {
        let mut t = tree(lib);
        t[1] = file("Cargo.lock", "lock2");
        t
      },
      tree("//! docs\n#![forbid(unsafe_code)]\npub mod classify;\n"),
      {
        let mut t = tree(lib);
        t.push(file("src/newer.rs", "fn n() {}"));
        t
      },
    ];
    for (index, edited) in edits.iter().enumerate() {
      std::assert_ne!(
        super::instrument_identity(edited, &["hit_rate"]),
        base,
        "edit {index}"
      );
    }
  }

  #[test]
  fn editing_what_cannot_decide_one_leaves_it_as_it_was() {
    // Test: a change to the excluded module, removing it altogether, a change to `lib.rs` documentation, adding
    // the excluded module's declaration to `lib.rs`, a change under `tests/`, and a file outside the layout each
    // leave the identity unchanged.
    // Justification: this is what keeps a new CLI flag or a revision-history line from discarding a 12-hour
    // bootstrap's kills.
    let lib = "//! docs\npub mod classify;\n";
    let base = super::instrument_identity(&tree(lib), &["hit_rate"]);
    let same: [std::vec::Vec<(std::string::String, std::vec::Vec<u8>)>; 6] = [
      {
        let mut t = tree(lib);
        t[4] = file("src/hit_rate.rs", "fn other() {}");
        t
      },
      {
        let mut t = tree(lib);
        t.remove(4);
        t
      },
      tree("//! different docs\n//! - revision\npub mod classify;\n"),
      tree("//! docs\npub mod classify;\npub mod hit_rate;\n"),
      {
        let mut t = tree(lib);
        t[5] = file("tests/t.rs", "fn changed() {}");
        t
      },
      {
        let mut t = tree(lib);
        t.push(file("README.md", "words"));
        t
      },
    ];
    for (index, edited) in same.iter().enumerate() {
      std::assert_eq!(
        super::instrument_identity(edited, &["hit_rate"]),
        base,
        "edit {index}"
      );
    }
  }

  #[test]
  fn a_lib_rs_that_is_not_utf8_is_hashed_as_it_is() {
    // Test: bytes that are not UTF-8 in `lib.rs` are used raw: changing one of them changes the identity.
    // Justification: normalisation needs text; when there is none the safe answer is to hash what is there.
    let with = |bytes: &[u8]| {
      let mut t = tree("");
      t[2] = ("src/lib.rs".to_string(), bytes.to_vec());
      super::instrument_identity(&t, &["hit_rate"])
    };
    std::assert_ne!(with(b"\xff\xfe a"), with(b"\xff\xfe b"));
  }
}
