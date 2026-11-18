//! `Argument`: one item of an argument list or an array literal, a value or a spread of an iterable.
//!
//! Scott's ruling (2026-11-18, "Argument lists hold Argument"): `Expr::Call`, `Expr::Construct`, `Expr::OptionalCall`
//! and `Expr::Array` hold their items as `Argument`s, so a spread (`...items`) stands only where JavaScript allows
//! one: among the arguments of a call or a `new`, and among the items of an array literal. A spread's operand is an
//! assignment-level expression in the grammar, and the model has no comma node, so the printer never groups it.
//! LANGUAGE-NEUTRAL (Scott's F3): Python spells the same item `*items`.
//!
//! Revision History
//! - 2026-11-18T05:06:00Z @AI(PRD-875-EXT TW-11, spread): NEW.

/// One item of an argument list or an array literal.
#[derive(Debug, Clone, PartialEq)]
pub enum Argument {
  /// A value, passed or held as it is.
  Value(crate::domain::ts_module::expr::Expr),
  /// `...iterable`: each value the iterable yields, in order.
  Spread(crate::domain::ts_module::expr::Expr),
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_spread_and_a_value_of_one_expression_are_different_items() {
    // Test: the same expression as a value and as a spread builds two different items.
    // Justification: `f(a)` and `f(...a)` are different programs; an item that lost which one it was would let
    // the printer write either.
    let held = crate::domain::ts_module::expr::Expr::null();
    std::assert_ne!(
      super::Argument::Value(held.clone()),
      super::Argument::Spread(held)
    );
  }
}
