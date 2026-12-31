//! `ledger_get`: reads the record for a key, and believes it only if it deserves to be believed.
//!
//! The answer is a `Lookup`. Nothing recorded is a `Miss`. Anything that is there and not trustworthy is
//! `Unreadable`, with the reason: not a regular file (a symbolic link or a directory put where a record belongs), larger
//! than a record can be, not UTF-8, not a valid record (`record_decode` is strict, and checks the checksum), or a
//! valid record that names a DIFFERENT key (a file copied onto this key's name). Only a valid record for exactly the
//! asked key is a `Hit`. The size limit is a control on an input that anything may have written (the design book ch15
//! §235), so an over-size record is refused loudly, never read.
//!
//! Revision History
//! - 2026-10-28T00:20:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): asks the file port what is at the record's path (never following a link) and reads it through the port; its tests run on `MemoryFiles`.

/// The most bytes a record file may have. A real record is a few hundred bytes plus its test names.
const LIMIT: u64 = 1024 * 1024;

/// The ledger's answer for `key` under the ledger directory `root`.
pub fn ledger_get(
  files: &dyn crate::files_port::FilesPort,
  root: &std::path::Path,
  key: &crate::key::Key,
) -> crate::lookup::Lookup {
  let path = crate::ledger_path::ledger_path(root, key);
  let len = match files.kind(&path) {
    std::result::Result::Ok(crate::file_kind::FileKind::File { len }) => len,
    std::result::Result::Ok(_) => {
      return crate::lookup::Lookup::Unreadable(std::string::String::from("not a regular file"));
    }
    std::result::Result::Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
      return crate::lookup::Lookup::Miss;
    }
    std::result::Result::Err(error) => return crate::lookup::Lookup::Unreadable(error.to_string()),
  };
  if len > LIMIT {
    return crate::lookup::Lookup::Unreadable(std::string::String::from(
      "larger than a record can be",
    ));
  }
  let text = match files.read_text(&path) {
    std::result::Result::Ok(text) => text,
    std::result::Result::Err(error) => return crate::lookup::Lookup::Unreadable(error.to_string()),
  };
  match crate::record_decode::record_decode(&text) {
    std::result::Result::Ok(record) if record.key == *key => crate::lookup::Lookup::Hit(record),
    std::result::Result::Ok(_) => {
      crate::lookup::Lookup::Unreadable(std::string::String::from("the record names another key"))
    }
    std::result::Result::Err(reason) => crate::lookup::Lookup::Unreadable(reason),
  }
}

#[cfg(test)]
mod tests {
  /// Where the ledger is, in memory.
  const LEDGER: &str = "/ledger";

  fn record(seed: &str) -> crate::ledger_record::LedgerRecord {
    crate::ledger_record::LedgerRecord {
      key: crate::key::Key::of(seed.as_bytes()),
      base: crate::key::Key::of(b"base"),
      label: "label".to_string(),
      tests: std::vec!["tests::one".to_string()],
      unix_seconds: 9,
    }
  }

  /// Puts `record`, then replaces its file's content with `bytes`; returns the lookup.
  fn after_replacing(bytes: &[u8]) -> crate::lookup::Lookup {
    let files = crate::memory_files::MemoryFiles::new();
    let dir = std::path::Path::new(LEDGER);
    let one = record("one");
    std::assert!(crate::ledger_put::ledger_put(&files, dir, &one).is_ok());
    files.put_file(crate::ledger_path::ledger_path(dir, &one.key), bytes);
    super::ledger_get(&files, dir, &one.key)
  }

  fn unreadable(lookup: crate::lookup::Lookup) -> std::string::String {
    match lookup {
      crate::lookup::Lookup::Unreadable(reason) => reason,
      other => std::panic!("expected Unreadable, got {other:?}"),
    }
  }

  #[test]
  fn nothing_recorded_is_a_miss_and_a_good_record_is_a_hit() {
    // Test: a key never put is `Miss` (even when the ledger directory does not exist); a put record is a `Hit`
    // equal to what was put.
    // Justification: the two ordinary answers.
    let files = crate::memory_files::MemoryFiles::new();
    let dir = std::path::Path::new(LEDGER);
    let one = record("one");
    std::assert_eq!(
      super::ledger_get(&files, dir, &one.key),
      crate::lookup::Lookup::Miss
    );
    std::assert!(crate::ledger_put::ledger_put(&files, dir, &one).is_ok());
    std::assert_eq!(
      super::ledger_get(&files, dir, &one.key),
      crate::lookup::Lookup::Hit(one.clone())
    );
    std::assert_eq!(
      super::ledger_get(&files, dir, &record("two").key),
      crate::lookup::Lookup::Miss
    );
  }

  #[test]
  fn a_record_that_cannot_be_believed_is_unreadable_with_its_reason_and_never_a_hit() {
    // Test: an empty file, garbage, text cut in half, bytes that are not UTF-8, and a file over the size limit are
    // each `Unreadable` with a reason.
    // Justification: a damaged ledger costs re-runs and is reported; it must never serve a kill.
    let good = crate::record_encode::record_encode(&record("one")).unwrap_or_default();
    std::assert!(!unreadable(after_replacing(b"")).is_empty());
    std::assert!(!unreadable(after_replacing(b"hello")).is_empty());
    std::assert!(!unreadable(after_replacing(&good.as_bytes()[..good.len() / 2])).is_empty());
    std::assert!(!unreadable(after_replacing(&[0xff, 0xfe, 0x00])).is_empty());
    let big = std::vec![b'x'; 1024 * 1024 + 1];
    std::assert!(unreadable(after_replacing(&big)).contains("larger"));
    // The limit is inclusive: a file of EXACTLY the limit is read (and then refused as not a record).
    let exact = std::vec![b'x'; 1024 * 1024];
    std::assert!(!unreadable(after_replacing(&exact)).contains("larger"));
  }

  #[test]
  fn a_valid_record_for_another_key_a_link_and_a_directory_are_not_hits() {
    // Test: the file of key two copied onto key one's name is `Unreadable` ("another key"); a symbolic link where
    // the record belongs and a directory where it belongs are `Unreadable` ("not a regular file").
    // Justification: a copied file passes every check except the one that matters, so the key inside must equal
    // the key asked for; links and directories are refused without being followed.
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let dir = std::path::Path::new(LEDGER);
    let one = record("one");
    let two = record("two");
    std::assert!(crate::ledger_put::ledger_put(port, dir, &one).is_ok());
    std::assert!(crate::ledger_put::ledger_put(port, dir, &two).is_ok());
    let one_path = crate::ledger_path::ledger_path(dir, &one.key);
    let two_path = crate::ledger_path::ledger_path(dir, &two.key);
    files.put_file(&one_path, port.read(&two_path).unwrap_or_default());
    std::assert!(unreadable(super::ledger_get(port, dir, &one.key)).contains("another key"));
    files.put_link(&one_path, &two_path);
    std::assert!(unreadable(super::ledger_get(port, dir, &one.key)).contains("regular file"));
    files.put_dir(&one_path);
    std::assert!(unreadable(super::ledger_get(port, dir, &one.key)).contains("regular file"));
  }
}
