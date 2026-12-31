//! `journal_recover`: puts back every file a dead run left mutated.
//!
//! Run FIRST at every start, before anything reads a source file: a mutated file that was never restored would
//! otherwise be judged, committed or built as if it were the code. Each entry's original bytes are written back,
//! READ BACK AND COMPARED, and only then is the entry removed; a failure leaves the entry in place and is an
//! error, so the next start tries again and nothing is claimed restored that is not.
//!
//! Revision History
//! - 2026-10-26T08:30:00Z @AI(typewright-v1 P14 phase 2): NEW.
//! - 2026-10-26T10:10:00Z @AI(typewright-v1 P14 phase 2): a `/dev/null` test of the read-back check (a write that succeeds and does not land).
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): writes each file back, reads it back and drops its entry through the file port; its tests run on `MemoryFiles`.

/// Restores every pending entry in `directory`; returns the files restored, in order.
pub fn journal_recover(
  files: &dyn crate::files_port::FilesPort,
  directory: &std::path::Path,
) -> std::result::Result<std::vec::Vec<std::path::PathBuf>, crate::mutate_error::MutateError> {
  let mut restored = std::vec::Vec::new();
  for entry in crate::journal_pending::journal_pending(files, directory)? {
    let failed = |reason: std::string::String| crate::mutate_error::MutateError::RestoreFailed {
      path: entry.target.display().to_string(),
      reason,
    };
    files
      .write(&entry.target, &entry.original)
      .map_err(|error| failed(error.to_string()))?;
    let back = files
      .read(&entry.target)
      .map_err(|error| failed(error.to_string()))?;
    if back != entry.original {
      return std::result::Result::Err(failed(std::string::String::from(
        "the bytes read back differ from the journal's",
      )));
    }
    crate::journal_remove::journal_remove(files, directory, &entry.id)?;
    restored.push(entry.target);
  }
  std::result::Result::Ok(restored)
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_file_left_mutated_is_put_back_byte_for_byte_and_the_entry_is_gone() {
    // Test: with a journal entry for a file whose content has since been changed, recovery restores the original
    // bytes (a non-UTF-8 byte included), reports the path, and leaves no pending entry.
    // Justification: this is the whole reason the journal exists (a run killed with `kill -9` leaves exactly
    // this), so it is tested as exactly that.
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let dir = std::path::Path::new("/r");
    let journal = dir.join("journal");
    let victim = dir.join("victim.rs");
    files.put_file(&victim, b"fn a() { 1 } \xff");
    let original = port.read(&victim).unwrap_or_default();
    let id = crate::journal_write::journal_write(port, &journal, &victim, &original);
    std::assert!(id.is_ok());
    files.put_file(&victim, b"fn a() { 2 } MUTATED");
    std::assert_eq!(
      super::journal_recover(port, &journal),
      std::result::Result::Ok(std::vec![victim.clone()])
    );
    std::assert_eq!(port.read(&victim).unwrap_or_default(), original);
    std::assert_eq!(
      crate::journal_pending::journal_pending(port, &journal),
      std::result::Result::Ok(std::vec::Vec::new())
    );
  }

  #[test]
  fn recovery_that_cannot_make_the_bytes_land_is_an_error_and_keeps_the_entry() {
    // Test: with the target a sink, as `/dev/null` is (writes succeed, reads come back empty), and a non-empty
    // original, recovery returns `RestoreFailed` and the entry stays pending.
    // Justification: the read-back comparison cannot trigger on a healthy file, so it needs a way to make a write
    // not land; the entry staying pending is what makes the next start try again instead of claiming success.
    let files = crate::memory_files::MemoryFiles::new();
    files.put_sink("/dev/null");
    let dir = std::path::Path::new("/journal");
    std::assert!(
      crate::journal_write::journal_write(
        &files,
        dir,
        std::path::Path::new("/dev/null"),
        b"original"
      )
      .is_ok()
    );
    match super::journal_recover(&files, dir) {
      std::result::Result::Err(crate::mutate_error::MutateError::RestoreFailed {
        reason, ..
      }) => {
        std::assert!(reason.contains("differ"), "{reason}");
      }
      other => std::panic!("expected RestoreFailed, got {other:?}"),
    }
    std::assert_eq!(
      crate::journal_pending::journal_pending(&files, dir).map(|e| e.len()),
      std::result::Result::Ok(1)
    );
  }

  #[test]
  fn recovery_with_nothing_pending_does_nothing_and_a_corrupt_journal_stops_it() {
    // Test: an absent journal returns an empty list; a corrupt entry (a target with no original) is an error and
    // restores nothing.
    // Justification: starting a run must be free when nothing died, and loud when something did and cannot be
    // undone.
    let files = crate::memory_files::MemoryFiles::new();
    let dir = std::path::Path::new("/journal");
    std::assert_eq!(
      super::journal_recover(&files, dir),
      std::result::Result::Ok(std::vec::Vec::new())
    );
    files.put_file(dir.join("3-3.target"), "/x");
    std::assert!(super::journal_recover(&files, dir).is_err());
  }
}
