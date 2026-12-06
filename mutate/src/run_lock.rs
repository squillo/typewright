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

/// A held lock. Dropping it releases it.
#[derive(Debug)]
pub struct RunLock {
  path: std::path::PathBuf,
  pid: u32,
}

impl RunLock {
  /// Takes the lock at `path`, or says who holds it.
  pub fn acquire(
    path: &std::path::Path,
  ) -> std::result::Result<RunLock, crate::mutate_error::MutateError> {
    let shown = path.display().to_string();
    let refused = |reason: std::string::String| crate::mutate_error::MutateError::Refused {
      path: shown.clone(),
      reason,
    };
    if let std::option::Option::Some(parent) = path.parent() {
      std::fs::create_dir_all(parent).map_err(|error| refused(error.to_string()))?;
    }
    let pid = std::process::id();
    for attempt in 0..2 {
      let mut options = std::fs::OpenOptions::new();
      options.write(true).create_new(true);
      std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
      match options.open(path) {
        std::result::Result::Ok(mut file) => {
          std::io::Write::write_all(&mut file, pid.to_string().as_bytes())
            .map_err(|error| refused(error.to_string()))?;
          return std::result::Result::Ok(RunLock {
            path: path.to_path_buf(),
            pid,
          });
        }
        std::result::Result::Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
          let text = std::fs::read_to_string(path).unwrap_or_default();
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
          std::fs::remove_file(path).map_err(|error| refused(error.to_string()))?;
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

impl std::ops::Drop for RunLock {
  fn drop(&mut self) {
    if std::fs::read_to_string(&self.path).is_ok_and(|text| text.trim() == self.pid.to_string()) {
      let _ = std::fs::remove_file(&self.path);
    }
  }
}

#[cfg(test)]
mod tests {
  fn lock_path(name: &str) -> std::path::PathBuf {
    let dir = crate::checkout_temp_dir::checkout_temp_dir()
      .join(std::format!("typewright-mutate-run-lock-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    dir.join("nested").join("run.lock")
  }

  #[test]
  fn a_lock_holds_our_pid_blocks_a_second_taker_and_is_released_on_drop() {
    // Test: acquiring creates the file (and its missing directory) holding our pid with mode 0600; a second acquire
    // while it is held is `Refused` naming this process; after the first guard is dropped the file is gone and a
    // new acquire succeeds.
    // Justification: this is the whole contract: exclusion, and release without a manual step.
    let path = lock_path("held");
    let first = super::RunLock::acquire(&path).unwrap_or_else(|error| std::panic!("{error}"));
    std::assert_eq!(
      std::fs::read_to_string(&path).unwrap_or_default(),
      std::process::id().to_string()
    );
    std::assert_eq!(
      std::fs::metadata(&path)
        .map(|m| std::os::unix::fs::PermissionsExt::mode(&m.permissions()) & 0o777)
        .unwrap_or(0),
      0o600
    );
    match super::RunLock::acquire(&path) {
      std::result::Result::Err(crate::mutate_error::MutateError::Refused { reason, .. }) => {
        std::assert!(reason.contains(&std::process::id().to_string()), "{reason}");
      }
      other => std::panic!("expected Refused, got {other:?}"),
    }
    drop(first);
    std::assert!(!path.exists());
    std::assert!(super::RunLock::acquire(&path).is_ok());
  }

  #[test]
  fn a_lock_whose_owner_is_gone_is_replaced_and_one_that_is_not_a_pid_refuses() {
    // Test: a lock file naming a pid that has exited (written with a trailing line break, as an editor would) is replaced by ours; a lock file with text that is not a pid
    // (and an empty one) refuses and says to remove it if no run is going.
    // Justification: a killed run must not wedge the gates forever, and a half-written lock must not be stolen.
    let path = lock_path("stale");
    let mut child = std::process::Command::new("true")
      .spawn()
      .unwrap_or_else(|error| std::panic!("{error}"));
    let dead = child.id();
    std::assert!(child.wait().is_ok());
    std::assert!(std::fs::create_dir_all(path.parent().unwrap_or(&path)).is_ok());
    std::assert!(std::fs::write(&path, std::format!("{dead}\n")).is_ok());
    let taken = super::RunLock::acquire(&path).unwrap_or_else(|error| std::panic!("{error}"));
    std::assert_eq!(
      std::fs::read_to_string(&path).unwrap_or_default(),
      std::process::id().to_string()
    );
    drop(taken);
    for junk in ["not a pid", ""] {
      std::assert!(std::fs::write(&path, junk).is_ok());
      match super::RunLock::acquire(&path) {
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
    let path = lock_path("foreign");
    let ours = super::RunLock::acquire(&path).unwrap_or_else(|error| std::panic!("{error}"));
    std::assert!(std::fs::write(&path, "1").is_ok());
    drop(ours);
    std::assert_eq!(std::fs::read_to_string(&path).unwrap_or_default(), "1");
  }
}
