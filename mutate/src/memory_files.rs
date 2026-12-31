//! `MemoryFiles`: the `FilesPort` over a tree held in memory, so a test hands the orchestrator files without
//! writing any to disk (the owner's rulings "Data in, port at the edge" and "The tests' scratch trees").
//!
//! It answers as a Unix file system does, for the owner of every entry. An absolute path is resolved one name at a
//! time from `/`, which is always a directory; a symbolic link on the way is followed (at most 40 of them), and
//! the last one too unless the operation reads the link itself (`kind`, `create_new`, `rename`, `remove_file`,
//! `remove_tree`). Each refusal is the operating system's own error number, so its kind and text are the ones a
//! disk gives: a missing name is `ENOENT`, a file on the way is `ENOTDIR`, a directory where a file is wanted
//! `EISDIR`, a name already there `EEXIST`, and a permission bit the owner lacks `EACCES` (passing through a
//! directory wants its `x`, listing it its `r`, and adding or removing a name its `w`; reading a file wants
//! its `r` and writing it its `w`). New entries take their mode less a umask of `0o022`. A SINK answers as
//! `/dev/null` does: a write to it succeeds and lands nowhere, and it reads back empty.
//!
//! Revision History
//! - 2026-12-31T04:39:17Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): NEW.

/// The umask a new entry's mode is taken less, as a login shell's `umask 022`.
const UMASK: u32 = 0o022;

/// The most symbolic links one resolution follows before it refuses.
const MAX_LINKS: usize = 40;

/// What the tree holds at a path.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Entry {
  /// A regular file.
  File { bytes: std::vec::Vec<u8>, mode: u32 },
  /// A directory.
  Directory { mode: u32 },
  /// A symbolic link to `target`.
  Link { target: std::path::PathBuf },
  /// A device that takes every write and reads back empty, as `/dev/null` does.
  Sink,
}

/// The operating system's error `number` (the same on Linux and macOS for every one used here).
fn os(number: i32) -> std::io::Error {
  std::io::Error::from_raw_os_error(number)
}

/// No such file or directory.
const ENOENT: i32 = 2;
/// Permission denied.
const EACCES: i32 = 13;
/// File exists.
const EEXIST: i32 = 17;
/// Not a directory.
const ENOTDIR: i32 = 20;
/// Is a directory.
const EISDIR: i32 = 21;

/// The names of `path` from the root, `.` dropped and `..` kept for the resolution to apply.
fn names_of(path: &std::path::Path) -> std::vec::Vec<std::ffi::OsString> {
  path
    .components()
    .filter_map(|component| match component {
      std::path::Component::Normal(name) => std::option::Option::Some(name.to_os_string()),
      std::path::Component::ParentDir => std::option::Option::Some(std::ffi::OsString::from("..")),
      _ => std::option::Option::None,
    })
    .collect()
}

/// The `FilesPort` over a tree held in memory.
#[derive(Debug, Default, hexser::HexAdapter)]
#[hex(implements(crate::files_port_node::FilesPortNode))]
pub struct MemoryFiles {
  entries: std::sync::Mutex<std::collections::BTreeMap<std::path::PathBuf, Entry>>,
}

impl MemoryFiles {
  /// An empty tree: only `/`.
  pub fn new() -> MemoryFiles {
    MemoryFiles::default()
  }

