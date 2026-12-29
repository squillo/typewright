//! `GapFunction<'s, T>`: what building a forward function's body that reads its own `arguments` gives, the
//! `FunctionBody` or the refusal.
//!
//! It names the result of `Gap::void_function` to `void_function5`, as `GapArrow` names the result of a gap's arrow
//! builders.
//!
//! Revision History
//! - 2026-12-29T04:19:53Z @AI(typewright-v1 0.2.0 own arguments, on the owner's rulings "Typed, function bodies only (Recommended)" and "Void, 0-5 params (Recommended)"): created.

/// The function body of type `T`, or why it could not be built.
pub type GapFunction<'s, T> = std::result::Result<
  crate::rust::function_body::FunctionBody<'s, T>,
  crate::error::build_error::BuildError,
>;
