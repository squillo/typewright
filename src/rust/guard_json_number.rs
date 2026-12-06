//! `Block::guard_json_number`: text read as a number whose JSON text is that number.
//!
//! Revision History
//! - 2026-12-05T03:12:52Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"; and G8 "Guard NaN and blank (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, 'b, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, crate::rust::ts_void::TsVoid, At>
{
  /// `guard_number`, then a return from this void body when the number is an infinity: what is left is finite, so
  /// `JSON.stringify` writes it as itself and never as `null`.
  ///
  /// # Errors
  ///
  /// A string from a closed scope is refused before any statement is written.
  pub fn guard_json_number(
    &mut self,
    text: &crate::rust::var::Var<'s, crate::rust::ts_string::TsString>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::json_number::JsonNumber>,
    crate::error::build_error::BuildError,
  > {
    let number = self.guard_number(text)?;
    let class = self.scope.number_ref();
    let finite = crate::domain::ts_module::expr::Expr::method_call(
      crate::domain::ts_module::expr::Expr::ident(class.name().clone()),
      crate::domain::ts_module::member_name::MemberName::new("isFinite")?,
      std::vec![number.expr().clone()],
    );
    self.push_early_return(
      crate::domain::ts_module::expr::Expr::logical_not(finite),
      number.refs(),
    )?;
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(
      number.expr().clone(),
      number.refs().to_vec(),
    ))
  }
}
