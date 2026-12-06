//! `Signature`: a call, construct, method or function signature.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
