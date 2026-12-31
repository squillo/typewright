//! `prune_command`: removes old or unbelievable ledger records, or says which it would.
//!
//! Lists the ledger (`ledger_keys`), asks `ledger_get` about each, plans (`prune_plan`), and with `--yes` removes. A
//! failure to remove is exit 2 with the error and stops at that record (the ones before it are already gone).
//!
//! Revision History
//! - 2026-10-28T13:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): lists, reads and removes ledger records through the file port; its tests run on `MemoryFiles`.

/// Prunes the ledger at `ledger` as of `now_seconds`; `yes` makes it real.
pub fn prune_command(
  files: &dyn crate::files_port::FilesPort,
  ledger: &std::path::Path,
  now_seconds: u64,
  older_than_days: u64,
  yes: bool,
) -> (
  crate::gate_exit::GateExit,
  std::vec::Vec<std::string::String>,
) {
  let keys = match crate::ledger_keys::ledger_keys(files, ledger) {
    std::result::Result::Ok(keys) => keys,
    std::result::Result::Err(error) => {
      return (
        crate::gate_exit::GateExit::Refused,
        std::vec![std::format!("{error}")],
      );
    }
  };
  let found: std::vec::Vec<(crate::key::Key, crate::lookup::Lookup)> = keys
    .iter()
    .map(|key| {
      (
        key.clone(),
        crate::ledger_get::ledger_get(files, ledger, key),
      )
    })
    .collect();
  let plan = crate::prune_plan::prune_plan(&found, now_seconds, older_than_days);
  if yes {
    for (key, _) in &plan {
      if let std::result::Result::Err(error) =
        crate::ledger_remove::ledger_remove(files, ledger, key)
      {
        return (
          crate::gate_exit::GateExit::Refused,
          std::vec![std::format!("{error}")],
        );
      }
    }
  }
  (
    crate::gate_exit::GateExit::Ok,
    crate::render_prune::render_prune(&plan, keys.len(), yes),
  )
}

#[cfg(test)]
mod tests {
  fn record(seed: &str, unix_seconds: u64) -> crate::ledger_record::LedgerRecord {
    crate::ledger_record::LedgerRecord {
      key: crate::key::Key::of(seed.as_bytes()),
      base: crate::key::Key::of(b"b"),
      label: "x".to_string(),
      tests: std::vec!["t".to_string()],
      unix_seconds,
    }
  }

  /// Where the ledger is, in memory.
  const LEDGER: &str = "/ledger";

  /// A ledger in memory with a fresh record, a 90-day-old one and a garbage file.
  fn ledger() -> crate::memory_files::MemoryFiles {
    let files = crate::memory_files::MemoryFiles::new();
    let dir = std::path::Path::new(LEDGER);
    let day = 86_400;
    for (seed, when) in [("fresh", 99 * day), ("old", 10 * day)] {
      std::assert!(crate::ledger_put::ledger_put(&files, dir, &record(seed, when)).is_ok());
    }
    let broken = crate::ledger_path::ledger_path(dir, &crate::key::Key::of(b"broken"));
    files.put_file(&broken, "garbage");
    files
  }

  #[test]
  fn a_dry_run_lists_the_old_and_the_broken_and_removes_nothing() {
    // Test: with a fresh record, a 90-day-old one and a garbage file, `prune` at 30 days without `--yes` plans two
    // removals out of three, prints `would remove`, exits 0, and all three records are still there.
    // Justification: the default must be safe.
    let files = ledger();
    let dir = std::path::Path::new(LEDGER);
    let (exit, lines) = super::prune_command(&files, dir, 100 * 86_400, 30, false);
    std::assert_eq!(exit, crate::gate_exit::GateExit::Ok);
    std::assert_eq!(
      lines
        .iter()
        .filter(|line| line.starts_with("would remove "))
        .count(),
      2,
      "{lines:?}"
    );
    std::assert!(
      lines
        .last()
        .is_some_and(|line| line.contains("2 of 3") && line.contains("dry run")),
      "{lines:?}"
    );
    std::assert_eq!(
      crate::ledger_keys::ledger_keys(&files, dir).map(|keys| keys.len()),
      std::result::Result::Ok(3)
    );
  }

  #[test]
  fn with_yes_the_old_and_the_broken_go_and_the_fresh_one_stays_served() {
    // Test: with `--yes`, two records are removed, the fresh one is still a hit, the old one and the broken one are
    // misses, and the lines say `removed`.
    // Justification: the real run does exactly the plan.
    let files = ledger();
    let dir = std::path::Path::new(LEDGER);
    let (exit, lines) = super::prune_command(&files, dir, 100 * 86_400, 30, true);
    std::assert_eq!(exit, crate::gate_exit::GateExit::Ok);
    std::assert!(
      lines
        .last()
        .is_some_and(|line| line == "== prune: 2 of 3 record(s) removed"),
      "{lines:?}"
    );
    std::assert!(matches!(
      crate::ledger_get::ledger_get(&files, dir, &crate::key::Key::of(b"fresh")),
      crate::lookup::Lookup::Hit(_)
    ));
    std::assert_eq!(
      crate::ledger_get::ledger_get(&files, dir, &crate::key::Key::of(b"old")),
      crate::lookup::Lookup::Miss
    );
    std::assert_eq!(
      crate::ledger_get::ledger_get(&files, dir, &crate::key::Key::of(b"broken")),
      crate::lookup::Lookup::Miss
    );
  }

  #[test]
  fn a_ledger_that_does_not_exist_has_nothing_to_prune() {
    // Test: no ledger directory gives exit 0 and `0 of 0`.
    // Justification: a machine that has never recorded anything.
    let (exit, lines) = super::prune_command(
      &crate::memory_files::MemoryFiles::new(),
      std::path::Path::new(LEDGER),
      1,
      30,
      true,
    );
    std::assert_eq!(exit, crate::gate_exit::GateExit::Ok);
    std::assert!(lines[0].contains("0 of 0"), "{lines:?}");
  }
}
