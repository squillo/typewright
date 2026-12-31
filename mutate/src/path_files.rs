//! `path_files`: every file under a path with its bytes: THE ONE TRAVERSAL of a hashed tree.
//!
//! A file is returned as itself; a directory as all the files below it, each named by its path relative to where
//! the walk started, joined with `/`. The walk REFUSES rather than guesses: a symbolic link (it can point outside
//! the tree, and what it points at can change without the link changing), anything that is neither a file nor a
//! directory, and a name that is not valid UTF-8.
//!
//! It skips ONE kind of directory, identified by CONTENT and not by name: a cargo build directory, which cargo
//! marks with a regular file `CACHEDIR.TAG` holding the standard cache-directory signature. A build left inside a
//! tracked fixture (found when the first real measurement read 8 MB of `target/` from `mutate/tests/fixture`) is
//! untracked, differs on every machine and every build, and would make a key that no other machine can match. A
//! directory merely NAMED `target` (a module, say) has no such file and is hashed like any other, so source is
//! never skipped by a guess.
//!
//! Revision History
//! - 2026-10-27T23:40:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-10-28T01:10:00Z @AI(typewright-v1 P14 phase 3): skips a directory that carries cargo's `CACHEDIR.TAG` (found by `parity_keys`: 8 MB of untracked build output in `mutate/tests/fixture/target` entered the hash).
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): asks the file port what each path is (never following a link) and reads and lists through it; its tests run on `MemoryFiles`.

/// What cargo writes in `CACHEDIR.TAG`: the cache-directory signature (https://bford.info/cachedir/).
const CACHEDIR_SIGNATURE: &[u8] = b"Signature: 8a477f597d28d172789f06886806bc55";

/// Whether `directory` is a cargo build directory: it holds a regular file `CACHEDIR.TAG` with the signature.
fn is_build_directory(
  files: &dyn crate::files_port::FilesPort,
  directory: &std::path::Path,
) -> bool {
  let tag = directory.join("CACHEDIR.TAG");
  files
    .kind(&tag)
    .is_ok_and(|kind| std::matches!(kind, crate::file_kind::FileKind::File { .. }))
    && files
      .read(&tag)
      .is_ok_and(|bytes| bytes.starts_with(CACHEDIR_SIGNATURE))
}

/// The files at `path`, each as `(relative path, bytes)`; `relative` is the name `path` itself is given (empty for
/// the start of a walk, so a directory's children are named by their own names).
pub fn path_files(
  files: &dyn crate::files_port::FilesPort,
  path: &std::path::Path,
  relative: &str,
) -> std::result::Result<
  std::vec::Vec<(std::string::String, std::vec::Vec<u8>)>,
  crate::mutate_error::MutateError,
> {
  let shown = path.display().to_string();
  let unreadable = |error: std::io::Error| crate::mutate_error::MutateError::Read {
    path: shown.clone(),
    reason: error.to_string(),
  };
  let kind = files.kind(path).map_err(unreadable)?;
  if kind == crate::file_kind::FileKind::Link {
    return std::result::Result::Err(crate::mutate_error::MutateError::Refused {
      path: shown,
      reason: std::string::String::from("a symbolic link in a hashed tree"),
    });
  }
  if std::matches!(kind, crate::file_kind::FileKind::File { .. }) {
    let bytes = files
      .read(path)
      .map_err(|error| crate::mutate_error::MutateError::Read {
        path: shown.clone(),
        reason: error.to_string(),
      })?;
    return std::result::Result::Ok(std::vec![(relative.to_string(), bytes)]);
  }
  if kind == crate::file_kind::FileKind::Directory {
    if is_build_directory(files, path) {
      return std::result::Result::Ok(std::vec::Vec::new());
    }
    let listing = files
      .names(path)
      .map_err(|error| crate::mutate_error::MutateError::Read {
        path: shown.clone(),
        reason: error.to_string(),
      })?;
    let mut found = std::vec::Vec::new();
    for item in listing {
      let child_path = path.join(&item);
      let name = crate::entry_name::entry_name(item, path)?;
      let child = if relative.is_empty() {
        name
      } else {
        std::format!("{relative}/{name}")
      };
      found.extend(path_files(files, &child_path, &child)?);
    }
    return std::result::Result::Ok(found);
  }
  std::result::Result::Err(crate::mutate_error::MutateError::Refused {
    path: shown,
    reason: std::string::String::from("neither a file nor a directory"),
  })
}

#[cfg(test)]
mod tests {
  fn sorted(
    mut files: std::vec::Vec<(std::string::String, std::vec::Vec<u8>)>,
  ) -> std::vec::Vec<(std::string::String, std::vec::Vec<u8>)> {
    files.sort();
    files
  }

