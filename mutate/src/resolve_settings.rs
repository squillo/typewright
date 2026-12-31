//! `resolve_settings`: the `RunSettings` for a command line, from the real repository, process and clock.
//!
//! The repository is made ABSOLUTE and symlink-free (`canonicalize`): the journal records the path of every file it
//! protects, so a relative path would restore the wrong file if `recover` ran from another directory. The
//! orchestrator's identity (`instrument_for`) is needed only by a command that keys verdicts (`run`); for the others
//! (`pending`, `recover`, `prune`, `preflight`) it is not read, and a repository without `mutate/` is fine, so they
//! are given a placeholder that nothing they do looks at.
//!
//! Paths given on the command line (`--output`, `--ledger`) are made ABSOLUTE too (`std::path::absolute`: against the
//! current directory, no symlink resolution, no I/O). The oracle gate's judge is a subprocess run in another directory
//! (`oracle/`) and is handed its corpus snapshot, which lives under the output, as an environment variable: a relative
//! `--output` named a directory that did not exist there, and that gate's unmutated baseline went red on the M1 (A1's
//! bootstrap run, 2026-11-01).
//!
//! Revision History
//! - 2026-10-28T14:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-11-02T00:08:20Z @AI(typewright-v1 P14 phase 4, found by the A1 bootstrap run): `--output` and `--ledger` are made absolute before
//! - 2026-11-02T17:32:26Z @AI(typewright-v1 P11 step A1 closure, found by the M1 bash `mutate` gate): ADDED `the_process_environment_reaches_the_settings_whatever_this_machine_sets`; RSS03 (the environment is lost) survived on the M1, where the process sets no `CARGO*`/`RUST*` variable, because the existing check compares the settings with `ambient_from_process()`, equal to an empty list there. The new test gives a child process `RUSTFLAGS` and asserts it arrives. No existing line changed.
//!   the settings are derived; a relative `--output` reached the oracle judge (cwd `oracle/`) as a relative corpus path.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): makes the repository canonical through the file port; its tests read the real repository through `DiskFiles` and the rest from `MemoryFiles`.

