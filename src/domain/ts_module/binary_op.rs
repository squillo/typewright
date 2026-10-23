//! `BinaryOp`: the closed set of infix operators an `Expr::Binary` applies.
//!
//! Language-neutral (Scott's F3): an operator here is a MEANING, never a spelling. The
//! TypeScript/JavaScript printer spells each from its token table and binds it by its precedence
//! table (`precedence::Precedence::of_binary`); the Python printer (W5-HERMES) owns its own of both.
//! `InstanceOf` is the runtime narrowing a DOM lookup needs (`target instanceof Element`, its right
//! operand usually `Expr::dom_class`): the JavaScript that runs checks it and TypeScript narrows on
//! it, which is why the model needs no type assertion. The set is the subset the first generated
//! seam needs; a new operator is a LAST-POSITION variant (SQUILLO_BOOK ch15 §172).
//!
//! Revision History
//! - 2026-10-15T19:50:00Z @AI(PRD-875 M1A + M1B partial, the subset the first generated seam needs):
//!   NEW. Strict equality and inequality, logical and/or, `instanceof`.
//! - 2026-10-15T20:30:00Z @AI(PRD-875 M1A + M1B partial, review fix): docs only: `instanceof` is the
//!   model's one narrowing (the type assertion is gone) and its class operand is `Expr::dom_class`.
//! - 2026-10-20T00:00:00Z @AI(PRD-608-EXT ONS-6, the verify-card seam): `Add` appended LAST — the
//!   one arithmetic/concatenation operator the second generated seam needs (a poll counter and a
//!   selector built from an attribute name). Its level is `Precedence::Additive`.

/// An infix operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BinaryOp {
  /// Strict equality: `left === right`.
  StrictEquals,
  /// Strict inequality: `left !== right`.
  StrictNotEquals,
  /// Logical and: `left && right`.
  And,
  /// Logical or: `left || right`.
  Or,
  /// Prototype-chain membership: `left instanceof right`.
  InstanceOf,
  /// Addition, or string concatenation when an operand is a string: `left + right`.
  Add,
}
