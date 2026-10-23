//! `StorageEntry`: one key and its value in a Web Storage area.
//!
//! Web Storage holds strings only, so both halves are strings; a vector that needs a structured
//! value stores the JSON text a script would (`JSON.stringify`), and reads it back the same way.
//!
//! Revision History
//! - 2026-10-15T02:30:00Z @AI(PRD-875 W0-A): NEW. `key`, `value`.

/// One stored key and its value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageEntry {
  /// The storage key.
  pub key: std::string::String,
  /// The stored string.
  pub value: std::string::String,
}
