//! `pending_command`: is a mutation possibly still live? Exit 6 if so, 0 if not.
//!
//! A journal entry is written BEFORE a file is edited and removed only after the original bytes are verified back, so
//! an entry that is still there means a run was killed (or crashed) between the two and a source file may still hold
//! a mutation. `verify.sh` calls this first, so a mutation can never be verified or pushed unnoticed. A journal that
//! cannot be read counts as pending: if the tool cannot tell, it must not say "clean".
//!
//! Revision History
//! - 2026-10-28T13:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Whether anything is pending in the journal at `journal`, and the lines to print.
pub fn pending_command(
  journal: &std::path::Path,
) -> (
  crate::gate_exit::GateExit,
  std::vec::Vec<std::string::String>,
) {
  match crate::journal_pending::journal_pending(journal) {
    std::result::Result::Ok(entries) if entries.is_empty() => (
      crate::gate_exit::GateExit::Ok,
      std::vec![std::string::String::from("no journal entry is pending: no file is waiting to be restored")],
    ),
    std::result::Result::Ok(entries) => (
      crate::gate_exit::GateExit::JournalPending,
      entries
        .iter()
        .map(|entry| {
          std::format!(
            "PENDING {} (journal entry {}): a file may still hold a mutation; run `typewright-mutate recover`",
            entry.target.display(),
            entry.id
          )
        })
        .collect(),
    ),
    std::result::Result::Err(error) => (
      crate::gate_exit::GateExit::JournalPending,
      std::vec![std::format!("the journal cannot be read, so a file may still hold a mutation: {error}")],
    ),
  }
}

#[cfg(test)]
mod tests {
  fn journal(name: &str) -> std::path::PathBuf {
    let dir = crate::checkout_temp_dir::checkout_temp_dir()
      .join(std::format!("typewright-mutate-pending-command-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    dir
  }

  #[test]
  fn no_journal_and_an_empty_one_are_clean() {
    // Test: a journal directory that does not exist, and one that exists and is empty, both give exit 0 and the
    // "no journal entry is pending" line.
    // Justification: a machine that has never had a mutation interrupted has no journal at all.
    let missing = journal("missing");
    let (exit, lines) = super::pending_command(&missing);
    std::assert_eq!(exit, crate::gate_exit::GateExit::Ok);
    std::assert!(
      lines[0].starts_with("no journal entry is pending"),
      "{lines:?}"
    );
    std::assert!(std::fs::create_dir_all(&missing).is_ok());
    std::assert_eq!(
      super::pending_command(&missing).0,
      crate::gate_exit::GateExit::Ok
    );
  }

  #[test]
  fn a_pending_entry_is_exit_6_naming_the_file_and_the_remedy_and_a_corrupt_journal_is_too() {
    // Test: an entry written and never removed gives exit 6 and a PENDING line naming the target file and `recover`;
    // a journal with a `.target` but no `.orig` also gives exit 6 (it cannot be read, so it is not "clean").
    // Justification: this is the refusal the owner's "journal" ruling asks `verify.sh` to make.
    let dir = journal("pending");
    let id =
      crate::journal_write::journal_write(&dir, std::path::Path::new("/some/file.rs"), b"original")
        .unwrap_or_default();
    let (exit, lines) = super::pending_command(&dir);
    std::assert_eq!(exit, crate::gate_exit::GateExit::JournalPending);
    std::assert!(
      lines[0].contains("/some/file.rs") && lines[0].contains(&id) && lines[0].contains("recover"),
      "{lines:?}"
    );
    std::assert!(crate::journal_remove::journal_remove(&dir, &id).is_ok());
    std::assert!(std::fs::write(dir.join("9-9.target"), "/x").is_ok());
    let (exit, lines) = super::pending_command(&dir);
    std::assert_eq!(exit, crate::gate_exit::GateExit::JournalPending);
    std::assert!(lines[0].contains("cannot be read"), "{lines:?}");
  }
}
