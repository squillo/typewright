//! `journal_remove`: deletes a journal entry once its file has been verified restored.
//!
//! The `.target` goes first: the entry stops existing the moment it does, so a crash between the two removals
//! leaves an orphan `.orig` that recovery ignores, never an entry that points at a file already restored.
//!
//! Revision History
//! - 2026-10-26T08:30:00Z @AI(typewright-v1 P14 phase 2): NEW.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): removes the entry's files through the file port; its tests run on `MemoryFiles`.

/// Removes the entry `id` from `directory`.
pub fn journal_remove(
  files: &dyn crate::files_port::FilesPort,
  directory: &std::path::Path,
  id: &str,
) -> std::result::Result<(), crate::mutate_error::MutateError> {
  for suffix in ["target", "orig"] {
    let path = directory.join(std::format!("{id}.{suffix}"));
    if let std::result::Result::Err(error) = files.remove_file(&path)
      && error.kind() != std::io::ErrorKind::NotFound
    {
      return std::result::Result::Err(crate::mutate_error::MutateError::Journal {
        path: path.display().to_string(),
        reason: error.to_string(),
      });
    }
  }
  std::result::Result::Ok(())
}

#[cfg(test)]
mod tests {
  #[test]
  fn removing_an_entry_removes_both_files_and_removing_it_again_is_not_an_error() {
    // Test: after a write and a remove the directory is empty; removing the same id again succeeds.
    // Justification: a restore that already removed the entry, then runs again (a retry, a Drop after an explicit
    // restore), must not fail.
    let files = crate::memory_files::MemoryFiles::new();
    let dir = std::path::Path::new("/journal");
    let id = crate::journal_write::journal_write(&files, dir, std::path::Path::new("/a"), b"x")
      .unwrap_or_default();
    std::assert_eq!(
      super::journal_remove(&files, dir, &id),
      std::result::Result::Ok(())
    );
    std::assert_eq!(
      crate::files_port::FilesPort::names(&files, dir).map_or(1, |names| names.len()),
      0
    );
    std::assert_eq!(
      super::journal_remove(&files, dir, &id),
      std::result::Result::Ok(())
    );
  }
}
