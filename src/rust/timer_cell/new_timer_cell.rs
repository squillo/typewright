//! Declare the private variable for a timer cell.
//!
//! Revision History
//! - 2026-12-04T03:30:37Z @AI(typewright-v1 12-interval, on the owner's ruling "Later slice, IntervalId (Recommended)"): Declare the private variable for a timer cell.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  pub(super) fn new_timer_cell<Id: crate::rust::ty::Ty>(
    &mut self,
    name: &(impl crate::rust::binding_name::BindingName + ?Sized),
  ) -> std::result::Result<super::TimerCell<'s, Id>, crate::error::build_error::BuildError> {
    let (binding, cell) = self.parameter::<Id>(name)?;
    self.push(
      crate::domain::ts_module::stmt::Stmt::Let {
        binding,
        init: std::option::Option::Some(crate::domain::ts_module::expr::Expr::number(0.0)),
      },
      &[],
    )?;
    std::result::Result::Ok(super::TimerCell { cell })
  }
}
