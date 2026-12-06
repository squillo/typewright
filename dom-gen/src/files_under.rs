//! `files_under`: every file below a directory of the crate, as crate-relative paths, so a generated file left
//! behind can be found.
//!
//! Revision History
//! - 2026-11-21T08:21:34Z @AI(typewright-v1 TW-7 (c)-1, on the owner's rulings "Whole file, by area" and "Markers first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Every file below `crate_root`/`directory`, recursively, as `directory/...` paths with `/` separators, sorted; a
/// missing directory has none.
pub fn files_under(
  crate_root: &std::path::Path,
  directory: &str,
) -> std::vec::Vec<std::string::String> {
  let mut found = std::vec::Vec::new();
  let mut pending = std::vec![std::string::String::from(directory)];
  while let std::option::Option::Some(next) = pending.pop() {
    for entry in std::fs::read_dir(crate_root.join(&next))
      .into_iter()
      .flatten()
      .flatten()
    {
      let path = std::format!("{next}/{}", entry.file_name().to_string_lossy());
      if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
        pending.push(path);
      } else {
        found.push(path);
      }
    }
  }
  found.sort();
  found
}

#[cfg(test)]
mod tests {
  #[test]
  fn files_are_found_through_subdirectories_and_a_missing_directory_has_none() {
    // Test: below this crate's `vendor/`, the vendored lib.dom.d.ts is found one directory down, every path found is
    // a file, and the paths are sorted; below a directory that does not exist nothing is.
    // Justification: the freshness test refuses a generated file left behind only if it can see every file below
    // `src/rust/dom/`, however deep.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let found = super::files_under(root, "vendor");
    std::assert!(found.contains(&std::string::String::from(
      "vendor/typescript-6.0.3/lib.dom.d.ts"
    )));
    std::assert!(found.iter().all(|path| root.join(path).is_file()));
    std::assert!(found.windows(2).all(|pair| pair[0] < pair[1]));
    std::assert!(super::files_under(root, "vendor/missing").is_empty());
  }
}
