//! `Heritage`: one entry of an interface's `extends` clause.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `extends Name<Arguments>`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Heritage {
  /// The interface (or other type) extended, a qualified name joined with `.`.
  pub name: std::string::String,
  /// The type arguments, in order.
  pub arguments: std::vec::Vec<crate::lib_type::LibType>,
}
