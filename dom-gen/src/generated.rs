//! `Generated`: what dom-gen writes into the crate, and the cargo features the crate must declare for it.
//!
//! Revision History
//! - 2026-11-21T08:21:34Z @AI(PRD-875-EXT TW-7 (c)-1, on Scott's rulings "Whole file, by area" and "Markers first"): NEW.

/// The generated files and the `dom-*` features they need.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Generated {
  /// Each file as (path relative to the crate root, text), in writing order.
  pub files: std::vec::Vec<(std::string::String, std::string::String)>,
  /// Each `dom-*` feature of the crate's `Cargo.toml`, with the features it turns on.
  pub features: std::collections::BTreeMap<
    std::string::String,
    std::collections::BTreeSet<std::string::String>,
  >,
}
