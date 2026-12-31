//! `Block::guard_defined_or`: `if (subject === undefined) { return fallback; }`, then `subject` as a `P`, a value
//! body's guard (the owner's ruling "Value guards (Recommended)").
//!
//! `guard_defined` returns nothing, so it guards a void body. A value body's guard gives a fallback instead
//! (`give_if`), typed as the body's tail is: a lookup that reads a record by a key, and gives the key itself where the
//! record holds none, guards each read so.
//!
//! Revision History
//! - 2026-12-30T19:32:29Z @AI(typewright-v1 0.2.0 Phase D step (b), TsRecord NonNull for the web i18n store, on the owner's ruling "Make it NonNull (Recommended)", and "Value guards (Recommended)"): NEW.

impl<'s, R: crate::rust::value_ty::ValueTy, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, '_, R, At>
{
  /// `if (subject === undefined) { return fallback; }`, then `subject` as a `P`, valid in this block only: TypeScript
  /// narrows it past the guard. `fallback` is given where an `R` is wanted: an `R`, or a bare `null` where `R` is
  /// `P | null`.
  ///
  /// # Errors
  ///
  /// `OutOfScope` when `subject` or `fallback` reads a declaration whose block has closed; `AfterThrow` or
  /// `AfterTryGive` once the block has ended.
  pub fn guard_defined_or<P: crate::rust::non_null::NonNull>(
    &mut self,
    subject: &crate::rust::var::Var<'s, crate::rust::or_undefined::OrUndefined<P>>,
    fallback: &dyn crate::rust::given::Given<'s, R>,
  ) -> std::result::Result<crate::rust::var::Var<'s, P>, crate::error::build_error::BuildError> {
    self.give_if(&subject.is_undefined(), fallback)?;
    let alias = self.scope.alias();
    std::result::Result::Ok(crate::rust::var::Var::declared(
      subject.name().clone(),
      alias,
    ))
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn an_undefined_subject_gives_the_fallback_and_is_narrowed_past_the_guard() {
    // Test: a value arrow of a `number | undefined` gives `0` for `undefined` and the number plus one otherwise,
    // printing `if (count === undefined) { return 0; }` before `return count + 1;`, the narrowed handle read as a
    // `number`.
    // Justification: the guard is what lets the body read the number as a `number`; a guard that gave nothing would be
    // a program TypeScript refuses, and an unnarrowed handle would offer no arithmetic.
    let printed = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let next = b.arrow1::<
          crate::rust::or_undefined::OrUndefined<crate::rust::ts_number::TsNumber>,
          crate::rust::ts_number::TsNumber,
          _,
        >("count", |b, count| {
          let count = b.guard_defined_or(count, &b.number(0.0))?;
          std::result::Result::Ok(count.plus_number(&b.number(1.0)))
        })?;
        b.constant("next", &next)?;
        std::result::Result::Ok(())
      },
    )
    .map(|module| {
      crate::domain::compile_native::compile_native(module.module())
        .ts()
        .to_owned()
    });
    std::assert_eq!(
      printed,
      std::result::Result::Ok(std::string::String::from(
        "(function () {\n  const next = (count: number | undefined): number => {\n    if (count === undefined) {\n      return 0;\n    }\n    return count + 1;\n  };\n})();\n"
      ))
    );
  }
}
