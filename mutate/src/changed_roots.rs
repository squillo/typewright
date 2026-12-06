//! `changed_roots`: which cargo roots changed between two measurements of a gate's tree.
//!
//! A measurement has a WINDOW, not a timestamp (the design book ch15 §320, §119): a build that takes minutes is a long
//! exposure, and a sister's edit inside it makes the verdict about a tree that no longer exists. The runner hashes
//! the roots before a mutant and after it is restored, and an answer other than empty means the tree moved under
//! the run: it stops the gate and records nothing further for it. A root present in only one of the two lists
//! counts as changed.
//!
//! Revision History
//! - 2026-10-28T00:25:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The names of the roots whose hash differs between `before` and `after` (in `before`'s order, then any that
/// only `after` has).
pub fn changed_roots(
  before: &[(std::string::String, crate::key::Key)],
  after: &[(std::string::String, crate::key::Key)],
) -> std::vec::Vec<std::string::String> {
  let differs =
    |name: &str, hash: &crate::key::Key, other: &[(std::string::String, crate::key::Key)]| {
      other
        .iter()
        .find(|(other_name, _)| other_name == name)
        .is_none_or(|(_, other_hash)| other_hash != hash)
    };
  before
    .iter()
    .filter(|(name, hash)| differs(name, hash, after))
    .map(|(name, _)| name.clone())
    .chain(
      after
        .iter()
        .filter(|(name, _)| !before.iter().any(|(before_name, _)| before_name == name))
        .map(|(name, _)| name.clone()),
    )
    .collect()
}

#[cfg(test)]
mod tests {
  fn root(name: &str, seed: &str) -> (std::string::String, crate::key::Key) {
    (name.to_string(), crate::key::Key::of(seed.as_bytes()))
  }

  #[test]
  fn equal_measurements_have_no_changed_root_and_a_changed_one_is_named() {
    // Test: identical lists give nothing; changing the hash of `harness` gives just `harness`; changing both gives
    // both in `before`'s order; the same roots in another order give nothing.
    // Justification: this is how a torn measurement is told from a still tree.
    let before = [root(".", "a"), root("harness", "b")];
    std::assert!(super::changed_roots(&before, &before).is_empty());
    std::assert_eq!(
      super::changed_roots(&before, &[root(".", "a"), root("harness", "CHANGED")]),
      ["harness"]
    );
    std::assert_eq!(
      super::changed_roots(&before, &[root("harness", "X"), root(".", "Y")]),
      [".", "harness"]
    );
    std::assert!(super::changed_roots(&before, &[root("harness", "b"), root(".", "a")]).is_empty());
  }

  #[test]
  fn a_root_that_appears_or_disappears_counts_as_changed() {
    // Test: a root missing from `after` is named; a root only `after` has is named after `before`'s.
    // Justification: a root that vanished or arrived mid-run is as much a moved tree as an edit.
    let before = [root(".", "a"), root("harness", "b")];
    std::assert_eq!(
      super::changed_roots(&before, &[root(".", "a")]),
      ["harness"]
    );
    std::assert_eq!(
      super::changed_roots(
        &before,
        &[root(".", "a"), root("harness", "b"), root("oracle", "c")]
      ),
      ["oracle"]
    );
  }
}
