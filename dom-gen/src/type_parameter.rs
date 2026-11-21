//! `TypeParameter`: one type parameter, with its constraint and default.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// A type parameter: `<K extends keyof M = D>`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TypeParameter {
  /// Its name.
  pub name: std::string::String,
  /// `extends C`, if written.
  pub constraint: std::option::Option<crate::lib_type::LibType>,
  /// `= D`, if written.
  pub default: std::option::Option<crate::lib_type::LibType>,
}
