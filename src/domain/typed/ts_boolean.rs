//! `TsBoolean`: TypeScript's `boolean`, and the logical operators over it.
//!
//! `ts_type` is `None` until the model's `TsType::Boolean` is committed; see `ts_string`. `or` and
//! `and` take and return booleans only, so `1 || 2` has no constructor.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW. `or` and `and`.
//! - 2026-10-23T14:25:04Z @AI(PRD-875-EXT production readiness): tests for and/or operators and nested grouping (and had none).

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

  /// A script that binds `build`'s two operands and prints its JavaScript.
  fn printed(
    build: impl for<'s> FnOnce(
      &mut crate::domain::typed::block::Block<'s, '_, crate::domain::typed::ts_void::TsVoid>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  ) -> std::result::Result<std::string::String, crate::error::build_error::BuildError> {
    let module = crate::domain::typed::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::HouseClassic,
      build,
    )?;
    std::result::Result::Ok(
      crate::domain::compile_native::compile_native(&module)
        .js()
        .to_string(),
    )
  }

  #[test]
  fn and_and_or_print_their_operators_with_the_left_operand_first()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `a && b` and `a || b` print their own operator, left operand first.
    // Justification: `and` had no test at all; the two share one builder and differ only in the
    // operator, so a swapped operator would change every guard built on them.
    let js = printed(|b| {
      let yes = b.boolean(true);
      let no = b.boolean(false);
      b.constant("both", &yes.and(&no))?;
      b.constant("either", &yes.or(&no))?;
      std::result::Result::Ok(())
    })?;
    std::assert_eq!(
      js,
      "(function () {\n  const both = true && false;\n  const either = true || false;\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_nested_logical_expression_keeps_its_grouping()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `(a || b) && c` prints with its parentheses, not as `a || b && c`.
    // Justification: the two groupings mean different programs; the builder hands the printer a tree, so
    // the printer must keep the structure the builder made.
    let js = printed(|b| {
      let yes = b.boolean(true);
      let no = b.boolean(false);
      b.constant("grouped", &yes.or(&no).and(&yes))?;
      std::result::Result::Ok(())
    })?;
    std::assert_eq!(
      js,
      "(function () {\n  const grouped = (true || false) && true;\n})();\n"
    );
    std::result::Result::Ok(())
  }
}
