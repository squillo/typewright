//! `Exclusion`: one entry of `dom-gen/exclusions.toml`, a declaration dom-gen never generates, with its reason.
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(PRD-875-EXT TW-7 (c)-2, on Scott's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW.

/// One excluded declaration: the interface that declares it, its name in the file, and why it is excluded.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exclusion {
  /// The interface (or `declare var` constructor object) that declares the member.
  pub owner: std::string::String,
  /// The member's name, as the file spells it.
  pub member: std::string::String,
  /// Why it is not generated.
  pub reason: std::string::String,
}
