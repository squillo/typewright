//! `HandMarker`: a hand-written marker type that names a lib type.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): the spelling's doc reads `spelling`, the one required `Ty` item, in place of `ts_type`.

/// A type in `src/rust` that implements `Ty` and whose name is the naming rule's name for a lib type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandMarker {
  /// The Rust name (`HtmlElement`).
  pub name: std::string::String,
  /// The lib type it names (`HTMLElement`).
  pub lib: std::string::String,
  /// What its `spelling` returns.
  pub spelling: crate::hand_spelling::HandSpelling,
  /// The Rust names of the markers it implements `Extends<_>` for, in source order (the reflexive blanket impl
  /// excluded).
  pub extends: std::vec::Vec<std::string::String>,
  /// The file its `Ty` impl is in.
  pub file: std::string::String,
}
