//! `MemberKey`: how a member is named.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// A member's key.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MemberKey {
  /// An identifier: `target`.
  Name(std::string::String),
  /// A string literal: `"click"` (the event and tag maps).
  Text(std::string::String),
  /// A well-known symbol: `[Symbol.iterator]`, by the symbol's name.
  Symbol(std::string::String),
  /// No key: a call, construct or index signature.
  Unnamed,
}
