//! `BinaryOp`: the closed set of infix operators an `Expr::Binary` applies.
//!
//! Language-neutral (the owner's F3): an operator here is a MEANING, never a spelling. The
//! TypeScript/JavaScript printer spells each from its token table and binds it by its precedence
//! table (`precedence::Precedence::of_binary`); the Python printer (W5-HERMES) owns its own of both.
//! `InstanceOf` is the runtime narrowing a DOM lookup needs (`target instanceof Element`, its right
//! operand usually `Expr::dom_class`): the JavaScript that runs checks it and TypeScript narrows on
//! it, which is why the model needs no type assertion. The set is the subset the first generated
//! seam needs; a new operator is a LAST-POSITION variant (the design book ch15 §172).
//!
//! Revision History
//! - 2026-10-15T19:50:00Z @AI(typewright-v1 M1A + M1B partial, the subset the first generated seam needs):
//!   NEW. Strict equality and inequality, logical and/or, `instanceof`.
//! - 2026-10-15T20:30:00Z @AI(typewright-v1 M1A + M1B partial, review fix): docs only: `instanceof` is the
//!   model's one narrowing (the type assertion is gone) and its class operand is `Expr::dom_class`.
//! - 2026-10-20T00:00:00Z @AI(PRD-608-EXT ONS-6, the verify-card seam): `Add` appended LAST — the
//!   one arithmetic/concatenation operator the second generated seam needs (a poll counter and a
//!   selector built from an attribute name). Its level is `Precedence::Additive`.
//! - 2026-11-08T20:50:46Z @AI(typewright-v1 W6 landing lane E): `GreaterThan` appended LAST (`left > right`), at `Precedence::Relational`
//!   with `instanceof`; the printer's token is `Token::GreaterThan` and the digest word is `gt`. No existing variant moved.
//! - 2026-11-14T15:05:00Z @AI(a consumer calculator seam, the owner 2026-11-14: "Fold it into rung-6"): four
//!   LAST-POSITION variants, `Subtract` (`-`, `Precedence::Additive`, with `+`), and `Multiply`, `Divide`, `Remainder` (`*`,
//!   `/`, `%`, at the new `Precedence::Multiplicative`); tokens `Minus`, `Star`, `Slash`, `Percent`; digest words `sub`,
//!   `mul`, `div`, `rem`. No existing variant moved.
//! - 2026-11-15T03:05:00Z @AI(typewright-v1 TW-11 S1, L6): `LessThan`, `LessThanOrEqual` and `GreaterThanOrEqual`, appended last. A `<` always prints inside its own parentheses: TypeScript reads `a < b > (c)` as a call with type arguments (measured with oxc).
//! - 2026-11-17T17:00:00Z @AI(typewright-v1 TW-11 L5): `Coalesce`, appended last.
//! - 2026-11-17T23:00:00Z @AI(typewright-v1 TW-11 L6): `Exponent` (`**`) and `In` (`in`), appended last.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
  /// Strictly greater than: `left > right`. Relational, like `instanceof`, so it is left-associative and
  /// `a + b > c` groups as `(a + b) > c`.
  GreaterThan,
  /// Subtraction: `left - right`. Additive, like `+`, so it is left-associative and `a - (b - c)` keeps its group.
  Subtract,
  /// Multiplication: `left * right`. Multiplicative: tighter than `+` and `-`, looser than a prefix operator.
  Multiply,
  /// Division: `left / right`, at `*`'s level.
  Divide,
  /// Remainder: `left % right`, at `*`'s level.
  Remainder,
  /// Strictly less than: `left < right`. Relational for its operands, and ALWAYS printed inside its own
  /// parentheses: TypeScript reads `a < b > (c)` and `f(a < b, c > (d))` as a call with type arguments,
  /// JavaScript as two comparisons, so an unwrapped `<` could make the two projections different programs
  /// (measured with the oracle's parser, 2026-11-15).
  LessThan,
  /// Less than or equal: `left <= right`. Relational, like `>`.
  LessThanOrEqual,
  /// Greater than or equal: `left >= right`. Relational, like `>`.
  GreaterThanOrEqual,
  /// Nullish coalescing: `left ?? right`. It binds like `||`, and the grammar forbids mixing it bare with `&&`
  /// or `||`, so the printer always groups one beside the other. Appended last (TW-11 L5).
  Coalesce,
  /// Exponentiation: `left ** right`. Appended last (TW-11 L6), as `In` below. It is RIGHT-associative and binds
  /// tighter than `*`; a prefix operator on its left is a SyntaxError bare, so the printer groups one there.
  Exponent,
  /// Property presence: `key in object`. Relational, like `>`.
  In,
}
