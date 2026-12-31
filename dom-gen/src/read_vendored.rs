//! `read_vendored`: a vendored file's text, refused unless its bytes are the pinned bytes.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T04:14:43Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)" and "Read fixtures + gate (Recommended)"): the test reads the tracked fixtures under `tests/fixtures/vendored` (`good`, `tampered`, `latin`) in place of scratch files; every assertion is unchanged.

/// The text of `file` inside `directory`, after its SHA-256 is checked against `file.sha256`.
pub fn read_vendored(
  directory: &std::path::Path,
  file: &crate::vendored_file::VendoredFile,
) -> std::result::Result<std::string::String, crate::dom_gen_error::DomGenError> {
  let refused = |reason: std::string::String| crate::dom_gen_error::DomGenError::Vendored {
    file: std::string::String::from(file.name),
    reason,
  };
  let bytes = std::fs::read(directory.join(file.name))
    .map_err(|error| refused(std::format!("unreadable: {error}")))?;
  let found = crate::sha256_hex::sha256_hex(&bytes);
  if found != file.sha256 {
    return std::result::Result::Err(refused(std::format!(
      "SHA-256 is {found}, the pin is {}",
      file.sha256
    )));
  }
  std::string::String::from_utf8(bytes).map_err(|_| refused(std::string::String::from("not UTF-8")))
}

#[cfg(test)]
mod tests {
  /// The tracked fixture directory `name` under `tests/fixtures/vendored`, which holds one `f.txt`.
  fn fixture(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
      .join("tests/fixtures/vendored")
      .join(name)
  }

  const ABC: crate::vendored_file::VendoredFile = crate::vendored_file::VendoredFile {
    name: "f.txt",
    sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
  };

  #[test]
  fn the_pinned_bytes_are_read_and_any_other_bytes_are_refused() {
    // Test: a file holding `abc` is read against the pin of `abc`; `abd` under the same pin is `Vendored`, naming the
    // digest it found; a missing file and bytes that are not UTF-8 are `Vendored` too. Each file is a tracked fixture.
    // Justification: a model built from an input that is not the pinned release would make every count and every
    // agreement verdict about a different file than the one PROVENANCE.md names.
    std::assert_eq!(
      super::read_vendored(&fixture("good"), &ABC),
      std::result::Result::Ok(std::string::String::from("abc"))
    );
    match super::read_vendored(&fixture("tampered"), &ABC) {
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Vendored { file, reason }) => {
        std::assert_eq!(file, "f.txt");
        std::assert!(reason.contains("the pin is ba7816bf"), "{reason}");
      }
      other => std::panic!("expected Vendored, got {other:?}"),
    }
    let missing = crate::vendored_file::VendoredFile {
      name: "absent.txt",
      sha256: ABC.sha256,
    };
    std::assert!(std::matches!(
      super::read_vendored(&fixture("good"), &missing),
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Vendored { .. })
    ));
    let pinned = crate::vendored_file::VendoredFile {
      name: "f.txt",
      sha256: "b3d510ef04275ca8e698e5b3cbb0ece3949ef9252f0cdc839e9ee347409a2209",
    };
    match super::read_vendored(&fixture("latin"), &pinned) {
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Vendored { reason, .. }) => {
        std::assert_eq!(reason, "not UTF-8");
      }
      other => std::panic!("expected Vendored, got {other:?}"),
    }
  }
}
