//! `hand_marker_path`: the Rust path of a hand marker, from the file its `Ty` impl is in.
//!
//! Revision History
//! - 2026-11-21T08:21:34Z @AI(typewright-v1 TW-7 (c)-1, on the owner's rulings "Whole file, by area" and "Markers first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): the test's marker is spelled `Other`, as `Absent` is gone.

/// The path of `marker`: `src/rust/element.rs` and `Element` is `crate::rust::element::Element`, and a `mod.rs`
/// names its directory's module.
pub fn hand_marker_path(marker: &crate::hand_marker::HandMarker) -> std::string::String {
  let module = marker
    .file
    .strip_prefix("src/")
    .unwrap_or(&marker.file)
    .trim_end_matches(".rs")
    .trim_end_matches("/mod")
    .replace('/', "::");
  std::format!("crate::{module}::{}", marker.name)
}

#[cfg(test)]
mod tests {
  fn marker(file: &str) -> crate::hand_marker::HandMarker {
    crate::hand_marker::HandMarker {
      name: std::string::String::from("Element"),
      lib: std::string::String::from("Element"),
      spelling: crate::hand_spelling::HandSpelling::Other,
      extends: std::vec::Vec::new(),
      file: std::string::String::from(file),
    }
  }

  #[test]
  fn a_file_is_its_module_path_under_crate() {
    // Test: `src/rust/element.rs` is `crate::rust::element::Element`, and `src/rust/dom/mod.rs` is
    // `crate::rust::dom::Element`.
    // Justification: a generated marker names its hand ancestors by this path, so a wrong one does not compile.
    std::assert_eq!(
      super::hand_marker_path(&marker("src/rust/element.rs")),
      "crate::rust::element::Element"
    );
    std::assert_eq!(
      super::hand_marker_path(&marker("src/rust/dom/mod.rs")),
      "crate::rust::dom::Element"
    );
  }
}
