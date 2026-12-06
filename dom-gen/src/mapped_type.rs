//! `MappedType`: a lib type the typed layer already has a marker for, with the areas that marker needs.
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(typewright-v1 TW-7 (c)-2, on the owner's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A lib type as a Rust marker path.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct MappedType {
  /// The marker's path (`crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>`).
  pub rust: std::string::String,
  /// The areas whose features the marker needs; a primitive or a hand marker needs none.
  pub areas: std::collections::BTreeSet<std::string::String>,
  /// Whether it is `T | null`, which cannot be made nullable again.
  pub nullable: bool,
}
