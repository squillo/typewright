//! `Step`: how one visit of a walk ends, a value only the walk or an arm of `when` takes.
//!
//! A walk body is written as one step of a recursion over its list (the owner's ruling "Typed list recursion
//! (Recommended)"): it ends in a tail, `again()` (go on to the next item) or `stop()` (leave the list), and each arm of
//! `when` ends in its own (the owner's ruling "Arm ends the step (Recommended)"). Making a step pushes nothing. Only
//! `Block::walk` (for the body's end) and `WalkBody::when` (for an arm's end) take one, and only there is it printed:
//! `stop()` as `break;` in both places; `again()` as nothing at the body's end, where the loop goes on to the next item
//! anyway, and as `continue;` at an arm's end. So a step that is made and dropped prints nothing, and a step is not
//! `Clone`, so one step ends one path.
//!
//! The brand `'w` names the walk the step belongs to. It is invariant, and a walk's body is higher-ranked over it, so
//! every walk has its own: a step made in one walk's body is not a tail of another walk's body or arm, and handing one
//! over does not compile (the cases `tests/ui/typed/walk_step_*.rs`).
//!
//! Revision History
//! - 2026-12-01T18:26:27Z @AI(typewright-v1 tour gap G9, on the owner's rulings "Typed list recursion (Recommended)" and "Arm ends the step (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The end of one visit of the walk branded `'w`: go on to the next item, or stop.
#[must_use = "a step prints only where a walk body or a `when` arm ends in it"]
pub struct Step<'w> {
  stop: bool,
  brand: std::marker::PhantomData<fn(&'w ()) -> &'w ()>,
}

impl<'w> Step<'w> {
  /// A step that stops when `stop`, and goes on to the next item otherwise; only `again` and `stop` call this.
  pub(crate) fn of(stop: bool) -> Step<'w> {
    Step {
      stop,
      brand: std::marker::PhantomData,
    }
  }

  /// What the step prints at the end of a walk body: `break;` for a stop, and nothing for a step that goes on.
  pub(crate) fn at_body_end(self) -> std::option::Option<crate::domain::ts_module::stmt::Stmt> {
    if self.stop {
      std::option::Option::Some(crate::domain::ts_module::stmt::Stmt::Break)
    } else {
      std::option::Option::None
    }
  }

  /// What the step prints at the end of a `when` arm: `break;` for a stop, and `continue;` for a step that goes on.
  pub(crate) fn at_arm_end(self) -> crate::domain::ts_module::stmt::Stmt {
    if self.stop {
      crate::domain::ts_module::stmt::Stmt::Break
    } else {
      crate::domain::ts_module::stmt::Stmt::Continue
    }
  }
}