/// The settings for `options`; `needs_instrument` is true for a command that keys verdicts.
pub fn resolve_settings(
  files: &dyn crate::files_port::FilesPort,
  options: &crate::options::Options,
  needs_instrument: bool,
) -> std::result::Result<crate::run_settings::RunSettings, std::string::String> {
  let repository = files.canonical(&options.repository).map_err(|error| {
    std::format!(
      "cannot use the repository {}: {error}",
      options.repository.display()
    )
  })?;
  let absolute = |path: &std::path::PathBuf| {
    std::path::absolute(path)
      .map_err(|error| std::format!("cannot use the path {}: {error}", path.display()))
  };
  let options = crate::options::Options {
    ledger: options.ledger.as_ref().map(absolute).transpose()?,
    output: options.output.as_ref().map(absolute).transpose()?,
    ..options.clone()
  };
  let instrument = match crate::instrument_for::instrument_for(files, &repository) {
    std::result::Result::Ok(key) => key,
    std::result::Result::Err(error) if needs_instrument => {
      return std::result::Result::Err(std::format!("{error}"));
    }
    std::result::Result::Err(_) => crate::key::Key::of(b"no instrument: this command keys nothing"),
  };
  std::result::Result::Ok(crate::settings_for::settings_for(
    &options,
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
    let disk = crate::disk_files::DiskFiles;
    let manifest = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let given = manifest.join("src").join("..").join("..");
    let settings = super::resolve_settings(&disk, &options_for(&given), true)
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
      crate::instrument_for::instrument_for(&disk, &settings.repository).ok(),
      std::option::Option::Some(settings.instrument.clone())
    );
    std::assert!(settings.now_seconds > 1_700_000_000);
    std::assert_eq!(
      settings.environment,
      crate::ambient_from_process::ambient_from_process()
    );
  }

  #[test]
  fn the_process_environment_reaches_the_settings_whatever_this_machine_sets() {
    // Test: a child copy of this very test binary, started with `RUSTFLAGS` set for it alone, runs `resolve_settings`
    // and finds `RUSTFLAGS` in `settings.environment`; the parent only starts the child and checks that it passed.
    // Justification: the test above compares `settings.environment` with `ambient_from_process()`, which is equal to
    // an EMPTY list on a machine that sets no relevant variable, so a mutant that drops the environment survived on
    // the M1 (RSS03) and was killed only where the machine happened to set one. Setting a variable inside a test is
    // `unsafe` in this edition and this crate has none, so the variable is given to a child process instead.
    const PROBE: &str = "TYPEWRIGHT_MUTATE_AMBIENT_PROBE";
    const NAME: &str = "resolve_settings::tests::the_process_environment_reaches_the_settings_whatever_this_machine_sets";
    if std::env::var_os(PROBE).is_some() {
      let files = crate::memory_files::MemoryFiles::new();
      let empty = std::path::Path::new("/empty");
      files.put_dir(empty);
      let settings = super::resolve_settings(&files, &options_for(empty), false)
        .unwrap_or_else(|reason| std::panic!("{reason}"));
      std::assert!(
        settings
          .environment
          .iter()
          .any(|(name, value)| name == "RUSTFLAGS" && value == "-C opt-level=1"),
        "{:?}",
        settings.environment
      );
      return;
    }
    let executable = std::env::current_exe().unwrap_or_else(|error| std::panic!("{error}"));
    let output = std::process::Command::new(executable)
      .args(["--exact", NAME, "--test-threads", "1"])
      .env(PROBE, "1")
      .env("RUSTFLAGS", "-C opt-level=1")
      .output()
      .unwrap_or_else(|error| std::panic!("{error}"));
    let text = std::format!(
      "{}{}",
      std::string::String::from_utf8_lossy(&output.stdout),
      std::string::String::from_utf8_lossy(&output.stderr)
    );
    std::assert!(
      output.status.success() && text.contains("1 passed"),
      "{text}"
    );
  }

  #[test]
  fn a_repository_without_the_orchestrator_is_fine_for_pending_and_refused_for_run() {
    // Test: an empty directory resolves for a command that does not key verdicts, and is an error naming the
    // missing `Cargo.toml` for one that does; a directory that does not exist is an error for both.
    // Justification: `recover` must work on a machine where `mutate/` is the thing that is broken.
    let files = crate::memory_files::MemoryFiles::new();
    let empty = std::path::Path::new("/empty");
    files.put_dir(empty);
    std::assert!(super::resolve_settings(&files, &options_for(empty), false).is_ok());
    let refused = super::resolve_settings(&files, &options_for(empty), true);
    std::assert!(
      refused
        .as_ref()
        .err()
        .is_some_and(|reason| reason.contains("Cargo.toml")),
      "{refused:?}"
    );
    let missing = std::path::PathBuf::from("/nonexistent/typewright-mutate-repo");
    std::assert!(super::resolve_settings(&files, &options_for(&missing), false).is_err());
    std::assert!(super::resolve_settings(&files, &options_for(&missing), true).is_err());
  }

  #[test]
  fn a_relative_output_and_ledger_become_absolute_and_an_absolute_or_absent_one_is_kept() {
    // Test: `--output target/x` and `--ledger l` resolve to the current directory joined with them, an absolute
    // `--output` is unchanged, and an absent one is the default below the repository; every one is absolute.
    // Justification: the oracle gate's judge runs in another directory and is handed its corpus under the output as
    // an environment variable: a relative path there named a directory that did not exist, and the gate's unmutated
    // baseline went red on the M1 (A1's bootstrap run, 2026-11-01).
    let disk = crate::disk_files::DiskFiles;
    let manifest = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let current = std::env::current_dir().unwrap_or_else(|error| std::panic!("{error}"));
    let resolved = |output: std::option::Option<&str>, ledger: std::option::Option<&str>| {
      let options = crate::options::Options {
        output: output.map(std::path::PathBuf::from),
        ledger: ledger.map(std::path::PathBuf::from),
        ..options_for(&manifest)
      };
      super::resolve_settings(&disk, &options, false)
        .unwrap_or_else(|reason| std::panic!("{reason}"))
    };
    let relative = resolved(
      std::option::Option::Some("target/x"),
      std::option::Option::Some("l"),
    );
    std::assert_eq!(relative.output, current.join("target/x"));
    std::assert_eq!(relative.ledger, current.join("l"));
    let kept = resolved(
      std::option::Option::Some("/elsewhere/out"),
      std::option::Option::None,
    );
    std::assert_eq!(kept.output, std::path::PathBuf::from("/elsewhere/out"));
    let default = resolved(std::option::Option::None, std::option::Option::None);
    std::assert!(default.output.is_absolute() && default.ledger.is_absolute());
    std::assert!(default.output.starts_with(&default.repository));
  }
}
