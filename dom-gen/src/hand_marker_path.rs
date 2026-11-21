//! `hand_marker_path`: the Rust path of a hand marker, from the file its `Ty` impl is in.
//!
//! Revision History
//! - 2026-11-21T08:21:34Z @AI(PRD-875-EXT TW-7 (c)-1, on Scott's rulings "Whole file, by area" and "Markers first"): NEW.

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
      spelling: crate::hand_spelling::HandSpelling::Absent,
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
