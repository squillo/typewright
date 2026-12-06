//! `journal_entries_for`: the journal entries for the given ids, in id order, each read whole.
//!
//! Split out of `journal_pending` so the ORDERING is testable. A directory listing comes back in whatever order the
//! filesystem chooses (observed here: it changes from run to run, because the ids contain a process id and a
//! timestamp), so a test that wrote entries and read them back could not tell a sorted result from a lucky one.
//! This function takes the ids as a caller-chosen `Vec`, so a test can hand it them out of order.
//!
//! An id's `.target` file must exist and name a non-empty path, and its `.orig` MUST exist (it is written first):
//! a `.target` without an `.orig` is a corrupted journal and an error, not something to skip, because skipping would
//! hide a file that may still be mutated.
//!
//! Revision History
//! - 2026-10-26T12:10:00Z @AI(typewright-v1 P14 phase 2): NEW, extracted from `journal_pending` (mutant `JP01`, "entries are not
//!   ordered", was killed or survived depending on the order the filesystem listed two files in).
//! - 2026-10-26T13:35:00Z @AI(typewright-v1 P14 phase 2): the empty-recorded-path test now lives here (it was in `journal_pending`; the killer audit showed mutant `JP02` of this file was killed by no test of this file).
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The entries for `ids` in `directory`, ordered by id.
pub fn journal_entries_for(
  directory: &std::path::Path,
  mut ids: std::vec::Vec<std::string::String>,
) -> std::result::Result<
  std::vec::Vec<crate::journal_entry::JournalEntry>,
  crate::mutate_error::MutateError,
> {
  let unusable = |path: &std::path::Path, reason: std::string::String| {
    crate::mutate_error::MutateError::Journal {
      path: path.display().to_string(),
      reason,
    }
  };
  ids.sort();
  let mut entries = std::vec::Vec::new();
  for id in ids {
    let target_file = directory.join(std::format!("{id}.target"));
    let orig_file = directory.join(std::format!("{id}.orig"));
    let target = std::fs::read_to_string(&target_file)
      .map_err(|error| unusable(&target_file, error.to_string()))?;
    if target.is_empty() {
      return std::result::Result::Err(unusable(
        &target_file,
        std::string::String::from("the recorded path is empty"),
      ));
    }
    let original = std::fs::read(&orig_file).map_err(|error| {
      unusable(
        &orig_file,
        std::format!("the entry's original bytes are missing: {error}"),
      )
    })?;
    entries.push(crate::journal_entry::JournalEntry {
      id,
      target: std::path::PathBuf::from(target),
      original,
    });
  }
  std::result::Result::Ok(entries)
}

#[cfg(test)]
mod tests {
  #[test]
  fn ids_given_out_of_order_come_back_in_id_order_whatever_order_they_were_written_in() {
    // Test: three entries are written under the ids `c`, `a`, `b` (in that order), then asked for as
    // `["c", "a", "b"]`; the result is a, b, c with each entry's own path and bytes.
    // Justification: this is the ordering contract, tested without a filesystem listing in the way. Removing the
    // sort leaves the caller's order (c, a, b), which this catches on every run and every filesystem.
    let dir =
      crate::checkout_temp_dir::checkout_temp_dir().join("typewright-mutate-entries-for-order");
    let _ = std::fs::remove_dir_all(&dir);
    std::assert!(std::fs::create_dir_all(&dir).is_ok());
    for (id, path, bytes) in [
      ("c", "/c.rs", "C"),
      ("a", "/a.rs", "A"),
      ("b", "/b.rs", "B"),
    ] {
      std::assert!(std::fs::write(dir.join(std::format!("{id}.target")), path).is_ok());
      std::assert!(std::fs::write(dir.join(std::format!("{id}.orig")), bytes).is_ok());
    }
    let ids = std::vec!["c".to_string(), "a".to_string(), "b".to_string()];
    let found = super::journal_entries_for(&dir, ids).unwrap_or_default();
    let order: std::vec::Vec<(&str, std::path::PathBuf, std::vec::Vec<u8>)> = found
      .iter()
      .map(|entry| {
        (
          entry.id.as_str(),
          entry.target.clone(),
          entry.original.clone(),
        )
      })
      .collect();
    std::assert_eq!(
      order,
      std::vec![
        ("a", std::path::PathBuf::from("/a.rs"), b"A".to_vec()),
        ("b", std::path::PathBuf::from("/b.rs"), b"B".to_vec()),
        ("c", std::path::PathBuf::from("/c.rs"), b"C".to_vec()),
      ]
    );
  }

  #[test]
  fn no_ids_give_no_entries_and_an_id_with_no_files_is_an_error() {
    // Test: an empty id list is empty; an id whose `.target` does not exist is a `Journal` error naming it.
    // Justification: the caller lists ids from the directory, but the files can vanish between the listing and
    // the read; that must be an error, never a silently shorter result.
    let dir =
      crate::checkout_temp_dir::checkout_temp_dir().join("typewright-mutate-entries-for-empty");
    let _ = std::fs::remove_dir_all(&dir);
    std::assert!(std::fs::create_dir_all(&dir).is_ok());
    std::assert_eq!(
      super::journal_entries_for(&dir, std::vec::Vec::new()),
      std::result::Result::Ok(std::vec::Vec::new())
    );
    match super::journal_entries_for(&dir, std::vec!["gone".to_string()]) {
      std::result::Result::Err(crate::mutate_error::MutateError::Journal { path, .. }) => {
        std::assert!(path.ends_with("gone.target"), "{path}");
      }
      other => std::panic!("expected a Journal error, got {other:?}"),
    }
  }

  #[test]
  fn an_empty_recorded_path_is_an_error_not_a_file_to_write() {
    // Test: an id whose `.target` file is empty (its `.orig` present) is a `Journal` error naming that file and
    // saying the path is empty.
    // Justification: recovery writes bytes to the recorded path; an empty one must never be turned into a write.
    let dir = crate::checkout_temp_dir::checkout_temp_dir()
      .join("typewright-mutate-entries-for-empty-path");
    let _ = std::fs::remove_dir_all(&dir);
    std::assert!(std::fs::create_dir_all(&dir).is_ok());
    std::assert!(std::fs::write(dir.join("5-5.target"), "").is_ok());
    std::assert!(std::fs::write(dir.join("5-5.orig"), b"x").is_ok());
    match super::journal_entries_for(&dir, std::vec!["5-5".to_string()]) {
      std::result::Result::Err(crate::mutate_error::MutateError::Journal { path, reason }) => {
        std::assert!(path.ends_with("5-5.target"), "{path}");
        std::assert!(reason.contains("empty"), "{reason}");
      }
      other => std::panic!("expected a Journal error, got {other:?}"),
    }
  }
}
