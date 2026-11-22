//! `ExclusionTable`: `dom-gen/exclusions.toml`, the members dom-gen never generates.
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(PRD-875-EXT TW-7 (c)-2, on Scott's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW.

/// The exclusions: one rule, and three lists of single declarations.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExclusionTable {
  /// The reason no member marked `@deprecated` is generated.
  pub deprecated: std::string::String,
  /// The write side of a property or setter; the read is still generated.
  #[serde(default)]
  pub write: std::vec::Vec<crate::exclusion::Exclusion>,
  /// A method, not generated at all.
  #[serde(default)]
  pub call: std::vec::Vec<crate::exclusion::Exclusion>,
  /// A member of a `declare var` constructor object.
  #[serde(default, rename = "static")]
  pub statics: std::vec::Vec<crate::exclusion::Exclusion>,
}
