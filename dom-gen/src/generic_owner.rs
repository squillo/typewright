//! `GenericOwner`: the type arguments an `impl .. Ex<'s, Owner<..>>` block gives a generic owner, and its type parameters.
//!
//! `impl<'s, T: Ty> Ex<'s, TsMap<T>>` gives `TsMap` the argument `T`, a type parameter of the block. The member check
//! reads each member's types on that instantiation (`Map<string, T>`), with `T` standing for itself.
//!
//! Revision History
//! - 2026-12-30T06:00:13Z @AI(typewright-v1 0.2.0 Phase D step (b), Map and Set under the ES check, on the owner's ruling "Check in place (Recommended)"): NEW.

/// A generic owner's type arguments and the type parameters of the blocks that give them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GenericOwner {
  /// The owner's type arguments, as the block's self type writes them (`T` of `TsMap<T>`).
  pub arguments: std::vec::Vec<crate::hand_type::HandType>,
  /// The block's type parameters, by name (`T`).
  pub parameters: std::vec::Vec<std::string::String>,
}
