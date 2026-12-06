//! `snapshot_tree`: a private copy of named files and directories, replacing any earlier copy.
//!
//! The oracle gate judges a SNAPSHOT of the corpus the unmutated generator wrote, never the live directory: the
//! live one is rewritten by every root-crate `cargo test`, and the printer, syntax, digest and sink gates run those
//! tests with a MUTANT compiled in, so reading it from the oracle lane raced (a false red, or worse a false kill).
//! The `dom-gen` gate judges a snapshot of the crate files its tests read (`dom_gen_root::DOM_GEN_ROOT`) for the same
//! reason: lane-B mutants edit the crate's `src/` in place. Each name is a file or a directory below the source and
//! keeps its path relative to the source; the empty name is the source itself (the oracle's whole corpus directory),
//! taken as it is, because the source joined with an empty name ends in a slash and a link there would be followed.
//! Uses `path_files` (so a symbolic link is refused and a cargo build directory is skipped) and writes plain files.
//!
//! Revision History
//! - 2026-10-28T13:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-11-28T01:06:53Z @AI(typewright-v1 gate speed SPD-2, on the owner's ruling "dom-gen to lane A"): `names`, a parameter appended last: only the files at those names are copied, each at its path below the source, and all are read before the old copy goes; the oracle passes the empty name. The two existing tests pass it too and no expected value changed; a test of the names, appended LAST.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Copies the files at `names` below `from` into `to`, which is replaced, each at its path relative to `from`.
pub fn snapshot_tree(
  from: &std::path::Path,
  to: &std::path::Path,
  names: &[&str],
) -> std::result::Result<usize, crate::mutate_error::MutateError> {
  let mut files = std::vec::Vec::new();
  for name in names {
    let path = if name.is_empty() {
      from.to_path_buf()
    } else {
      from.join(name)
    };
    files.extend(crate::path_files::path_files(&path, name)?);
  }
  let _ = std::fs::remove_dir_all(to);
  let failed =
    |path: &std::path::Path, error: std::io::Error| crate::mutate_error::MutateError::Write {
      path: path.display().to_string(),
      reason: error.to_string(),
    };
  for (relative, bytes) in &files {
    let target = to.join(relative);
    if let std::option::Option::Some(parent) = target.parent() {
      std::fs::create_dir_all(parent).map_err(|error| failed(parent, error))?;
    }
    std::fs::write(&target, bytes).map_err(|error| failed(&target, error))?;
  }
  std::result::Result::Ok(files.len())
}

#[cfg(test)]
mod tests {
  #[test]
  fn every_file_is_copied_with_its_bytes_and_a_stale_copy_is_replaced() {
    // Test: a source with a file, a nested file (with a non-UTF-8 byte) is copied to a destination that already
    // held a leftover file; the result has the two files byte for byte and NOT the leftover; the count is 2.
    // Justification: the snapshot must be exactly the source, never the source plus yesterday's files (a stale
    // pair once failed an oracle baseline).
    let base =
      crate::checkout_temp_dir::checkout_temp_dir().join("typewright-mutate-snapshot-tree");
    let _ = std::fs::remove_dir_all(&base);
    let (from, to) = (base.join("from"), base.join("to"));
    std::assert!(std::fs::create_dir_all(from.join("sub")).is_ok());
    std::assert!(std::fs::write(from.join("a.txt"), b"alpha").is_ok());
    std::assert!(std::fs::write(from.join("sub/b.bin"), b"be\xffta").is_ok());
    std::assert!(std::fs::create_dir_all(&to).is_ok());
    std::assert!(std::fs::write(to.join("leftover.txt"), b"old").is_ok());
    std::assert_eq!(
      super::snapshot_tree(&from, &to, &[""]),
      std::result::Result::Ok(2)
    );
    std::assert_eq!(
      std::fs::read(to.join("a.txt")).unwrap_or_default(),
      b"alpha"
    );
    std::assert_eq!(
      std::fs::read(to.join("sub/b.bin")).unwrap_or_default(),
      b"be\xffta"
    );
    std::assert!(!to.join("leftover.txt").exists());
  }

