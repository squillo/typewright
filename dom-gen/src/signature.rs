//! `Signature`: a call, construct, method or function signature.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// A signature: type parameters, an optional `this` type, parameters in order, and the return type.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Signature {
  /// The type parameters, in order.
  pub type_parameters: std::vec::Vec<crate::type_parameter::TypeParameter>,
  /// `this: T`, if written.
  pub this: std::option::Option<crate::lib_type::LibType>,
  /// The parameters, in order.
  pub parameters: std::vec::Vec<crate::parameter::Parameter>,
  /// The return type (for a construct signature, the type constructed).
  pub returns: crate::lib_type::LibType,
}
