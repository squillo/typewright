//! `UnaryOp`: the closed set of prefix operators an `Expr::Unary` applies.
//!
//! Language-neutral (Scott's F3): an operator here is a MEANING, never a spelling. The
//! TypeScript/JavaScript printer spells it from its token table (`token::Token::Bang`) and binds it
//! by its precedence table; the Python printer (W5-HERMES) spells it its own way (`not`). The set is
//! the subset the first generated seam needs; a new operator (M1A's `typeof`, a sign) is a
//! LAST-POSITION variant (SQUILLO_BOOK ch15 §172), and a sign arrives with the injectivity rule it
//! needs against a negative number literal.
//!
//! Revision History
//! - 2026-10-15T19:50:00Z @AI(PRD-875 M1A + M1B partial, the subset the first generated seam needs):
//!   NEW. `UnaryOp::Not`.
//! - 2026-10-20T00:00:00Z @AI(PRD-608-EXT ONS-6, the verify-card seam): `TypeOf` appended LAST — the
//!   feature-detection read (`typeof value === 'function'`) the second generated seam needs; a
//!   word operator, printed with one space before its operand.

/// A prefix operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnaryOp {
  /// Logical not: `!operand`.
  Not,
  /// The type tag of a value: `typeof operand`.
  TypeOf,
}
