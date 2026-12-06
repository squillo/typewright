//! `read_list`: a mutant list from a file.
//!
//! Revision History
//! - 2026-10-26T04:55:00Z @AI(typewright-v1 P14 phase 1): NEW.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The rows of the list at `path`, or why it cannot be used.
pub fn read_list(
  path: &std::path::Path,
) -> std::result::Result<std::vec::Vec<crate::mutant_row::MutantRow>, crate::list_error::ListError>
{
  let text =
    std::fs::read_to_string(path).map_err(|error| crate::list_error::ListError::Unreadable {
      path: path.display().to_string(),
      reason: error.to_string(),
    })?;
  crate::parse_list::parse_list(&text)
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_file_is_read_and_parsed_and_a_missing_one_is_unreadable() {
    // Test: a list written to a temporary file reads back as its rows; a path that does not exist is
    // `Unreadable` and names the path.
    // Justification: the caller needs to tell "the list is wrong" from "there is no list"; a missing list must
    // never read as an empty (and therefore passing) gate.
    let directory =
      crate::checkout_temp_dir::checkout_temp_dir().join("typewright-mutate-read-list-test");
    std::assert!(std::fs::create_dir_all(&directory).is_ok());
    let file = directory.join("one.tsv");
    std::assert!(std::fs::write(&file, "# h\nA\tf\tx\ty\t1\t-\n").is_ok());
    std::assert_eq!(
      super::read_list(&file).map(|rows| rows.len()),
      std::result::Result::Ok(1)
    );
    let missing = directory.join("absent.tsv");
    match super::read_list(&missing) {
      std::result::Result::Err(crate::list_error::ListError::Unreadable { path, .. }) => {
        std::assert!(path.ends_with("absent.tsv"), "{path}");
      }
      other => std::panic!("expected Unreadable, got {other:?}"),
    }
  }
}