  /// The tree, locked; a panic in another test thread does not hide it.
  fn tree(
    &self,
  ) -> std::sync::MutexGuard<'_, std::collections::BTreeMap<std::path::PathBuf, Entry>> {
    self
      .entries
      .lock()
      .unwrap_or_else(std::sync::PoisonError::into_inner)
  }

  /// Puts `entry` at `path`, with every missing parent a directory of mode `0o755`, replacing what was there.
  fn put(&self, path: &std::path::Path, entry: Entry) {
    let mut tree = self.tree();
    let mut parent = std::path::PathBuf::from("/");
    let names = names_of(path);
    for name in names.iter().take(names.len().saturating_sub(1)) {
      parent.push(name);
      tree
        .entry(parent.clone())
        .or_insert(Entry::Directory { mode: 0o755 });
    }
    tree.insert(std::path::Path::new("/").join(path), entry);
  }

  /// Puts a file of mode `0o644` holding `bytes` at `path` (its parents made), replacing what was there.
  pub fn put_file(
    &self,
    path: impl std::convert::AsRef<std::path::Path>,
    bytes: impl std::convert::AsRef<[u8]>,
  ) {
    self.put(
      path.as_ref(),
      Entry::File {
        bytes: bytes.as_ref().to_vec(),
        mode: 0o644,
      },
    );
  }

  /// Puts a directory of mode `0o755` at `path` (its parents made), replacing what was there.
  pub fn put_dir(&self, path: impl std::convert::AsRef<std::path::Path>) {
    self.put(path.as_ref(), Entry::Directory { mode: 0o755 });
  }

  /// Puts a symbolic link to `target` at `path` (its parents made), replacing what was there.
  pub fn put_link(
    &self,
    path: impl std::convert::AsRef<std::path::Path>,
    target: impl std::convert::AsRef<std::path::Path>,
  ) {
    self.put(
      path.as_ref(),
      Entry::Link {
        target: target.as_ref().to_path_buf(),
      },
    );
  }

  /// Puts a sink, as `/dev/null` is, at `path` (its parents made), replacing what was there.
  pub fn put_sink(&self, path: impl std::convert::AsRef<std::path::Path>) {
    self.put(path.as_ref(), Entry::Sink);
  }

  /// The permission bits of the file or directory at `path` (a link is not followed), if one is there.
  pub fn mode_of(
    &self,
    path: impl std::convert::AsRef<std::path::Path>,
  ) -> std::option::Option<u32> {
    match self
      .tree()
      .get(&std::path::Path::new("/").join(path.as_ref()))
    {
      std::option::Option::Some(Entry::File { mode, .. } | Entry::Directory { mode }) => {
        std::option::Option::Some(*mode)
      }
      _ => std::option::Option::None,
    }
  }
}

/// The mode of the directory at `path` in `tree` (`/` is `0o755`), or `None` if it is not a directory.
fn directory_mode(
  tree: &std::collections::BTreeMap<std::path::PathBuf, Entry>,
  path: &std::path::Path,
) -> std::option::Option<u32> {
  match tree.get(path) {
    std::option::Option::Some(Entry::Directory { mode }) => std::option::Option::Some(*mode),
    std::option::Option::None if path == std::path::Path::new("/") => {
      std::option::Option::Some(0o755)
    }
    _ => std::option::Option::None,
  }
}

/// `path` resolved in `tree`: each name looked up from `/` through directories the owner may pass (`x`), each
/// link on the way followed, and the last one too when `follow_last`. The last name need not exist; one before it
/// must, as a directory.
fn resolve(
  tree: &std::collections::BTreeMap<std::path::PathBuf, Entry>,
  path: &std::path::Path,
  follow_last: bool,
) -> std::io::Result<std::path::PathBuf> {
  let mut resolved = std::path::PathBuf::from("/");
  let mut rest: std::vec::Vec<std::ffi::OsString> = names_of(path).into_iter().rev().collect();
  let mut links = 0;
  while let std::option::Option::Some(name) = rest.pop() {
    if name == ".." {
      resolved.pop();
      continue;
    }
    if directory_mode(tree, &resolved).is_some_and(|mode| mode & 0o100 == 0) {
      return std::result::Result::Err(os(EACCES));
    }
    let candidate = resolved.join(&name);
    let last = rest.is_empty();
    match tree.get(&candidate) {
      std::option::Option::Some(Entry::Link { target }) if !last || follow_last => {
        links += 1;
        if links > MAX_LINKS {
          return std::result::Result::Err(std::io::Error::other(
            "too many levels of symbolic links",
          ));
        }
        if target.is_absolute() {
          resolved = std::path::PathBuf::from("/");
        }
        rest.extend(names_of(target).into_iter().rev());
      }
      std::option::Option::Some(Entry::Directory { .. }) => resolved = candidate,
      std::option::Option::Some(_) | std::option::Option::None if last => resolved = candidate,
      std::option::Option::Some(_) => return std::result::Result::Err(os(ENOTDIR)),
      std::option::Option::None => return std::result::Result::Err(os(ENOENT)),
    }
  }
  std::result::Result::Ok(resolved)
}

