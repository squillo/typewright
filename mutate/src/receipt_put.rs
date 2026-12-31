//! `receipt_put`: writes the receipt's text to its tracked file, atomically.
//!
//! The text is written to a temporary file BESIDE the target (same directory, so the same file system), its mode is
//! set to `0644` explicitly (the receipt is tracked and read by other people and by a fresh clone's checkout: unlike a
//! ledger record, which is `0600`, and unlike a creation mode, which a umask would change), and then ONE `rename`
//! puts it on the final name. The rename is the single commit point (the idiom of `ledger_put`): a reader sees the
//! old receipt or the whole new one, never a torn one, and a symbolic link at the target is replaced by the new file,
//! never followed. If anything fails after the temporary file exists it is removed, so no half-written file is left
//! beside the receipt. No directory is created: a target in a missing directory is a failure, not a request.
//!
//! The temporary name carries the process id, the time and the thread, and is created with `create_new`, so two
//! writers never share one; there is no global counter.
//!
//! Revision History
//! - 2026-11-06T19:49:19Z @AI(typewright-v1 P14 phase 5): NEW (lane L4).
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): creates the temporary with `create_new` at 0600, sets it to 0644 and renames it into place through the file port; its tests run on `MemoryFiles`.

/// A name for a temporary file beside `name` that no other writer uses at the same time.
fn temporary_name(name: &str) -> std::string::String {
  let nanos = std::time::SystemTime::now()
    .duration_since(std::time::UNIX_EPOCH)
    .map_or(0, |elapsed| elapsed.as_nanos());
  let thread: std::string::String = std::format!("{:?}", std::thread::current().id())
    .chars()
    .filter(char::is_ascii_digit)
    .collect();
  std::format!(".{name}.{}.{nanos}.{thread}.tmp", std::process::id())
}

/// Writes `text` as the file `target`, replacing what is there, or says why it could not.
pub fn receipt_put(
  files: &dyn crate::files_port::FilesPort,
  target: &std::path::Path,
  text: &str,
) -> std::result::Result<(), crate::receipt_problem::ReceiptProblem> {
  let shown = target.display().to_string();
  let failed = |reason: std::string::String| crate::receipt_problem::ReceiptProblem::WriteFailed {
    path: shown.clone(),
    reason,
  };
  let (std::option::Option::Some(directory), std::option::Option::Some(name)) = (
    target.parent(),
    target.file_name().and_then(|name| name.to_str()),
  ) else {
    return std::result::Result::Err(failed(std::string::String::from(
      "the target has no directory or no file name that is text",
    )));
  };
  let temporary = directory.join(temporary_name(name));
  // Created new and owner-only until it is complete; a failed create leaves nothing to remove.
  files
    .create_new(&temporary, text.as_bytes(), 0o600)
    .map_err(|error| failed(error.to_string()))?;
  let outcome = files
    .set_mode(&temporary, 0o644)
    .and_then(|()| files.rename(&temporary, target));
  if let std::result::Result::Err(error) = outcome {
    let _ = files.remove_file(&temporary);
    return std::result::Result::Err(failed(error.to_string()));
  }
  std::result::Result::Ok(())
}

#[cfg(test)]
mod tests {
  /// The names in `directory`, sorted.
  fn names(
    files: &dyn crate::files_port::FilesPort,
    directory: &std::path::Path,
  ) -> std::vec::Vec<std::string::String> {
    let mut names: std::vec::Vec<std::string::String> = files
      .names(directory)
      .unwrap_or_default()
      .into_iter()
      .map(|name| name.to_string_lossy().to_string())
      .collect();
    names.sort();
    names
  }

  /// The reason of a `WriteFailed` for `target`; anything else fails the test.
  fn write_failed(
    result: std::result::Result<(), crate::receipt_problem::ReceiptProblem>,
    target: &std::path::Path,
  ) -> std::string::String {
    match result {
      std::result::Result::Err(crate::receipt_problem::ReceiptProblem::WriteFailed {
        path,
        reason,
      }) => {
        std::assert_eq!(path, target.display().to_string());
        reason
      }
      other => std::panic!("expected WriteFailed, got {other:?}"),
    }
  }

  #[test]
  fn a_receipt_is_written_whole_and_reads_back_byte_for_byte() {
    // Test: a multi-line text with tabs, a final line feed and non-ASCII text (about 13 KB) written to a new
    // target reads back as exactly the same bytes.
    // Justification: the receipt is a sealed text whose check covers every byte; a write that changed one byte
    // (a trimmed line feed, a re-encoded character) would make a fresh receipt fail its own check.
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let dir = std::path::Path::new("/whole");
    files.put_dir(dir);
    let target = dir.join("mutation-receipt.txt");
    let text = "gate\tdigest\tmutants-digest.tsv\té\n".repeat(400) + "check 38fe1addf8c2a598\n";
    std::assert!(super::receipt_put(port, &target, &text).is_ok());
    std::assert_eq!(port.read(&target).unwrap_or_default(), text.as_bytes());
  }

