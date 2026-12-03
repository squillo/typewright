//! `WalkBody::again`: the tail that goes on to the next item.
//!
//! Revision History
//! - 2026-12-01T18:26:27Z @AI(PRD-875-EXT tour gap G9, on Scott's rulings "Typed list recursion (Recommended)" and "Arm ends the step (Recommended)"): NEW.

impl<'s, 'b, 'w, At: crate::rust::place::Place> crate::rust::walk_body::WalkBody<'s, 'b, 'w, At> {
  /// The tail that goes on to the next item: the walk prints nothing for it at the end of the body, where the loop
  /// goes on anyway, and `when` prints `continue;` for it at the end of an arm. Making it pushes nothing, so a step
  /// that is made and dropped prints nothing.
  pub fn again(&self) -> crate::rust::step::Step<'w> {
    crate::rust::step::Step::of(false)
  }
}
