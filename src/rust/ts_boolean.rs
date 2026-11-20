//! `TsBoolean`: TypeScript's `boolean`, and the logical operators over it.
//!
//! `ts_type` is `boolean` (`TsType::Boolean`); see `ts_string` for why it once had none. `or` and
//! `and` take and return booleans only, so `1 || 2` has no constructor.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW. `or` and `and`.
//! - 2026-10-23T14:25:04Z @AI(PRD-875-EXT production readiness): tests for and/or operators and nested grouping (and had none).
//! - 2026-11-19T01:07:53Z @AI(PRD-875-EXT TW-11, record read, on Scott's word "Yes, spell all three"): `ts_type` is `Some(TsType::Boolean)`, the model's type being in HEAD; the test pins the spelling (it pinned `None`, as its justification said it would until this wiring).
//! - 2026-11-19T14:55:20Z @AI(PRD-875-EXT, the typed layer's move, on Scott's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-20T06:29:23Z @AI(PRD-875-EXT TW-10 E3, the typed environment typestate): the test helper names its block's place, `InPage` (test only).
//! - 2026-11-20T19:26:22Z @AI(PRD-875-EXT TW-9, on Scott's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).

/// TypeScript's `boolean`.
#[derive(Debug)]
pub enum TsBoolean {}

impl crate::rust::seal::Seal for TsBoolean {}

impl crate::rust::ty::Ty for TsBoolean {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::Some(crate::domain::ts_module::types::TsType::Boolean)
  }
}

impl crate::rust::non_null::NonNull for TsBoolean {}

impl<'s> crate::rust::ex::Ex<'s, TsBoolean> {
  /// `self || other`.
  pub fn or(
    &self,
    other: &crate::rust::ex::Ex<'s, TsBoolean>,
  ) -> crate::rust::ex::Ex<'s, TsBoolean> {
    self.logical(crate::domain::ts_module::binary_op::BinaryOp::Or, other)
  }

  /// `self && other`.
  pub fn and(
    &self,
    other: &crate::rust::ex::Ex<'s, TsBoolean>,
  ) -> crate::rust::ex::Ex<'s, TsBoolean> {
    self.logical(crate::domain::ts_module::binary_op::BinaryOp::And, other)
  }

  /// `self op other` for a logical operator.
  fn logical(
    &self,
    op: crate::domain::ts_module::binary_op::BinaryOp,
    other: &crate::rust::ex::Ex<'s, TsBoolean>,
  ) -> crate::rust::ex::Ex<'s, TsBoolean> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::binary(op, self.expr().clone(), other.expr().clone()),
      [self.refs(), other.refs()].concat(),
    )
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_boolean_is_spelled_boolean() {
    // Test: the marker spells `boolean`.
    // Justification: every annotation of a boolean (a parameter, a `let`, a record's values) is derived from here.
    std::assert_eq!(
      <super::TsBoolean as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Boolean)
    );
  }

  /// A script that binds `build`'s two operands and prints its JavaScript.
  fn printed(
    build: impl for<'s> FnOnce(
      &mut crate::rust::block::Block<
        's,
        '_,
        crate::rust::ts_void::TsVoid,
        crate::rust::in_page::InPage,
      >,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  ) -> std::result::Result<std::string::String, crate::error::build_error::BuildError> {
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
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
