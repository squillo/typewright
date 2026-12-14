//! `GapArrow<'s, T>`: what building an arrow of type `T` for a forward function's body gives, the `Lambda` or the
//! refusal.
//!
//! It names the result of the `Gap`'s arrow builders, and of the crate's own builders behind them, which
//! `Block::arrow1` and the other block builders share, keeping the parts a function declaration of the arrow needs.
//!
//! Revision History
//! - 2026-12-14T07:57:10Z @AI(typewright-v1 0.2.0 Phase C E, on the owner's ruling "Yes, all of Phase C (Recommended)"): NEW.

/// The arrow of type `T`, with its declaration's parts, or why it could not be built.
pub type GapArrow<'s, T> =
  std::result::Result<crate::rust::lambda::Lambda<'s, T>, crate::error::build_error::BuildError>;
