//! Build a timer call with a checked delay and a typed void arrow.
//!
//! Revision History
//! - 2026-12-04T03:30:37Z @AI(PRD-875-EXT 12-interval, on Scott's ruling "Later slice, IntervalId (Recommended)"): Build a timer call with a checked delay and a typed void arrow.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  pub(super) fn set_timer<Id: crate::rust::ty::Ty, F>(
    &mut self,
    global: &str,
    delay: &crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    body: F,
  ) -> std::result::Result<crate::rust::ex::Ex<'s, Id>, crate::error::build_error::BuildError>
  where
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self.scope.check(delay.refs())?;
    let callback = self.void_arrow(body)?;
    self.global_call(
      global,
      std::vec![callback.expr().clone(), delay.expr().clone()],
      &[callback.refs(), delay.refs()].concat(),
    )
  }
}
