//! `Function`: `declare function f(...)`, with its overloads grouped under one name.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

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
