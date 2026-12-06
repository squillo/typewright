//! `MemberKey`: how a member is named.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
