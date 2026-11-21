//! `DomInterfaceTables`: the per-variant answers of `DomInterface`'s const fns, as they are read.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// What `text`, `is_node` and (if it exists) `has_class` answer for each variant.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DomInterfaceTables {
  /// `text`, by variant.
  pub text: std::collections::BTreeMap<std::string::String, std::string::String>,
  /// `is_node`, by variant.
  pub is_node: std::collections::BTreeMap<std::string::String, bool>,
  /// `has_class`, by variant, if `DomInterface` has that fn.
  pub has_class: std::option::Option<std::collections::BTreeMap<std::string::String, bool>>,
}
