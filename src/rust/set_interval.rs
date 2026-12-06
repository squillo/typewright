//! Schedule a void arrow every `delay` milliseconds and return its interval handle.
//!
//! Revision History
//! - 2026-12-04T03:24:23Z @AI(typewright-v1 12-interval, on the owner's ruling "Later slice, IntervalId (Recommended)"): Add the typed interval operation.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// Schedule a void arrow every `delay` milliseconds and return its interval handle.
  ///
  /// # Errors
  ///
  /// A stale delay, a shadowed global, or a refused callback fails the call.
  pub fn set_interval<F>(
    &mut self,
    delay: &crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    body: F,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::interval_id::IntervalId>,
    crate::error::build_error::BuildError,
  >
  where
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self.set_timer(
      crate::domain::ts_module::host_member::SET_INTERVAL,
      delay,
      body,
    )
  }
}
