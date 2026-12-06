//! `include_target`: the file an include macro names, as a path inside the cargo root, or nothing if it leaves it.
//!
//! `include_str!("../tests/logs/x.log")` in `src/classify_judge.rs` names `tests/logs/x.log`: the path is relative
//! to the including file. If that file is among the root's hashed package files the key already covers what the
//! macro pulls in; if the path climbs out of the root, is absolute, or is not a literal, it is an input the key
//! cannot see and the scan reports it. Purely lexical (no disk): `.` is dropped, `..` removes the last directory,
//! and a `..` with nothing left to remove means the path left the root.
//!
//! Revision History
//! - 2026-10-28T01:15:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The root-relative path named by `literal` in the file `including` (root-relative, `/`-separated), or `None`
/// if it is absolute, leaves the root, or names nothing.
pub fn include_target(including: &str, literal: &str) -> std::option::Option<std::string::String> {
  if literal.starts_with('/')
    || literal
      .split('/')
      .all(|component| component.is_empty() || component == ".")
  {
    return std::option::Option::None;
  }
  let mut parts: std::vec::Vec<&str> = including.split('/').collect();
  parts.pop();
  for component in literal.split('/') {
    match component {
      "" | "." => {}
      ".." => {
        parts.pop()?;
      }
      name => parts.push(name),
    }
  }
  (!parts.is_empty()).then(|| parts.join("/"))
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_path_is_resolved_against_the_including_files_directory() {
    // Test: from `src/a.rs`, `x.txt` is `src/x.txt`, `../tests/logs/x.log` is `tests/logs/x.log`, `./sub/../y` is
    // `src/y`; from a file in the root itself, `x` is `x`; from `src/deep/b.rs`, `../../tests/z` is `tests/z`.
    // Justification: the answer is compared with the root's hashed files; a wrong resolution would either flag
    // covered files or pass uncovered ones.
    std::assert_eq!(
      super::include_target("src/a.rs", "x.txt"),
      std::option::Option::Some("src/x.txt".to_string())
    );
    std::assert_eq!(
      super::include_target("src/a.rs", "../tests/logs/x.log"),
      std::option::Option::Some("tests/logs/x.log".to_string())
    );
    std::assert_eq!(
      super::include_target("src/a.rs", "./sub/../y"),
      std::option::Option::Some("src/y".to_string())
    );
    std::assert_eq!(
      super::include_target("build.rs", "x"),
      std::option::Option::Some("x".to_string())
    );
    std::assert_eq!(
      super::include_target("src/deep/b.rs", "../../tests/z"),
      std::option::Option::Some("tests/z".to_string())
    );
  }

  #[test]
  fn a_path_that_leaves_the_root_is_absolute_or_names_nothing_is_none() {
    // Test: from `src/a.rs`, `../../outside` and `../../../x` leave the root; `/etc/passwd` is absolute; `..` and
    // `../..` leave or empty the path; an empty literal and `.` name no file below the root's top.
    // Justification: these are the includes the scan exists to catch.
    for literal in [
      "../../outside",
      "../../../x",
      "/etc/passwd",
      "../..",
      "..",
      "",
      ".",
      "./",
    ] {
      std::assert_eq!(
        super::include_target("src/a.rs", literal),
        std::option::Option::None,
        "{literal:?}"
      );
    }
    std::assert_eq!(
      super::include_target("a.rs", "../x"),
      std::option::Option::None
    );
  }
}
