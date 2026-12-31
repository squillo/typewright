//! `journal_write`: records a file's original bytes BEFORE it is edited.
//!
//! Two files per entry, `<id>.orig` (the bytes) then `<id>.target` (the path). Each is written to a temporary name
//! and renamed, which is atomic, and the `.target` goes LAST: an entry exists only once its `.target` does, so a
//! crash while writing never leaves a half-entry that recovery could act on (a torn path would make recovery
//! write a file somewhere it should not).
//!
//! Revision History
//! - 2026-10-26T08:30:00Z @AI(typewright-v1 P14 phase 2): NEW.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): creates the directory, writes each temporary and renames it into place through the file port; its tests run on `MemoryFiles`.

/// Writes the journal entry for `target` (whose current bytes are `original`) in `directory` and returns its id.
pub fn journal_write(
  files: &dyn crate::files_port::FilesPort,
  directory: &std::path::Path,
  target: &std::path::Path,
  original: &[u8],
) -> std::result::Result<std::string::String, crate::mutate_error::MutateError> {
  let fail =
    |path: &std::path::Path, error: std::io::Error| crate::mutate_error::MutateError::Journal {
      path: path.display().to_string(),
      reason: error.to_string(),
    };
  files
    .create_dirs(directory, 0o777)
    .map_err(|error| fail(directory, error))?;
  let target_text = target
    .to_str()
    .ok_or_else(|| crate::mutate_error::MutateError::Journal {
      path: target.display().to_string(),
      reason: std::string::String::from("the path is not UTF-8, so it cannot be recorded"),
    })?;
  let nanos = std::time::SystemTime::now()
    .duration_since(std::time::UNIX_EPOCH)
    .map_or(0, |elapsed| elapsed.as_nanos());
  let id = std::format!("{}-{nanos}", std::process::id());
  for (suffix, bytes) in [("orig", original), ("target", target_text.as_bytes())] {
    let temporary = directory.join(std::format!("{id}.{suffix}.tmp"));
    let finished = directory.join(std::format!("{id}.{suffix}"));
    files
      .write(&temporary, bytes)
      .map_err(|error| fail(&temporary, error))?;
    files
      .rename(&temporary, &finished)
      .map_err(|error| fail(&finished, error))?;
  }
  std::result::Result::Ok(id)
}

#[cfg(test)]
mod tests {
  /// The names in `dir`, as text.
  fn names(
    port: &dyn crate::files_port::FilesPort,
    dir: &std::path::Path,
  ) -> std::vec::Vec<std::string::String> {
    port
      .names(dir)
      .unwrap_or_default()
      .iter()
      .map(|name| name.to_string_lossy().into_owned())
      .collect()
  }

  #[test]
  fn an_entry_is_two_complete_files_and_no_temporary_is_left() {
    // Test: after a write, `<id>.orig` holds the bytes, `<id>.target` holds the path text, and nothing ends in
    // `.tmp`.
    // Justification: recovery trusts these two files; a leftover temporary would mean a rename did not happen.
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let dir = std::path::Path::new("/journal");
    let id = super::journal_write(
      port,
      dir,
      std::path::Path::new("/some/file.rs"),
      b"original \xff bytes",
    );
    let id = id.unwrap_or_default();
    std::assert!(!id.is_empty());
    std::assert_eq!(
      port
        .read(&dir.join(std::format!("{id}.orig")))
        .unwrap_or_default(),
      b"original \xff bytes".to_vec()
    );
    std::assert_eq!(
      port
        .read_text(&dir.join(std::format!("{id}.target")))
        .unwrap_or_default(),
      "/some/file.rs"
    );
    let names = names(port, dir);
    std::assert_eq!(names.len(), 2, "{names:?}");
    std::assert!(
      names.iter().all(|name| !name.ends_with(".tmp")),
      "{names:?}"
    );
  }

  #[test]
  fn two_entries_written_in_a_row_have_different_ids() {
    // Test: two writes to one directory give two ids and four files.
    // Justification: a run mutates one file after another; entries must never overwrite each other.
    let files = crate::memory_files::MemoryFiles::new();
    let dir = std::path::Path::new("/journal");
    let first =
      super::journal_write(&files, dir, std::path::Path::new("/a"), b"1").unwrap_or_default();
    let second =
      super::journal_write(&files, dir, std::path::Path::new("/b"), b"2").unwrap_or_default();
    std::assert_ne!(first, second);
    std::assert_eq!(names(&files, dir).len(), 4);
  }
}
