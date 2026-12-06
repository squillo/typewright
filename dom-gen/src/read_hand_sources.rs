//! `read_hand_sources`: the crate's hand-marker source files, read from its checkout.
//!
//! Every `.rs` file under `src/rust` (the markers, their members, the event keys and `Block`), and
//! `src/domain/ts_module/dom_interface.rs` (the core's spelling table), each as its crate-relative path and text,
//! sorted by path. dom-gen's own output below `src/rust` (`dom.rs` and the `dom/` tree of generated markers) is not
//! hand source, so it is skipped: read back, a generated marker would pass for a hand one.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-11-21T08:21:34Z @AI(typewright-v1 TW-7 (c)-1, on the owner's rulings "Whole file, by area" and "Markers first"): skips the generated `src/rust/dom.rs` and `src/rust/dom/`.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// dom-gen's own output below `src/rust`, which is not hand source.
const GENERATED: [&str; 2] = ["src/rust/dom", "src/rust/dom.rs"];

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
    if GENERATED.contains(&path.as_str()) {
      continue;
    }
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
    let root =
      crate::checkout_temp_dir::checkout_temp_dir().join("typewright-dom-gen-read-hand-sources");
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

  #[test]
  fn the_generated_dom_module_and_tree_are_not_hand_source() {
    // Test: in a scratch crate with `src/rust/dom.rs`, `src/rust/dom/core/node.rs`, `src/rust/dome.rs` and the table,
    // only the table and `dome.rs` are read.
    // Justification: on the second run the generated `Node` would be read as a hand marker, and its lib name then
    // left out of the markers it was generated as; only the generated paths themselves are skipped, not a hand file
    // whose name merely starts with `dom`.
    let root = crate::checkout_temp_dir::checkout_temp_dir()
      .join("typewright-dom-gen-read-hand-sources-generated");
    let _ = std::fs::remove_dir_all(&root);
    for (path, text) in [
      ("src/rust/dom.rs", "g"),
      ("src/rust/dom/core/node.rs", "n"),
      ("src/rust/dome.rs", "h"),
      ("src/domain/ts_module/dom_interface.rs", "d"),
    ] {
      std::assert!(std::fs::create_dir_all(root.join(path).parent().unwrap_or(&root)).is_ok());
      std::assert!(std::fs::write(root.join(path), text).is_ok());
    }
    std::assert_eq!(
      super::read_hand_sources(&root),
      std::result::Result::Ok(std::vec![
        (
          std::string::String::from("src/domain/ts_module/dom_interface.rs"),
          std::string::String::from("d")
        ),
        (
          std::string::String::from("src/rust/dome.rs"),
          std::string::String::from("h")
        ),
      ])
    );
    std::assert!(std::fs::remove_dir_all(&root).is_ok());
  }
}
