//! `StorageEntry`: one key and its value in a Web Storage area.
//!
//! Web Storage holds strings only, so both halves are strings; a vector that needs a structured
//! value stores the JSON text a script would (`JSON.stringify`), and reads it back the same way.
//!
//! Revision History
//! - 2026-10-15T02:30:00Z @AI(typewright-v1 W0-A): NEW. `key`, `value`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One stored key and its value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageEntry {
  /// The storage key.
  pub key: std::string::String,
  /// The stored string.
  pub value: std::string::String,
}
