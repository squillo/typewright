//! Negate a number.
//!
//! Revision History
//! - 2026-12-10T14:05:45Z @AI(typewright-v1 G22 for the STC content script, on the owner's ruling "Bounded recursion"): NEW. `negate`, so a queue keeps its last `cap` elements with `queue.slice(-cap)`.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

impl<'s> crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber> {
  /// `-self`: the number with its sign flipped. `-0` is a number of its own that every comparison takes for `0`.
  pub fn negate(&self) -> Self {
    Self::from_parts(
      crate::domain::ts_module::expr::Expr::negate(self.expr().clone()),
      self.refs().to_vec(),
    )
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_negated_number_prints_its_operand_after_a_minus_and_keeps_its_reads()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `-cap` of a declared `cap` prints `-cap`, reads `cap`, and of a sum prints the sum in parentheses.
    // Justification: a negated position read after its scope closed must be refused when it is used, and `-a + b`
    // would negate `a` alone.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let cap = b.constant("cap", &b.number(2.0))?;
        let negated = cap.negate();
        std::assert_eq!(negated.refs(), cap.refs());
        b.constant("low", &negated)?;
        b.constant("both", &cap.plus_number(&b.number(1.0)).negate())?;
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).ts(),
      "(function () {\n  const cap = 2;\n  const low = -cap;\n  const both = -(cap + 1);\n})();\n"
    );
    std::result::Result::Ok(())
  }
}
