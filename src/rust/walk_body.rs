//! `WalkBody`: the block of a walk body, branded with its walk.
//!
//! `Block::walk` hands its body one, and `WalkBody::when` hands one to its arm. It is a `Block` whose return type is
//! `InWalk` (it dereferences to one), so every statement that does not leave the block is written through it as in
//! any block (`run`, `constant`, `if_`, `listen`, a nested `walk`), and nothing that prints `return` is: `bail` and the
//! `guard_*` methods exist only in a `void` block, and a walk body is not a function body. It adds what only a walk
//! body has: the two tails, `again` and `stop`, and `when`, an `if` whose arm ends in its own tail.
//!
//! The brand `'w` is the walk's, the one its steps carry (`Step`). It is invariant, and a walk's body is
//! higher-ranked over it, so a step made here is a tail of this walk only. An `if_` inside a walk body gets a plain
//! block, which offers neither tail nor `when`: its body ends in no tail, so it cannot end the visit.
//!
//! Revision History
//! - 2026-12-01T18:26:27Z @AI(typewright-v1 tour gap G9, on the owner's rulings "Typed list recursion (Recommended)" and "Arm ends the step (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The block of a walk body, branded with its walk `'w`.
pub struct WalkBody<'s, 'b, 'w, At: crate::rust::place::Place> {
  block: crate::rust::block::Block<'s, 'b, crate::rust::in_walk::InWalk, At>,
  brand: std::marker::PhantomData<fn(&'w ()) -> &'w ()>,
}

impl<'s, 'b, 'w, At: crate::rust::place::Place> WalkBody<'s, 'b, 'w, At> {
  /// A walk body over `block`; only `Block::walk` and `when` call this.
  pub(crate) fn open(
    block: crate::rust::block::Block<'s, 'b, crate::rust::in_walk::InWalk, At>,
  ) -> WalkBody<'s, 'b, 'w, At> {
    WalkBody {
      block,
      brand: std::marker::PhantomData,
    }
  }

  /// The statements built so far, in order.
  pub(crate) fn into_stmts(self) -> std::vec::Vec<crate::domain::ts_module::stmt::Stmt> {
    self.block.into_stmts()
  }
}

impl<'s, 'b, 'w, At: crate::rust::place::Place> std::ops::Deref for WalkBody<'s, 'b, 'w, At> {
  type Target = crate::rust::block::Block<'s, 'b, crate::rust::in_walk::InWalk, At>;

  fn deref(&self) -> &crate::rust::block::Block<'s, 'b, crate::rust::in_walk::InWalk, At> {
    &self.block
  }
}

impl<'s, 'b, 'w, At: crate::rust::place::Place> std::ops::DerefMut for WalkBody<'s, 'b, 'w, At> {
  fn deref_mut(
    &mut self,
  ) -> &mut crate::rust::block::Block<'s, 'b, crate::rust::in_walk::InWalk, At> {
    &mut self.block
  }
}