  #[test]
  fn a_file_is_itself_and_a_directory_is_every_file_below_it_named_by_its_relative_path() {
    // Test: a file gives one entry under the name it was given; a directory with a file, a subdirectory holding a
    // file, and an empty subdirectory gives the two files, named `a.txt` and `sub/b.txt`, with their bytes (one
    // not UTF-8), and nothing for the empty directory.
    // Justification: the names and bytes are what a tree hash covers; the walk must find all of them and invent
    // none.
    let files = crate::memory_files::MemoryFiles::new();
    let dir = std::path::Path::new("/walk");
    files.put_dir(dir.join("sub/empty"));
    files.put_file(dir.join("a.txt"), b"alpha");
    files.put_file(dir.join("sub/b.txt"), b"be\xffta");
    std::assert_eq!(
      super::path_files(&files, &dir.join("a.txt"), "named").map(sorted),
      std::result::Result::Ok(std::vec![("named".to_string(), b"alpha".to_vec())])
    );
    std::assert_eq!(
      super::path_files(&files, dir, "").map(sorted),
      std::result::Result::Ok(std::vec![
        ("a.txt".to_string(), b"alpha".to_vec()),
        ("sub/b.txt".to_string(), b"be\xffta".to_vec()),
      ])
    );
    std::assert_eq!(
      super::path_files(&files, &dir.join("sub"), "pre").map(sorted),
      std::result::Result::Ok(std::vec![("pre/b.txt".to_string(), b"be\xffta".to_vec())])
    );
  }

  #[test]
  fn a_symbolic_link_anywhere_in_the_tree_is_refused_and_so_is_a_missing_path() {
    // Test: a link to a file inside the walked directory, a link to the walked path itself, and a path that does
    // not exist: the first two are `Refused` naming the link, the third is `Read`.
    // Justification: a link can point outside the tree and change what it points at without changing itself, so a
    // hash over the tree would not mean what it says.
    let files = crate::memory_files::MemoryFiles::new();
    let dir = std::path::Path::new("/link");
    files.put_file(dir.join("real.txt"), b"x");
    files.put_link(dir.join("alias.txt"), dir.join("real.txt"));
    match super::path_files(&files, dir, "") {
      std::result::Result::Err(crate::mutate_error::MutateError::Refused { path, reason }) => {
        std::assert!(path.ends_with("alias.txt"), "{path}");
        std::assert!(reason.contains("symbolic link"), "{reason}");
      }
      other => std::panic!("expected Refused, got {other:?}"),
    }
    match super::path_files(&files, &dir.join("alias.txt"), "x") {
      std::result::Result::Err(crate::mutate_error::MutateError::Refused { .. }) => {}
      other => std::panic!("expected Refused for the link itself, got {other:?}"),
    }
    match super::path_files(&files, &dir.join("absent"), "x") {
      std::result::Result::Err(crate::mutate_error::MutateError::Read { .. }) => {}
      other => std::panic!("expected Read, got {other:?}"),
    }
  }

  #[test]
  fn a_directory_named_target_is_hashed_like_any_other_but_a_cargo_build_directory_is_not() {
    // Test: `target/x.rs` (no tag) is returned; a directory holding a `CACHEDIR.TAG` with cargo's signature is
    // skipped with everything under it, at any depth; a tag with another signature, an empty tag, and a tag
    // that is a symbolic link to a good one (the link is refused, not followed) do not skip the directory.
    // Justification: source is never skipped by a guess about its name (a stale hit), while build output that
    // differs on every machine must not enter a key (a miss on every machine). The content test is cargo's own
    // marker.
    let signature = b"Signature: 8a477f597d28d172789f06886806bc55\n# created by cargo\n";
    let files = crate::memory_files::MemoryFiles::new();
    let dir = std::path::Path::new("/tree");
    let make = |path: &str, bytes: &[u8]| files.put_file(dir.join(path), bytes);
    make("target/x.rs", b"fn main() {}");
    make("build/CACHEDIR.TAG", signature);
    make("build/debug/deps/lib.rlib", b"binary");
    make("keep/nested/CACHEDIR.TAG", signature);
    make("keep/nested/artifact", b"binary");
    make("keep/source.rs", b"fn s() {}");
    make(
      "other/CACHEDIR.TAG",
      b"Signature: ffffffffffffffffffffffffffffffff",
    );
    make("other/y.rs", b"fn y() {}");
    make("empty/CACHEDIR.TAG", b"");
    make("empty/z.rs", b"fn z() {}");
    make("good-tag-elsewhere", signature);
    make("linked/w.rs", b"fn w() {}");
    files.put_link(
      dir.join("linked/CACHEDIR.TAG"),
      dir.join("good-tag-elsewhere"),
    );
    let names = |sub: &str| {
      let mut names: std::vec::Vec<std::string::String> =
        super::path_files(&files, &dir.join(sub), "")
          .unwrap_or_default()
          .into_iter()
          .map(|(name, _)| name)
          .collect();
      names.sort();
      names
    };
    std::assert_eq!(names("target"), ["x.rs"]);
    std::assert!(names("build").is_empty());
    std::assert_eq!(names("keep"), ["source.rs"]);
    std::assert_eq!(names("other"), ["CACHEDIR.TAG", "y.rs"]);
    std::assert_eq!(names("empty"), ["CACHEDIR.TAG", "z.rs"]);
    match super::path_files(&files, &dir.join("linked"), "") {
      std::result::Result::Err(crate::mutate_error::MutateError::Refused { path, .. }) => {
        std::assert!(path.ends_with("CACHEDIR.TAG"), "{path}");
      }
      other => std::panic!("expected Refused for the linked tag, got {other:?}"),
    }
  }
}
