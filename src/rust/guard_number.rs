//! The checked string to number conversion for a void block.
//!
//! Revision History
//! - 2026-12-03T20:47:01Z @AI(PRD-875-EXT G8, on Scott's ruling "Guard NaN and blank (Recommended)"): Bind the conversion once and return early on blank text or NaN.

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
    let mut suffix = 0u64;
    let number = loop {
      let name = format!("typewright$number{suffix}");
      match self.constant(name.as_str(), &value) {
        Err(crate::error::build_error::BuildError::Redeclared { .. }) => suffix += 1,
        result => break result?,
      }
    };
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
