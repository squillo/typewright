//! `Literal`: a literal type (`"click"`, `1`, `true`).
//!
//! A numeric literal keeps the text the file writes (`0xFFFFFFFF`, `-1`), so nothing is lost to a float.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// A literal type.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Literal {
  /// A string literal type, by its value.
  String(std::string::String),
  /// A numeric literal type, by its source text (a leading `-` included).
  Number(std::string::String),
  /// `true` or `false`.
  Boolean(bool),
}
