//! `Arrow<'s, T>`: what building an arrow of type `T` gives, the arrow or the refusal.
//!
//! It names the return type of `Block::void_arrow1` to `void_arrow5`, which would otherwise spell
//! `Result<Ex<'s, Fn5<A, B, C, D, E, TsVoid>>, BuildError>` in full.
//!
//! Revision History
//! - 2026-11-22T22:25:22Z @AI(PRD-875-EXT TW-7 (c) FnN, on Scott's ruling "Fn1 through Fn5 now"): NEW.

/// The arrow of type `T`, or why it could not be built.
pub type Arrow<'s, T> =
  std::result::Result<crate::rust::ex::Ex<'s, T>, crate::error::build_error::BuildError>;