  #[test]
  fn a_link_in_the_source_is_refused_and_a_missing_source_is_an_error_and_the_old_copy_is_kept() {
    // Test: a source containing a symbolic link is `Refused`; a source that does not exist is `Read`; in both cases
    // an existing destination is left as it was (the copy is replaced only once the source has been read).
    // Justification: a failed snapshot must not destroy the previous good one.
    let base =
      crate::checkout_temp_dir::checkout_temp_dir().join("typewright-mutate-snapshot-tree-bad");
    let _ = std::fs::remove_dir_all(&base);
    let (from, to) = (base.join("from"), base.join("to"));
    std::assert!(std::fs::create_dir_all(&from).is_ok());
    std::assert!(std::fs::write(from.join("real.txt"), b"x").is_ok());
    std::assert!(std::os::unix::fs::symlink(from.join("real.txt"), from.join("alias.txt")).is_ok());
    std::assert!(std::fs::create_dir_all(&to).is_ok());
    std::assert!(std::fs::write(to.join("kept.txt"), b"kept").is_ok());
    std::assert!(std::matches!(
      super::snapshot_tree(&from, &to, &[""]),
      std::result::Result::Err(crate::mutate_error::MutateError::Refused { .. })
    ));
    std::assert!(std::matches!(
      super::snapshot_tree(&base.join("absent"), &to, &[""]),
      std::result::Result::Err(crate::mutate_error::MutateError::Read { .. })
    ));
    std::assert_eq!(
      std::fs::read(to.join("kept.txt")).unwrap_or_default(),
      b"kept"
    );
  }

  #[test]
  fn only_the_named_files_and_directories_are_copied_at_their_paths_and_a_linked_source_is_refused()
  {
    // Test: from a source holding `a.txt`, `sub/b.txt`, `sub/deep/c.txt`, `other/d.txt` and `e.txt`, the names
    // `a.txt` and `sub` copy exactly `a.txt`, `sub/b.txt` and `sub/deep/c.txt` (a count of 3), with their bytes, and
    // not `other/` or `e.txt`; a name that is not there is `Read` and leaves that copy as it was; and the empty name
    // on a source that is itself a symbolic link to a directory is `Refused`.
    // Justification: the dom-gen gate's snapshot is a selection of the crate and its key hashes the snapshot: a file
    // beyond the names would key the gate on what it never reads, a name dropped or renamed would fail its baseline;
    // and a link is refused at the source as it is inside it.
    let base =
      crate::checkout_temp_dir::checkout_temp_dir().join("typewright-mutate-snapshot-tree-names");
    let _ = std::fs::remove_dir_all(&base);
    let (from, to) = (base.join("from"), base.join("to"));
    let files = [
      ("a.txt", "alpha"),
      ("sub/b.txt", "beta"),
      ("sub/deep/c.txt", "gamma"),
      ("other/d.txt", "delta"),
      ("e.txt", "eps"),
    ];
    for (path, text) in files {
      let target = from.join(path);
      std::assert!(std::fs::create_dir_all(target.parent().unwrap_or(&from)).is_ok());
      std::assert!(std::fs::write(&target, text).is_ok());
    }
    std::assert_eq!(
      super::snapshot_tree(&from, &to, &["a.txt", "sub"]),
      std::result::Result::Ok(3)
    );
    for (path, text) in &files[..3] {
      std::assert_eq!(
        std::fs::read_to_string(to.join(path)).unwrap_or_default(),
        *text
      );
    }
    std::assert!(!to.join("other").exists());
    std::assert!(!to.join("e.txt").exists());
    std::assert!(std::matches!(
      super::snapshot_tree(&from, &to, &["a.txt", "absent"]),
      std::result::Result::Err(crate::mutate_error::MutateError::Read { .. })
    ));
    std::assert!(to.join("sub/deep/c.txt").exists());
    let link = base.join("link");
    std::assert!(std::os::unix::fs::symlink(&from, &link).is_ok());
    std::assert!(std::matches!(
      super::snapshot_tree(&link, &base.join("linked"), &[""]),
      std::result::Result::Err(crate::mutate_error::MutateError::Refused { .. })
    ));
  }
}
