//! `snapshot_tree`: a private copy of a directory of files, replacing any earlier copy.
//!
//! The oracle gate judges a SNAPSHOT of the corpus the unmutated generator wrote, never the live directory: the
//! live one is rewritten by every root-crate `cargo test`, and the printer, syntax, digest and sink gates run those
//! tests with a MUTANT compiled in, so reading it from the oracle lane raced (a false red, or worse a false kill).
//! Uses `path_files` (so a symbolic link is refused and a cargo build directory is skipped) and writes plain files.
//!
//! Revision History
//! - 2026-10-28T13:00:00Z @AI(PRD-875-EXT P14 phase 4): NEW.

/// Copies the files under `from` into `to`, which is replaced.
pub fn snapshot_tree(
  from: &std::path::Path,
  to: &std::path::Path,
) -> std::result::Result<usize, crate::mutate_error::MutateError> {
  let files = crate::path_files::path_files(from, "")?;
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
    let base = std::env::temp_dir().join("typewright-mutate-snapshot-tree");
    let _ = std::fs::remove_dir_all(&base);
    let (from, to) = (base.join("from"), base.join("to"));
    std::assert!(std::fs::create_dir_all(from.join("sub")).is_ok());
    std::assert!(std::fs::write(from.join("a.txt"), b"alpha").is_ok());
    std::assert!(std::fs::write(from.join("sub/b.bin"), b"be\xffta").is_ok());
    std::assert!(std::fs::create_dir_all(&to).is_ok());
    std::assert!(std::fs::write(to.join("leftover.txt"), b"old").is_ok());
    std::assert_eq!(super::snapshot_tree(&from, &to), std::result::Result::Ok(2));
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
    let base = std::env::temp_dir().join("typewright-mutate-snapshot-tree-bad");
    let _ = std::fs::remove_dir_all(&base);
    let (from, to) = (base.join("from"), base.join("to"));
    std::assert!(std::fs::create_dir_all(&from).is_ok());
    std::assert!(std::fs::write(from.join("real.txt"), b"x").is_ok());
    std::assert!(std::os::unix::fs::symlink(from.join("real.txt"), from.join("alias.txt")).is_ok());
    std::assert!(std::fs::create_dir_all(&to).is_ok());
    std::assert!(std::fs::write(to.join("kept.txt"), b"kept").is_ok());
    std::assert!(matches!(
      super::snapshot_tree(&from, &to),
      std::result::Result::Err(crate::mutate_error::MutateError::Refused { .. })
    ));
    std::assert!(matches!(
      super::snapshot_tree(&base.join("absent"), &to),
      std::result::Result::Err(crate::mutate_error::MutateError::Read { .. })
    ));
    std::assert_eq!(
      std::fs::read(to.join("kept.txt")).unwrap_or_default(),
      b"kept"
    );
  }
}
