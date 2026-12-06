//! Checked JSON data in the current script.
//!
//! Revision History
//! - 2026-12-03T21:22:06Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Register checked data declarations in the current script.
//! - 2026-12-03T23:18:12Z @AI(typewright-v1 G7 DEC, on the owner's instruction to build the recommended options ("get to work on the obvious")): Admit named enum schemas.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s> crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::unknown::Unknown>> {
  /// Register the payload declaration and validate fulfilment through its generated decoder.
  pub fn then_decode<R: crate::rust::serde_trace::schema::Schema>(
    &self,
    b: &mut crate::rust::block::Block<
      's,
      '_,
      impl crate::rust::ty::Ty,
      impl crate::rust::place::Place,
    >,
  ) -> Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::serde_trace::data::Data<R>>>,
    crate::error::build_error::BuildError,
  > {
    b.scope.check(self.refs())?;
    let root = crate::rust::serde_trace::data::Data::<R>::type_name()?;
    let decls = crate::rust::serde_trace::data::Data::<R>::declarations()?;
    let name = crate::domain::data_model::decoders::Decoders::name_of(
      &crate::domain::data_model::data_type::DataType::Named(root.clone()),
    )
    .map_err(|e| crate::error::build_error::BuildError::Data {
      rust: root.ident().as_str().into(),
      reason: e.to_string(),
    })?;
    for global in ["TypeError", "Array"] {
      b.scope.ambient(global)?;
    }
    b.scope.data.add(decls, &root, true)?;
    self.call_method(
      crate::domain::ts_module::host_member::PROMISE_THEN,
      vec![crate::domain::ts_module::expr::Expr::ident(name)],
      &[],
    )
  }
}
