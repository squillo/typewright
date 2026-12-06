//! `TypeParameter`: one type parameter, with its constraint and default.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
