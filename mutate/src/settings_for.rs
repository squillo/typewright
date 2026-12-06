//! `settings_for`: the `RunSettings` for a command line: defaults filled in below the repository.
//!
//! Pure: the repository (absolute), the instrument's identity, the ambient environment and the clock are arguments.
//! Defaults: ledger `.gate/ledger`, journal `.gate/journal`, lock `.gate/run.lock` (`.gate` is where this repository
//! already keeps gate artifacts, and is gitignored), output `target/mutation` (where the shipped tool and the M1
//! driver already look).
//!
//! Revision History
//! - 2026-10-28T11:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The settings for `options` on the repository at the absolute path `repository`.
pub fn settings_for(
  options: &crate::options::Options,
  repository: &std::path::Path,
  instrument: crate::key::Key,
  environment: std::vec::Vec<(std::string::String, std::string::String)>,
  now_seconds: u64,
) -> crate::run_settings::RunSettings {
  crate::run_settings::RunSettings {
    repository: repository.to_path_buf(),
    ledger: options
      .ledger
      .clone()
      .unwrap_or_else(|| repository.join(".gate/ledger")),
    journal: repository.join(".gate/journal"),
    output: options
      .output
      .clone()
      .unwrap_or_else(|| repository.join("target/mutation")),
    lock: repository.join(".gate/run.lock"),
    timeout: std::time::Duration::from_secs(options.timeout_seconds),
    reverify: options.reverify,
    instrument,
    environment,
    now_seconds,
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn defaults_land_below_the_repository_where_the_existing_tools_look() {
    // Test: with default options on `/repo`, the ledger is `/repo/.gate/ledger`, the journal `/repo/.gate/journal`,
    // the lock `/repo/.gate/run.lock`, the output `/repo/target/mutation`, the timeout 1800 s, reverify 0, and the
    // key, environment and clock are the ones given.
    // Justification: the M1 driver and `.gitignore` already know these places; a different default would put
    // verdicts where nothing reads them.
    let settings = super::settings_for(
      &crate::options::Options::default(),
      std::path::Path::new("/repo"),
      crate::key::Key::of(b"i"),
      std::vec![("RUSTFLAGS".to_string(), "x".to_string())],
      1234,
    );
    std::assert_eq!(settings.repository, std::path::PathBuf::from("/repo"));
    std::assert_eq!(
      settings.ledger,
      std::path::PathBuf::from("/repo/.gate/ledger")
    );
    std::assert_eq!(
      settings.journal,
      std::path::PathBuf::from("/repo/.gate/journal")
    );
    std::assert_eq!(
      settings.lock,
      std::path::PathBuf::from("/repo/.gate/run.lock")
    );
    std::assert_eq!(
      settings.output,
      std::path::PathBuf::from("/repo/target/mutation")
    );
    std::assert_eq!(
      (settings.timeout, settings.reverify),
      (std::time::Duration::from_secs(1800), 0)
    );
    std::assert_eq!(settings.instrument, crate::key::Key::of(b"i"));
    std::assert_eq!(settings.environment.len(), 1);
    std::assert_eq!(settings.now_seconds, 1234);
  }

  #[test]
  fn the_ledger_and_output_flags_override_their_defaults_and_nothing_else() {
    // Test: `--ledger`, `--output`, `--timeout 90` and `--reverify 4` change exactly those four settings.
    // Justification: the journal and lock must not move with `--ledger`: they protect source files, not verdicts.
    let options = crate::options::Options {
      ledger: std::option::Option::Some(std::path::PathBuf::from("/elsewhere/ledger")),
      output: std::option::Option::Some(std::path::PathBuf::from("/elsewhere/out")),
      timeout_seconds: 90,
      reverify: 4,
      ..crate::options::Options::default()
    };
    let settings = super::settings_for(
      &options,
      std::path::Path::new("/repo"),
      crate::key::Key::of(b"i"),
      std::vec::Vec::new(),
      0,
    );
    std::assert_eq!(
      settings.ledger,
      std::path::PathBuf::from("/elsewhere/ledger")
    );
    std::assert_eq!(settings.output, std::path::PathBuf::from("/elsewhere/out"));
    std::assert_eq!(
      (settings.timeout, settings.reverify),
      (std::time::Duration::from_secs(90), 4)
    );
    std::assert_eq!(
      settings.journal,
      std::path::PathBuf::from("/repo/.gate/journal")
    );
    std::assert_eq!(
      settings.lock,
      std::path::PathBuf::from("/repo/.gate/run.lock")
    );
  }
}
