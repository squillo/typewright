//! Replace the interval in its declaring scope.
//!
//! Revision History
//! - 2026-12-04T03:24:23Z @AI(typewright-v1 12-interval, on the owner's ruling "Later slice, IntervalId (Recommended)"): Replace the interval in a sealed cell.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// Clear the previous interval and store the handle of the repeating callback.
  ///
  /// # Errors
  ///
  /// A stale cell or delay, a shadowed timer global, or a refused callback fails the restart.
  pub fn restart_interval<F>(
    &mut self,
    timer: &super::TimerCell<'s, crate::rust::interval_id::IntervalId>,
    delay: &crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    body: F,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>
  where
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self.restart_timer(
      timer,
      delay,
      body,
      crate::domain::ts_module::host_member::SET_INTERVAL,
      crate::domain::ts_module::host_member::CLEAR_INTERVAL,
    )
  }
}
