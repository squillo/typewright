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

/// A mutated file. Restore it with `restore`; dropping it restores it too.
#[derive(Debug)]
pub struct AppliedEdit {
  target: std::path::PathBuf,
  original: std::vec::Vec<u8>,
  journal: std::path::PathBuf,
  id: std::string::String,
  restored: bool,
}

impl AppliedEdit {
  /// Journals `target`'s current bytes in `journal`, then replaces its content with `mutated`.
  pub fn apply(
    journal: &std::path::Path,
    target: &std::path::Path,
    mutated: &str,
  ) -> std::result::Result<AppliedEdit, crate::mutate_error::MutateError> {
    let original =
      std::fs::read(target).map_err(|error| crate::mutate_error::MutateError::Read {
        path: target.display().to_string(),
        reason: error.to_string(),
      })?;
    let id = crate::journal_write::journal_write(journal, target, &original)?;
    let mut edit = AppliedEdit {
      target: target.to_path_buf(),
      original,
      journal: journal.to_path_buf(),
      id,
      restored: false,
    };
    if let std::result::Result::Err(error) = std::fs::write(target, mutated) {
      let write_error = crate::mutate_error::MutateError::Write {
        path: target.display().to_string(),
        reason: error.to_string(),
      };
      // A failed write may have changed nothing (a read-only file) or part of the file (a full disk). If the file
      // still holds the original there is nothing to put back, and rewriting it would fail for the same reason and
      // hide THIS error; otherwise it is restored like any other mutation.
      let untouched = std::fs::read(target).is_ok_and(|now| now == edit.original);
      if untouched {
        crate::journal_remove::journal_remove(journal, &edit.id)?;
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
    std::fs::write(&self.target, &self.original).map_err(|error| failed(error.to_string()))?;
    let back = std::fs::read(&self.target).map_err(|error| failed(error.to_string()))?;
    if back != self.original {
      return std::result::Result::Err(failed(std::string::String::from(
        "the bytes read back differ from the original",
      )));
    }
    crate::journal_remove::journal_remove(&self.journal, &self.id)?;
    self.restored = true;
    std::result::Result::Ok(())
  }

  /// Restores the file and verifies it; an error means the file may STILL be mutated.
  pub fn restore(mut self) -> std::result::Result<(), crate::mutate_error::MutateError> {
    self.finish()
  }
}

impl std::ops::Drop for AppliedEdit {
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
  fn scratch(name: &str) -> (std::path::PathBuf, std::path::PathBuf, std::path::PathBuf) {
    let dir = crate::checkout_temp_dir::checkout_temp_dir()
      .join(std::format!("typewright-mutate-applied-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    let journal = dir.join("journal");
    let file = dir.join("file.rs");
    let _ = std::fs::create_dir_all(&dir);
    (dir, journal, file)
  }

  fn pending(journal: &std::path::Path) -> usize {
    crate::journal_pending::journal_pending(journal).map_or(usize::MAX, |entries| entries.len())
  }

  #[test]
  fn apply_mutates_the_file_and_restore_puts_back_the_exact_bytes_and_clears_the_journal() {
    // Test: after `apply` the file holds the mutated text and one journal entry is pending; after `restore` the
    // file holds the original bytes (a non-UTF-8 byte included) and nothing is pending.
    // Justification: the contract in one test: mutated while applied, identical afterwards, no residue.
    let (_dir, journal, file) = scratch("restore");
    std::assert!(std::fs::write(&file, b"let a = 1; \xff").is_ok());
    let edit = match super::AppliedEdit::apply(&journal, &file, "let a = 2;") {
      std::result::Result::Ok(edit) => edit,
      std::result::Result::Err(error) => std::panic!("apply failed: {error}"),
    };
    std::assert_eq!(
      std::fs::read(&file).unwrap_or_default(),
      b"let a = 2;".to_vec()
    );
    std::assert_eq!(pending(&journal), 1);
    std::assert_eq!(edit.restore(), std::result::Result::Ok(()));
    std::assert_eq!(
      std::fs::read(&file).unwrap_or_default(),
      b"let a = 1; \xff".to_vec()
    );
    std::assert_eq!(pending(&journal), 0);
  }

  #[test]
  fn dropping_without_restoring_still_restores() {
    // Test: an `AppliedEdit` that goes out of scope (an early return, or a panic unwinding) puts the file back.
    // Justification: layer 2. The code that holds the guard can fail in ways that skip `restore`.
    let (_dir, journal, file) = scratch("drop");
    std::assert!(std::fs::write(&file, "original").is_ok());
    {
      let _edit = super::AppliedEdit::apply(&journal, &file, "mutated");
      std::assert_eq!(
        std::fs::read_to_string(&file).unwrap_or_default(),
        "mutated"
      );
    }
    std::assert_eq!(
      std::fs::read_to_string(&file).unwrap_or_default(),
      "original"
    );
    std::assert_eq!(pending(&journal), 0);
  }

  #[test]
  fn a_panic_while_the_edit_is_applied_leaves_the_file_restored() {
    // Test: a panic inside a closure that holds the guard is caught, and afterwards the file is the original.
    // Justification: layer 2 under unwinding, the case a test or a bug in the judge's caller would hit.
    let (_dir, journal, file) = scratch("panic");
    std::assert!(std::fs::write(&file, "original").is_ok());
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
      let _edit = super::AppliedEdit::apply(&journal, &file, "mutated");
      std::panic!("the judge's caller failed");
    }));
    std::assert!(outcome.is_err());
    std::assert_eq!(
      std::fs::read_to_string(&file).unwrap_or_default(),
      "original"
    );
    std::assert_eq!(pending(&journal), 0);
  }

  #[test]
  fn a_run_killed_without_unwinding_is_undone_by_recovery() {
    // Test: forgetting the guard (no destructor runs, as after `kill -9`) leaves the file mutated and the journal
    // entry pending; `journal_recover` then puts the original back.
    // Justification: layer 3, the one that matters most. `forget` models a process that died holding the edit.
    let (_dir, journal, file) = scratch("forget");
    std::assert!(std::fs::write(&file, "original").is_ok());
    let edit = super::AppliedEdit::apply(&journal, &file, "mutated");
    std::assert!(edit.is_ok());
    std::mem::forget(edit);
    std::assert_eq!(
      std::fs::read_to_string(&file).unwrap_or_default(),
      "mutated"
    );
    std::assert_eq!(pending(&journal), 1);
    std::assert_eq!(
      crate::journal_recover::journal_recover(&journal),
      std::result::Result::Ok(std::vec![file.clone()])
    );
    std::assert_eq!(
      std::fs::read_to_string(&file).unwrap_or_default(),
      "original"
    );
    std::assert_eq!(pending(&journal), 0);
  }

  #[test]
  fn a_restore_whose_bytes_do_not_read_back_is_a_failure_not_a_success() {
    // Test: with the target `/dev/null` (a write to it succeeds and reads back EMPTY) and a non-empty original,
    // `restore` returns `RestoreFailed`, and the journal entry is kept.
    // Justification: the read-back comparison is a safety net that cannot trigger on a healthy file, so without a
    // way to make a write "succeed" without landing it, it could be deleted unnoticed. `/dev/null` is that way,
    // from the operating system and not from a mock. The kept journal entry is what lets recovery try again.
    let (_dir, journal, _file) = scratch("devnull");
    let id =
      crate::journal_write::journal_write(&journal, std::path::Path::new("/dev/null"), b"original");
    let edit = super::AppliedEdit {
      target: std::path::PathBuf::from("/dev/null"),
      original: b"original".to_vec(),
      journal: journal.clone(),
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
    std::assert_eq!(pending(&journal), 1);
  }

  #[test]
  fn a_write_that_fails_leaves_no_pending_entry_and_the_file_as_it_was() {
    // Test: applying to a READ-ONLY file returns a `Write` error, the file keeps its content, and no journal
    // entry is left pending.
    // Justification: nothing was changed, so nothing may be left to recover; a stale entry would make the next
    // start "restore" a file that was never mutated. (Needs a non-root user, as every dev machine here has.)
    let (_dir, journal, file) = scratch("readonly");
    std::assert!(std::fs::write(&file, "original").is_ok());
    let mut permissions = std::fs::metadata(&file)
      .map(|m| m.permissions())
      .unwrap_or_else(|e| std::panic!("{e}"));
    permissions.set_readonly(true);
    std::assert!(std::fs::set_permissions(&file, permissions).is_ok());
    let outcome = super::AppliedEdit::apply(&journal, &file, "mutated");
    // An exact mode (owner read and write), not `set_readonly(false)`, which on Unix makes a file world-writable.
    let writable = <std::fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode(0o644);
    std::assert!(std::fs::set_permissions(&file, writable).is_ok());
    match outcome {
      std::result::Result::Err(crate::mutate_error::MutateError::Write { .. }) => {}
      other => std::panic!("expected Write, got {other:?}"),
    }
    std::assert_eq!(
      std::fs::read_to_string(&file).unwrap_or_default(),
      "original"
    );
    std::assert_eq!(pending(&journal), 0);
  }

  #[test]
  fn applying_to_a_file_that_does_not_exist_is_a_read_error_and_writes_no_journal() {
    // Test: a missing file is `Read`, and no journal entry is left.
    // Justification: nothing was edited, so there must be nothing to recover.
    let (_dir, journal, file) = scratch("missing");
    match super::AppliedEdit::apply(&journal, &file, "x") {
      std::result::Result::Err(crate::mutate_error::MutateError::Read { .. }) => {}
      other => std::panic!("expected Read, got {other:?}"),
    }
    std::assert_eq!(pending(&journal), 0);
  }
}
