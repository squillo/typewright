//! The freshness test: every generated file in the crate is byte for byte what dom-gen writes.
//!
//! It regenerates in memory from the vendored, pinned inputs and the crate's own hand table, and compares each
//! file. A stale file is fixed by running `cargo run --locked` in `dom-gen/`, never by editing it.
//!
//! Revision History
//! - 2026-11-21T01:08:15Z @AI(PRD-875-EXT TW-7 step (b), on Scott's rulings "Refuse every lib name" and "Two tables"): NEW.

extern crate oxc as _;
extern crate serde as _;
extern crate sha2 as _;
extern crate syn as _;
extern crate thiserror as _;
extern crate toml as _;

#[test]
fn every_generated_file_is_what_the_generator_writes() {
  // Test: the ledger, `lib_class.rs`, `lib_type.rs` and `lib_generic.rs` under the crate root equal what `generated_files` returns.
  // Justification: the tables are the core's spelling of every lib.dom type name; a hand edit, or a table left behind
  // after the vendored file or the hand `DomInterface` changed, would print a name the file does not declare or miss
  // one it does.
  let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
  match typewright_dom_gen::generated_files::generated_files(&root) {
    std::result::Result::Ok(files) => {
      std::assert_eq!(files.len(), 4);
      for (path, text) in files {
        let checked_in = std::fs::read_to_string(root.join(&path)).unwrap_or_default();
        std::assert!(
          checked_in == text,
          "{path} is stale: run `cargo run --locked` in dom-gen/ and check the result in"
        );
      }
    }
    std::result::Result::Err(error) => std::panic!("{error}"),
  }
}
