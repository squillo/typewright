//! `Block::guard_not_null_or`: `if (subject === null) { return fallback; }`, then `subject` as a `P`, a value body's
//! guard (the owner's ruling "Value guards (Recommended)").
//!
//! `guard_not_null` returns nothing, so it guards a void body. A value body's guard gives a fallback instead
//! (`give_if`), typed as the body's tail is. A find-first is a bounded recursion that stops at the end of its
//! collection with one: `item(at)` is `null` past the last element.
//!
//! Revision History
//! - 2026-12-30T16:56:10Z @AI(typewright-v1 0.2.0 Phase D step (b), value guards, on the owner's ruling "Value guards (Recommended)"): NEW.

impl<'s, R: crate::rust::value_ty::ValueTy, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, '_, R, At>
{
  /// `if (subject === null) { return fallback; }`, then `subject` as a `P`, valid in this block only: TypeScript
  /// narrows it past the guard. `fallback` is given where an `R` is wanted: an `R`, or a bare `null` where `R` is
  /// `P | null`.
  ///
  /// # Errors
  ///
  /// `OutOfScope` when `subject` or `fallback` reads a declaration whose block has closed; `AfterThrow` or
  /// `AfterTryGive` once the block has ended.
  pub fn guard_not_null_or<P: crate::rust::non_null::NonNull>(
    &mut self,
    subject: &crate::rust::var::Var<'s, crate::rust::nullable::Nullable<P>>,
    fallback: &dyn crate::rust::given::Given<'s, R>,
  ) -> std::result::Result<crate::rust::var::Var<'s, P>, crate::error::build_error::BuildError> {
    self.give_if(&subject.is_null(), fallback)?;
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
  fn a_null_subject_gives_the_fallback_and_is_narrowed_past_the_guard() {
    // Test: a value arrow of a `string | null` gives `0` for `null` and the text's length otherwise, printing
    // `if (text === null) { return 0; }` before `return text.length;`, the narrowed handle read as a `string`.
    // Justification: the guard is what lets the body read the text as a `string`; a guard that gave nothing would be a
    // program TypeScript refuses, and an unnarrowed handle would offer no `length`.
    let printed = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let size = b.arrow1::<
          crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>,
          crate::rust::ts_number::TsNumber,
          _,
        >("text", |b, text| {
          let text = b.guard_not_null_or(text, &b.number(0.0))?;
          text.length()
        })?;
        b.constant("size", &size)?;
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
        "(function () {\n  const size = (text: string | null): number => {\n    if (text === null) {\n      return 0;\n    }\n    return text.length;\n  };\n})();\n"
      ))
    );
  }
}
