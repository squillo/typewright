//! `AppliedEdit`: a source file that is mutated right now, and the obligation to put it back.
//!
//! Three layers, because no single one covers every end a run can have:
//! 1. `restore` (explicit): writes the original bytes, reads them BACK and compares, then removes the journal
//!    entry. This is the normal path and it VERIFIES, which the bash tool did by `cmp` too.
//! 2. `Drop` (implicit): a panic, or an early return that forgot `restore`, still restores. A failure there is
//!    printed loudly (a destructor cannot return an error) and the journal entry stays.
//! 3. The journal (`journal_write`, before the edit; `journal_recover`, at the next start): covers what no code
//!    in the process can, `kill -9`, an out-of-memory kill, a power cut.
//!
//! The original is held as BYTES, not text, so a file that is not valid UTF-8 comes back exactly. Verification is
//! byte equality, which is stronger than the hash the plan named and needs no dependency (the hash arrives in
//! phase 3, for cache keys).
//!
//! Revision History
//! - 2026-10-26T08:45:00Z @AI(typewright-v1 P14 phase 2): NEW.
//! - 2026-10-26T10:10:00Z @AI(typewright-v1 P14 phase 2): a FAILED mutated write no longer tries to rewrite an untouched file (found by the read-only test: the rewrite failed for the same reason and masked the real `Write` error as `RestoreFailed`, leaving a pending entry for a file never changed); `/dev/null` tests of the read-back check.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): reads, writes and journals the file through `files: &dyn FilesPort`, not `std::fs`; its tests run on `MemoryFiles` (the full disk is a sink).

/// A mutated file. Restore it with `restore`; dropping it restores it too.
#[derive(Debug)]
pub struct AppliedEdit<'a> {
  files: &'a dyn crate::files_port::FilesPort,
  target: std::path::PathBuf,
  original: std::vec::Vec<u8>,
  journal: std::path::PathBuf,
  id: std::string::String,
  restored: bool,
}

impl<'a> AppliedEdit<'a> {
  /// Journals `target`'s current bytes in `journal`, then replaces its content with `mutated`.
  pub fn apply(
    files: &'a dyn crate::files_port::FilesPort,
    journal: &std::path::Path,
    target: &std::path::Path,
    mutated: &str,
  ) -> std::result::Result<AppliedEdit<'a>, crate::mutate_error::MutateError> {
    let original = files
      .read(target)
      .map_err(|error| crate::mutate_error::MutateError::Read {
        path: target.display().to_string(),
        reason: error.to_string(),
      })?;
    let id = crate::journal_write::journal_write(files, journal, target, &original)?;
    let mut edit = AppliedEdit {
      files,
      target: target.to_path_buf(),
      original,
      journal: journal.to_path_buf(),
      id,
      restored: false,
    };
    if let std::result::Result::Err(error) = files.write(target, mutated.as_bytes()) {
      let write_error = crate::mutate_error::MutateError::Write {
        path: target.display().to_string(),
        reason: error.to_string(),
      };
      // A failed write may have changed nothing (a read-only file) or part of the file (a full disk). If the file
      // still holds the original there is nothing to put back, and rewriting it would fail for the same reason and
      // hide THIS error; otherwise it is restored like any other mutation.
      let untouched = files.read(target).is_ok_and(|now| now == edit.original);
      if untouched {
        crate::journal_remove::journal_remove(files, journal, &edit.id)?;
        edit.restored = true;
      } else {
        edit.finish()?;
      }
      return std::result::Result::Err(write_error);
    }
    std::result::Result::Ok(edit)
  }

  /// Puts the original bytes back, checks them, and drops the journal entry.
  fn finish(&mut self) -> std::result::Result<(), crate::mutate_error::MutateError> {
    let failed = |reason: std::string::String| crate::mutate_error::MutateError::RestoreFailed {
      path: self.target.display().to_string(),
      reason,
    };
    self
      .files
      .write(&self.target, &self.original)
      .map_err(|error| failed(error.to_string()))?;
    let back = self
      .files
      .read(&self.target)
      .map_err(|error| failed(error.to_string()))?;
    if back != self.original {
      return std::result::Result::Err(failed(std::string::String::from(
        "the bytes read back differ from the original",
      )));
    }
    crate::journal_remove::journal_remove(self.files, &self.journal, &self.id)?;
    self.restored = true;
    std::result::Result::Ok(())
  }

  /// Restores the file and verifies it; an error means the file may STILL be mutated.
  pub fn restore(mut self) -> std::result::Result<(), crate::mutate_error::MutateError> {
    self.finish()
  }
}

