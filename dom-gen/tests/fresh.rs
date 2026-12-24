//! The freshness test: every generated file in the crate is byte for byte what dom-gen writes.
//!
//! It regenerates in memory from the vendored, pinned inputs, the area table and the crate's own hand source, and
//! compares each file. A file below `src/rust/dom/` that dom-gen does not write is refused, and the crate's `dom-*`
//! features must be the ones the areas need. A stale file is fixed by running `cargo run --locked` in `dom-gen/`,
//! never by editing it.
//!
//! Revision History
//! - 2026-11-21T01:08:15Z @AI(typewright-v1 TW-7 step (b), on the owner's rulings "Refuse every lib name" and "Two tables"): NEW.
//! - 2026-11-21T08:21:34Z @AI(typewright-v1 TW-7 (c)-1, on the owner's rulings "Whole file, by area" and "Markers first"): the area files, a file left behind below `src/rust/dom/`, and the `dom-*` features.
//! - 2026-11-28T01:06:53Z @AI(typewright-v1 gate speed SPD-2, on the owner's ruling "dom-gen to lane A"): the checkout is `crate_root::crate_root()`, the runner's private snapshot when `TYPEWRIGHT_ROOT` is set; no expected value changed.
//! - 2026-11-29T18:14:21Z @AI(typewright-v1 typed fixes, on the owner's ruling "Settled payloads only (Recommended)"): Require the generated promise payload table.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): pin collection output and history.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): the generator must also emit `src/rust/dom_reach.rs`, which is outside the directory scanned for orphan files, as `dom_settled.rs` is; a new assertion, after that one's.

extern crate oxc as _;
extern crate serde as _;
extern crate sha2 as _;
extern crate syn as _;
extern crate thiserror as _;

#[test]
fn every_generated_file_is_what_the_generator_writes() {
  // Test: the ledger, the three lib tables, `src/rust/dom.rs` and every area and marker file under the crate root
  // equal what `generated_files` returns; no other file is below `src/rust/dom/`; and the `dom-*` features of the
  // crate's `Cargo.toml` are exactly `Generated::features`.
  // Justification: the tables and markers are the core's spelling of every lib.dom type name; a hand edit, a file
  // left behind after the vendored file, the area table or the hand source changed, or a feature that does not turn
  // on an ancestor's area would print a name the file does not declare or fail to build with one area on.
  let root = typewright_dom_gen::crate_root::crate_root();
  let generated = match typewright_dom_gen::generated_files::generated_files(&root) {
    std::result::Result::Ok(generated) => generated,
    std::result::Result::Err(error) => std::panic!("{error}"),
  };
  std::assert!(generated.files.len() > 5);
  // The payload module is included by rust/mod.rs, outside the directory scanned for orphan files below.
  std::assert!(
    generated
      .files
      .iter()
      .any(|(path, _)| path == "src/rust/dom_settled.rs"),
    "the generator must emit the DOM promise payload table"
  );
  // So is the reach table, which no other file names.
  std::assert!(
    generated
      .files
      .iter()
      .any(|(path, _)| path == "src/rust/dom_reach.rs"),
    "the generator must emit the generated markers' reach table"
  );
  let generated_text = |path: &str| {
    generated
      .files
      .iter()
      .find(|(file, _)| file == path)
      .expect("collection output")
      .1
      .as_str()
  };
  for (module, marker) in [
    ("node_list_of", "NodeListOf"),
    ("html_collection_of", "HtmlCollectionOf"),
  ] {
    let text = generated_text(&std::format!("src/rust/dom/core/{module}.rs"));
    for expected in [
      "type Value = Self;",
      "crate::rust::non_callable::NonCallable",
      "pub fn item",
      "pub fn index",
    ] {
      assert!(text.contains(expected), "{marker}: {expected}");
    }
    assert!(
      generated_text("src/rust/dom/prelude.rs")
        .contains(&std::format!("{module}::{marker}Members"))
    );
    assert!(!generated_text("src/rust/dom_settled.rs").contains(&std::format!("::{module}::")));
  }
  let options = generated_text("src/rust/dom/html/html_data_list_element.rs");
  assert!(options.contains("TW-7 collections") && !options.contains("its member trait, generated"));
  for (path, text) in &generated.files {
    let checked_in = std::fs::read_to_string(root.join(path)).unwrap_or_default();
    std::assert!(
      checked_in == *text,
      "{path} is stale: run `cargo run --locked` in dom-gen/ and check the result in"
    );
  }
  for path in typewright_dom_gen::files_under::files_under(&root, "src/rust/dom") {
    std::assert!(
      generated.files.iter().any(|(written, _)| *written == path),
      "{path} is no longer generated: delete it"
    );
  }
  let manifest: toml::Table = match std::fs::read_to_string(root.join("Cargo.toml"))
    .map_err(|error| error.to_string())
    .and_then(|text| toml::from_str(&text).map_err(|error| error.to_string()))
  {
    std::result::Result::Ok(manifest) => manifest,
    std::result::Result::Err(error) => std::panic!("Cargo.toml: {error}"),
  };
  let declared: std::collections::BTreeMap<
    std::string::String,
    std::collections::BTreeSet<std::string::String>,
  > = manifest
    .get("features")
    .and_then(toml::Value::as_table)
    .into_iter()
    .flatten()
    .filter(|(feature, _)| feature.starts_with("dom-"))
    .map(|(feature, needs)| {
      let needs = needs
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(toml::Value::as_str)
        .map(std::string::String::from)
        .collect();
      (feature.clone(), needs)
    })
    .collect();
  std::assert!(
    declared == generated.features,
    "the dom-* features of Cargo.toml are not the areas' (run `cargo run --locked` in dom-gen/ for the list): {declared:?} against {:?}",
    generated.features
  );
}
