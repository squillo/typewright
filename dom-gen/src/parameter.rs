//! `Parameter`: one parameter of a signature.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// A parameter: its name, its type, and whether it is optional or a rest parameter.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Parameter {
  /// The parameter's name.
  pub name: std::string::String,
  /// Its declared type (for a rest parameter, the array type the file writes).
  pub ty: crate::lib_type::LibType,
  /// `name?: T`.
  pub optional: bool,
  /// `...name: T`.
  pub rest: bool,
}
