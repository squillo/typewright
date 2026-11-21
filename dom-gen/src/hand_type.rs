//! `HandType`: a Rust type as a hand marker names it, by the last segment of its path.
//!
//! `crate::rust::nullable::Nullable<Element>` is `Nullable` with the argument `Element`; lifetimes are dropped and
//! `()` is the name `()`. The markers are named by their last segment everywhere in `src/rust`, and the naming rule
//! is about that segment alone.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// A named Rust type and its type arguments.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct HandType {
  /// The last path segment (`Nullable`), or `()`.
  pub name: std::string::String,
  /// The type arguments, lifetimes dropped.
  pub arguments: std::vec::Vec<HandType>,
}
