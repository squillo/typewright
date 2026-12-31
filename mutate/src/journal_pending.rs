//! `journal_pending`: the mutations that were never restored.
//!
//! An entry is pending when its `.target` file exists. Its `.orig` MUST then exist too (it is written first), so
//! a `.target` without an `.orig` is a corrupted journal and an error, not something to skip: skipping would hide
//! a file that may still be mutated. An `.orig` without a `.target` is the leftover of a crash before the entry
//! was complete (the edit had not started) and is ignored.
//!
//! Revision History
//! - 2026-10-26T08:30:00Z @AI(typewright-v1 P14 phase 2): NEW.
//! - 2026-10-26T12:10:00Z @AI(typewright-v1 P14 phase 2): the ordering and the reading of each entry moved to `journal_entries_for` (the listing order is the filesystem's, so the sort could not be tested from here).
//! - 2026-10-26T13:35:00Z @AI(typewright-v1 P14 phase 2): the empty-recorded-path test moved to `journal_entries_for`, where the check lives (found by the killer audit: mutant `JP02` in `journal_entries_for` was killed only by this test, so its own module's tests did not judge it).
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): lists and reads the journal through the file port; its tests run on `MemoryFiles`.

/// The pending entries in `directory`, ordered by id; none if the directory does not exist.
pub fn journal_pending(
  files: &dyn crate::files_port::FilesPort,
  directory: &std::path::Path,
) -> std::result::Result<
  std::vec::Vec<crate::journal_entry::JournalEntry>,
  crate::mutate_error::MutateError,
> {
  let unusable = |reason: std::string::String| crate::mutate_error::MutateError::Journal {
    path: directory.display().to_string(),
    reason,
  };
  let names = match files.names(directory) {
    std::result::Result::Ok(names) => names,
    std::result::Result::Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
      return std::result::Result::Ok(std::vec::Vec::new());
    }
    std::result::Result::Err(error) => {
      return std::result::Result::Err(unusable(error.to_string()));
    }
  };
  let mut ids: std::vec::Vec<std::string::String> = std::vec::Vec::new();
  for name in names {
    if let std::option::Option::Some(id) = name.to_string_lossy().strip_suffix(".target") {
      ids.push(std::string::String::from(id));
    }
  }
  crate::journal_entries_for::journal_entries_for(files, directory, ids)
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_missing_directory_has_nothing_pending_and_written_entries_come_back_whole() {
    // Test: no directory gives no entries; two written entries come back with their targets and original bytes
    // (including a byte that is not UTF-8), in id order.
    // Justification: recovery runs at every start, on a machine that has usually never had a journal.
    let files = crate::memory_files::MemoryFiles::new();
    let dir = std::path::Path::new("/journal");
    std::assert_eq!(
      super::journal_pending(&files, dir),
      std::result::Result::Ok(std::vec::Vec::new())
    );
    let first = crate::journal_write::journal_write(
      &files,
      dir,
      std::path::Path::new("/a/one.rs"),
      b"one \xff",
    )
    .unwrap_or_default();
    let second =
      crate::journal_write::journal_write(&files, dir, std::path::Path::new("/b/two.rs"), b"two")
        .unwrap_or_default();
    let found = super::journal_pending(&files, dir).unwrap_or_default();
    std::assert_eq!(found.len(), 2);
    std::assert_eq!(found[0].id, first);
    std::assert_eq!(found[0].target, std::path::PathBuf::from("/a/one.rs"));
    std::assert_eq!(found[0].original, b"one \xff".to_vec());
    std::assert_eq!(found[1].id, second);
  }

  #[test]
  fn an_entry_without_its_original_bytes_is_an_error_and_an_unfinished_one_is_ignored() {
    // Test: a `.target` with no `.orig` is an error naming the missing file; an `.orig` with no `.target` is
    // not an entry.
    // Justification: skipping the first would hide a file that may still be mutated; the second is a crash that
    // happened before any edit, so there is nothing to restore.
    let files = crate::memory_files::MemoryFiles::new();
    let dir = std::path::Path::new("/journal");
    files.put_file(dir.join("9-9.orig"), b"x");
    std::assert_eq!(
      super::journal_pending(&files, dir),
      std::result::Result::Ok(std::vec::Vec::new())
    );
    files.put_file(dir.join("7-7.target"), "/some/file");
    match super::journal_pending(&files, dir) {
      std::result::Result::Err(crate::mutate_error::MutateError::Journal { path, reason }) => {
        std::assert!(path.ends_with("7-7.orig"), "{path}");
        std::assert!(reason.contains("missing"), "{reason}");
      }
      other => std::panic!("expected a Journal error, got {other:?}"),
    }
  }
}
