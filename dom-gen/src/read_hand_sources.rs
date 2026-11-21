//! `read_hand_sources`: the crate's hand-marker source files, read from its checkout.
//!
//! Every `.rs` file under `src/rust` (the markers, their members, the event keys and `Block`), and
//! `src/domain/ts_module/dom_interface.rs` (the core's spelling table), each as its crate-relative path and text,
//! sorted by path.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

fn walk(
  root: &std::path::Path,
  relative: &str,
  found: &mut std::vec::Vec<(std::string::String, std::string::String)>,
) -> std::result::Result<(), crate::dom_gen_error::DomGenError> {
  let refused = |reason: std::string::String| crate::dom_gen_error::DomGenError::HandSource {
    file: std::string::String::from(relative),
    reason,
  };
  let entries = std::fs::read_dir(root.join(relative))
    .map_err(|error| refused(std::format!("unreadable: {error}")))?;
  for entry in entries {
    let entry = entry.map_err(|error| refused(std::format!("unreadable: {error}")))?;
    let name = entry.file_name().to_string_lossy().into_owned();
    let path = std::format!("{relative}/{name}");
    if entry.path().is_dir() {
      walk(root, &path, found)?;
    } else if name.ends_with(".rs") {
      found.push((path, std::string::String::new()));
    }
  }
  std::result::Result::Ok(())
}

/// The hand sources of the crate checked out at `crate_root`.
pub fn read_hand_sources(
  crate_root: &std::path::Path,
) -> std::result::Result<
  std::vec::Vec<(std::string::String, std::string::String)>,
  crate::dom_gen_error::DomGenError,
> {
  let mut found = std::vec![(
    std::string::String::from("src/domain/ts_module/dom_interface.rs"),
    std::string::String::new()
  )];
  walk(crate_root, "src/rust", &mut found)?;
  found.sort();
  for (path, text) in &mut found {
    *text = std::fs::read_to_string(crate_root.join(path.as_str())).map_err(|error| {
      crate::dom_gen_error::DomGenError::HandSource {
        file: path.clone(),
        reason: std::format!("unreadable: {error}"),
      }
    })?;
  }
  std::result::Result::Ok(found)
}

#[cfg(test)]
mod tests {
  #[test]
  fn every_rust_file_under_src_rust_and_the_table_are_read_sorted() {
    // Test: in a scratch crate with `src/rust/b.rs`, `src/rust/a/c.rs`, `src/rust/notes.txt` and the table, the
    // three `.rs` files are read with their text, sorted by path; without the table it is `HandSource` naming it,
    // and without `src/rust` it is `HandSource` naming that.
    // Justification: a hand file the walk missed is a marker nothing checks; a nested directory (`serde_trace`) is
    // part of `src/rust`.
    let root = std::env::temp_dir().join("typewright-dom-gen-read-hand-sources");
    let _ = std::fs::remove_dir_all(&root);
    for (path, text) in [
      ("src/rust/b.rs", "b"),
      ("src/rust/a/c.rs", "c"),
      ("src/rust/notes.txt", "n"),
      ("src/domain/ts_module/dom_interface.rs", "d"),
    ] {
      std::assert!(std::fs::create_dir_all(root.join(path).parent().unwrap_or(&root)).is_ok());
      std::assert!(std::fs::write(root.join(path), text).is_ok());
    }
    let owned = |pairs: &[(&str, &str)]| {
      pairs
        .iter()
        .map(|(path, text)| {
          (
            std::string::String::from(*path),
            std::string::String::from(*text),
          )
        })
        .collect::<std::vec::Vec<_>>()
    };
    std::assert_eq!(
      super::read_hand_sources(&root),
      std::result::Result::Ok(owned(&[
        ("src/domain/ts_module/dom_interface.rs", "d"),
        ("src/rust/a/c.rs", "c"),
        ("src/rust/b.rs", "b")
      ]))
    );
    std::assert!(std::fs::remove_file(root.join("src/domain/ts_module/dom_interface.rs")).is_ok());
    std::assert!(
      std::matches!(super::read_hand_sources(&root), std::result::Result::Err(crate::dom_gen_error::DomGenError::HandSource { file, .. }) if file == "src/domain/ts_module/dom_interface.rs")
    );
    std::assert!(std::fs::remove_dir_all(root.join("src/rust")).is_ok());
    std::assert!(
      std::matches!(super::read_hand_sources(&root), std::result::Result::Err(crate::dom_gen_error::DomGenError::HandSource { file, .. }) if file == "src/rust")
    );
  }
}
