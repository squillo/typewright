//! `HandMarker`: a hand-written marker type that names a lib type.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// A type in `src/rust` that implements `Ty` and whose name is the naming rule's name for a lib type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandMarker {
  /// The Rust name (`HtmlElement`).
  pub name: std::string::String,
  /// The lib type it names (`HTMLElement`).
  pub lib: std::string::String,
  /// What its `ts_type` returns.
  pub spelling: crate::hand_spelling::HandSpelling,
  /// The Rust names of the markers it implements `Extends<_>` for, in source order (the reflexive blanket impl
  /// excluded).
  pub extends: std::vec::Vec<std::string::String>,
  /// The file its `Ty` impl is in.
  pub file: std::string::String,
}