/// `Ok` if the owner may add or remove a name in the directory that holds `path` (its `w`).
fn may_change_parent(
  tree: &std::collections::BTreeMap<std::path::PathBuf, Entry>,
  path: &std::path::Path,
) -> std::io::Result<()> {
  let parent = path.parent().unwrap_or(std::path::Path::new("/"));
  match directory_mode(tree, parent) {
    std::option::Option::Some(mode) if mode & 0o200 == 0 => std::result::Result::Err(os(EACCES)),
    _ => std::result::Result::Ok(()),
  }
}

/// `path` and every entry below it in `tree`.
fn subtree(
  tree: &std::collections::BTreeMap<std::path::PathBuf, Entry>,
  path: &std::path::Path,
) -> std::vec::Vec<std::path::PathBuf> {
  tree
    .keys()
    .filter(|key| key.starts_with(path))
    .cloned()
    .collect()
}

impl crate::files_port::FilesPort for MemoryFiles {
  fn read(&self, path: &std::path::Path) -> std::io::Result<std::vec::Vec<u8>> {
    let tree = self.tree();
    let resolved = resolve(&tree, path, true)?;
    match tree.get(&resolved) {
      std::option::Option::Some(Entry::File { mode, .. }) if mode & 0o400 == 0 => {
        std::result::Result::Err(os(EACCES))
      }
      std::option::Option::Some(Entry::File { bytes, .. }) => {
        std::result::Result::Ok(bytes.clone())
      }
      std::option::Option::Some(Entry::Sink) => std::result::Result::Ok(std::vec::Vec::new()),
      std::option::Option::Some(_) => std::result::Result::Err(os(EISDIR)),
      std::option::Option::None if directory_mode(&tree, &resolved).is_some() => {
        std::result::Result::Err(os(EISDIR))
      }
      std::option::Option::None => std::result::Result::Err(os(ENOENT)),
    }
  }

  fn read_text(&self, path: &std::path::Path) -> std::io::Result<std::string::String> {
    std::string::String::from_utf8(self.read(path)?).map_err(|_| {
      std::io::Error::new(
        std::io::ErrorKind::InvalidData,
        "stream did not contain valid UTF-8",
      )
    })
  }

  fn read_at_most(&self, path: &std::path::Path, limit: u64) -> std::io::Result<std::vec::Vec<u8>> {
    let mut bytes = self.read(path)?;
    bytes.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
    std::result::Result::Ok(bytes)
  }

  fn kind(&self, path: &std::path::Path) -> std::io::Result<crate::file_kind::FileKind> {
    let tree = self.tree();
    let resolved = resolve(&tree, path, false)?;
    match tree.get(&resolved) {
      std::option::Option::Some(Entry::File { bytes, .. }) => {
        std::result::Result::Ok(crate::file_kind::FileKind::File {
          len: u64::try_from(bytes.len()).unwrap_or(u64::MAX),
        })
      }
      std::option::Option::Some(Entry::Directory { .. }) => {
        std::result::Result::Ok(crate::file_kind::FileKind::Directory)
      }
      std::option::Option::Some(Entry::Link { .. }) => {
        std::result::Result::Ok(crate::file_kind::FileKind::Link)
      }
      std::option::Option::Some(Entry::Sink) => {
        std::result::Result::Ok(crate::file_kind::FileKind::Other)
      }
      std::option::Option::None if directory_mode(&tree, &resolved).is_some() => {
        std::result::Result::Ok(crate::file_kind::FileKind::Directory)
      }
      std::option::Option::None => std::result::Result::Err(os(ENOENT)),
    }
  }

