//! `list_file_path`: the file a mutant row names, as a path INSIDE the repository, or nothing.
//!
//! A row's `file` is relative to the repository root. An absolute path, a `..`, a drive prefix or an empty name
//! would let a list (a tracked text file, but still input) make the tool edit anything its user can write:
//! `~/.ssh/config`, say. Only plain names are accepted, so the result is always below `repository`. It is lexical:
//! a symbolic link inside the repository that points out of it is not followed here (the hashed trees refuse
//! links, `path_files`, but a source file reached through a linked directory is a limit this does not cover).
//!
//! Revision History
//! - 2026-10-28T09:00:00Z @AI(typewright-v1 P14 phase 4): NEW. Plan section 8: "paths from the list are checked to stay under the repository root".
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `relative` below `repository`, if every component of it is a plain name.
pub fn list_file_path(
  repository: &std::path::Path,
  relative: &str,
) -> std::option::Option<std::path::PathBuf> {
  let path = std::path::Path::new(relative);
  let plain = path.components().count() > 0
    && path
      .components()
      .all(|component| matches!(component, std::path::Component::Normal(_)));
  plain.then(|| repository.join(path))
}

#[cfg(test)]
mod tests {
  #[test]
  fn plain_relative_names_are_joined_below_the_repository() {
    // Test: `mutate/src/a.rs` and `a.rs` and `dir/./a.rs` (the `.` is dropped by the path parser) resolve below the root.
    // Justification: these are the shapes real lists use.
    let root = std::path::Path::new("/repo");
    std::assert_eq!(
      super::list_file_path(root, "mutate/src/a.rs"),
      std::option::Option::Some(std::path::PathBuf::from("/repo/mutate/src/a.rs"))
    );
    std::assert_eq!(
      super::list_file_path(root, "a.rs"),
      std::option::Option::Some(std::path::PathBuf::from("/repo/a.rs"))
    );
    std::assert_eq!(
      super::list_file_path(root, "dir/./a.rs"),
      std::option::Option::Some(std::path::PathBuf::from("/repo/dir/a.rs"))
    );
  }

  #[test]
  fn anything_that_could_leave_the_repository_or_names_nothing_is_none() {
    // Test: an absolute path, a leading `..`, a `..` in the middle, a bare `..`, `.`, the empty string and a lone
    // `/` are each `None`.
    // Justification: this is the whole defence against a list editing a file outside the repository.
    let root = std::path::Path::new("/repo");
    for relative in ["/etc/hosts", "../x", "a/../../x", "..", ".", "", "/"] {
      std::assert_eq!(
        super::list_file_path(root, relative),
        std::option::Option::None,
        "{relative:?}"
      );
    }
  }
}
