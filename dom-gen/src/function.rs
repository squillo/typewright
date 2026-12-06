//! `Function`: `declare function f(...)`, with its overloads grouped under one name.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A global function.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Function {
  /// Its name.
  pub name: std::string::String,
  /// Each overload's signature, in declaration order.
  pub overloads: std::vec::Vec<crate::signature::Signature>,
  /// The 1-based line of each overload, in the same order.
  pub lines: std::vec::Vec<u32>,
}
