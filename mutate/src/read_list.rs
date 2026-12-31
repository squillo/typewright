//! `read_list`: a mutant list from a file.
//!
//! Revision History
//! - 2026-10-26T04:55:00Z @AI(typewright-v1 P14 phase 1): NEW.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): reads the list through the file port; its tests run on `MemoryFiles`.

/// The rows of the list at `path`, or why it cannot be used.
pub fn read_list(
  files: &dyn crate::files_port::FilesPort,
  path: &std::path::Path,
) -> std::result::Result<std::vec::Vec<crate::mutant_row::MutantRow>, crate::list_error::ListError>
{
  let text = files
    .read_text(path)
    .map_err(|error| crate::list_error::ListError::Unreadable {
      path: path.display().to_string(),
      reason: error.to_string(),
    })?;
  crate::parse_list::parse_list(&text)
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_file_is_read_and_parsed_and_a_missing_one_is_unreadable() {
    // Test: a list held in a file reads back as its rows; a path that does not exist is `Unreadable` and names the
    // path.
    // Justification: the caller needs to tell "the list is wrong" from "there is no list"; a missing list must
    // never read as an empty (and therefore passing) gate.
    let files = crate::memory_files::MemoryFiles::new();
    let directory = std::path::Path::new("/lists");
    let file = directory.join("one.tsv");
    files.put_file(&file, "# h\nA\tf\tx\ty\t1\t-\n");
    std::assert_eq!(
      super::read_list(&files, &file).map(|rows| rows.len()),
      std::result::Result::Ok(1)
    );
    let missing = directory.join("absent.tsv");
    match super::read_list(&files, &missing) {
      std::result::Result::Err(crate::list_error::ListError::Unreadable { path, .. }) => {
        std::assert!(path.ends_with("absent.tsv"), "{path}");
      }
      other => std::panic!("expected Unreadable, got {other:?}"),
    }
  }
}
