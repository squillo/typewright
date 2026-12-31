//! `ledger_put`: writes one record, atomically, with no lock.
//!
//! The write is a temporary file in the record's own directory followed by ONE `rename` onto the final name. The
//! rename is the single commit point (the design book ch15 §10: work lock-free, coordinate once at the commit): a
//! reader sees the whole record or none of it, so there is no torn record to handle and nothing to lock. Two
//! writers of the SAME key write identical content, and one rename wins harmlessly; writers of different keys never
//! touch the same file. The temporary name carries the key, the process id, the time and a counter, so no two
//! writers share one.
//!
//! The directories are created `0700` and the file `0600`: the ledger holds hashes, labels and test names and no
//! secret, but it steers what a push is told was measured, so it is the owner's alone.
//!
//! A record that `record_encode` refuses is not written, and nothing is created for it (the refusal comes first).
//!
//! Revision History
//! - 2026-10-28T00:20:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): creates the directory owner-only, the temporary with `create_new` at 0600, and renames it into place through the file port; its tests run on `MemoryFiles`, sixteen threads at once.

/// Distinguishes two temporary files made by one process in the same nanosecond.
static SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Writes `record` under the ledger directory `root`.
pub fn ledger_put(
  files: &dyn crate::files_port::FilesPort,
  root: &std::path::Path,
  record: &crate::ledger_record::LedgerRecord,
) -> std::result::Result<(), crate::mutate_error::MutateError> {
  let path = crate::ledger_path::ledger_path(root, &record.key);
  let shown = path.display().to_string();
  let text = crate::record_encode::record_encode(record).map_err(|reason| {
    crate::mutate_error::MutateError::Refused {
      path: shown.clone(),
      reason,
    }
  })?;
  let write_failed = |error: std::io::Error| crate::mutate_error::MutateError::Write {
    path: shown.clone(),
    reason: error.to_string(),
  };
  let directory = path
    .parent()
    .ok_or_else(|| crate::mutate_error::MutateError::Refused {
      path: shown.clone(),
      reason: std::string::String::from("the record path has no directory"),
    })?;
  files.create_dirs(directory, 0o700).map_err(write_failed)?;
  let nanos = std::time::SystemTime::now()
    .duration_since(std::time::UNIX_EPOCH)
    .map(|elapsed| elapsed.as_nanos())
    .unwrap_or_default();
  let temporary = directory.join(std::format!(
    ".{}.{}.{nanos}.{}.tmp",
    record.key.as_str(),
    std::process::id(),
    SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
  ));
  let outcome = files
    .create_new(&temporary, text.as_bytes(), 0o600)
    .and_then(|()| files.rename(&temporary, &path));
  if let std::result::Result::Err(error) = outcome {
    let _ = files.remove_file(&temporary);
    return std::result::Result::Err(write_failed(error));
  }
  std::result::Result::Ok(())
}

#[cfg(test)]
mod tests {
  /// Where the ledger is, in memory.
  const LEDGER: &str = "/ledger";

  fn record(seed: &str) -> crate::ledger_record::LedgerRecord {
    crate::ledger_record::LedgerRecord {
      key: crate::key::Key::of(seed.as_bytes()),
      base: crate::key::Key::of(b"base"),
      label: std::format!("label {seed}"),
      tests: std::vec![std::format!("tests::{seed}")],
      unix_seconds: 5,
    }
  }

  fn files_in(
    files: &dyn crate::files_port::FilesPort,
    directory: &std::path::Path,
  ) -> std::vec::Vec<std::string::String> {
    let mut names: std::vec::Vec<std::string::String> = files
      .names(directory)
      .unwrap_or_default()
      .into_iter()
      .map(|item| item.to_string_lossy().into_owned())
      .collect();
    names.sort();
    names
  }

  #[test]
  fn a_record_lands_whole_under_its_key_with_private_modes_and_no_temporary_left() {
    // Test: after a put the file `v1/<2>/<key>` holds exactly the encoded text, its directories are `0700` and
    // the file `0600`, and the record's directory holds nothing but that file.
    // Justification: the content is what `ledger_get` verifies; the modes keep the ledger the owner's; a leftover
    // temporary would be litter that a prune would have to know about.
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let dir = std::path::Path::new(LEDGER);
    let one = record("one");
    std::assert_eq!(
      super::ledger_put(port, dir, &one),
      std::result::Result::Ok(())
    );
    let path = crate::ledger_path::ledger_path(dir, &one.key);
    std::assert_eq!(
      port.read_text(&path).unwrap_or_default(),
      crate::record_encode::record_encode(&one).unwrap_or_default()
    );
    let mode = |p: &std::path::Path| files.mode_of(p).unwrap_or(0);
    std::assert_eq!(mode(&path), 0o600);
    std::assert_eq!(mode(path.parent().unwrap_or(dir)), 0o700);
    std::assert_eq!(mode(&dir.join("v1")), 0o700);
    std::assert_eq!(
      files_in(port, path.parent().unwrap_or(dir)),
      [one.key.as_str().to_string()]
    );
  }

