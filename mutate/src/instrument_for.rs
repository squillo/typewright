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
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): hashes the orchestrator through the file port; its test reads the real repository through `DiskFiles`, read-only.

/// The identity of the orchestrator in `repository`.
pub fn instrument_for(
  files: &dyn crate::files_port::FilesPort,
  repository: &std::path::Path,
) -> std::result::Result<crate::key::Key, crate::mutate_error::MutateError> {
  let found = crate::tree_files::tree_files(files, &repository.join("mutate"))?;
  std::result::Result::Ok(crate::instrument_identity::instrument_identity(
    &found,
    &crate::instrument_excluded::INSTRUMENT_EXCLUDED,
  ))
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_real_repositorys_identity_is_repeatable_and_a_directory_without_mutate_is_refused() {
    // Test: for the repository that holds this crate the identity is the same twice; for an empty directory the
    // answer is `Refused` (no `mutate/Cargo.toml`).
    // Justification: a run is keyed by this; a repository with no orchestrator in it cannot be judged by one. The
    // real repository is read where it is, read-only; the empty directory is a tree held in memory.
    let disk = crate::disk_files::DiskFiles;
    let repository = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let first = super::instrument_for(&disk, &repository);
    std::assert!(first.is_ok(), "{first:?}");
    std::assert_eq!(first, super::instrument_for(&disk, &repository));
    // The identity leaves out exactly INSTRUMENT_EXCLUDED: with nothing excluded it is a different hash, and with the
    // list it is the same one.
    let files =
      crate::tree_files::tree_files(&disk, &repository.join("mutate")).unwrap_or_default();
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
    let memory = crate::memory_files::MemoryFiles::new();
    memory.put_dir("/empty");
    std::assert!(matches!(
      super::instrument_for(&memory, std::path::Path::new("/empty")),
      std::result::Result::Err(crate::mutate_error::MutateError::Refused { .. })
    ));
  }
}
