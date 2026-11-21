//! The vendored TypeScript 6.0.3 files are the pinned bytes.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

extern crate oxc as _;
extern crate serde as _;
extern crate sha2 as _;
extern crate syn as _;
extern crate thiserror as _;
extern crate toml as _;

#[test]
fn every_vendored_file_has_its_pinned_sha256() {
  // Test: lib.dom.d.ts, lib.webworker.d.ts, LICENSE.txt and ThirdPartyNoticeText.txt under
  // `vendor/typescript-6.0.3` each read through `read_vendored`, so each has the SHA-256 `PROVENANCE.md` records.
  // Justification: the model, its counts and the agreement check are about these bytes; a vendored file edited or
  // replaced (a newer TypeScript dropped in) must fail here, by name, before anything is modelled from it.
  let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
    .join(typewright_dom_gen::vendor_directory::VENDOR_DIRECTORY);
  let names: std::vec::Vec<&str> = typewright_dom_gen::vendored_files::VENDORED_FILES
    .iter()
    .map(|pinned| pinned.name)
    .collect();
  std::assert_eq!(
    names,
    [
      "lib.dom.d.ts",
      "lib.webworker.d.ts",
      "LICENSE.txt",
      "ThirdPartyNoticeText.txt"
    ]
  );
  for pinned in &typewright_dom_gen::vendored_files::VENDORED_FILES {
    if let std::result::Result::Err(error) =
      typewright_dom_gen::read_vendored::read_vendored(&directory, pinned)
    {
      std::panic!("{error}");
    }
  }
  let provenance = std::fs::read_to_string(directory.join("PROVENANCE.md")).unwrap_or_default();
  for pinned in &typewright_dom_gen::vendored_files::VENDORED_FILES {
    std::assert!(
      provenance.contains(pinned.sha256),
      "PROVENANCE.md does not record {}'s {}",
      pinned.name,
      pinned.sha256
    );
  }
}
