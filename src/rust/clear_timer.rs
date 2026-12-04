//! Emit a timer cancellation after checking its handle.
//!
//! Revision History
//! - 2026-12-04T03:30:37Z @AI(PRD-875-EXT 12-interval, on Scott's ruling "Later slice, IntervalId (Recommended)"): Emit a timer cancellation after checking its handle.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  pub(super) fn clear_timer<Id: crate::rust::ty::Ty>(
    &mut self,
    global: &str,
    id: &crate::rust::ex::Ex<'s, Id>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    self.scope.check(id.refs())?;
    let call = self.global_call::<crate::rust::ts_void::TsVoid>(
      global,
      std::vec![id.expr().clone()],
      id.refs(),
    )?;
    self.run(&call)
  }
}
