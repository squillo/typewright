//! `TypeofAlias`: `declare var X: typeof Y;`, a second name for another value (`SVGMatrix` is `DOMMatrix`).
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// A `declare var` whose type is `typeof` another value.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TypeofAlias {
  /// The variable's name.
  pub name: std::string::String,
  /// The (qualified) name of the value it aliases.
  pub target: std::string::String,
  /// The 1-based line of the declaration.
  pub line: u32,
}
