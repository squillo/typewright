//! `recover_command`: puts every file in the journal back, and says which.
//!
//! The explicit half of the owner's "journal" ruling (the other half is the refusal in `pending_command`). Nothing is
//! recovered silently at the start of a run: a file is only rewritten when a person (or a script that chose to) asks.
//! A failure to restore is exit 3: a file may STILL hold a mutation.
//!
//! Revision History
//! - 2026-10-28T13:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Restores every journalled file under `journal`.
pub fn recover_command(
  journal: &std::path::Path,
) -> (
  crate::gate_exit::GateExit,
  std::vec::Vec<std::string::String>,
) {
  match crate::journal_recover::journal_recover(journal) {
    std::result::Result::Ok(files) if files.is_empty() => (
      crate::gate_exit::GateExit::Ok,
      std::vec![std::string::String::from(
        "nothing to recover: no journal entry is pending"
      )],
    ),
    std::result::Result::Ok(files) => (
      crate::gate_exit::GateExit::Ok,
      files
        .iter()
        .map(|file| std::format!("restored {}", file.display()))
        .collect(),
    ),
    std::result::Result::Err(error) => (
      crate::gate_exit::GateExit::RestoreFailed,
      std::vec![std::format!("{error}")],
    ),
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_mutated_file_is_put_back_and_named_and_a_second_recover_has_nothing_to_do() {
    // Test: a file left mutated with its journal entry is restored byte for byte, the line says `restored <file>`,
    // the exit is 0, and `pending_command` is clean afterwards; recovering again says nothing was pending.
    // Justification: the end-to-end of the recovery path, through the same commands a person runs.
    let dir =
      crate::checkout_temp_dir::checkout_temp_dir().join("typewright-mutate-recover-command");
    let _ = std::fs::remove_dir_all(&dir);
    let file = dir.join("victim.rs");
    let journal = dir.join("journal");
    std::assert!(std::fs::create_dir_all(&dir).is_ok());
    std::assert!(std::fs::write(&file, "the original").is_ok());
    std::assert!(crate::journal_write::journal_write(&journal, &file, b"the original").is_ok());
    std::assert!(std::fs::write(&file, "the MUTATED text").is_ok());
    let (exit, lines) = super::recover_command(&journal);
    std::assert_eq!(exit, crate::gate_exit::GateExit::Ok);
    std::assert_eq!(lines, [std::format!("restored {}", file.display())]);
    std::assert_eq!(
      std::fs::read_to_string(&file).unwrap_or_default(),
      "the original"
    );
    std::assert_eq!(
      crate::pending_command::pending_command(&journal).0,
      crate::gate_exit::GateExit::Ok
    );
    let (exit, lines) = super::recover_command(&journal);
    std::assert_eq!(exit, crate::gate_exit::GateExit::Ok);
    std::assert!(lines[0].starts_with("nothing to recover"), "{lines:?}");
  }

  #[test]
  fn a_restore_that_fails_is_exit_3() {
    // Test: an entry whose recorded target is a directory (so it cannot be rewritten) gives exit 3 and the error text.
    // Justification: a file that may still be mutated must never look recovered.
    let dir =
      crate::checkout_temp_dir::checkout_temp_dir().join("typewright-mutate-recover-command-fail");
    let _ = std::fs::remove_dir_all(&dir);
    let target = dir.join("a-directory");
    std::assert!(std::fs::create_dir_all(&target).is_ok());
    std::assert!(crate::journal_write::journal_write(&dir.join("journal"), &target, b"x").is_ok());
    let (exit, lines) = super::recover_command(&dir.join("journal"));
    std::assert_eq!(exit, crate::gate_exit::GateExit::RestoreFailed);
    std::assert!(lines[0].contains("NOT restored"), "{lines:?}");
  }
}