  #[test]
  fn putting_the_same_record_twice_changes_nothing() {
    // Test: a second put of an identical record succeeds and leaves one file with the same content.
    // Justification: a resumed run may record a kill it already recorded; that must be harmless.
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let dir = std::path::Path::new(LEDGER);
    let one = record("one");
    std::assert!(super::ledger_put(port, dir, &one).is_ok());
    std::assert!(super::ledger_put(port, dir, &one).is_ok());
    let path = crate::ledger_path::ledger_path(dir, &one.key);
    std::assert_eq!(files_in(port, path.parent().unwrap_or(dir)).len(), 1);
    std::assert_eq!(
      crate::ledger_get::ledger_get(port, dir, &one.key),
      crate::lookup::Lookup::Hit(one)
    );
  }

  #[test]
  fn sixteen_writers_of_one_key_and_of_sixteen_keys_leave_only_whole_valid_records() {
    // Test: 16 threads put the same key at once, then 16 threads put 16 different keys at once: every put
    // succeeds, every key reads back as a hit, and no temporary file is left anywhere.
    // Justification: the claim is "atomic and lock-free"; concurrency is what could break it.
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let dir = std::path::Path::new(LEDGER);
    let shared = record("shared");
    let results: std::vec::Vec<_> = std::thread::scope(|scope| {
      let handles: std::vec::Vec<_> = (0..16)
        .map(|_| scope.spawn(|| super::ledger_put(port, dir, &shared)))
        .collect();
      handles.into_iter().map(|handle| handle.join()).collect()
    });
    std::assert!(
      results
        .iter()
        .all(|result| matches!(result, std::result::Result::Ok(std::result::Result::Ok(()))))
    );
    std::assert_eq!(
      crate::ledger_get::ledger_get(port, dir, &shared.key),
      crate::lookup::Lookup::Hit(shared.clone())
    );
    let many: std::vec::Vec<crate::ledger_record::LedgerRecord> =
      (0..16).map(|n| record(&std::format!("many-{n}"))).collect();
    let outcomes: std::vec::Vec<_> = std::thread::scope(|scope| {
      let handles: std::vec::Vec<_> = many
        .iter()
        .map(|each| scope.spawn(|| super::ledger_put(port, dir, each)))
        .collect();
      handles.into_iter().map(|handle| handle.join()).collect()
    });
    std::assert!(
      outcomes
        .iter()
        .all(|result| matches!(result, std::result::Result::Ok(std::result::Result::Ok(()))))
    );
    for each in &many {
      std::assert_eq!(
        crate::ledger_get::ledger_get(port, dir, &each.key),
        crate::lookup::Lookup::Hit(each.clone())
      );
    }
    let shards = dir.join("v1");
    let temporaries = port
      .names(&shards)
      .map(|listing| {
        listing
          .into_iter()
          .flat_map(|shard| files_in(port, &shards.join(shard)))
          .filter(|name| name.ends_with(".tmp"))
          .count()
      })
      .unwrap_or(usize::MAX);
    std::assert_eq!(temporaries, 0);
  }

  #[test]
  fn a_record_that_cannot_be_read_back_is_refused_and_nothing_is_created() {
    // Test: a record with no tests is `Refused`, and the ledger directory does not exist afterwards.
    // Justification: the refusal comes before any file work, so a refused record leaves no trace.
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let dir = std::path::Path::new(LEDGER);
    let mut bad = record("bad");
    bad.tests = std::vec::Vec::new();
    match super::ledger_put(port, dir, &bad) {
      std::result::Result::Err(crate::mutate_error::MutateError::Refused { .. }) => {}
      other => std::panic!("expected Refused, got {other:?}"),
    }
    std::assert!(port.kind(dir).is_err());
  }

  #[test]
  fn a_ledger_root_that_is_a_file_is_a_write_error_not_a_panic() {
    // Test: when the ledger directory's path is occupied by a regular file, the put returns `Write`.
    // Justification: a full disk or a bad path must be an error the run can report.
    let files = crate::memory_files::MemoryFiles::new();
    let dir = std::path::Path::new(LEDGER);
    files.put_file(dir, b"not a directory");
    match super::ledger_put(&files, dir, &record("x")) {
      std::result::Result::Err(crate::mutate_error::MutateError::Write { .. }) => {}
      other => std::panic!("expected Write, got {other:?}"),
    }
  }

  #[test]
  fn a_write_that_fails_after_the_temporary_exists_removes_it_and_reports_the_error() {
    // Test: with a DIRECTORY already sitting where the record belongs, the final rename fails; the put returns
    // `Write`, and the record's directory holds only that directory, with no `.tmp` file left behind.
    // Justification: the failure path is the one that can leave litter, and nothing else exercises it. A leftover
    // temporary per failed put would accumulate in the ledger without a word.
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let dir = std::path::Path::new(LEDGER);
    let one = record("one");
    let path = crate::ledger_path::ledger_path(dir, &one.key);
    files.put_dir(&path);
    match super::ledger_put(port, dir, &one) {
      std::result::Result::Err(crate::mutate_error::MutateError::Write { .. }) => {}
      other => std::panic!("expected Write, got {other:?}"),
    }
    std::assert_eq!(
      files_in(port, path.parent().unwrap_or(dir)),
      [one.key.as_str().to_string()]
    );
  }
}
