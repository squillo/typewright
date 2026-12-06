//! `Literal`: a literal type (`"click"`, `1`, `true`).
//!
//! A numeric literal keeps the text the file writes (`0xFFFFFFFF`, `-1`), so nothing is lost to a float.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
