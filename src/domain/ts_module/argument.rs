//! `Argument`: one item of an argument list or an array literal, a value or a spread of an iterable.
//!
//! the owner's ruling (2026-11-18, "Argument lists hold Argument"): `Expr::Call`, `Expr::Construct`, `Expr::OptionalCall`
//! and `Expr::Array` hold their items as `Argument`s, so a spread (`...items`) stands only where JavaScript allows
//! one: among the arguments of a call or a `new`, and among the items of an array literal. A spread's operand is an
//! assignment-level expression in the grammar, and the model has no comma node, so the printer never groups it.
//! LANGUAGE-NEUTRAL (the owner's F3): Python spells the same item `*items`.
//!
//! Revision History
//! - 2026-11-18T05:06:00Z @AI(typewright-v1 TW-11, spread): NEW.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `Argument` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One item of an argument list or an array literal.
#[derive(Debug, Clone, PartialEq)]
pub enum Argument<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// A value, passed or held as it is.
  Value(crate::domain::ts_module::expr::Expr<V>),
  /// `...iterable`: each value the iterable yields, in order.
  Spread(crate::domain::ts_module::expr::Expr<V>),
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
