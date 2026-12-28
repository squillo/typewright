//! `Block::set_of`: declares an empty, annotated `Set<T>`.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `set_of` annotates from `Ty::spelling` through `Block::annotation`, so it never refuses a type as `Unannotatable`; the errors say so; the test pins a set of functions' annotation in place of the refusal.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `const name: Set<T> = new Set();`. The global `Set` is held, so the script can never declare that name.
  ///
  /// # Errors
  ///
  /// `Redeclared` when `name` or `Set` is taken, or when a class `T`'s spelling queries is; `T`'s spelling's own
  /// refusal (a decoded record's trace). Every `T` is spelled (the owner's ruling "Spell all (Recommended)").
  pub fn set_of<T: crate::rust::ty::Ty>(
    &mut self,
    name: &(impl crate::rust::binding_name::BindingName + ?Sized),
  ) -> std::result::Result<
    crate::rust::var::Var<'s, crate::rust::ts_set::TsSet<T>>,
    crate::error::build_error::BuildError,
  > {
    let spelling = <crate::rust::ts_set::TsSet<T> as crate::rust::ty::Ty>::spelling()?;
    let constructor = self
      .scope
      .ambient(crate::domain::ts_module::host_member::SET_CLASS)?;
    let init = crate::domain::ts_module::expr::Expr::construct(
      crate::domain::ts_module::expr::Expr::ident(constructor.name().clone()),
      std::vec::Vec::new(),
    );
    let (ident, id) = self.scope.declare(name)?;
    let annotation = self.annotation(spelling)?;
    let binding = crate::domain::ts_module::binding::Binding::typed(ident.clone(), annotation);
    self.push(
      crate::domain::ts_module::stmt::Stmt::Const { binding, init },
      &[constructor],
    )?;
    std::result::Result::Ok(crate::rust::var::Var::declared(ident, id))
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_set_of_functions_is_annotated_and_set_is_held() {
    // Test: a set of a function type is annotated `Set<() => unknown>`; after a set is declared, a constant named
    // `Set` is `Redeclared`.
    // Justification: an unannotated `new Set()` is `Set<any>`, so the annotation is the set's whole type, and every
    // marker is spelled (the owner's ruling "Spell all (Recommended)"); a script's own `Set` would be what
    // `new Set()` reads.
    let spelled = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        b.set_of::<crate::rust::fn0::Fn0<crate::rust::unknown::Unknown>>("handlers")?;
        std::result::Result::Ok(())
      },
    );
    std::assert_eq!(
      spelled.map(
        |module| crate::domain::compile_native::compile_native(module.module())
          .ts()
          .to_owned()
      ),
      std::result::Result::Ok(std::string::String::from(
        "(function () {\n  const handlers: Set<() => unknown> = new Set();\n})();\n"
      ))
    );
    let held = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        b.set_of::<crate::rust::ts_number::TsNumber>("ids")?;
        let one = b.number(1.0);
        b.constant("Set", &one).map(|_| ())
      },
    );
    std::assert_eq!(
      held.map(|_| ()),
      std::result::Result::Err(crate::error::build_error::BuildError::Redeclared {
        ident: std::string::String::from("Set"),
      })
    );
  }
}
