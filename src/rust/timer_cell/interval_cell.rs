//! Declare an interval cell in the current scope.
//!
//! Revision History
//! - 2026-12-04T03:24:23Z @AI(PRD-875-EXT 12-interval, on Scott's ruling "Later slice, IntervalId (Recommended)"): Declare a sealed interval cell.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// Declare a private, zero-initialized interval slot for restart and cancellation.
  ///
  /// # Errors
  ///
  /// Returns the declaration error if the binding name is invalid or already visible.
  pub fn interval_cell(
    &mut self,
    name: &(impl crate::rust::binding_name::BindingName + ?Sized),
  ) -> std::result::Result<
    super::TimerCell<'s, crate::rust::interval_id::IntervalId>,
    crate::error::build_error::BuildError,
  > {
    self.new_timer_cell(name)
  }
}
