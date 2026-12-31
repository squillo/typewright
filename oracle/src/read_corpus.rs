//! `read_corpus`: the one reader that takes a corpus directory from disk, as the data the corpus checks take.
//!
//! `check_corpus` and `check_svelte_corpus` read nothing themselves: they take a map from each file's full path
//! (`directory` joined with its name, so every refusal names the file's path on disk) to its text. This reader
//! makes that map from a directory: every entry, read whole. It is strict (FAIL-CLOSED): a directory it cannot list
//! is refused naming the directory, and an entry it cannot read (not UTF-8, a subdirectory) is refused naming the
//! entry, never skipped, because a file left out is a file never checked. Which entries are corpus files is the
//! checks' to say, not the reader's.
//!
//! Revision History
//! - 2026-12-31T04:15:36Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)" and "Read fixtures + gate (Recommended)"): NEW.

/// Every file of `directory`, keyed by its full path, holding its text.
pub fn read_corpus(
  directory: &std::path::Path,
) -> std::result::Result<
  std::collections::BTreeMap<std::path::PathBuf, std::string::String>,
  crate::oracle_error::OracleError,
> {
  let refuse =
    |path: &std::path::Path, error: std::io::Error| crate::oracle_error::OracleError::Corpus {
      file: path.display().to_string(),
      reason: error.to_string(),
    };
  let mut files = std::collections::BTreeMap::new();
  for entry in std::fs::read_dir(directory).map_err(|error| refuse(directory, error))? {
    let path = entry.map_err(|error| refuse(directory, error))?.path();
    let text = std::fs::read_to_string(&path).map_err(|error| refuse(&path, error))?;
    files.insert(path, text);
  }
  std::result::Result::Ok(files)
}

#[cfg(test)]
mod tests {
  #[test]
  fn every_file_is_read_by_its_full_path_and_what_cannot_be_read_is_refused_by_name() {
    // Test: the tracked fixture directory `tests/fixtures/hex` reads as its three files, each keyed by the directory
    // joined with its name and holding its exact text (the empty one too); a directory the fixtures do not hold is
    // refused naming that directory; and `tests/fixtures`, whose one entry is the directory `hex`, is refused naming
    // that entry.
    // Justification: the checks' only way to the disk is this map, so its keys must be the paths a refusal names and
    // no file may be left out; a missing directory must not read as an empty corpus, and an entry that cannot be read
    // must not be skipped, or a file would go unchecked.
    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let directory = fixtures.join("hex");
    let expected: std::collections::BTreeMap<std::path::PathBuf, std::string::String> = [
      ("bad.hex", "6161\nzz\n"),
      ("empty.hex", ""),
      ("good.hex", "6161\n3c62\n"),
    ]
    .into_iter()
    .map(|(name, text)| (directory.join(name), std::string::String::from(text)))
    .collect();
    std::assert_eq!(
      super::read_corpus(&directory).ok(),
      std::option::Option::Some(expected)
    );
    for (read, named) in [
      (
        directory.join("absent-directory"),
        directory.join("absent-directory"),
      ),
      (fixtures.clone(), directory.clone()),
    ] {
      match super::read_corpus(&read) {
        std::result::Result::Err(crate::oracle_error::OracleError::Corpus { file, .. }) => {
          std::assert_eq!(file, named.display().to_string());
        }
        other => std::panic!(
          "{}: expected a Corpus refusal, got {other:?}",
          read.display()
        ),
      }
    }
  }
}
