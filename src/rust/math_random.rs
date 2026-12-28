//! `Math.random()` in the typed layer.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `Math.random()`: a number in `[0, 1)`, NOT from a cryptographic source. The global `Math` is held, as
  /// `date_now` holds `Date`.
  ///
  /// # Errors
  ///
  /// `Redeclared` while one of the script's own declarations holds the name `Math`.
  pub fn math_random(
    &mut self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    let math = self
      .scope
      .ambient(crate::domain::ts_module::host_member::MATH)?;
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::method_call(
        crate::domain::ts_module::expr::Expr::ident(math.name().clone()),
        crate::domain::ts_module::member_name::MemberName::fixed(
          crate::domain::ts_module::host_member::MATH_RANDOM,
        ),
        std::vec::Vec::new(),
      ),
      std::vec::Vec::new(),
    ))
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn math_random_prints_and_a_script_math_is_refused()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `Math.random()` prints; a script that declares `Math` first is refused `Redeclared`.
    // Justification: the call must read the global, never a binding of the script's own.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let roll = b.math_random()?;
        b.constant("roll", &roll).map(|_| ())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).js(),
      "(function () {\n  const roll = Math.random();\n})();\n"
    );
    let taken = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let one = b.number(1.0);
        b.constant("Math", &one)?;
        b.math_random().map(|_| ())
      },
    );
    std::assert_eq!(
      taken.map(|_| ()),
      std::result::Result::Err(crate::error::build_error::BuildError::Redeclared {
        ident: std::string::String::from("Math"),
      })
    );
    std::result::Result::Ok(())
  }
}
