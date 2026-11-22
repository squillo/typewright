//! `MappedType`: a lib type the typed layer already has a marker for, with the areas that marker needs.
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(PRD-875-EXT TW-7 (c)-2, on Scott's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW.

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
