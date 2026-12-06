//! `ledger_path`: where a key's record lives: the ONE place a path is built from a key.
//!
//! `<root>/v1/<first two digits>/<key>`. The two-digit directory keeps any one directory to a few hundred entries
//! (a full suite per tree version is about 700 records). The argument is a `Key`, never a string, so what ends up
//! in a path is 64 lowercase hex digits by construction (the rule of
//! `docs/rules/an-identifier-is-never-a-path-component.md`, kept here without that repository's crate).
//!
//! Revision History
//! - 2026-10-28T00:20:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The record file of `key` under the ledger directory `root`.
pub fn ledger_path(root: &std::path::Path, key: &crate::key::Key) -> std::path::PathBuf {
  root.join("v1").join(&key.as_str()[..2]).join(key.as_str())
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_path_is_version_then_two_digits_then_the_whole_key() {
    // Test: key `ba7816bf...` under `/led` is `/led/v1/ba/ba7816bf...`; a key with the same first two digits
    // shares the directory, one with other digits does not.
    // Justification: the shape is what `ledger_put`, `ledger_get` and a prune all rely on.
    let abc = crate::key::Key::of(b"abc");
    std::assert_eq!(
      super::ledger_path(std::path::Path::new("/led"), &abc),
      std::path::PathBuf::from(
        "/led/v1/ba/ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
      )
    );
    let same = crate::key::Key::parse(&std::format!("ba{}", "0".repeat(62)))
      .unwrap_or_else(|| std::panic!("not a key"));
    let other = crate::key::Key::of(b"");
    let root = std::path::Path::new("/led");
    std::assert_eq!(
      super::ledger_path(root, &same).parent(),
      super::ledger_path(root, &abc).parent()
    );
    std::assert_ne!(
      super::ledger_path(root, &other).parent(),
      super::ledger_path(root, &abc).parent()
    );
  }
}
