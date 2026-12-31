//! A guard that puts a tracked fixture directory back as it found it, even when the test fails (typewright-v1 0.2.0 no
//! scratch trees).
//!
//! The integration tests run the orchestrator on tracked fixtures where they live (the owner's ruling "Tracked fixture
//! in place"). A run writes into the fixture: a mutation edits a source and restores it, the ledger, the journal and
//! the lock go under `.gate/`, the output and cargo's build under `target/`, and a test may write an input of its own.
//! On construction the guard first recovers, everywhere below the directory, each mutation that a killed earlier run
//! left journaled under a `.gate/journal`, and only then removes every `.gate/`, `target/`, `ledger` and
//! `mutation-receipt.txt` below it (a fixture holds none of them), and keeps the bytes of every other file; when it is dropped (the test returning, failing or panicking) it removes every file and directory it did
//! not keep and writes back each kept file whose bytes changed. It writes with `std::fs` itself, so a mutant of the
//! orchestrator's own restore cannot stop it.
//!
//! Revision History
//! - 2026-12-31T04:39:17Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): NEW.
//! - 2026-12-31T16:12:11Z @AI(typewright-v1 0.2.0 no scratch trees, the gate on 4f66d45): the guard replays every journal first and only then removes what runs leave, now also a `ledger` and a `mutation-receipt.txt`, so neither is ever kept as the fixture's own and restored at every drop; on the 4f66d45 gate a golden receipt kept that way was the one file that left `mutate/` differing from the commit.

/// What a tracked fixture directory held when the test began, put back when the guard drops.
pub struct FixtureGuard {
  root: std::path::PathBuf,
  kept: std::vec::Vec<(std::path::PathBuf, std::vec::Vec<u8>)>,
}

impl FixtureGuard {
  /// Recovers what a killed run left below `root`, then keeps every file below it.
  pub fn new(root: &std::path::Path) -> FixtureGuard {
    clear(root);
    let mut kept = std::vec::Vec::new();
    keep(root, &mut kept);
    FixtureGuard {
      root: root.to_path_buf(),
      kept,
    }
  }
}

impl Drop for FixtureGuard {
  fn drop(&mut self) {
    sweep(&self.root, &self.kept);
    for (path, bytes) in &self.kept {
      if std::fs::read(path).ok().as_ref() != std::option::Option::Some(bytes) {
        if let std::option::Option::Some(parent) = path.parent() {
          let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(path, bytes);
      }
    }
  }
}

/// Whether an entry named `name` is what a run leaves behind, which a fixture never holds: a `.gate/` (the ledger, the
/// journal and the lock), a `target/`, a `ledger` given by `--ledger`, or the `mutation-receipt.txt` a test or
/// `receipt write` puts at a repository's root.
fn left_by_a_run(name: &std::ffi::OsStr) -> bool {
  name == ".gate" || name == "target" || name == "ledger" || name == "mutation-receipt.txt"
}

/// Puts back each file a run's journal says it mutated, everywhere below `directory`, and only then removes what runs
/// left there, so that nothing a replay writes is kept as the fixture's own.
fn clear(directory: &std::path::Path) {
  recover(directory);
  remove_left(directory);
}

/// Replays every `.gate/journal` below `directory`.
fn recover(directory: &std::path::Path) {
  for entry in std::fs::read_dir(directory).into_iter().flatten().flatten() {
    let path = entry.path();
    if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
      continue;
    }
    if entry.file_name() == ".gate" {
      let journal = path.join("journal");
      if journal.is_dir() {
        let _ = typewright_mutate::journal_recover::journal_recover(
          &typewright_mutate::disk_files::DiskFiles,
          &journal,
        );
      }
    } else {
      recover(&path);
    }
  }
}

/// Removes every entry below `directory` that a run leaves behind.
fn remove_left(directory: &std::path::Path) {
  for entry in std::fs::read_dir(directory).into_iter().flatten().flatten() {
    let path = entry.path();
    let is_directory = entry.file_type().is_ok_and(|kind| kind.is_dir());
    if left_by_a_run(&entry.file_name()) {
      let _ = if is_directory {
        std::fs::remove_dir_all(&path)
      } else {
        std::fs::remove_file(&path)
      };
    } else if is_directory {
      remove_left(&path);
    }
  }
}

/// Pushes every file below `directory` with its bytes onto `kept`.
fn keep(
  directory: &std::path::Path,
  kept: &mut std::vec::Vec<(std::path::PathBuf, std::vec::Vec<u8>)>,
) {
  for entry in std::fs::read_dir(directory).into_iter().flatten().flatten() {
    let path = entry.path();
    if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
      keep(&path, kept);
    } else if let std::result::Result::Ok(bytes) = std::fs::read(&path) {
      kept.push((path, bytes));
    }
  }
}

/// Removes every file below `directory` that is not kept, and every directory that holds no kept file.
fn sweep(directory: &std::path::Path, kept: &[(std::path::PathBuf, std::vec::Vec<u8>)]) {
  for entry in std::fs::read_dir(directory).into_iter().flatten().flatten() {
    let path = entry.path();
    if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
      if kept.iter().any(|(file, _)| file.starts_with(&path)) {
        sweep(&path, kept);
      } else {
        let _ = std::fs::remove_dir_all(&path);
      }
    } else if !kept.iter().any(|(file, _)| *file == path) {
      let _ = std::fs::remove_file(&path);
    }
  }
}
