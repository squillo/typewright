//! `DiskFiles`: the `FilesPort` over the real file system, the only code in the orchestrator that calls `std::fs`.
//!
//! Each operation is the one call the orchestrator made before the port existed: `create_new` is `O_EXCL` with a
//! mode, `create_dirs` a recursive `DirBuilder` with a mode (`0o777` is `create_dir_all`), `rename` the
//! atomic `rename(2)`. Its writes are proven by the M1 gate's real runs (the owner's ruling "Read fixtures + gate");
//! its reads are tested against tracked fixture files.
//!
//! Revision History
//! - 2026-12-31T04:39:17Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): NEW.

/// The `FilesPort` over the real file system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, hexser::HexAdapter)]
#[hex(implements(crate::files_port_node::FilesPortNode))]
pub struct DiskFiles;

impl crate::files_port::FilesPort for DiskFiles {
  fn read(&self, path: &std::path::Path) -> std::io::Result<std::vec::Vec<u8>> {
    std::fs::read(path)
  }

  fn read_text(&self, path: &std::path::Path) -> std::io::Result<std::string::String> {
    std::fs::read_to_string(path)
  }

  fn read_at_most(&self, path: &std::path::Path, limit: u64) -> std::io::Result<std::vec::Vec<u8>> {
    let file = std::fs::File::open(path)?;
    let mut bytes = std::vec::Vec::new();
    std::io::Read::read_to_end(&mut std::io::Read::take(file, limit), &mut bytes)?;
    std::result::Result::Ok(bytes)
  }

  fn kind(&self, path: &std::path::Path) -> std::io::Result<crate::file_kind::FileKind> {
    let metadata = std::fs::symlink_metadata(path)?;
    let kind = metadata.file_type();
    std::result::Result::Ok(if kind.is_symlink() {
      crate::file_kind::FileKind::Link
    } else if kind.is_file() {
      crate::file_kind::FileKind::File {
        len: metadata.len(),
      }
    } else if kind.is_dir() {
      crate::file_kind::FileKind::Directory
    } else {
      crate::file_kind::FileKind::Other
    })
  }

  fn names(&self, path: &std::path::Path) -> std::io::Result<std::vec::Vec<std::ffi::OsString>> {
    std::fs::read_dir(path)?
      .map(|entry| entry.map(|entry| entry.file_name()))
      .collect()
  }

  fn write(&self, path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    std::fs::write(path, bytes)
  }

  fn append(&self, path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = std::fs::OpenOptions::new().append(true).open(path)?;
    std::io::Write::write_all(&mut file, bytes)
  }

  fn create_new(&self, path: &std::path::Path, bytes: &[u8], mode: u32) -> std::io::Result<()> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, mode);
    let mut file = options.open(path)?;
    let written = std::io::Write::write_all(&mut file, bytes);
    if written.is_err() {
      let _ = std::fs::remove_file(path);
    }
    written
  }

  fn set_mode(&self, path: &std::path::Path, mode: u32) -> std::io::Result<()> {
    std::fs::set_permissions(
      path,
      <std::fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode(mode),
    )
  }

  fn create_dirs(&self, path: &std::path::Path, mode: u32) -> std::io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, mode);
    builder.create(path)
  }

  fn rename(&self, from: &std::path::Path, to: &std::path::Path) -> std::io::Result<()> {
    std::fs::rename(from, to)
  }

  fn remove_file(&self, path: &std::path::Path) -> std::io::Result<()> {
    std::fs::remove_file(path)
  }

  fn remove_tree(&self, path: &std::path::Path) -> std::io::Result<()> {
    std::fs::remove_dir_all(path)
  }

  fn canonical(&self, path: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
    std::fs::canonicalize(path)
  }
}

