//! A tracked fixture directory read into a tree in memory at its own path, for the tests (typewright-v1 0.2.0 no
//! scratch trees).
//!
//! A test that runs a process (`rustc` and `cargo` asked for the toolchain) needs the process's directory to exist on
//! the disk, and a test that changes files must not change a tracked one. So the fixture is read from the disk once,
//! into memory at the same path: the test changes the copy, and the processes run in the real directory.
//!
//! Revision History
//! - 2026-12-31T04:39:17Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): NEW.

/// The tracked directory `tests/fixtures/<name>` read into a new tree in memory at its own path, and that path.
pub(crate) fn memory_fixture(name: &str) -> (crate::memory_files::MemoryFiles, std::path::PathBuf) {
  let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .join("tests/fixtures")
    .join(name);
  let files = crate::memory_files::MemoryFiles::new();
  copy(&files, &dir);
  (files, dir)
}

/// Puts what the disk holds at `path` into `files` at the same path; a fixture holds files and directories only.
fn copy(files: &crate::memory_files::MemoryFiles, path: &std::path::Path) {
  let disk: &dyn crate::files_port::FilesPort = &crate::disk_files::DiskFiles;
  match disk.kind(path) {
    std::result::Result::Ok(crate::file_kind::FileKind::Directory) => {
      files.put_dir(path);
      for name in disk.names(path).unwrap_or_default() {
        copy(files, &path.join(name));
      }
    }
    std::result::Result::Ok(crate::file_kind::FileKind::File { .. }) => files.put_file(
      path,
      disk
        .read(path)
        .unwrap_or_else(|error| std::panic!("{}: {error}", path.display())),
    ),
    other => std::panic!(
      "{}: a fixture holds files and directories, not {other:?}",
      path.display()
    ),
  }
}
