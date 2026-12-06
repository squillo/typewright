//! `AreaRule`: one area of `dom-gen/areas.toml`, with the names, prefixes and roots that place a marker in it.
//!
//! Revision History
//! - 2026-11-21T08:21:34Z @AI(typewright-v1 TW-7 (c)-1, on the owner's rulings "Whole file, by area" and "Markers first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One area: its name, and the three rules that place a marker in it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AreaRule {
  /// The area's name: lowercase words joined by `-` (`ui-events`), the feature `dom-<name>`.
  pub name: std::string::String,
  /// A marker whose lib name starts with one of these is in the area (rule 2).
  #[serde(default)]
  pub prefixes: std::vec::Vec<std::string::String>,
  /// A marker with one of these among its proper ancestors is in the area (rule 3).
  #[serde(default)]
  pub roots: std::vec::Vec<std::string::String>,
  /// The lib names placed in the area by name (rule 1).
  #[serde(default)]
  pub names: std::vec::Vec<std::string::String>,
}