impl std::ops::Drop for AppliedEdit<'_> {
  fn drop(&mut self) {
    if !self.restored
      && let std::result::Result::Err(error) = self.finish()
    {
      std::eprintln!("typewright-mutate: {error}");
    }
  }
}

#[cfg(test)]
mod tests {
  /// Where the journal is, and the file a mutation edits, in a tree in memory.
  const JOURNAL: &str = "/edit/journal";
  const FILE: &str = "/edit/file.rs";

  fn paths() -> (&'static std::path::Path, &'static std::path::Path) {
    (std::path::Path::new(JOURNAL), std::path::Path::new(FILE))
  }

  fn pending(files: &dyn crate::files_port::FilesPort, journal: &std::path::Path) -> usize {
    crate::journal_pending::journal_pending(files, journal)
      .map_or(usize::MAX, |entries| entries.len())
  }

  #[test]
  fn apply_mutates_the_file_and_restore_puts_back_the_exact_bytes_and_clears_the_journal() {
    // Test: after `apply` the file holds the mutated text and one journal entry is pending; after `restore` the
    // file holds the original bytes (a non-UTF-8 byte included) and nothing is pending.
    // Justification: the contract in one test: mutated while applied, identical afterwards, no residue.
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let (journal, file) = paths();
    files.put_file(file, b"let a = 1; \xff");
    let edit = match super::AppliedEdit::apply(port, journal, file, "let a = 2;") {
      std::result::Result::Ok(edit) => edit,
      std::result::Result::Err(error) => std::panic!("apply failed: {error}"),
    };
    std::assert_eq!(port.read(file).unwrap_or_default(), b"let a = 2;".to_vec());
    std::assert_eq!(pending(port, journal), 1);
    std::assert_eq!(edit.restore(), std::result::Result::Ok(()));
    std::assert_eq!(
      port.read(file).unwrap_or_default(),
      b"let a = 1; \xff".to_vec()
    );
    std::assert_eq!(pending(port, journal), 0);
  }

  #[test]
  fn dropping_without_restoring_still_restores() {
    // Test: an `AppliedEdit` that goes out of scope (an early return, or a panic unwinding) puts the file back.
    // Justification: layer 2. The code that holds the guard can fail in ways that skip `restore`.
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let (journal, file) = paths();
    files.put_file(file, "original");
    {
      let _edit = super::AppliedEdit::apply(port, journal, file, "mutated");
      std::assert_eq!(port.read_text(file).unwrap_or_default(), "mutated");
    }
    std::assert_eq!(port.read_text(file).unwrap_or_default(), "original");
    std::assert_eq!(pending(port, journal), 0);
  }

