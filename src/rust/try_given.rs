//! `TryGiven<'s, 'b, U>`: the proof that a value arrow's body ends in a try whose two arms each give its value.
//!
//! `Block::try_give` and `AsyncBlock::try_give` build `try { …; return a; } catch { …; return b; }` as the last
//! statement of their block and return one; `Block::arrow1_given`, `arrow2_given`, `async_arrow1_given` and
//! `async_arrow_given` take a body that hands it back (the owner's rulings "Try as a body's tail (Recommended)",
//! "Sibling builders (Recommended)" and "TryGiven (Recommended)"). Every path of such a body returns a `U`, so the arrow
//! needs no final value, and nothing after the try builds (`BuildError::AfterTryGive`).
//!
//! `'b` is the lifetime of the block `try_give` was called on, and it is invariant, as the script's brand `'s` is: a
//! body's closure must return the `TryGiven` of its own block, so one built in a nested block (an `if_` arm, a `try_`
//! arm, another arrow) does not type-check where the body's is wanted. Only `try_give` makes one.
//!
//! Revision History
//! - 2026-12-29T00:15:39Z @AI(typewright-v1 0.2.0 value try, on the owner's rulings "Try as a body's tail (Recommended)", "Sibling builders (Recommended)" and "TryGiven (Recommended)"): created.

/// The proof that the block of lifetime `'b` ends in a try whose arms each return a `U`.
#[must_use = "a `TryGiven` is its body's tail: return it from the closure of its `*_given` builder"]
pub struct TryGiven<'s, 'b, U: crate::rust::ty::Ty> {
  brand: std::marker::PhantomData<fn(&'s ()) -> &'s ()>,
  block: std::marker::PhantomData<fn(&'b ()) -> &'b ()>,
  kind: std::marker::PhantomData<fn(U) -> U>,
}

impl<'s, 'b, U: crate::rust::ty::Ty> TryGiven<'s, 'b, U> {
  /// The proof for a block whose last statement `try_give` just pushed.
  pub(crate) fn pushed() -> TryGiven<'s, 'b, U> {
    TryGiven {
      brand: std::marker::PhantomData,
      block: std::marker::PhantomData,
      kind: std::marker::PhantomData,
    }
  }
}
