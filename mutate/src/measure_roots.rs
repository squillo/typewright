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
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): hashes each root through the file port; its tests run on `MemoryFiles`.

/// The (name, hash) of each of `names`, cargo roots relative to `repository`.
pub fn measure_roots(
  files: &dyn crate::files_port::FilesPort,
  repository: &std::path::Path,
  names: &[&str],
) -> std::result::Result<
  std::vec::Vec<(std::string::String, crate::key::Key)>,
  crate::mutate_error::MutateError,
> {
  names
    .iter()
    .map(|name| {
      crate::tree_files::tree_files(files, &repository.join(name))
        .map(|found| (name.to_string(), crate::tree_hash::tree_hash(&found)))
    })
    .collect()
}

#[cfg(test)]
mod tests {
  /// A repository in memory with the cargo roots `a` and `b`.
  fn repository() -> crate::memory_files::MemoryFiles {
    let files = crate::memory_files::MemoryFiles::new();
    for root in ["a", "b"] {
      files.put_file(std::format!("/r/{root}/Cargo.toml"), root.as_bytes());
      files.put_file(std::format!("/r/{root}/src/lib.rs"), b"fn f() {}");
    }
    files
  }

  #[test]
  fn each_root_is_named_in_order_and_an_edit_changes_only_its_own_hash() {
    // Test: roots `b` then `a` come back in that order; editing a file under `a` changes `a`'s hash and leaves `b`'s
    // as it was; restoring it restores the hash.
    // Justification: the torn-tree guard compares these lists; a hash that moved with another root's edit would
    // stop a gate for a sister's unrelated work, and one that did not move would miss a real change.
    let files = repository();
    let dir = std::path::Path::new("/r");
    let before = super::measure_roots(&files, dir, &["b", "a"]).unwrap_or_default();
    std::assert_eq!(
      before
        .iter()
        .map(|(name, _)| name.as_str())
        .collect::<std::vec::Vec<_>>(),
      ["b", "a"]
    );
    files.put_file(dir.join("a/src/lib.rs"), b"fn f() { 1; }");
    let during = super::measure_roots(&files, dir, &["b", "a"]).unwrap_or_default();
    std::assert_eq!(during[0], before[0]);
    std::assert_ne!(during[1], before[1]);
    files.put_file(dir.join("a/src/lib.rs"), b"fn f() {}");
    std::assert_eq!(
      super::measure_roots(&files, dir, &["b", "a"]).unwrap_or_default(),
      before
    );
  }

  #[test]
  fn a_root_that_is_not_a_cargo_root_is_an_error_not_an_empty_hash() {
    // Test: a name with no `Cargo.toml` is `Refused`.
    // Justification: a mistyped root would otherwise hash to "nothing" and never change, so a gate would never see the tree move.
    let files = repository();
    match super::measure_roots(&files, std::path::Path::new("/r"), &["a", "nowhere"]) {
      std::result::Result::Err(crate::mutate_error::MutateError::Refused { .. }) => {}
      other => std::panic!("expected Refused, got {other:?}"),
    }
  }
}
