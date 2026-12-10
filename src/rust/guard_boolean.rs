//! `Block::guard_boolean`: an `unknown` value narrowed to a boolean, an early-return guard.
//!
//! Revision History
//! - 2026-12-10T13:17:49Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): NEW (G15).

impl<'s, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, '_, crate::rust::ts_void::TsVoid, At>
{
  /// `if (typeof subject !== 'boolean') { return; }`, then `subject` as a `TsBoolean`, valid in this block only:
  /// TypeScript narrows it to `boolean`. Anything else, `null` and `undefined` and the strings `'true'` and
  /// `'false'` included, returns. `subject` is a declared name, so the test and every later read see one value.
  ///
  /// # Errors
  ///
  /// `OutOfScope` when `subject` reads a declaration whose block has closed.
  pub fn guard_boolean<T: crate::rust::unnarrowed::Unnarrowed>(
    &mut self,
    subject: &crate::rust::var::Var<'s, T>,
  ) -> std::result::Result<
    crate::rust::var::Var<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.scope.check(subject.refs())?;
    let test = crate::domain::ts_module::expr::Expr::binary(
      crate::domain::ts_module::binary_op::BinaryOp::StrictNotEquals,
      crate::domain::ts_module::expr::Expr::type_of(subject.expr().clone()),
      crate::domain::ts_module::expr::Expr::string("boolean"),
    );
    self.push_early_return(test, subject.refs())?;
    let alias = self.scope.alias();
    std::result::Result::Ok(crate::rust::var::Var::declared(
      subject.name().clone(),
      alias,
    ))
  }
}
