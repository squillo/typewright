//! `TsBoolean`: TypeScript's `boolean`, and the logical operators over it.
//!
//! `ts_type` is `None` until the model's `TsType::Boolean` is committed; see `ts_string`. `or` and
//! `and` take and return booleans only, so `1 || 2` has no constructor.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW. `or` and `and`.

/// TypeScript's `boolean`.
#[derive(Debug)]
pub enum TsBoolean {}

impl crate::domain::typed::seal::Seal for TsBoolean {}

impl crate::domain::typed::ty::Ty for TsBoolean {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::None
  }
}

impl crate::domain::typed::non_null::NonNull for TsBoolean {}

impl<'s> crate::domain::typed::ex::Ex<'s, TsBoolean> {
  /// `self || other`.
  pub fn or(
    &self,
    other: &crate::domain::typed::ex::Ex<'s, TsBoolean>,
  ) -> crate::domain::typed::ex::Ex<'s, TsBoolean> {
    self.logical(crate::domain::ts_module::binary_op::BinaryOp::Or, other)
  }

  /// `self && other`.
  pub fn and(
    &self,
    other: &crate::domain::typed::ex::Ex<'s, TsBoolean>,
  ) -> crate::domain::typed::ex::Ex<'s, TsBoolean> {
    self.logical(crate::domain::ts_module::binary_op::BinaryOp::And, other)
  }

  /// `self op other` for a logical operator.
  fn logical(
    &self,
    op: crate::domain::ts_module::binary_op::BinaryOp,
    other: &crate::domain::typed::ex::Ex<'s, TsBoolean>,
  ) -> crate::domain::typed::ex::Ex<'s, TsBoolean> {
    crate::domain::typed::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::binary(op, self.expr().clone(), other.expr().clone()),
      [self.refs(), other.refs()].concat(),
    )
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_boolean_has_no_spelling_until_the_model_commits_one() {
    // Test: the marker reports no spelling.
    // Justification: PENDING `TsType::Boolean` in HEAD (see `ts_string`); changes with that wiring.
    std::assert_eq!(
      <super::TsBoolean as crate::domain::typed::ty::Ty>::ts_type(),
      std::option::Option::None
    );
  }
}
