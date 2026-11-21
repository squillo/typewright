//! `AreaTable`: `dom-gen/areas.toml`, the areas in order; the first is the core every other area depends on.
//!
//! Revision History
//! - 2026-11-21T08:21:34Z @AI(PRD-875-EXT TW-7 (c)-1, on Scott's rulings "Whole file, by area" and "Markers first"): NEW.

/// The areas, in table order.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AreaTable {
  /// The areas; the first is the core.
  pub area: std::vec::Vec<crate::area_rule::AreaRule>,
}
