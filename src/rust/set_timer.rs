//! Build a timer call with a checked delay and a typed void arrow.
//!
//! Revision History
//! - 2026-12-04T03:30:37Z @AI(typewright-v1 12-interval, on the owner's ruling "Later slice, IntervalId (Recommended)"): Build a timer call with a checked delay and a typed void arrow.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
