//! `measure_roots`: the hash of each cargo root a gate compiles, now.
//!
//! The tree is measured before a gate's first mutant and again after EVERY restore (`changed_roots`): a measurement
//! has a window, and anything that changed inside it is not what was measured (the design book ch15 §320). Each root is
//! its package layout (`tree_files`), so the hash covers exactly what the judge builds. Names keep their order.
//!
//! Revision History
//! - 2026-10-28T11:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The (name, hash) of each of `names`, cargo roots relative to `repository`.
pub fn measure_roots(
  repository: &std::path::Path,
  names: &[&str],
) -> std::result::Result<
  std::vec::Vec<(std::string::String, crate::key::Key)>,
  crate::mutate_error::MutateError,
> {
  names
    .iter()
    .map(|name| {
      crate::tree_files::tree_files(&repository.join(name))
        .map(|files| (name.to_string(), crate::tree_hash::tree_hash(&files)))
    })
    .collect()
}

#[cfg(test)]
mod tests {
  fn repository(name: &str) -> std::path::PathBuf {
    let dir = crate::checkout_temp_dir::checkout_temp_dir()
      .join(std::format!("typewright-mutate-measure-roots-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    for root in ["a", "b"] {
      std::assert!(std::fs::create_dir_all(dir.join(root).join("src")).is_ok());
      std::assert!(std::fs::write(dir.join(root).join("Cargo.toml"), root.as_bytes()).is_ok());
      std::assert!(std::fs::write(dir.join(root).join("src/lib.rs"), b"fn f() {}").is_ok());
    }
    dir
  }

  #[test]
  fn each_root_is_named_in_order_and_an_edit_changes_only_its_own_hash() {
    // Test: roots `b` then `a` come back in that order; editing a file under `a` changes `a`'s hash and leaves `b`'s
    // as it was; restoring it restores the hash.
    // Justification: the torn-tree guard compares these lists; a hash that moved with another root's edit would
    // stop a gate for a sister's unrelated work, and one that did not move would miss a real change.
    let dir = repository("edit");
    let before = super::measure_roots(&dir, &["b", "a"]).unwrap_or_default();
    std::assert_eq!(
      before
        .iter()
        .map(|(name, _)| name.as_str())
        .collect::<std::vec::Vec<_>>(),
      ["b", "a"]
    );
    std::assert!(std::fs::write(dir.join("a/src/lib.rs"), b"fn f() { 1; }").is_ok());
    let during = super::measure_roots(&dir, &["b", "a"]).unwrap_or_default();
    std::assert_eq!(during[0], before[0]);
    std::assert_ne!(during[1], before[1]);
    std::assert!(std::fs::write(dir.join("a/src/lib.rs"), b"fn f() {}").is_ok());
    std::assert_eq!(
      super::measure_roots(&dir, &["b", "a"]).unwrap_or_default(),
      before
    );
  }

  #[test]
  fn a_root_that_is_not_a_cargo_root_is_an_error_not_an_empty_hash() {
    // Test: a name with no `Cargo.toml` is `Refused`.
    // Justification: a mistyped root would otherwise hash to "nothing" and never change, so a gate would never see the tree move.
    let dir = repository("missing");
    match super::measure_roots(&dir, &["a", "nowhere"]) {
      std::result::Result::Err(crate::mutate_error::MutateError::Refused { .. }) => {}
      other => std::panic!("expected Refused, got {other:?}"),
    }
  }
}
