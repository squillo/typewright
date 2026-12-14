//! `tree_files`: the files of a cargo root that a judge's result can depend on, with their bytes.
//!
//! A cargo root's package layout is a short, closed list: the manifest and lock, the toolchain pin, a build
//! script, and the directories cargo builds from (`src`, `tests`, `benches`, `examples`) and configures from
//! (`.cargo`). Anything else under the root is NOT part of the root: a sibling cargo root (the repository's `.`
//! contains `harness/`, `oracle/` and `mutate/`, each its own root with its own gate), `target/`, `.git/`,
//! `.gate/`, `scripts/`, documentation. Hashing only the layout is what lets a change to `mutate/` leave the
//! nineteen gates that do not build it with their cached kills (the design book ch15 §329: scoped to what was
//! compiled, nothing narrower, and nothing wider either).
//!
//! It refuses a root with no `Cargo.toml`, so a mistyped root cannot hash to "nothing" and then match forever.
//!
//! Revision History
//! - 2026-10-27T23:40:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-14T07:56:45Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "New 20th gate (Recommended)"): the module doc and a test comment count the 19 gates that do not build `mutate/`, now the `backstop` gate is in the table (they had said seventeen since before `dom-gen`); no code or expectation changed.

/// The files of a package layout that cargo reads (all optional but the manifest).
const FILES: [&str; 5] = [
  "Cargo.toml",
  "Cargo.lock",
  "rust-toolchain.toml",
  "rust-toolchain",
  "build.rs",
];
/// The directories of a package layout that cargo builds or configures from.
const DIRECTORIES: [&str; 5] = [".cargo", "src", "tests", "benches", "examples"];

/// The package files under `root`, each as `(relative path, bytes)`.
pub fn tree_files(
  root: &std::path::Path,
) -> std::result::Result<
  std::vec::Vec<(std::string::String, std::vec::Vec<u8>)>,
  crate::mutate_error::MutateError,
> {
  let mut files = std::vec::Vec::new();
  for name in FILES.iter().chain(DIRECTORIES.iter()) {
    let path = root.join(name);
    match std::fs::symlink_metadata(&path) {
      std::result::Result::Ok(_) => files.extend(crate::path_files::path_files(&path, name)?),
      std::result::Result::Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
      std::result::Result::Err(error) => {
        return std::result::Result::Err(crate::mutate_error::MutateError::Read {
          path: path.display().to_string(),
          reason: error.to_string(),
        });
      }
    }
  }
  if files.iter().any(|(path, _)| path == "Cargo.toml") {
    std::result::Result::Ok(files)
  } else {
    std::result::Result::Err(crate::mutate_error::MutateError::Refused {
      path: root.display().to_string(),
      reason: std::string::String::from("no Cargo.toml: not a cargo root"),
    })
  }
}

#[cfg(test)]
mod tests {
  fn scratch(name: &str) -> std::path::PathBuf {
    let path = crate::checkout_temp_dir::checkout_temp_dir()
      .join(std::format!("typewright-mutate-tree-files-{name}"));
    let _ = std::fs::remove_dir_all(&path);
    path
  }

  fn names(
    files: std::result::Result<
      std::vec::Vec<(std::string::String, std::vec::Vec<u8>)>,
      crate::mutate_error::MutateError,
    >,
  ) -> std::vec::Vec<std::string::String> {
    let mut names: std::vec::Vec<std::string::String> = files
      .unwrap_or_default()
      .into_iter()
      .map(|(name, _)| name)
      .collect();
    names.sort();
    names
  }

