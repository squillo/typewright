//! `a ?? b`: the one expression behind `unwrap_or` and `or` on a value that may be missing.
//!
//! `Nullable<P>` (`nullable.rs`) and `OrUndefined<P>` (`or_undefined.rs`) each offer the two, and each names its
//! result's type; this file only builds the expression. The left is evaluated first and the fallback only when the
//! left is `null` or `undefined`, as JavaScript does. Both operands' reads are kept, so a fallback read after its
//! scope closed is refused where the result is used.
//!
//! Revision History
//! - 2026-12-29T07:10:16Z @AI(typewright-v1 0.2.0 lane M nullish coalescing, on the owner's rulings "Both kinds (Recommended)" and "unwrap_or + or (Recommended)"): NEW.

impl<'s, T: crate::rust::ty::Ty> crate::rust::ex::Ex<'s, T> {
  /// `self ?? fallback`, typed `U` by its caller.
  pub(crate) fn coalesce<F: crate::rust::ty::Ty, U: crate::rust::ty::Ty>(
    &self,
    fallback: &crate::rust::ex::Ex<'s, F>,
  ) -> crate::rust::ex::Ex<'s, U> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::Coalesce,
        self.expr().clone(),
        fallback.expr().clone(),
      ),
      [self.refs(), fallback.refs()].concat(),
    )
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_fallback_prints_its_value_first_and_keeps_both_reads()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a nullable string and an array element, each given a fallback by `unwrap_or` and by `or`, print
    // `value ?? fallback` with the value on the left, and each result reads the value's names then the
    // fallback's.
    // Justification: `??` evaluates its right side only when its left is missing, so operands swapped would
    // print a different program; and a fallback read after its scope closed must be refused where the result
    // is used, which needs its reads kept.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let held = b.constant("held", &b.string("x").or_null())?;
        let other = b.constant("other", &b.string("y").or_null())?;
        let empty = b.constant("empty", &b.string(""))?;
        let text = held.unwrap_or(&empty);
        std::assert_eq!(text.refs(), [held.refs(), empty.refs()].concat());
        b.constant("text", &text)?;
        let either = held.or(&other);
        std::assert_eq!(either.refs(), [held.refs(), other.refs()].concat());
        b.constant("either", &either)?;
        let list = b.constant("list", &b.array(&b.string("a"), &[&b.string("b")])?)?;
        let first = list.index(&b.number(0.0));
        let second = list.index(&b.number(1.0));
        let item = first.unwrap_or(&empty);
        std::assert_eq!(item.refs(), [list.refs(), empty.refs()].concat());
        b.constant("item", &item)?;
        b.constant("found", &first.or(&second))?;
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).ts(),
      "(function () {\n  const held = 'x';\n  const other = 'y';\n  const empty = '';\n  const text = held ?? empty;\n  const either = held ?? other;\n  const list = ['a', 'b'];\n  const item = list[0] ?? empty;\n  const found = list[0] ?? list[1];\n})();\n"
    );
    std::result::Result::Ok(())
  }
}
