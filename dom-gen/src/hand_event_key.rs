//! `HandEventKey`: a hand-written `EventKey`.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// An `impl EventKey for Key` in `src/rust`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandEventKey {
  /// The key's Rust name (`TransitionEnd`).
  pub name: std::string::String,
  /// Its `NAME` (`"transitionend"`).
  pub dom_name: std::string::String,
  /// The Rust name of its `Event` type.
  pub delivers: std::string::String,
  /// The file it is in.
  pub file: std::string::String,
}
