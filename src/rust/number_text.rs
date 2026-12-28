//! `Number.prototype.toString(radix)` on a typed number.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

impl<'s> crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber> {
  /// `self.toString(radix)`: the number's digits in `radix`, a base the type holds to 2..=36.
  ///
  /// # Errors
  ///
  /// None in practice: the member name is fixed.
  pub fn to_string_radix(
    &self,
    radix: crate::rust::radix::Radix,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      crate::domain::ts_module::host_member::TO_STRING,
      std::vec![crate::domain::ts_module::expr::Expr::number(f64::from(
        radix.base(),
      ))],
      &[],
    )
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_number_prints_its_to_string_call_with_the_base()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `(255).toString(16)` prints, the number grouped as a member object.
    // Justification: the base is the variant's, so a wrong base would print another number.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let n = b.number(255.0);
        b.constant("hex", &n.to_string_radix(crate::rust::radix::Radix::R16)?)
          .map(|_| ())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).js(),
      "(function () {\n  const hex = (255).toString(16);\n})();\n"
    );
    std::result::Result::Ok(())
  }
}
