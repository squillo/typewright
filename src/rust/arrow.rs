//! `Arrow<'s, T>`: what building an arrow of type `T` gives, the arrow or the refusal.
//!
//! It names the result of `Block::arrow1`, `arrow2`, and `void_arrow1` through `void_arrow5`.
//! The function marker carries each parameter type and its return type.
//!
//! Revision History
//! - 2026-11-22T22:25:22Z @AI(typewright-v1 TW-7 (c) FnN, on the owner's ruling "Fn1 through Fn5 now"): NEW.
//! - 2026-11-28T20:38:57Z @AI(typewright-v1 iteration landing I2, on the owner's ruling "Expression body when it can"): name the result of building a value arrow as well.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The arrow of type `T`, or why it could not be built.
pub type Arrow<'s, T> =
  std::result::Result<crate::rust::ex::Ex<'s, T>, crate::error::build_error::BuildError>;
