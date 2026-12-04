//! Cancel the interval in its declaring scope.
//!
//! Revision History
//! - 2026-12-04T03:24:23Z @AI(PRD-875-EXT 12-interval, on Scott's ruling "Later slice, IntervalId (Recommended)"): Clear the handle in a sealed interval cell.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `clearInterval(timer);`: cancels the interval the cell holds. The cell keeps its value; a later
  /// restart clears it again, which does nothing.
  ///
  /// # Errors
  ///
  /// `OutOfScope` when the cell's scope has closed; `Redeclared` while one of the script's own declarations holds the
  /// name `clearInterval`.
  pub fn cancel_interval(
    &mut self,
    timer: &super::TimerCell<'s, crate::rust::interval_id::IntervalId>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    self.clear_interval(&timer.cell)
  }
}
