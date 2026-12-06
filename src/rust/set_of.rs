//! `Block::set_of`: declares an empty, annotated `Set<T>`.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `const name: Set<T> = new Set();`. The global `Set` is held, so the script can never declare that name.
  ///
  /// # Errors
  ///
  /// `Unannotatable` when `T` has no spelling, `Redeclared` when `name` or `Set` is taken.
  pub fn set_of<T: crate::rust::ty::Ty>(
    &mut self,
    name: &(impl crate::rust::binding_name::BindingName + ?Sized),
  ) -> std::result::Result<
    crate::rust::var::Var<'s, crate::rust::ts_set::TsSet<T>>,
    crate::error::build_error::BuildError,
  > {
    let annotation =
      <crate::rust::ts_set::TsSet<T> as crate::rust::ty::Ty>::ts_type().ok_or_else(|| {
        crate::error::build_error::BuildError::Unannotatable {
          ident: std::string::String::from(name.text()),
        }
      })?;
    let constructor = self
      .scope
      .ambient(crate::domain::ts_module::host_member::SET_CLASS)?;
    let init = crate::domain::ts_module::expr::Expr::construct(
      crate::domain::ts_module::expr::Expr::ident(constructor.name().clone()),
      std::vec::Vec::new(),
    );
    let (ident, id) = self.scope.declare(name)?;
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
  fn a_set_of_an_unspelled_type_is_unannotatable_and_set_is_held() {
    // Test: a set of a function type with no spelling is refused as `Unannotatable`; after a set is declared, a
    // constant named `Set` is `Redeclared`.
    // Justification: an unannotated `new Set()` is `Set<any>`, and a script's own `Set` would be what `new Set()`
    // reads.
    let refused = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        b.set_of::<crate::rust::fn0::Fn0<crate::rust::unknown::Unknown>>("bad")?;
        std::result::Result::Ok(())
      },
    );
    std::assert_eq!(
      refused.map(|_| ()),
      std::result::Result::Err(crate::error::build_error::BuildError::Unannotatable {
        ident: std::string::String::from("bad"),
      })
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
