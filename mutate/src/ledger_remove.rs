//! `ledger_remove`: deletes one record, if it is there.
//!
//! For `prune`, and for a re-verified kill that did not die: a record proven false must not be served again. A
//! record that is already gone is not an error (two runs may both remove it). Only the file is removed; the shard
//! directory stays (it is cheap and the next put reuses it).
//!
//! Revision History
//! - 2026-10-28T11:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): removes the record through the file port; its tests run on `MemoryFiles`.

/// Removes the record for `key` under the ledger directory `root`.
pub fn ledger_remove(
  files: &dyn crate::files_port::FilesPort,
  root: &std::path::Path,
  key: &crate::key::Key,
) -> std::result::Result<(), crate::mutate_error::MutateError> {
  let path = crate::ledger_path::ledger_path(root, key);
  match files.remove_file(&path) {
    std::result::Result::Ok(()) => std::result::Result::Ok(()),
    std::result::Result::Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
      std::result::Result::Ok(())
    }
    std::result::Result::Err(error) => {
      std::result::Result::Err(crate::mutate_error::MutateError::Write {
        path: path.display().to_string(),
        reason: error.to_string(),
      })
    }
  }
}

#[cfg(test)]
mod tests {
  fn record(seed: &str) -> crate::ledger_record::LedgerRecord {
    crate::ledger_record::LedgerRecord {
      key: crate::key::Key::of(seed.as_bytes()),
      base: crate::key::Key::of(b"b"),
      label: "x".to_string(),
      tests: std::vec!["t".to_string()],
      unix_seconds: 1,
    }
  }

  #[test]
  fn a_removed_record_is_a_miss_and_its_neighbour_is_untouched_and_removing_twice_is_fine() {
    // Test: after removing `one`, `ledger_get` says `Miss` for it and still a hit for `two`; removing it again, and
    // removing a key that was never put, both succeed.
    // Justification: a false record must stop being served, only that one, and a race between two removers is harmless.
    let files = crate::memory_files::MemoryFiles::new();
    let dir = std::path::Path::new("/ledger");
    let (one, two) = (record("one"), record("two"));
    std::assert!(crate::ledger_put::ledger_put(&files, dir, &one).is_ok());
    std::assert!(crate::ledger_put::ledger_put(&files, dir, &two).is_ok());
    std::assert_eq!(
      super::ledger_remove(&files, dir, &one.key),
      std::result::Result::Ok(())
    );
    std::assert_eq!(
      crate::ledger_get::ledger_get(&files, dir, &one.key),
      crate::lookup::Lookup::Miss
    );
    std::assert_eq!(
      crate::ledger_get::ledger_get(&files, dir, &two.key),
      crate::lookup::Lookup::Hit(two)
    );
    std::assert_eq!(
      super::ledger_remove(&files, dir, &one.key),
      std::result::Result::Ok(())
    );
    std::assert_eq!(
      super::ledger_remove(&files, dir, &crate::key::Key::of(b"never")),
      std::result::Result::Ok(())
    );
  }

  #[test]
  fn a_record_that_cannot_be_removed_is_a_write_error() {
    // Test: where the record path is a non-empty DIRECTORY, removal fails with `Write` naming the path.
    // Justification: a failure to remove must be visible, because a record that stays is a record that is served.
    let files = crate::memory_files::MemoryFiles::new();
    let dir = std::path::Path::new("/ledger");
    let key = crate::key::Key::of(b"blocked");
    let path = crate::ledger_path::ledger_path(dir, &key);
    files.put_dir(path.join("inside"));
    match super::ledger_remove(&files, dir, &key) {
      std::result::Result::Err(crate::mutate_error::MutateError::Write { path: shown, .. }) => {
        std::assert!(shown.ends_with(key.as_str()), "{shown}");
      }
      other => std::panic!("expected Write, got {other:?}"),
    }
  }
}
