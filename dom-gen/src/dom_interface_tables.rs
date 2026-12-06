//! `DomInterfaceTables`: the per-variant answers of `DomInterface`'s const fns, as they are read.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-11-25T23:24:18Z @AI(typewright-v1 TW-7 step (e), on the owner's rulings "Admit in_worker names" and "Re-pin both"): `in_worker`, appended last, read as `has_class` is.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): carry the checked DOM collection facts through dom interface tables.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// What `text`, `is_node` and (if they exist) `has_class` and `in_worker` answer for each variant.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DomInterfaceTables {
  /// `text`, by variant.
  pub text: std::collections::BTreeMap<std::string::String, std::string::String>,
  /// `is_node`, by variant.
  pub is_node: std::collections::BTreeMap<std::string::String, bool>,
  /// `has_class`, by variant, if `DomInterface` has that fn.
  pub has_class: std::option::Option<std::collections::BTreeMap<std::string::String, bool>>,
  /// `in_worker`, by variant, if `DomInterface` has that fn.
  pub in_worker: std::option::Option<std::collections::BTreeMap<std::string::String, bool>>,
  /// The hand element fact, when declared.
  pub is_element: std::option::Option<std::collections::BTreeMap<std::string::String, bool>>,
}
