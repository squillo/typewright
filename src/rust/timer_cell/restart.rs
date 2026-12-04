//! Restart a sealed timer cell in its declaring scope.
//!
//! Revision History
//! - 2026-12-03T20:29:30Z @AI(PRD-875-EXT G5/G6, on Scott's ruling "Sealed timer cell (Recommended)"): Integrate the typed timer door and cell on the current scoped builder.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `clearTimeout(timer); timer = setTimeout((): void => { body }, delay);`: cancels the timeout the cell holds and
  /// keeps the id of a new one, `delay` milliseconds from now. `body` builds the callback as `set_timeout`'s does. The
  /// statements read the cell and every declaration the callback and `delay` read.
  ///
  /// # Errors
  ///
  /// `OutOfScope` when the cell or `delay` reads a declaration whose scope has closed; `Redeclared` while one of the
  /// script's own declarations holds the name `setTimeout` or `clearTimeout`; and whatever `body` refuses. The cell is
  /// checked first and nothing is written until the callback is built, so a refused restart writes no statement.
  pub fn restart<F>(
    &mut self,
    timer: &super::TimerCell<'s>,
    delay: &crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    body: F,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>
  where
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self.scope.check(timer.cell.refs())?;
    let scheduled = self.set_timeout(delay, body)?;
    self.clear_timeout(&timer.cell)?;
    let assign = crate::domain::ts_module::expr::Expr::assign(
      crate::domain::ts_module::reference::Reference::name(timer.cell.name().clone()),
      scheduled.expr().clone(),
    );
    self.push(
      crate::domain::ts_module::stmt::Stmt::Expression(assign),
      &[timer.cell.refs(), scheduled.refs()].concat(),
    )
  }
}
