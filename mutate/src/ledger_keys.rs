//! `ledger_keys`: the keys of every record file in a ledger, sorted.
//!
//! Walks `<root>/v1/<shard>/<file>` and keeps each file whose NAME is a key (`Key::parse`). Anything else in a shard
//! (a leftover temporary, a stray file) is not a record and is not listed; a shard that is not a plain directory
//! (a symbolic link) is not entered. It does not read the records: `ledger_get` is what decides whether a record can
//! be believed, and `prune` asks it for each key listed here. A ledger that does not exist has no keys.
//!
//! Revision History
//! - 2026-10-28T11:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The keys in the ledger at `root`.
pub fn ledger_keys(
  root: &std::path::Path,
) -> std::result::Result<std::vec::Vec<crate::key::Key>, crate::mutate_error::MutateError> {
  let read = |path: &std::path::Path| {
    std::fs::read_dir(path).map_err(|error| crate::mutate_error::MutateError::Read {
      path: path.display().to_string(),
      reason: error.to_string(),
    })
  };
  let version = root.join("v1");
  let shards = match std::fs::read_dir(&version) {
    std::result::Result::Ok(shards) => shards,
    std::result::Result::Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
      return std::result::Result::Ok(std::vec::Vec::new());
    }
    std::result::Result::Err(error) => {
      return std::result::Result::Err(crate::mutate_error::MutateError::Read {
        path: version.display().to_string(),
        reason: error.to_string(),
      });
    }
  };
  let mut keys = std::vec::Vec::new();
  for shard in shards {
    let shard = shard.map_err(|error| crate::mutate_error::MutateError::Read {
      path: version.display().to_string(),
      reason: error.to_string(),
    })?;
    if !shard.file_type().is_ok_and(|kind| kind.is_dir()) {
      continue;
    }
    for item in read(&shard.path())? {
      let item = item.map_err(|error| crate::mutate_error::MutateError::Read {
        path: shard.path().display().to_string(),
        reason: error.to_string(),
      })?;
      if let std::option::Option::Some(key) =
        item.file_name().to_str().and_then(crate::key::Key::parse)
      {
        keys.push(key);
      }
    }
  }
  keys.sort();
  std::result::Result::Ok(keys)
}

#[cfg(test)]
mod tests {
  fn root(name: &str) -> std::path::PathBuf {
    let path = crate::checkout_temp_dir::checkout_temp_dir()
      .join(std::format!("typewright-mutate-ledger-keys-{name}"));
    let _ = std::fs::remove_dir_all(&path);
    path
  }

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
  fn every_put_record_is_listed_once_in_key_order_and_a_missing_ledger_has_none() {
    // Test: three put records come back sorted; a ledger directory that does not exist gives an empty list.
    // Justification: `prune` removes exactly what this lists; a missed or doubled key would leave or double-remove one.
    let dir = root("listed");
    std::assert_eq!(
      super::ledger_keys(&dir),
      std::result::Result::Ok(std::vec::Vec::new())
    );
    let mut wanted: std::vec::Vec<crate::key::Key> = ["a", "b", "c"]
      .iter()
      .map(|seed| {
        let each = record(seed);
        std::assert!(crate::ledger_put::ledger_put(&dir, &each).is_ok());
        each.key
      })
      .collect();
    wanted.sort();
    std::assert_eq!(super::ledger_keys(&dir), std::result::Result::Ok(wanted));
  }

  #[test]
  fn files_that_are_not_named_like_a_key_and_shards_that_are_not_directories_are_ignored() {
    // Test: a leftover `.tmp`, a file named `README`, a 63-digit name and an upper-case name inside a shard, a plain
    // FILE where a shard belongs, and a symbolic link where a shard belongs are not listed; the one real record is.
    // Justification: only a Key-named file is a record, and a link must not be walked out of the ledger.
    let dir = root("ignored");
    let real = record("real");
    std::assert!(crate::ledger_put::ledger_put(&dir, &real).is_ok());
    let shard = crate::ledger_path::ledger_path(&dir, &real.key);
    let shard = shard.parent().unwrap_or(&dir).to_path_buf();
    for name in [".leftover.tmp", "README", &"a".repeat(63), &"A".repeat(64)] {
      std::assert!(std::fs::write(shard.join(name), b"x").is_ok());
    }
    std::assert!(std::fs::write(dir.join("v1").join("zz"), b"not a directory").is_ok());
    let outside = root("ignored-outside");
    std::assert!(std::fs::create_dir_all(&outside).is_ok());
    std::assert!(
      std::fs::write(
        outside.join(crate::key::Key::of(b"smuggled").as_str()),
        b"x"
      )
      .is_ok()
    );
    std::assert!(std::os::unix::fs::symlink(&outside, dir.join("v1").join("yy")).is_ok());
    std::assert_eq!(
      super::ledger_keys(&dir),
      std::result::Result::Ok(std::vec![real.key])
    );
  }
}
