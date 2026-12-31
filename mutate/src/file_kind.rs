//! `FileKind`: what is at a path, as `FilesPort::kind` reads it, without following a symbolic link.
//!
//! The readers that refuse a link (a hashed tree, a ledger record, a receipt, the bash output) ask this before they
//! read, so a link is seen as a link and never as the file it names.
//!
//! Revision History
//! - 2026-12-31T04:39:17Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): NEW.

/// What is at a path, read without following a symbolic link.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
  /// A regular file of `len` bytes.
  File {
    /// Its length in bytes.
    len: u64,
  },
  /// A directory.
  Directory,
  /// A symbolic link, never followed.
  Link,
  /// Anything else: a device, a pipe, a socket.
  Other,
}
