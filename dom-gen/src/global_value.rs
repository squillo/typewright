//! `GlobalValue`: a global of any type other than an object literal or a `typeof` (`declare var document: Document;`).
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// A global value.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GlobalValue {
  /// Its name.
  pub name: std::string::String,
  /// Its type.
  pub ty: crate::lib_type::LibType,
  /// `var` or `const`.
  pub binding: crate::global_binding::GlobalBinding,
  /// The 1-based line of the declaration.
  pub line: u32,
}
