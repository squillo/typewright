//! `ConstructorObject`: `declare var X: { prototype: X; new (...): X; ... }`.
//!
//! The value side of a class: its `prototype`, its construct signatures and its static members. Whether a construct
//! signature is real at run time is not something the file can say (plan §0, finding 4).
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// A `declare var` whose type is an object type literal.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConstructorObject {
  /// The variable's name.
  pub name: std::string::String,
  /// The object type's members.
  pub members: std::vec::Vec<crate::member::Member>,
  /// The 1-based line of the declaration.
  pub line: u32,
}
