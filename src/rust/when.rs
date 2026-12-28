//! `WalkBody::when`: an `if` in a walk body whose arm ends the visit.
//!
//! Revision History
//! - 2026-12-01T18:26:27Z @AI(typewright-v1 tour gap G9, on the owner's ruling "Arm ends the step (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T21:24:47Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "Typed throw of an Error (Recommended)"): an arm that ends in `Block::throw_error` is refused with `BuildError::AfterThrow` once it returns, since its tail follows the throw; the doc says so (the test is `Block::walk`'s, in walk.rs). No printed byte of an existing program changes.

impl<'s, 'b, 'w, At: crate::rust::place::Place> crate::rust::walk_body::WalkBody<'s, 'b, 'w, At> {
  /// `if (test) { arm }`, where the arm ends in its own tail (the owner's ruling "Arm ends the step (Recommended)"):
  /// `stop()` prints `if (test) { …; break; }` and `again()` prints `if (test) { …; continue; }`. So each path through
  /// the body ends in exactly one tail, like the arms of a recursive match, and no statement can follow a `break;` or a
  /// `continue;`: the tail is the value the arm returns. The arm is a walk body of the same walk, built in a new scope,
  /// so it offers `when` again and its tails are this walk's; a tail of another walk is a compile error. The test's
  /// reads must still be in scope (`OutOfScope` otherwise), checked before the arm is built, and the arm's reads from
  /// outside it are the statement's reads, as `if_`'s are. Only a walk body offers `when`. The tail always prints, so
  /// an arm that ends in a `throw` (`Block::throw_error`) is refused (`AfterThrow`): nothing builds after a throw.
  pub fn when<F>(
    &mut self,
    test: &crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    arm: F,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>
  where
    F: FnOnce(
      &mut crate::rust::walk_body::WalkBody<'s, '_, 'w, At>,
    ) -> std::result::Result<
      crate::rust::step::Step<'w>,
      crate::error::build_error::BuildError,
    >,
  {
    self.scope.check(test.refs())?;
    let (consequent, free) = self.framed(|me| {
      let mut inner =
        crate::rust::walk_body::WalkBody::open(me.child::<crate::rust::in_walk::InWalk>());
      let tail = arm(&mut inner)?;
      inner.check_open()?;
      let mut stmts = inner.into_stmts();
      stmts.push(tail.at_arm_end());
      std::result::Result::Ok(stmts)
    })?;
    let mut refs = test.refs().to_vec();
    refs.extend(free);
    self.push(
      crate::domain::ts_module::stmt::Stmt::If {
        test: test.expr().clone(),
        consequent,
        alternate: std::option::Option::None,
      },
      &refs,
    )
  }
}
