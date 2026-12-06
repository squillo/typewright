//! Clear a timer and assign its replacement in the same scope.
//!
//! Revision History
//! - 2026-12-04T03:30:37Z @AI(typewright-v1 12-interval, on the owner's ruling "Later slice, IntervalId (Recommended)"): Clear a timer and assign its replacement in the same scope.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  pub(super) fn restart_timer<Id: crate::rust::ty::Ty, F>(
    &mut self,
    timer: &super::TimerCell<'s, Id>,
    delay: &crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    body: F,
    set: &str,
    clear: &str,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>
  where
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self.scope.check(timer.cell.refs())?;
    let scheduled = self.set_timer::<Id, _>(set, delay, body)?;
    self.clear_timer(clear, &timer.cell)?;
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
