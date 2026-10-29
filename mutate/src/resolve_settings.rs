//! `resolve_settings`: the `RunSettings` for a command line, from the real repository, process and clock.
//!
//! The repository is made ABSOLUTE and symlink-free (`canonicalize`): the journal records the path of every file it
//! protects, so a relative path would restore the wrong file if `recover` ran from another directory. The
//! orchestrator's identity (`instrument_for`) is needed only by a command that keys verdicts (`run`); for the others
//! (`pending`, `recover`, `prune`, `preflight`) it is not read, and a repository without `mutate/` is fine, so they
//! are given a placeholder that nothing they do looks at.
//!
//! Revision History
//! - 2026-10-28T14:00:00Z @AI(PRD-875-EXT P14 phase 4): NEW.

/// The settings for `options`; `needs_instrument` is true for a command that keys verdicts.
pub fn resolve_settings(
  options: &crate::options::Options,
  needs_instrument: bool,
) -> std::result::Result<crate::run_settings::RunSettings, std::string::String> {
  let repository = std::fs::canonicalize(&options.repository).map_err(|error| {
    std::format!(
      "cannot use the repository {}: {error}",
      options.repository.display()
    )
  })?;
  let instrument = match crate::instrument_for::instrument_for(&repository) {
    std::result::Result::Ok(key) => key,
    std::result::Result::Err(error) if needs_instrument => {
      return std::result::Result::Err(std::format!("{error}"));
    }
    std::result::Result::Err(_) => crate::key::Key::of(b"no instrument: this command keys nothing"),
  };
  std::result::Result::Ok(crate::settings_for::settings_for(
    options,
    &repository,
    instrument,
    crate::ambient_from_process::ambient_from_process(),
    crate::unix_now::unix_now(),
  ))
}

#[cfg(test)]
mod tests {
  fn options_for(repository: &std::path::Path) -> crate::options::Options {
    crate::options::Options {
      repository: repository.to_path_buf(),
      ..crate::options::Options::default()
    }
  }

  #[test]
  fn the_repository_becomes_absolute_and_a_command_that_keys_verdicts_gets_a_real_identity() {
    // Test: a repository given with a `..` in it resolves to the canonical absolute path (no `..`), the journal is
    // below it, and for `needs_instrument` the identity equals `instrument_for` of it.
    // Justification: a relative path in the journal would restore the wrong file from another directory.
    let manifest = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let given = manifest.join("src").join("..").join("..");
    let settings = super::resolve_settings(&options_for(&given), true)
      .unwrap_or_else(|reason| std::panic!("{reason}"));
    std::assert!(settings.repository.is_absolute());
    std::assert!(
      !settings
        .repository
        .components()
        .any(|part| part == std::path::Component::ParentDir)
    );
    std::assert!(settings.journal.starts_with(&settings.repository));
    std::assert_eq!(
      crate::instrument_for::instrument_for(&settings.repository).ok(),
      std::option::Option::Some(settings.instrument.clone())
    );
    std::assert!(settings.now_seconds > 1_700_000_000);
    std::assert_eq!(
      settings.environment,
      crate::ambient_from_process::ambient_from_process()
    );
  }

  #[test]
  fn a_repository_without_the_orchestrator_is_fine_for_pending_and_refused_for_run() {
    // Test: an empty directory resolves for a command that does not key verdicts, and is an error naming the
    // missing `Cargo.toml` for one that does; a directory that does not exist is an error for both.
    // Justification: `recover` must work on a machine where `mutate/` is the thing that is broken.
    let empty = std::env::temp_dir().join("typewright-mutate-resolve-settings-empty");
    let _ = std::fs::remove_dir_all(&empty);
    std::assert!(std::fs::create_dir_all(&empty).is_ok());
    std::assert!(super::resolve_settings(&options_for(&empty), false).is_ok());
    let refused = super::resolve_settings(&options_for(&empty), true);
    std::assert!(
      refused
        .as_ref()
        .err()
        .is_some_and(|reason| reason.contains("Cargo.toml")),
      "{refused:?}"
    );
    let missing = std::path::PathBuf::from("/nonexistent/typewright-mutate-repo");
    std::assert!(super::resolve_settings(&options_for(&missing), false).is_err());
    std::assert!(super::resolve_settings(&options_for(&missing), true).is_err());
  }
}
