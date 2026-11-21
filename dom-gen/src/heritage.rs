//! `Heritage`: one entry of an interface's `extends` clause.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// `extends Name<Arguments>`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Heritage {
  /// The interface (or other type) extended, a qualified name joined with `.`.
  pub name: std::string::String,
  /// The type arguments, in order.
  pub arguments: std::vec::Vec<crate::lib_type::LibType>,
}
