//! `if (Array.isArray(subject)) { … }` in the typed layer: an unknown value narrowed to a read-only list of
//! unknowns.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `if (Array.isArray(subject)) { body }`: `body` gets `subject` as a `readonly unknown[]`, in its own scope
  /// only. Each element stays `unknown`, so it is narrowed before use. The global `Array` is held.
  ///
  /// # Errors
  ///
  /// `Redeclared` while the script holds the name `Array`, or what `body` refuses.
  pub fn if_array<F>(
    &mut self,
    subject: &crate::rust::var::Var<'s, crate::rust::unknown::Unknown>,
    body: F,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>
  where
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, R, At>,
      &crate::rust::var::Var<
        's,
        crate::rust::ts_readonly_array::TsReadonlyArray<crate::rust::unknown::Unknown>,
      >,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self.scope.check(subject.refs())?;
    let array = self
      .scope
      .ambient(crate::domain::ts_module::host_member::ARRAY)?;
    let test = crate::domain::ts_module::expr::Expr::method_call(
      crate::domain::ts_module::expr::Expr::ident(array.name().clone()),
      crate::domain::ts_module::member_name::MemberName::fixed(
        crate::domain::ts_module::host_member::ARRAY_IS_ARRAY,
      ),
      std::vec![subject.expr().clone()],
    );
    let name = subject.name().clone();
    let (consequent, free) = self.framed(|me| {
      let alias = me.scope.alias();
      let narrowed = crate::rust::var::Var::declared(name, alias);
      let mut inner = me.child::<R>();
      body(&mut inner, &narrowed)?;
      std::result::Result::Ok(inner.into_stmts())
    })?;
    let mut refs = subject.refs().to_vec();
    refs.push(array);
    refs.extend(free);
    self.push(
      crate::domain::ts_module::stmt::Stmt::If {
        test,
        consequent,
        alternate: std::option::Option::None,
      },
      &refs,
    )
  }
}
