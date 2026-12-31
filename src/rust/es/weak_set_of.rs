//! `Block::weak_set_of`: declares an empty, annotated `WeakSet<T>`.
//!
//! Revision History
//! - 2026-12-30T15:10:22Z @AI(typewright-v1 0.2.0 Phase D step (b), WeakSet, on the owner's ruling "Sealed WeakKey trait (Recommended)"): NEW.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `const name: WeakSet<T> = new WeakSet();`. The global `WeakSet` is held, so the script can never declare that
  /// name. `T` is a `WeakKey`, a type whose values are objects, as the lib's `WeakSet<T extends WeakKey>` requires.
  ///
  /// # Errors
  ///
  /// `Redeclared` when `name` or `WeakSet` is taken, or when a class `T`'s spelling queries is; `T`'s spelling's own
  /// refusal.
  pub fn weak_set_of<T: crate::rust::weak_key::WeakKey>(
    &mut self,
    name: &(impl crate::rust::binding_name::BindingName + ?Sized),
  ) -> std::result::Result<
    crate::rust::var::Var<'s, crate::rust::es::weak_set::WeakSet<T>>,
    crate::error::build_error::BuildError,
  > {
    let spelling = <crate::rust::es::weak_set::WeakSet<T> as crate::rust::ty::Ty>::spelling()?;
    let constructor = self.scope.ambient("WeakSet")?;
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
  fn a_weak_set_is_annotated_and_weak_set_is_held() {
    // Test: a weak set of ports is declared `const ports: WeakSet< chrome.runtime.Port> = new WeakSet();`; after it, a
    // constant named `WeakSet` is `Redeclared`.
    // Justification: an unannotated `new WeakSet()` is `WeakSet<WeakKey>`, which would take any object, so the
    // annotation is the set's whole type; a script's own `WeakSet` would be what `new WeakSet()` reads.
    let printed = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        b.weak_set_of::<crate::rust::runtime_port::RuntimePort>("ports")?;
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
        "(function () {\n  const ports: WeakSet< chrome.runtime.Port> = new WeakSet();\n})();\n"
      ))
    );
    let held = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        b.weak_set_of::<crate::rust::runtime_port::RuntimePort>("ports")?;
        b.constant("WeakSet", &b.number(1.0))?;
        std::result::Result::Ok(())
      },
    );
    std::assert_eq!(
      held.map(|_| ()),
      std::result::Result::Err(crate::error::build_error::BuildError::Redeclared {
        ident: std::string::String::from("WeakSet"),
      })
    );
  }
}
