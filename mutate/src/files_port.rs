//! `FilesPort`: the one way the orchestrator touches files.
//!
//! Every journal entry, ledger record, receipt, lock, snapshot, list and source file the orchestrator reads or
//! writes goes through this port, so its logic takes the files as a value and a test hands it a tree held in memory
//! (`MemoryFiles`) instead of building one on disk. The command line builds `DiskFiles`, the only code that
//! calls `std::fs` (the owner's ruling "Data in, port at the edge"). The operations are the ones the orchestrator
//! performs, no more. Processes (cargo, git) are not files and stay real.
//!
//! What only the operating system can show (an atomic rename, a file's mode, `O_EXCL`, the pid lock on a real
//! disk) is proven by the M1 gate's real runs, not by a test of `DiskFiles`'s writes (the owner's ruling "Read
//! fixtures + gate").
//!
//! Revision History
//! - 2026-12-31T04:39:17Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): NEW.

/// The files the orchestrator reads and writes.
pub trait FilesPort: std::fmt::Debug + std::marker::Sync {
  /// The bytes of the file at `path`, following a symbolic link.
  fn read(&self, path: &std::path::Path) -> std::io::Result<std::vec::Vec<u8>>;

  /// The text of the file at `path`, following a symbolic link; bytes that are not UTF-8 are an error.
  fn read_text(&self, path: &std::path::Path) -> std::io::Result<std::string::String>;

  /// The first `limit` bytes of the file at `path` (all of them if it is shorter), following a symbolic link.
  fn read_at_most(&self, path: &std::path::Path, limit: u64) -> std::io::Result<std::vec::Vec<u8>>;

  /// What is at `path`, without following a symbolic link.
  fn kind(&self, path: &std::path::Path) -> std::io::Result<crate::file_kind::FileKind>;

  /// The names in the directory at `path`, in no promised order.
  fn names(&self, path: &std::path::Path) -> std::io::Result<std::vec::Vec<std::ffi::OsString>>;

  /// Makes the file at `path` hold `bytes`, creating it or replacing what it held.
  fn write(&self, path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()>;

  /// Adds `bytes` to the end of the existing file at `path`.
  fn append(&self, path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()>;

  /// Creates the file at `path` with `mode` and `bytes`, refusing if anything is there already (`O_EXCL`); a write that
  /// fails after the file was made removes it, so a failure leaves nothing behind.
  fn create_new(&self, path: &std::path::Path, bytes: &[u8], mode: u32) -> std::io::Result<()>;

  /// Gives the file at `path` the permission bits `mode`.
  fn set_mode(&self, path: &std::path::Path, mode: u32) -> std::io::Result<()>;

  /// Creates the directory at `path` and any missing parent, each with `mode`; one already there is kept.
  fn create_dirs(&self, path: &std::path::Path, mode: u32) -> std::io::Result<()>;

  /// Moves `from` to `to` in one step, replacing what `to` held.
  fn rename(&self, from: &std::path::Path, to: &std::path::Path) -> std::io::Result<()>;

  /// Removes the file (or the symbolic link itself) at `path`.
  fn remove_file(&self, path: &std::path::Path) -> std::io::Result<()>;

  /// Removes the directory at `path` and everything in it.
  fn remove_tree(&self, path: &std::path::Path) -> std::io::Result<()>;

  /// `path` made absolute, with every symbolic link in it resolved.
  fn canonical(&self, path: &std::path::Path) -> std::io::Result<std::path::PathBuf>;
}
