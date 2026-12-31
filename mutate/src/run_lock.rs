//! `RunLock`: at most one run of the gates at a time, decided in ONE place.
//!
//! The gates edit source files in place, so two runs would judge one mutant against the other's edit. The shipped
//! tool guarded this with `pgrep -f scripts/mutate.sh`, a pattern over every process on the machine, which another
//! program's command line can satisfy by accident (the hazard phase 2 already removed from its own tests). This is a
//! lock FILE (the design book ch15 §10: a concurrency policy decided in one place): created with `create_new`, holding
//! the owner's pid. A lock whose owner is gone (`process_alive`) is replaced; one held by a live process, or one
//! whose content cannot be read as a pid (it may be mid-creation by another run), REFUSES. It is removed when the
//! guard is dropped, and only if it still holds our pid.
//!
//! Revision History
//! - 2026-10-28T11:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): takes the lock with the file port's `create_new` at 0600 and reads and removes it through the port; its tests run on `MemoryFiles`.

/// A held lock. Dropping it releases it.
#[derive(Debug)]
pub struct RunLock<'a> {
  files: &'a dyn crate::files_port::FilesPort,
  path: std::path::PathBuf,
  pid: u32,
}

impl<'a> RunLock<'a> {
  /// Takes the lock at `path`, or says who holds it.
  pub fn acquire(
    files: &'a dyn crate::files_port::FilesPort,
    path: &std::path::Path,
  ) -> std::result::Result<RunLock<'a>, crate::mutate_error::MutateError> {
    let shown = path.display().to_string();
    let refused = |reason: std::string::String| crate::mutate_error::MutateError::Refused {
      path: shown.clone(),
      reason,
    };
    if let std::option::Option::Some(parent) = path.parent() {
      files
        .create_dirs(parent, 0o777)
        .map_err(|error| refused(error.to_string()))?;
    }
    let pid = std::process::id();
    for attempt in 0..2 {
      match files.create_new(path, pid.to_string().as_bytes(), 0o600) {
        std::result::Result::Ok(()) => {
          return std::result::Result::Ok(RunLock {
            files,
            path: path.to_path_buf(),
            pid,
          });
        }
        std::result::Result::Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
          let text = files.read_text(path).unwrap_or_default();
          let Some(owner) =
            crate::ascii_number::ascii_number(text.trim()).and_then(|n| u32::try_from(n).ok())
          else {
            return std::result::Result::Err(refused(std::format!(
              "the lock file holds `{}`, not a process id; if no run is going, remove it",
              text.trim()
            )));
          };
          if crate::process_alive::process_alive(owner) || attempt == 1 {
            return std::result::Result::Err(refused(std::format!(
              "another run holds the lock (process {owner}); the gates edit source files in place, so two must not overlap"
            )));
          }
          files
            .remove_file(path)
            .map_err(|error| refused(error.to_string()))?;
        }
        std::result::Result::Err(error) => {
          return std::result::Result::Err(refused(error.to_string()));
        }
      }
    }
    std::result::Result::Err(refused(std::string::String::from(
      "could not take the lock",
    )))
  }
}

impl std::ops::Drop for RunLock<'_> {
  fn drop(&mut self) {
    if self
      .files
      .read_text(&self.path)
      .is_ok_and(|text| text.trim() == self.pid.to_string())
    {
      let _ = self.files.remove_file(&self.path);
    }
  }
}

#[cfg(test)]
mod tests {
  /// Where the lock is taken: below a directory that does not exist yet.
  const LOCK: &str = "/r/nested/run.lock";

  #[test]
  fn a_lock_holds_our_pid_blocks_a_second_taker_and_is_released_on_drop() {
    // Test: acquiring creates the file (and its missing directory) holding our pid with mode 0600; a second acquire
    // while it is held is `Refused` naming this process; after the first guard is dropped the file is gone and a
    // new acquire succeeds.
    // Justification: this is the whole contract: exclusion, and release without a manual step.
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let path = std::path::Path::new(LOCK);
    let first = super::RunLock::acquire(port, path).unwrap_or_else(|error| std::panic!("{error}"));
    std::assert_eq!(
      port.read_text(path).unwrap_or_default(),
      std::process::id().to_string()
    );
    std::assert_eq!(files.mode_of(path).unwrap_or(0), 0o600);
    match super::RunLock::acquire(port, path) {
      std::result::Result::Err(crate::mutate_error::MutateError::Refused { reason, .. }) => {
        std::assert!(reason.contains(&std::process::id().to_string()), "{reason}");
      }
      other => std::panic!("expected Refused, got {other:?}"),
    }
    drop(first);
    std::assert!(port.kind(path).is_err());
    std::assert!(super::RunLock::acquire(port, path).is_ok());
  }

  #[test]
  fn a_lock_whose_owner_is_gone_is_replaced_and_one_that_is_not_a_pid_refuses() {
    // Test: a lock file naming a pid that has exited (written with a trailing line break, as an editor would) is replaced by ours; a lock file with text that is not a pid
    // (and an empty one) refuses and says to remove it if no run is going.
    // Justification: a killed run must not wedge the gates forever, and a half-written lock must not be stolen.
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let path = std::path::Path::new(LOCK);
    let mut child = std::process::Command::new("true")
      .spawn()
      .unwrap_or_else(|error| std::panic!("{error}"));
    let dead = child.id();
    std::assert!(child.wait().is_ok());
    files.put_file(path, std::format!("{dead}\n"));
    let taken = super::RunLock::acquire(port, path).unwrap_or_else(|error| std::panic!("{error}"));
    std::assert_eq!(
      port.read_text(path).unwrap_or_default(),
      std::process::id().to_string()
    );
    drop(taken);
    for junk in ["not a pid", ""] {
      files.put_file(path, junk);
      match super::RunLock::acquire(port, path) {
        std::result::Result::Err(crate::mutate_error::MutateError::Refused { reason, .. }) => {
          std::assert!(reason.contains("not a process id"), "{reason}");
        }
        other => std::panic!("expected Refused for {junk:?}, got {other:?}"),
      }
    }
  }

  #[test]
  fn dropping_does_not_remove_a_lock_that_someone_else_now_holds() {
    // Test: if the file was replaced by another pid's lock while ours was held, dropping our guard leaves it alone.
    // Justification: release must never delete another run's lock.
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let path = std::path::Path::new(LOCK);
    let ours = super::RunLock::acquire(port, path).unwrap_or_else(|error| std::panic!("{error}"));
    files.put_file(path, "1");
    drop(ours);
    std::assert_eq!(port.read_text(path).unwrap_or_default(), "1");
  }
}