  fn names(&self, path: &std::path::Path) -> std::io::Result<std::vec::Vec<std::ffi::OsString>> {
    let tree = self.tree();
    let resolved = resolve(&tree, path, true)?;
    match directory_mode(&tree, &resolved) {
      std::option::Option::Some(mode) if mode & 0o400 == 0 => std::result::Result::Err(os(EACCES)),
      std::option::Option::Some(_) => std::result::Result::Ok(
        tree
          .keys()
          .filter(|key| key.parent() == std::option::Option::Some(resolved.as_path()))
          .filter_map(|key| key.file_name().map(std::ffi::OsStr::to_os_string))
          .collect(),
      ),
      std::option::Option::None if tree.contains_key(&resolved) => {
        std::result::Result::Err(os(ENOTDIR))
      }
      std::option::Option::None => std::result::Result::Err(os(ENOENT)),
    }
  }

  fn write(&self, path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut tree = self.tree();
    let resolved = resolve(&tree, path, true)?;
    let is_directory = directory_mode(&tree, &resolved).is_some();
    match tree.get_mut(&resolved) {
      std::option::Option::Some(Entry::File { mode, .. }) if *mode & 0o200 == 0 => {
        std::result::Result::Err(os(EACCES))
      }
      std::option::Option::Some(Entry::File { bytes: held, .. }) => {
        *held = bytes.to_vec();
        std::result::Result::Ok(())
      }
      std::option::Option::Some(Entry::Sink) => std::result::Result::Ok(()),
      std::option::Option::Some(_) => std::result::Result::Err(os(EISDIR)),
      std::option::Option::None if is_directory => std::result::Result::Err(os(EISDIR)),
      std::option::Option::None => {
        may_change_parent(&tree, &resolved)?;
        tree.insert(
          resolved,
          Entry::File {
            bytes: bytes.to_vec(),
            mode: 0o666 & !UMASK,
          },
        );
        std::result::Result::Ok(())
      }
    }
  }

  fn append(&self, path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut tree = self.tree();
    let resolved = resolve(&tree, path, true)?;
    let is_directory = directory_mode(&tree, &resolved).is_some();
    match tree.get_mut(&resolved) {
      std::option::Option::Some(Entry::File { mode, .. }) if *mode & 0o200 == 0 => {
        std::result::Result::Err(os(EACCES))
      }
      std::option::Option::Some(Entry::File { bytes: held, .. }) => {
        held.extend_from_slice(bytes);
        std::result::Result::Ok(())
      }
      std::option::Option::Some(Entry::Sink) => std::result::Result::Ok(()),
      _ if is_directory => std::result::Result::Err(os(EISDIR)),
      _ => std::result::Result::Err(os(ENOENT)),
    }
  }

  fn create_new(&self, path: &std::path::Path, bytes: &[u8], mode: u32) -> std::io::Result<()> {
    let mut tree = self.tree();
    let resolved = resolve(&tree, path, false)?;
    if tree.contains_key(&resolved) || directory_mode(&tree, &resolved).is_some() {
      return std::result::Result::Err(os(EEXIST));
    }
    may_change_parent(&tree, &resolved)?;
    tree.insert(
      resolved,
      Entry::File {
        bytes: bytes.to_vec(),
        mode: mode & 0o777 & !UMASK,
      },
    );
    std::result::Result::Ok(())
  }

  fn set_mode(&self, path: &std::path::Path, mode: u32) -> std::io::Result<()> {
    let mut tree = self.tree();
    let resolved = resolve(&tree, path, true)?;
    match tree.get_mut(&resolved) {
      std::option::Option::Some(
        Entry::File { mode: held, .. } | Entry::Directory { mode: held },
      ) => {
        *held = mode & 0o777;
        std::result::Result::Ok(())
      }
      std::option::Option::Some(_) => std::result::Result::Ok(()),
      std::option::Option::None => std::result::Result::Err(os(ENOENT)),
    }
  }

