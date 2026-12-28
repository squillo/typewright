//! Whether one number is less than another.
//!
//! Revision History
//! - 2026-12-28T16:40:39Z @AI(typewright-v1 0.2.0 overlay compare, on the owner's ruling "Two, as named (Recommended)"): NEW. `less_than_number`, `self < other` of two numbers, a boolean, so a typed script compares numbers without leaving the typed layer.

impl<'s> crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber> {
  /// `self < other`: whether this number is less than `other`. Each operand is evaluated once, left to right, and both
  /// are numbers by type, so neither is coerced. `NaN` is less than nothing, and nothing is less than `NaN`.
  pub fn less_than_number(
    &self,
    other: &Self,
  ) -> crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::LessThan,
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
  fn a_comparison_prints_its_operands_in_order_and_keeps_both_reads()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `count < limit` of two declared numbers prints `(count < limit)` and reads `count` then `limit`; a sum
    // on its left prints inside the same parentheses, since `+` binds tighter. Every `<` prints inside its own
    // parentheses (`expr_printer`), so TypeScript never reads it as type arguments.
    // Justification: a comparison read after either operand's scope closed must be refused when it is used, and
    // operands swapped or an operator flipped would decide the opposite branch.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let count = b.constant("count", &b.number(2.0))?;
        let limit = b.constant("limit", &b.number(3.0))?;
        let compared = count.less_than_number(&limit);
        std::assert_eq!(compared.refs(), [count.refs(), limit.refs()].concat());
        b.constant("below", &compared)?;
        b.constant(
          "next",
          &count.plus_number(&b.number(1.0)).less_than_number(&limit),
        )?;
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).ts(),
      "(function () {\n  const count = 2;\n  const limit = 3;\n  const below = (count < limit);\n  const next = (count + 1 < limit);\n})();\n"
    );
    std::result::Result::Ok(())
  }
}
