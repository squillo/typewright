//! `instrument_for`: the orchestrator's identity as read from the `mutate/` directory of a repository.
//!
//! Reads the package files of `<repository>/mutate` and hashes the ones that decide a verdict
//! (`instrument_identity`, minus `INSTRUMENT_EXCLUDED`). KNOWN LIMIT, stated where it lives: this is the source ON
//! DISK when the tool starts, not the source the running binary was built from. The drivers always build first
//! (`cargo run`, and the M1 `start`), so they agree; a binary built before an edit and run by hand after it would
//! label the old code's verdicts with the new source's identity. A hash taken at build time would remove the hazard.
//!
//! Revision History
//! - 2026-10-28T14:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The identity of the orchestrator in `repository`.
pub fn instrument_for(
  repository: &std::path::Path,
) -> std::result::Result<crate::key::Key, crate::mutate_error::MutateError> {
  let files = crate::tree_files::tree_files(&repository.join("mutate"))?;
  std::result::Result::Ok(crate::instrument_identity::instrument_identity(
    &files,
    &crate::instrument_excluded::INSTRUMENT_EXCLUDED,
  ))
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_real_repositorys_identity_is_repeatable_and_a_directory_without_mutate_is_refused() {
    // Test: for the repository that holds this crate the identity is the same twice; for an empty directory the
    // answer is `Refused` (no `mutate/Cargo.toml`).
    // Justification: a run is keyed by this; a repository with no orchestrator in it cannot be judged by one.
    let repository = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let first = super::instrument_for(&repository);
    std::assert!(first.is_ok(), "{first:?}");
    std::assert_eq!(first, super::instrument_for(&repository));
    // The identity leaves out exactly INSTRUMENT_EXCLUDED: with nothing excluded it is a different hash, and with the
    // list it is the same one.
    let files = crate::tree_files::tree_files(&repository.join("mutate")).unwrap_or_default();
    std::assert_eq!(
      first.clone().ok(),
      std::option::Option::Some(crate::instrument_identity::instrument_identity(
        &files,
        &crate::instrument_excluded::INSTRUMENT_EXCLUDED
      ))
    );
    std::assert_ne!(
      first.ok(),
      std::option::Option::Some(crate::instrument_identity::instrument_identity(&files, &[]))
    );
    let empty =
      crate::checkout_temp_dir::checkout_temp_dir().join("typewright-mutate-instrument-for-empty");
    let _ = std::fs::remove_dir_all(&empty);
    std::assert!(std::fs::create_dir_all(&empty).is_ok());
    std::assert!(matches!(
      super::instrument_for(&empty),
      std::result::Result::Err(crate::mutate_error::MutateError::Refused { .. })
    ));
  }
}