  fn create_dirs(&self, path: &std::path::Path, mode: u32) -> std::io::Result<()> {
    let mut tree = self.tree();
    let names = names_of(path);
    let mut prefix = std::path::PathBuf::from("/");
    for (index, name) in names.iter().enumerate() {
      prefix.push(name);
      let resolved = resolve(&tree, &prefix, true)?;
      if directory_mode(&tree, &resolved).is_some() {
        continue;
      }
      if tree.contains_key(&resolved) {
        let last = index + 1 == names.len();
        return std::result::Result::Err(os(if last { EEXIST } else { ENOTDIR }));
      }
      may_change_parent(&tree, &resolved)?;
      tree.insert(
        resolved,
        Entry::Directory {
          mode: mode & 0o777 & !UMASK,
        },
      );
    }
    std::result::Result::Ok(())
  }

  fn rename(&self, from: &std::path::Path, to: &std::path::Path) -> std::io::Result<()> {
    let mut tree = self.tree();
    let source = resolve(&tree, from, false)?;
    let target = resolve(&tree, to, false)?;
    let moving = match tree.get(&source) {
      std::option::Option::Some(entry) => entry.clone(),
      std::option::Option::None => return std::result::Result::Err(os(ENOENT)),
    };
    if source == target {
      return std::result::Result::Ok(());
    }
    let source_is_directory = std::matches!(moving, Entry::Directory { .. });
    match tree.get(&target) {
      std::option::Option::Some(Entry::Directory { .. }) if !source_is_directory => {
        return std::result::Result::Err(os(EISDIR));
      }
      std::option::Option::Some(Entry::Directory { .. }) if subtree(&tree, &target).len() > 1 => {
        return std::result::Result::Err(std::io::Error::other("directory not empty"));
      }
      std::option::Option::Some(Entry::Directory { .. }) | std::option::Option::None => {}
      std::option::Option::Some(_) if source_is_directory => {
        return std::result::Result::Err(os(ENOTDIR));
      }
      std::option::Option::Some(_) => {}
    }
    may_change_parent(&tree, &source)?;
    may_change_parent(&tree, &target)?;
    let moved: std::vec::Vec<(std::path::PathBuf, Entry)> = subtree(&tree, &source)
      .into_iter()
      .filter_map(|key| {
        let entry = tree.remove(&key)?;
        let below = key.strip_prefix(&source).ok()?.to_path_buf();
        std::option::Option::Some((target.join(below), entry))
      })
      .collect();
    for key in subtree(&tree, &target) {
      tree.remove(&key);
    }
    tree.extend(moved);
    std::result::Result::Ok(())
  }

  fn remove_file(&self, path: &std::path::Path) -> std::io::Result<()> {
    let mut tree = self.tree();
    let resolved = resolve(&tree, path, false)?;
    match tree.get(&resolved) {
      std::option::Option::Some(Entry::Directory { .. }) => std::result::Result::Err(os(EISDIR)),
      std::option::Option::Some(_) => {
        may_change_parent(&tree, &resolved)?;
        tree.remove(&resolved);
        std::result::Result::Ok(())
      }
      std::option::Option::None if directory_mode(&tree, &resolved).is_some() => {
        std::result::Result::Err(os(EISDIR))
      }
      std::option::Option::None => std::result::Result::Err(os(ENOENT)),
    }
  }

  fn remove_tree(&self, path: &std::path::Path) -> std::io::Result<()> {
    let mut tree = self.tree();
    let resolved = resolve(&tree, path, false)?;
    match tree.get(&resolved) {
      std::option::Option::Some(Entry::Directory { .. } | Entry::Link { .. }) => {
        may_change_parent(&tree, &resolved)?;
        for key in subtree(&tree, &resolved) {
          tree.remove(&key);
        }
        std::result::Result::Ok(())
      }
      std::option::Option::Some(_) => std::result::Result::Err(os(ENOTDIR)),
      std::option::Option::None => std::result::Result::Err(os(ENOENT)),
    }
  }

  fn canonical(&self, path: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
    let tree = self.tree();
    let resolved = resolve(&tree, path, true)?;
    if tree.contains_key(&resolved) || directory_mode(&tree, &resolved).is_some() {
      std::result::Result::Ok(resolved)
    } else {
      std::result::Result::Err(os(ENOENT))
    }
  }
}
