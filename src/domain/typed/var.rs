//! `Var<'s, T>`: a declared name of TypeScript type `T`, usable wherever an `Ex<'s, T>` is.
//!
//! A `Var` is an `Ex` that reads one declaration, plus the printed name. It derefs to its `Ex`, so
//! every member of the interface `T` and every `&Ex` parameter accepts it directly. A narrowing
//! (`Block::guard_instance_of`) returns a NEW `Var` of the narrowed type with the same printed name
//! and a fresh alias id, scoped to the block that proved it.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW.
//! - 2026-10-23T14:25:04Z @AI(PRD-875-EXT production readiness): a test for Debug (it had none).

/// A declared name of TypeScript type `T`.
pub struct Var<'s, T: crate::domain::typed::ty::Ty> {
  ex: crate::domain::typed::ex::Ex<'s, T>,
  name: crate::domain::js_literal::js_ident::JsIdent,
}

impl<'s, T: crate::domain::typed::ty::Ty> Var<'s, T> {
  /// A read of declaration `id`, printed as `name`; only the scope and the guards call this.
  pub(crate) fn declared(
    name: crate::domain::js_literal::js_ident::JsIdent,
    id: crate::domain::typed::decl_id::DeclId,
  ) -> Var<'s, T> {
    let ex = crate::domain::typed::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::ident(name.clone()),
      std::vec![crate::domain::typed::decl_ref::DeclRef::new(
        id,
        name.clone()
      )],
    );
    Var { ex, name }
  }

  /// The printed name.
  pub fn name(&self) -> &crate::domain::js_literal::js_ident::JsIdent {
    &self.name
  }
}

impl<'s, T: crate::domain::typed::ty::Ty> std::ops::Deref for Var<'s, T> {
  type Target = crate::domain::typed::ex::Ex<'s, T>;

  fn deref(&self) -> &crate::domain::typed::ex::Ex<'s, T> {
    &self.ex
  }
}

impl<'s, T: crate::domain::typed::ty::Ty> std::clone::Clone for Var<'s, T> {
  fn clone(&self) -> Var<'s, T> {
    Var {
      ex: self.ex.clone(),
      name: self.name.clone(),
    }
  }
}

impl<'s, T: crate::domain::typed::ty::Ty> std::fmt::Debug for Var<'s, T> {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    formatter
      .debug_struct("Var")
      .field("name", &self.name)
      .finish()
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn debug_names_the_variable() -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a handle's `Debug` carries its declared name.
    // Justification: a build refusal is read by a person; a handle that formatted without its name
    // would leave them unable to tell which declaration it was.
    crate::domain::typed::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::HouseClassic,
      |b| {
        let one = b.number(1.0);
        let handle = b.constant("counter", &one)?;
        let shown = std::format!("{handle:?}");
        std::assert!(shown.starts_with("Var {"), "{shown}");
        std::assert!(shown.contains("counter"), "{shown}");
        std::result::Result::Ok(())
      },
    )?;
    std::result::Result::Ok(())
  }
}
