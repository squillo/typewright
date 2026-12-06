//! `receipt_gate_clear`: before a receipt is written or checked, is it safe to look at the tree at all?
//!
//! A mutation may still be live in a source file (a journal entry is pending: a run was killed between the edit and
//! the restore), or another run may be going right now and editing files in place. Either way a measurement of the
//! tree measures a mutant, so both verbs ask first, before anything is read or measured. The journal is checked FIRST
//! (`pending_command`: an unreadable journal counts as pending, because a tool that cannot tell must not say clean),
//! and only then is the run lock taken (`RunLock::acquire`, the one policy that decides "is a run live", which creates
//! the git-ignored `.gate/run.lock`). The lock is returned as a guard, so a verb holds it for its whole length and the
//! tree cannot be edited under it; dropping it releases it. Either refusal is `Pending`, alone, with the lines to print.
//!
//! Revision History
//! - 2026-11-06T19:49:55Z @AI(typewright-v1 P14 phase 5): NEW (lane L4).
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The run lock if no mutation is pending and no run is live, or the `Pending` problem saying why not.
pub fn receipt_gate_clear(
  settings: &crate::run_settings::RunSettings,
) -> std::result::Result<crate::run_lock::RunLock, crate::receipt_problem::ReceiptProblem> {
  let (exit, lines) = crate::pending_command::pending_command(&settings.journal);
  if exit != crate::gate_exit::GateExit::Ok {
    return std::result::Result::Err(crate::receipt_problem::ReceiptProblem::Pending { lines });
  }
  crate::run_lock::RunLock::acquire(&settings.lock).map_err(|error| {
    crate::receipt_problem::ReceiptProblem::Pending {
      lines: std::vec![error.to_string()],
    }
  })
}

#[cfg(test)]
mod tests {
  /// Settings for a scratch repository: a fresh directory, nothing in it yet.
  fn settings(name: &str) -> crate::run_settings::RunSettings {
    let dir = crate::checkout_temp_dir::checkout_temp_dir()
      .join(std::format!("typewright-mutate-receipt-gate-clear-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    crate::run_settings::RunSettings {
      repository: dir.clone(),
      ledger: dir.join(".gate").join("ledger"),
      journal: dir.join(".gate").join("journal"),
      output: dir.join("target").join("mutation"),
      lock: dir.join(".gate").join("run.lock"),
      timeout: std::time::Duration::from_secs(1),
      reverify: 0,
      instrument: crate::key::Key::of(b"instrument"),
      environment: std::vec::Vec::new(),
      now_seconds: 0,
    }
  }

  /// The lines of a `Pending` refusal, and its exit code; anything else fails the test.
  fn pending(
    result: std::result::Result<crate::run_lock::RunLock, crate::receipt_problem::ReceiptProblem>,
  ) -> (std::vec::Vec<std::string::String>, i32) {
    match result {
      std::result::Result::Err(problem) => match problem.clone() {
        crate::receipt_problem::ReceiptProblem::Pending { lines } => (lines, problem.exit().code()),
        other => std::panic!("expected Pending, got {other:?}"),
      },
      std::result::Result::Ok(lock) => std::panic!("expected Pending, got the lock {lock:?}"),
    }
  }

  #[test]
  fn a_clean_repository_gives_the_run_lock_and_dropping_it_releases_it() {
    // Test: with no journal and no lock, the lock comes back and `.gate/run.lock` exists while it is held; once
    // it is dropped the file is gone and the lock can be had again.
    // Justification: the verbs hold this guard for their whole length so no run can start under a measurement;
    // a guard that did not release would wedge every later run until someone removed the file by hand.
    let settings = settings("clean");
    let held =
      super::receipt_gate_clear(&settings).unwrap_or_else(|problem| std::panic!("{problem}"));
    std::assert!(settings.lock.is_file());
    drop(held);
    std::assert!(!settings.lock.exists());
    std::assert!(super::receipt_gate_clear(&settings).is_ok());
  }

  #[test]
  fn a_pending_journal_entry_is_pending_with_its_lines_and_takes_no_lock() {
    // Test: a journal entry written and never removed gives `Pending` (exit 6) whose line names the file that may
    // hold a mutation, the entry's id and `recover`, and no lock file is created.
    // Justification: a mutation that may still be in a source file makes every measurement a measurement of a
    // mutant; the refusal must say which file and what to do, and must come before anything is locked.
    let settings = settings("pending");
    let id = crate::journal_write::journal_write(
      &settings.journal,
      std::path::Path::new("/some/file.rs"),
      b"original",
    )
    .unwrap_or_default();
    std::assert!(!id.is_empty());
    let (lines, code) = pending(super::receipt_gate_clear(&settings));
    std::assert_eq!(code, 6);
    std::assert!(
      lines.iter().any(|line| line.contains("/some/file.rs")
        && line.contains(&id)
        && line.contains("recover")),
      "{lines:?}"
    );
    std::assert!(!settings.lock.exists());
  }

  #[test]
  fn a_journal_that_cannot_be_read_is_pending_too() {
    // Test: a journal holding a `.target` file with no `.orig` beside it gives `Pending` (exit 6) saying the
    // journal cannot be read, and no lock file is created.
    // Justification: a tool that cannot tell whether a mutation is live must not say clean, so an unreadable
    // journal is as much a refusal as a pending entry.
    let settings = settings("unreadable");
    std::assert!(std::fs::create_dir_all(&settings.journal).is_ok());
    std::assert!(std::fs::write(settings.journal.join("9-9.target"), "/x").is_ok());
    let (lines, code) = pending(super::receipt_gate_clear(&settings));
    std::assert_eq!(code, 6);
    std::assert!(
      lines.iter().any(|line| line.contains("cannot be read")),
      "{lines:?}"
    );
    std::assert!(!settings.lock.exists());
  }

  #[test]
  fn a_lock_held_by_this_live_process_is_pending() {
    // Test: with the run lock already held by this (live) process, the call gives `Pending` (exit 6) whose line
    // names this process as the holder; once the holder is dropped the call succeeds.
    // Justification: a run that is going now is editing files in place, so a measurement taken beside it is torn;
    // the lock is the one place that decides it, and a held lock must refuse, not be waited for or stolen.
    let settings = settings("held");
    let holder = crate::run_lock::RunLock::acquire(&settings.lock)
      .unwrap_or_else(|error| std::panic!("{error}"));
    let (lines, code) = pending(super::receipt_gate_clear(&settings));
    std::assert_eq!(code, 6);
    std::assert!(
      lines
        .iter()
        .any(|line| line.contains(&std::process::id().to_string())),
      "{lines:?}"
    );
    drop(holder);
    std::assert!(super::receipt_gate_clear(&settings).is_ok());
  }
}
