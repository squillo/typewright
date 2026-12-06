//! The checked string to number conversion for a void block.
//!
//! Revision History
//! - 2026-12-03T20:47:01Z @AI(typewright-v1 G8, on the owner's ruling "Guard NaN and blank (Recommended)"): Bind the conversion once and return early on blank text or NaN.
//! - 2026-12-03T21:27:02Z @AI(typewright-v1 G7, on the owner's ruling "typewright$ prefix (Recommended)"): Reserve the helper namespace for generated bindings.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, 'b, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, crate::rust::ts_void::TsVoid, At>
{
  /// Convert a bound string once. Return from this void body on blank input or NaN.
  ///
  /// # Errors
  /// A string from a closed scope is refused before any statement is written.
  pub fn guard_number(
    &mut self,
    text: &crate::rust::var::Var<'s, crate::rust::ts_string::TsString>,
  ) -> Result<
    crate::rust::var::Var<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    let value = self.number_of(text);
    self.scope.check(value.refs())?;
    let mut suffix = 0u64;
    let (name, id) = loop {
      let name = crate::domain::js_literal::js_ident::JsIdent::number_temporary(suffix);
      match self.scope.declare_resolved(name.into()) {
        Err(crate::error::build_error::BuildError::Redeclared { .. }) => suffix += 1,
        result => break result?,
      }
    };
    self.push(
      crate::domain::ts_module::stmt::Stmt::Const {
        binding: crate::domain::ts_module::binding::Binding::inferred(
          name.clone(),
          Some(crate::domain::ts_module::types::TsType::Number),
        ),
        init: value.expr().clone(),
      },
      value.refs(),
    )?;
    let number = crate::rust::var::Var::declared(name, id);
    let trimmed = text.call_method::<crate::rust::ts_string::TsString>("trim", vec![], &[])?;
    let blank = trimmed.strict_eq(&self.string(""));
    let class = self.scope.number_ref();
    let nan = crate::domain::ts_module::expr::Expr::method_call(
      crate::domain::ts_module::expr::Expr::ident(class.name().clone()),
      crate::domain::ts_module::member_name::MemberName::new("isNaN")?,
      vec![number.expr().clone()],
    );
    let invalid = blank.or(&crate::rust::ex::Ex::from_parts(
      nan,
      number.refs().to_vec(),
    ));
    self.push_early_return(invalid.expr().clone(), invalid.refs())?;
    Ok(number)
  }
}
