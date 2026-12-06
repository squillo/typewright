//! The vendored TypeScript 6.0.3 files are the pinned bytes.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-11-29T17:32:37Z @AI(typewright-v1 FU, on the owner's ruling "Intersect with TS 6.0.3"): Pin the scanner excerpt used by UnicodeIdent.
//! - 2026-11-29T18:14:33Z @AI(typewright-v1 FU take-in, on the owner's ruling "Intersect with TS 6.0.3 (Recommended)"): the scanner excerpt lives in the root crate beside the tables it generates; its digest is still pinned here and recorded in PROVENANCE.md.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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

#[test]
fn the_identifier_ranges_have_the_release_bytes() {
  // Test: the scanner excerpt has the SHA-256 recorded in PROVENANCE.md.
  // Justification: a table regenerated from a different compiler would describe a different contract.
  let root = typewright_dom_gen::crate_root::crate_root();
  let directory = root.join("src").join("domain").join("js_literal");
  let excerpt = typewright_dom_gen::vendored_file::VendoredFile {
    name: "typescript_identifier_ranges.txt",
    sha256: "7990e5e600f98d0467bf304ef681ee89745ce8dd2c264a60a22392cda680e072",
  };
  typewright_dom_gen::read_vendored::read_vendored(&directory, &excerpt).unwrap();
  std::assert!(
    std::fs::read_to_string(
      root
        .join("dom-gen")
        .join(typewright_dom_gen::vendor_directory::VENDOR_DIRECTORY)
        .join("PROVENANCE.md")
    )
    .unwrap()
    .contains(excerpt.sha256)
  );
}
