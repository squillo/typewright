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
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): reads the tree and writes the copy through the file port; its tests run on `MemoryFiles`.

/// Copies the files at `names` below `from` into `to`, which is replaced, each at its path relative to `from`.
pub fn snapshot_tree(
  files: &dyn crate::files_port::FilesPort,
  from: &std::path::Path,
  to: &std::path::Path,
  names: &[&str],
) -> std::result::Result<usize, crate::mutate_error::MutateError> {
  let mut found = std::vec::Vec::new();
  for name in names {
    let path = if name.is_empty() {
      from.to_path_buf()
    } else {
      from.join(name)
    };
    found.extend(crate::path_files::path_files(files, &path, name)?);
  }
  let _ = files.remove_tree(to);
  let failed =
    |path: &std::path::Path, error: std::io::Error| crate::mutate_error::MutateError::Write {
      path: path.display().to_string(),
      reason: error.to_string(),
    };
  for (relative, bytes) in &found {
    let target = to.join(relative);
    if let std::option::Option::Some(parent) = target.parent() {
      files
        .create_dirs(parent, 0o777)
        .map_err(|error| failed(parent, error))?;
    }
    files
      .write(&target, bytes)
      .map_err(|error| failed(&target, error))?;
  }
  std::result::Result::Ok(found.len())
}

#[cfg(test)]
mod tests {
  #[test]
  fn every_file_is_copied_with_its_bytes_and_a_stale_copy_is_replaced() {
    // Test: a source with a file, a nested file (with a non-UTF-8 byte) is copied to a destination that already
    // held a leftover file; the result has the two files byte for byte and NOT the leftover; the count is 2.
    // Justification: the snapshot must be exactly the source, never the source plus yesterday's files (a stale
    // pair once failed an oracle baseline).
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let (from, to) = (std::path::Path::new("/from"), std::path::Path::new("/to"));
    files.put_file(from.join("a.txt"), b"alpha");
    files.put_file(from.join("sub/b.bin"), b"be\xffta");
    files.put_file(to.join("leftover.txt"), b"old");
    std::assert_eq!(
      super::snapshot_tree(port, from, to, &[""]),
      std::result::Result::Ok(2)
    );
    std::assert_eq!(port.read(&to.join("a.txt")).unwrap_or_default(), b"alpha");
    std::assert_eq!(
      port.read(&to.join("sub/b.bin")).unwrap_or_default(),
      b"be\xffta"
    );
    std::assert!(port.kind(&to.join("leftover.txt")).is_err());
  }

  #[test]
  fn a_link_in_the_source_is_refused_and_a_missing_source_is_an_error_and_the_old_copy_is_kept() {
    // Test: a source containing a symbolic link is `Refused`; a source that does not exist is `Read`; in both cases
    // an existing destination is left as it was (the copy is replaced only once the source has been read).
    // Justification: a failed snapshot must not destroy the previous good one.
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let base = std::path::Path::new("/base");
    let (from, to) = (base.join("from"), base.join("to"));
    files.put_file(from.join("real.txt"), b"x");
    files.put_link(from.join("alias.txt"), from.join("real.txt"));
    files.put_file(to.join("kept.txt"), b"kept");
    std::assert!(std::matches!(
      super::snapshot_tree(port, &from, &to, &[""]),
      std::result::Result::Err(crate::mutate_error::MutateError::Refused { .. })
    ));
    std::assert!(std::matches!(
      super::snapshot_tree(port, &base.join("absent"), &to, &[""]),
      std::result::Result::Err(crate::mutate_error::MutateError::Read { .. })
    ));
    std::assert_eq!(port.read(&to.join("kept.txt")).unwrap_or_default(), b"kept");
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
    let held = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &held;
    let base = std::path::Path::new("/base");
    let (from, to) = (base.join("from"), base.join("to"));
    let files = [
      ("a.txt", "alpha"),
      ("sub/b.txt", "beta"),
      ("sub/deep/c.txt", "gamma"),
      ("other/d.txt", "delta"),
      ("e.txt", "eps"),
    ];
    for (path, text) in files {
      held.put_file(from.join(path), text);
    }
    std::assert_eq!(
      super::snapshot_tree(port, &from, &to, &["a.txt", "sub"]),
      std::result::Result::Ok(3)
    );
    for (path, text) in &files[..3] {
      std::assert_eq!(port.read_text(&to.join(path)).unwrap_or_default(), *text);
    }
    std::assert!(port.kind(&to.join("other")).is_err());
    std::assert!(port.kind(&to.join("e.txt")).is_err());
    std::assert!(std::matches!(
      super::snapshot_tree(port, &from, &to, &["a.txt", "absent"]),
      std::result::Result::Err(crate::mutate_error::MutateError::Read { .. })
    ));
    std::assert!(port.kind(&to.join("sub/deep/c.txt")).is_ok());
    let link = base.join("link");
    held.put_link(&link, &from);
    std::assert!(std::matches!(
      super::snapshot_tree(port, &link, &base.join("linked"), &[""]),
      std::result::Result::Err(crate::mutate_error::MutateError::Refused { .. })
    ));
  }
}
