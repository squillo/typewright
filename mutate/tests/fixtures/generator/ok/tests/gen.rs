//! A corpus generator for the orchestrator's `oracle_corpus` tests: it writes one file in each corpus.
//!
//! A tracked crate the tests run cargo in where it lives (the owner's ruling "Tracked fixture in place"); its one
//! test stands for the typewright crate's tests, which write the corpora under the build's `tmp` directory.
//!
//! Revision History
//! - 2026-12-31T04:39:17Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's ruling "Tracked fixture in place (Recommended)"): NEW, the
//!   generator the test used to write into a scratch crate.

#[test]
fn writes() {
  let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
  std::assert!(std::fs::create_dir_all(tmp.join("typewright-corpus")).is_ok());
  std::assert!(std::fs::write(tmp.join("typewright-corpus/a.ts"), "let a = 1;").is_ok());
  std::assert!(std::fs::create_dir_all(tmp.join("typewright-html-corpus")).is_ok());
  std::assert!(std::fs::write(tmp.join("typewright-html-corpus/b.html"), "<p>b</p>").is_ok());
}