  #[test]
  fn a_panic_while_the_edit_is_applied_leaves_the_file_restored() {
    // Test: a panic inside a closure that holds the guard is caught, and afterwards the file is the original.
    // Justification: layer 2 under unwinding, the case a test or a bug in the judge's caller would hit.
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let (journal, file) = paths();
    files.put_file(file, "original");
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
      let _edit = super::AppliedEdit::apply(port, journal, file, "mutated");
      std::panic!("the judge's caller failed");
    }));
    std::assert!(outcome.is_err());
    std::assert_eq!(port.read_text(file).unwrap_or_default(), "original");
    std::assert_eq!(pending(port, journal), 0);
  }

  #[test]
  fn a_run_killed_without_unwinding_is_undone_by_recovery() {
    // Test: forgetting the guard (no destructor runs, as after `kill -9`) leaves the file mutated and the journal
    // entry pending; `journal_recover` then puts the original back.
    // Justification: layer 3, the one that matters most. `forget` models a process that died holding the edit.
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let (journal, file) = paths();
    files.put_file(file, "original");
    let edit = super::AppliedEdit::apply(port, journal, file, "mutated");
    std::assert!(edit.is_ok());
    std::mem::forget(edit);
    std::assert_eq!(port.read_text(file).unwrap_or_default(), "mutated");
    std::assert_eq!(pending(port, journal), 1);
    std::assert_eq!(
      crate::journal_recover::journal_recover(port, journal),
      std::result::Result::Ok(std::vec![file.to_path_buf()])
    );
    std::assert_eq!(port.read_text(file).unwrap_or_default(), "original");
    std::assert_eq!(pending(port, journal), 0);
  }

  #[test]
  fn a_restore_whose_bytes_do_not_read_back_is_a_failure_not_a_success() {
    // Test: with the target a sink, as `/dev/null` is (a write to it succeeds and reads back EMPTY), and a
    // non-empty original, `restore` returns `RestoreFailed`, and the journal entry is kept.
    // Justification: the read-back comparison is a safety net that cannot trigger on a healthy file, so without a
    // way to make a write "succeed" without landing it, it could be deleted unnoticed. A sink is that way. The kept
    // journal entry is what lets recovery try again.
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let (journal, _file) = paths();
    files.put_sink("/dev/null");
    let id = crate::journal_write::journal_write(
      port,
      journal,
      std::path::Path::new("/dev/null"),
      b"original",
    );
    let edit = super::AppliedEdit {
      files: port,
      target: std::path::PathBuf::from("/dev/null"),
      original: b"original".to_vec(),
      journal: journal.to_path_buf(),
      id: id.unwrap_or_default(),
      restored: false,
    };
    match edit.restore() {
      std::result::Result::Err(crate::mutate_error::MutateError::RestoreFailed {
        reason, ..
      }) => {
        std::assert!(reason.contains("differ"), "{reason}");
      }
      other => std::panic!("expected RestoreFailed, got {other:?}"),
    }
    std::assert_eq!(pending(port, journal), 1);
  }

  #[test]
  fn a_write_that_fails_leaves_no_pending_entry_and_the_file_as_it_was() {
    // Test: applying to a READ-ONLY file returns a `Write` error, the file keeps its content, and no journal
    // entry is left pending.
    // Justification: nothing was changed, so nothing may be left to recover; a stale entry would make the next
    // start "restore" a file that was never mutated. (The tree in memory answers as the disk does for a non-root
    // user, as every dev machine here has.)
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let (journal, file) = paths();
    files.put_file(file, "original");
    std::assert!(port.set_mode(file, 0o444).is_ok());
    let outcome = super::AppliedEdit::apply(port, journal, file, "mutated");
    std::assert!(port.set_mode(file, 0o644).is_ok());
    match outcome {
      std::result::Result::Err(crate::mutate_error::MutateError::Write { .. }) => {}
      other => std::panic!("expected Write, got {other:?}"),
    }
    std::assert_eq!(port.read_text(file).unwrap_or_default(), "original");
    std::assert_eq!(pending(port, journal), 0);
  }

  #[test]
  fn applying_to_a_file_that_does_not_exist_is_a_read_error_and_writes_no_journal() {
    // Test: a missing file is `Read`, and no journal entry is left.
    // Justification: nothing was edited, so there must be nothing to recover.
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let (journal, file) = paths();
    match super::AppliedEdit::apply(port, journal, file, "x") {
      std::result::Result::Err(crate::mutate_error::MutateError::Read { .. }) => {}
      other => std::panic!("expected Read, got {other:?}"),
    }
    std::assert_eq!(pending(port, journal), 0);
  }
}
