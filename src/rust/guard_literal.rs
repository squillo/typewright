//! `Block::guard_literal`: a run-time string narrowed to a closed literal set, an early-return guard.
//!
//! Revision History
//! - 2026-12-05T21:59:19Z @AI(typewright-v1 21-literal-guard, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, '_, crate::rust::ts_void::TsVoid, At>
{
  /// `if (!(text === "a" || text === "b" || …)) { return; }` over `L::ALL`, each literal through the one
  /// string-literal printer, then `text` as an `L`, valid in this block only: TypeScript narrows it to the union,
  /// and `match_literal` matches it exhaustively. A text of another case, or any other string, returns.
  ///
  /// # Errors
  ///
  /// `OutOfScope` when `text` reads a declaration whose block has closed.
  pub fn guard_literal<L: crate::rust::literal_enum::LiteralEnum>(
    &mut self,
    text: &crate::rust::var::Var<'s, crate::rust::ts_string::TsString>,
  ) -> std::result::Result<crate::rust::var::Var<'s, L>, crate::error::build_error::BuildError> {
    self.scope.check(text.refs())?;
    let listed = L::ALL
      .iter()
      .map(|literal| {
        crate::domain::ts_module::expr::Expr::binary(
          crate::domain::ts_module::binary_op::BinaryOp::StrictEquals,
          text.expr().clone(),
          crate::domain::ts_module::expr::Expr::string(literal.text()),
        )
      })
      .reduce(|left, right| {
        crate::domain::ts_module::expr::Expr::binary(
          crate::domain::ts_module::binary_op::BinaryOp::Or,
          left,
          right,
        )
      })
      .unwrap_or(crate::domain::ts_module::expr::Expr::boolean(false));
    self.push_early_return(
      crate::domain::ts_module::expr::Expr::logical_not(listed),
      text.refs(),
    )?;
    let alias = self.scope.alias();
    std::result::Result::Ok(crate::rust::var::Var::declared(text.name().clone(), alias))
  }
}
