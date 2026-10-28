//! The instrument's identity leaves out only modules that nothing included refers to.
//!
//! `INSTRUMENT_EXCLUDED` lists the orchestrator modules whose edits keep cached kills valid (Scott's ruling D3).
//! That is sound only while those modules are LEAVES as far as a verdict goes. This test reads the real
//! `mutate/src` and fails if:
//! - an excluded name has no `src/<name>.rs` (a stale entry excludes nothing, and hides that it does);
//! - any other module's source mentions an excluded module by path (`<name>::`), which is how an excluded module
//!   that has acquired a job is found; the answer is then to take it OFF the list, which only ever makes the
//!   identity wider and the cache more cautious;
//! - what remains of `lib.rs` after normalisation still mentions an excluded name.
//!
//! The scan is a substring scan and over-reports on purpose. It reads live sources, so it is not part of the
//! `mutate` gate's judge (SQUILLO_BOOK ch15 §320).
//!
//! Revision History
//! - 2026-10-28T00:40:00Z @AI(PRD-875-EXT P14 phase 3): NEW.

extern crate sha2 as _;
extern crate thiserror as _;

type Failure = std::boxed::Box<dyn std::error::Error>;

#[test]
fn the_excluded_modules_are_leaves_that_exist() -> Result<(), Failure> {
  // Test: every excluded name has a source file; no other `src/` file mentions an excluded module's path; the
  // normalised `lib.rs` does not mention one; and the identity of the live tree is the same twice.
  // Justification: it is the guard D3 named. An excluded module that something included calls could change what a
  // verdict means without changing the identity.
  let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
  let files = typewright_mutate::tree_files::tree_files(&root)?;
  let excluded = typewright_mutate::instrument_excluded::INSTRUMENT_EXCLUDED;
  let mut problems: Vec<String> = Vec::new();
  for name in excluded {
    if !files
      .iter()
      .any(|(path, _)| *path == format!("src/{name}.rs"))
    {
      problems.push(format!(
        "`{name}` is excluded but src/{name}.rs does not exist"
      ));
    }
  }
  let mut checked = 0_usize;
  for (path, bytes) in files.iter().filter(|(path, _)| path.starts_with("src/")) {
    let text = String::from_utf8(bytes.clone())
      .map_err(|_| Failure::from(format!("{path} is not UTF-8")))?;
    let text = if path == "src/lib.rs" {
      typewright_mutate::normalized_lib::normalized_lib(&text, &excluded)
    } else {
      text
    };
    if excluded
      .iter()
      .any(|name| *path == format!("src/{name}.rs"))
    {
      continue;
    }
    checked += 1;
    for name in excluded {
      if text.contains(&format!("{name}::")) {
        problems.push(format!(
          "{path} refers to the excluded module `{name}`: take it off INSTRUMENT_EXCLUDED"
        ));
      }
    }
  }
  std::assert!(problems.is_empty(), "{}", problems.join("\n"));
  std::assert_eq!(
    typewright_mutate::instrument_identity::instrument_identity(&files, &excluded),
    typewright_mutate::instrument_identity::instrument_identity(&files, &excluded)
  );
  println!(
    "mutate instrument: {checked} included source file(s) checked, {} module(s) excluded and unreferenced",
    excluded.len()
  );
  Ok(())
}
