//! `WalkBody::stop`: the tail that leaves the list.
//!
//! Revision History
//! - 2026-12-01T18:26:27Z @AI(typewright-v1 tour gap G9, on the owner's rulings "Typed list recursion (Recommended)" and "Arm ends the step (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, 'b, 'w, At: crate::rust::place::Place> crate::rust::walk_body::WalkBody<'s, 'b, 'w, At> {
  /// The tail that leaves the list: the walk prints `break;` for it at the end of the body, and `when` at the end of
  /// an arm. Making it pushes nothing, so a step that is made and dropped prints nothing, and no statement follows a
  /// `break;` in the same block, since the step is the value the body or the arm ends in.
  pub fn stop(&self) -> crate::rust::step::Step<'w> {
    crate::rust::step::Step::of(true)
  }
}
