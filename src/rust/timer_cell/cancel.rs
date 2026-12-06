//! Cancel a sealed timer cell in its declaring scope.
//!
//! Revision History
//! - 2026-12-03T20:29:30Z @AI(typewright-v1 G5/G6, on the owner's ruling "Sealed timer cell (Recommended)"): Integrate the typed timer door and cell on the current scoped builder.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `clearTimeout(timer);`: cancels the timeout the cell holds, if it has not run. The cell keeps its value; a later
  /// restart clears it again, which does nothing.
  ///
  /// # Errors
  ///
  /// `OutOfScope` when the cell's scope has closed; `Redeclared` while one of the script's own declarations holds the
  /// name `clearTimeout`.
  pub fn cancel(
    &mut self,
    timer: &super::TimerCell<'s>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    self.clear_timeout(&timer.cell)
  }
}
