//! `ForwardDefinition<'s, T>`: what the closure of a forward function returns, its body and what else it hands out.
//!
//! The closure of `Block::forward` (and `Gap::forward`) must return its function's body, a `Lambda` of the
//! function's own type: that is what makes a function declared and never given its body, or given a body that is no
//! arrow, a compile error. Functions that call each other nest (`Gap::forward`), the inner one defined first, and a
//! nested forward's function is a value inside its closure only. So the closure may return the body with a value
//! beside it, `(body, extra)`, and `forward` returns `(function, extra)`: how a cycle of three hands its innermost
//! function out to the outermost body and to the top level.
//!
//! Revision History
//! - 2026-12-14T07:24:47Z @AI(typewright-v1 0.2.0 Phase C E, on the owner's ruling "Yes, all of Phase C (Recommended)"): NEW. A body alone, or a body and what the closure hands out.

/// The body of a forward function of type `T`, and what `forward` returns once the function is defined.
pub trait ForwardDefinition<'s, T: crate::rust::forward_signature::ForwardSignature> {
  /// What `forward` returns: the defined function, with whatever the closure handed out beside its body.
  type Defined;

  /// The body, and what `forward` returns, given the defined `function`.
  fn defined(
    self,
    function: crate::rust::var::Var<'s, T>,
  ) -> (crate::rust::lambda::Lambda<'s, T>, Self::Defined);
}

impl<'s, T: crate::rust::forward_signature::ForwardSignature> ForwardDefinition<'s, T>
  for crate::rust::lambda::Lambda<'s, T>
{
  type Defined = crate::rust::var::Var<'s, T>;

  fn defined(
    self,
    function: crate::rust::var::Var<'s, T>,
  ) -> (
    crate::rust::lambda::Lambda<'s, T>,
    crate::rust::var::Var<'s, T>,
  ) {
    (self, function)
  }
}

impl<'s, T: crate::rust::forward_signature::ForwardSignature, X> ForwardDefinition<'s, T>
  for (crate::rust::lambda::Lambda<'s, T>, X)
{
  type Defined = (crate::rust::var::Var<'s, T>, X);

  fn defined(
    self,
    function: crate::rust::var::Var<'s, T>,
  ) -> (
    crate::rust::lambda::Lambda<'s, T>,
    (crate::rust::var::Var<'s, T>, X),
  ) {
    let (body, extra) = self;
    (body, (function, extra))
  }
}
