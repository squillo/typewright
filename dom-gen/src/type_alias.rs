//! `TypeAlias`: `type X<T> = ...;`.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A type alias.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TypeAlias {
  /// Its name.
  pub name: std::string::String,
  /// Its type parameters.
  pub type_parameters: std::vec::Vec<crate::type_parameter::TypeParameter>,
  /// The type it names.
  pub ty: crate::lib_type::LibType,
  /// The 1-based line of the declaration.
  pub line: u32,
}
