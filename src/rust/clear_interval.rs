//! Stop the interval whose handle is `id`.
//!
//! Revision History
//! - 2026-12-04T03:24:23Z @AI(typewright-v1 12-interval, on the owner's ruling "Later slice, IntervalId (Recommended)"): Add the typed interval operation.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// Stop the interval whose handle is `id`.
  ///
  /// # Errors
  ///
  /// A stale handle or a shadowed global fails the call.
  pub fn clear_interval(
    &mut self,
    id: &crate::rust::ex::Ex<'s, crate::rust::interval_id::IntervalId>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    self.clear_timer(crate::domain::ts_module::host_member::CLEAR_INTERVAL, id)
  }
}
