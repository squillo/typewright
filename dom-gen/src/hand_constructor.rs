//! `HandConstructor`: a hand-written `Block` method that constructs an ES built-in.
//!
//! Revision History
//! - 2026-12-24T21:17:01Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "Hand-typed, lib-checked (Recommended)"): NEW.
//! - 2026-12-28T15:58:54Z @AI(typewright-v1 0.2.0 overlay promise, on the owner's rulings "resolve + Error reject (Recommended)" and "Keep what lowers (Recommended)"): `type_parameters`, appended last.

/// A method of an `impl Block` in `src/rust/es/` that ends in `self.global_construct("Class", args, refs)`:
/// `fn new_class(&mut self, a: &Ex<'s, A>, ..) -> Result<Ex<'s, C>, _>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandConstructor {
  /// The method's name.
  pub rust_name: std::string::String,
  /// The global class its body passes as a string: the class `new` reads.
  pub class: std::string::String,
  /// The `T` of each `&Ex<'s, T>` it takes, in order.
  pub parameters: std::vec::Vec<crate::hand_type::HandType>,
  /// The `T` of the `Ex<'s, T>` it returns: the marker of the value constructed.
  pub constructs: crate::hand_type::HandType,
  /// The file it is in.
  pub file: std::string::String,
  /// The names of its type parameters, in order (`T` of `new_promise<T>`), each standing for the lib's type parameter at
  /// the same place.
  pub type_parameters: std::vec::Vec<std::string::String>,
}
