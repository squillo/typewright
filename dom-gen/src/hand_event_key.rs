//! `HandEventKey`: a hand-written `EventKey`.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