#[cfg(test)]
mod tests {
  /// The tracked fixture directory these reads are tested against: `twelve.txt` (the 12 bytes `twelve bytes`) and
  /// `directory/inner.txt`.
  fn fixture() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/disk")
  }

  #[test]
  fn a_file_a_directory_a_link_and_a_device_are_told_apart_without_following_the_link() {
    // Test: `twelve.txt` is a file of length 12, `directory` a directory, `/dev/stdin` a link (it is one on macOS and
    // on Linux, to the process's descriptor 0), `/dev/null` something else (a device), and a missing path is
    // "not found".
    // Justification: every refusal of a link or a directory, and the size checks made before a read, rest on this one
    // answer from the disk. A tracked link cannot be the fixture: the orchestrator's own identity hashes `tests/`
    // and refuses a link there, so the system's own link is read instead.
    let disk: &dyn crate::files_port::FilesPort = &super::DiskFiles;
    std::assert_eq!(
      disk.kind(&fixture().join("twelve.txt")).ok(),
      std::option::Option::Some(crate::file_kind::FileKind::File { len: 12 })
    );
    std::assert_eq!(
      disk.kind(&fixture().join("directory")).ok(),
      std::option::Option::Some(crate::file_kind::FileKind::Directory)
    );
    std::assert_eq!(
      disk.kind(std::path::Path::new("/dev/stdin")).ok(),
      std::option::Option::Some(crate::file_kind::FileKind::Link)
    );
    std::assert_eq!(
      disk.kind(std::path::Path::new("/dev/null")).ok(),
      std::option::Option::Some(crate::file_kind::FileKind::Other)
    );
    std::assert_eq!(
      disk
        .kind(&fixture().join("absent.txt"))
        .map_err(|error| error.kind()),
      std::result::Result::Err(std::io::ErrorKind::NotFound)
    );
  }

  #[test]
  fn a_bounded_read_stops_at_its_limit_and_the_other_reads_take_the_whole_file() {
    // Test: `twelve.txt` read with a limit of 5 gives its first 5 bytes, with a limit of 12 and of 100 the whole file;
    // `read` and `read_text` give the whole file; the directory lists exactly `inner.txt`, and listing a file fails.
    // Justification: the receipt, the list and the bash output are read with a bound one byte past their limit, so a
    // bound that read on would let a file that grew after its size was checked be read whole.
    let disk: &dyn crate::files_port::FilesPort = &super::DiskFiles;
    let file = fixture().join("twelve.txt");
    std::assert_eq!(
      disk.read_at_most(&file, 5).ok(),
      std::option::Option::Some(b"twelv".to_vec())
    );
    for limit in [12, 100] {
      std::assert_eq!(
        disk.read_at_most(&file, limit).ok(),
        std::option::Option::Some(b"twelve bytes".to_vec()),
        "{limit}"
      );
    }
    std::assert_eq!(
      disk.read(&file).ok(),
      std::option::Option::Some(b"twelve bytes".to_vec())
    );
    std::assert_eq!(
      disk.read_text(&file).ok().as_deref(),
      std::option::Option::Some("twelve bytes")
    );
    std::assert_eq!(
      disk.names(&fixture().join("directory")).ok(),
      std::option::Option::Some(std::vec![std::ffi::OsString::from("inner.txt")])
    );
    std::assert!(disk.names(&file).is_err());
  }

  #[test]
  fn a_path_with_a_parent_step_is_made_canonical() {
    // Test: `directory/..` below the fixture is canonical as the fixture itself, absolute and with no `..` left.
    // Justification: the journal records absolute canonical paths, so a recovery run from another directory restores
    // the file that was mutated and not one of the same name elsewhere.
    let disk: &dyn crate::files_port::FilesPort = &super::DiskFiles;
    let canonical = disk
      .canonical(&fixture().join("directory").join(".."))
      .unwrap_or_else(|error| std::panic!("{error}"));
    std::assert!(canonical.is_absolute());
    std::assert!(
      !canonical
        .components()
        .any(|part| part == std::path::Component::ParentDir)
    );
    std::assert_eq!(
      disk.canonical(&fixture()).ok(),
      std::option::Option::Some(canonical)
    );
  }
}
