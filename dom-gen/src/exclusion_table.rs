//! `ExclusionTable`: `dom-gen/exclusions.toml`, the members dom-gen never generates.
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(typewright-v1 TW-7 (c)-2, on the owner's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
