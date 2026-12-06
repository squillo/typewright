//! `Interface`: one interface, with every re-opening folded in.
//!
//! The file re-opens 78 interfaces (`NodeList` again for its iterator, for example). TypeScript merges them, and so
//! does the model: one `Interface` per name, its `extends` and `members` in the order the declarations give them,
//! and `lines` holding the line of each declaration.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// An interface.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Interface {
  /// Its name.
  pub name: std::string::String,
  /// Its type parameters (every declaration must write the same ones).
  pub type_parameters: std::vec::Vec<crate::type_parameter::TypeParameter>,
  /// Its `extends` clause, without repeats.
  pub extends: std::vec::Vec<crate::heritage::Heritage>,
  /// Its members, in declaration order.
  pub members: std::vec::Vec<crate::member::Member>,
  /// The 1-based line of each declaration, in order.
  pub lines: std::vec::Vec<u32>,
  /// Its kind.
  pub class: crate::interface_class::InterfaceClass,
}
