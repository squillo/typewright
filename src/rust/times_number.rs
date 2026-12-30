//! Multiply two numbers.
//!
//! Revision History
//! - 2026-12-30T04:15:00Z @AI(typewright-v1 0.2.0 Phase D step (b), number operators, ruled mechanical in the step (b) rulings of 2026-12-24): NEW. `times_number`, `self * other` of two numbers, so a typed script computes it without leaving the typed layer.

impl<'s> crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber> {
  /// `self * other`: this number times `other`. Each operand is evaluated once, left to right, and both are numbers
  /// by type, so neither is coerced.
  pub fn times_number(&self, other: &Self) -> Self {
    Self::from_parts(
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::Multiply,
        self.expr().clone(),
        other.expr().clone(),
      ),
      [self.refs(), other.refs()].concat(),
    )
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_product_prints_its_operands_in_order_and_keeps_both_reads()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `count * limit` of two declared numbers prints `count * limit` and reads `count` then `limit`; a sum
    // on its left prints in parentheses, since `*` binds tighter than `+`.
    // Justification: a product read after either operand's scope closed must be refused when it is used, and
    // operands swapped, the operator changed or a grouping lost would give another number.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let count = b.constant("count", &b.number(7.0))?;
        let limit = b.constant("limit", &b.number(3.0))?;
        let computed = count.times_number(&limit);
        std::assert_eq!(computed.refs(), [count.refs(), limit.refs()].concat());
        b.constant("product", &computed)?;
        b.constant(
          "grouped",
          &count.plus_number(&b.number(1.0)).times_number(&limit),
        )?;
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).ts(),
      "(function () {\n  const count = 7;\n  const limit = 3;\n  const product = count * limit;\n  const grouped = (count + 1) * limit;\n})();\n"
    );
    std::result::Result::Ok(())
  }
}