  #[test]
  fn an_existing_receipt_is_replaced_and_no_temporary_file_is_left_beside_it() {
    // Test: writing `new` over a target that holds `old` leaves the target holding `new`, and the directory then
    // holds the target and nothing else.
    // Justification: a leftover temporary file would be picked up by `git add` or by the push script's allow-list
    // check, and a receipt that was not replaced would be a stale one presented as fresh.
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let dir = std::path::Path::new("/replace");
    let target = dir.join("mutation-receipt.txt");
    files.put_file(&target, "old");
    std::assert!(super::receipt_put(port, &target, "new").is_ok());
    std::assert_eq!(port.read_text(&target).unwrap_or_default(), "new");
    std::assert_eq!(
      names(port, dir),
      std::vec![std::string::String::from("mutation-receipt.txt")]
    );
  }

  #[test]
  fn a_target_in_a_missing_directory_is_write_failed_and_names_the_path() {
    // Test: a target below a directory that does not exist gives `WriteFailed` carrying that very path and a
    // reason, and creates nothing; a target that is an existing directory holding a file gives `WriteFailed` too,
    // leaves that directory's content untouched and leaves no temporary file beside it.
    // Justification: a failed write must say where it failed and must leave the old state alone: no directory is
    // invented, no receipt is half written, and nothing is left behind.
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let dir = std::path::Path::new("/missing");
    files.put_dir(dir);
    let target = dir.join("no-such-directory").join("mutation-receipt.txt");
    let reason = write_failed(super::receipt_put(port, &target, "text"), &target);
    std::assert!(!reason.is_empty());
    std::assert!(port.kind(&dir.join("no-such-directory")).is_err());
    let occupied = dir.join("mutation-receipt.txt");
    files.put_file(occupied.join("inside"), "kept");
    let reason = write_failed(super::receipt_put(port, &occupied, "text"), &occupied);
    std::assert!(!reason.is_empty());
    std::assert_eq!(
      port.read_text(&occupied.join("inside")).unwrap_or_default(),
      "kept"
    );
    std::assert_eq!(
      names(port, dir),
      std::vec![std::string::String::from("mutation-receipt.txt")]
    );
  }

  #[test]
  fn the_written_file_is_readable_by_group_and_others_as_0644() {
    // Test: the written file's permission bits are exactly 0644, and so are those of a file that replaced an
    // existing one that was 0600.
    // Justification: the receipt is tracked and read by other people and by a fresh clone; `ledger_put`'s 0600
    // would make it private to the writer, and a creation mode alone would depend on the umask, so the mode is set
    // explicitly.
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let dir = std::path::Path::new("/mode");
    files.put_dir(dir);
    let target = dir.join("mutation-receipt.txt");
    std::assert!(super::receipt_put(port, &target, "text").is_ok());
    std::assert_eq!(files.mode_of(&target).unwrap_or(0), 0o644);
    std::assert!(port.set_mode(&target, 0o600).is_ok());
    std::assert!(super::receipt_put(port, &target, "again").is_ok());
    std::assert_eq!(files.mode_of(&target).unwrap_or(0), 0o644);
  }

  #[test]
  fn a_symbolic_link_at_the_target_is_replaced_not_followed() {
    // Test: with the target a symbolic link to another file, writing replaces the LINK with a regular file holding
    // the new text and leaves the file the link pointed at exactly as it was.
    // Justification: a write that followed the link would overwrite an arbitrary file the link names (a planted
    // link in a clone), and one that wrote the final path directly instead of renaming would do exactly that.
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let dir = std::path::Path::new("/link");
    let other = dir.join("other.txt");
    let target = dir.join("mutation-receipt.txt");
    files.put_file(&other, "other");
    files.put_link(&target, &other);
    std::assert!(super::receipt_put(port, &target, "new receipt").is_ok());
    std::assert_eq!(port.read_text(&other).unwrap_or_default(), "other");
    std::assert_eq!(port.read_text(&target).unwrap_or_default(), "new receipt");
    std::assert!(std::matches!(
      port.kind(&target),
      std::result::Result::Ok(crate::file_kind::FileKind::File { .. })
    ));
  }

  #[test]
  fn writing_the_receipt_changes_no_roots_hash() {
    // Test: in a cargo root, the hash `measure_roots` gives for `.` is equal before and after the receipt is
    // written at the root, and the receipt is there.
    // Justification: the receipt lives at the repository root, outside every root's package layout; if writing it
    // moved a root's hash it would change every gate's base and make the receipt stale the moment it was written.
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let dir = std::path::Path::new("/roots");
    for file in ["Cargo.toml", "src/lib.rs", "tests/a.rs"] {
      files.put_file(dir.join(file), file.as_bytes());
    }
    let before = crate::measure_roots::measure_roots(port, dir, &["."]);
    std::assert!(before.is_ok());
    std::assert!(super::receipt_put(port, &dir.join("mutation-receipt.txt"), "text\n").is_ok());
    std::assert!(std::matches!(
      port.kind(&dir.join("mutation-receipt.txt")),
      std::result::Result::Ok(crate::file_kind::FileKind::File { .. })
    ));
    std::assert_eq!(
      crate::measure_roots::measure_roots(port, dir, &["."]),
      before
    );
  }
}