  #[test]
  fn exactly_the_package_layout_is_returned_and_everything_else_is_left_out() {
    // Test: a root with every layout file and directory (and a nested file in `tests`), plus a sibling cargo
    // root `harness/`, `target/`, `.git/`, `.gate/`, `scripts/`, `README.md` and `deny.toml`, returns the layout
    // files only, with the right bytes and relative names.
    // Justification: this is what the key covers. Too narrow serves a stale kill; too wide (the sibling roots)
    // would discard nineteen gates' kills for an edit in one root.
    let dir = scratch("layout");
    for file in [
      "Cargo.toml",
      "Cargo.lock",
      "rust-toolchain.toml",
      "rust-toolchain",
      "build.rs",
      ".cargo/config.toml",
      "src/lib.rs",
      "tests/a.rs",
      "tests/fixture/src/lib.rs",
      "benches/b.rs",
      "examples/e.rs",
      "harness/Cargo.toml",
      "harness/src/lib.rs",
      "target/debug/x",
      ".git/HEAD",
      ".gate/log",
      "scripts/run.sh",
      "README.md",
      "deny.toml",
    ] {
      let path = dir.join(file);
      std::assert!(std::fs::create_dir_all(path.parent().unwrap_or(&dir)).is_ok());
      std::assert!(std::fs::write(&path, file.as_bytes()).is_ok());
    }
    let found = super::tree_files(&dir);
    std::assert_eq!(
      names(found.clone()),
      [
        ".cargo/config.toml",
        "Cargo.lock",
        "Cargo.toml",
        "benches/b.rs",
        "build.rs",
        "examples/e.rs",
        "rust-toolchain",
        "rust-toolchain.toml",
        "src/lib.rs",
        "tests/a.rs",
        "tests/fixture/src/lib.rs",
      ]
    );
    let lib = found
      .unwrap_or_default()
      .into_iter()
      .find(|(name, _)| name == "src/lib.rs");
    std::assert_eq!(
      lib,
      std::option::Option::Some(("src/lib.rs".to_string(), b"src/lib.rs".to_vec()))
    );
  }

  #[test]
  fn a_root_without_a_manifest_and_a_link_in_the_layout_are_refused() {
    // Test: a directory with a `src/` but no `Cargo.toml`, and one whose `Cargo.lock` is a symbolic link, are both
    // `Refused`; a directory that does not exist is `Refused` too (no manifest).
    // Justification: a mistyped root must not hash to nothing and then match forever, and a link can change what
    // it points at without changing itself.
    let bare = scratch("bare");
    std::assert!(std::fs::create_dir_all(bare.join("src")).is_ok());
    std::assert!(std::fs::write(bare.join("src/lib.rs"), b"x").is_ok());
    match super::tree_files(&bare) {
      std::result::Result::Err(crate::mutate_error::MutateError::Refused { reason, .. }) => {
        std::assert!(reason.contains("Cargo.toml"), "{reason}");
      }
      other => std::panic!("expected Refused, got {other:?}"),
    }
    let linked = scratch("linked");
    std::assert!(std::fs::create_dir_all(&linked).is_ok());
    std::assert!(std::fs::write(linked.join("Cargo.toml"), b"x").is_ok());
    std::assert!(std::fs::write(linked.join("real.lock"), b"x").is_ok());
    std::assert!(
      std::os::unix::fs::symlink(linked.join("real.lock"), linked.join("Cargo.lock")).is_ok()
    );
    match super::tree_files(&linked) {
      std::result::Result::Err(crate::mutate_error::MutateError::Refused { path, .. }) => {
        std::assert!(path.ends_with("Cargo.lock"), "{path}");
      }
      other => std::panic!("expected Refused, got {other:?}"),
    }
    std::assert!(matches!(
      super::tree_files(&scratch("absent")),
      std::result::Result::Err(crate::mutate_error::MutateError::Refused { .. })
    ));
  }

  #[test]
  fn a_root_that_cannot_be_inspected_is_a_read_error_and_never_an_empty_tree() {
    // Test: a root directory with no permissions at all (so `stat` of anything in it fails with "permission
    // denied", not "not found") gives `Read`, not `Refused` and not an empty list.
    // Justification: only "not found" means "this optional file is not there". Any other failure must stop the
    // key from being computed: treating it as absent would hash a tree that is missing files it has, and a key
    // for a tree that was not fully read serves a stale kill. (Needs a non-root user, as every dev machine here
    // has.)
    let dir = scratch("denied");
    std::assert!(std::fs::create_dir_all(&dir).is_ok());
    std::assert!(std::fs::write(dir.join("Cargo.toml"), b"x").is_ok());
    let locked = <std::fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode(0o000);
    std::assert!(std::fs::set_permissions(&dir, locked).is_ok());
    let outcome = super::tree_files(&dir);
    let open = <std::fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode(0o755);
    std::assert!(std::fs::set_permissions(&dir, open).is_ok());
    match outcome {
      std::result::Result::Err(crate::mutate_error::MutateError::Read { .. }) => {}
      other => std::panic!("expected Read, got {other:?}"),
    }
  }
}
