//! `UnaryOp`: the closed set of prefix operators an `Expr::Unary` applies.
//!
//! Language-neutral (the owner's F3): an operator here is a MEANING, never a spelling. The
//! TypeScript/JavaScript printer spells it from its token table (`token::Token::Bang`) and binds it
//! by its precedence table; the Python printer (W5-HERMES) spells it its own way (`not`). The set is
//! the subset the first generated seam needs; a new operator (M1A's `typeof`, a sign) is a
//! LAST-POSITION variant (the design book ch15 §172), and a sign arrives with the injectivity rule it
//! needs against a negative number literal.
//!
//! Revision History
//! - 2026-10-15T19:50:00Z @AI(typewright-v1 M1A + M1B partial, the subset the first generated seam needs):
//!   NEW. `UnaryOp::Not`.
//! - 2026-10-20T00:00:00Z @AI(PRD-608-EXT ONS-6, the verify-card seam): `TypeOf` appended LAST — the
//!   feature-detection read (`typeof value === 'function'`) the second generated seam needs; a
//!   word operator, printed with one space before its operand.
//! - 2026-11-17T23:00:00Z @AI(typewright-v1 TW-11 L6): `Negate`, appended last.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A prefix operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnaryOp {
  /// Logical not: `!operand`.
  Not,
  /// The type tag of a value: `typeof operand`.
  TypeOf,
  /// Arithmetic negation: `-operand`. Appended last (TW-11 L6). A number-literal operand prints in parentheses,
  /// `-(1)`, so the negation of a number never prints as the negative number literal `-1`.
  Negate,
}
