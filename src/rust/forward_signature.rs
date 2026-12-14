//! `ForwardSignature`: the function markers a forward handle may have, `Fn0` to `Fn5`.
//!
//! `Block::forward::<T, _>` declares a function before its body exists, so the body can call it from an arrow built
//! before it (mutual recursion). Only a function can be declared that way: `forward` prints the body as a hoisted
//! `function name(...) { ... }`, which a value of any other type has no spelling as. The bound makes a forward
//! handle of a number or a string a compile error. Sealed through `Ty`: a downstream crate can name no other marker.
//!
//! Revision History
//! - 2026-12-10T13:41:20Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW. The bound of `Block::forward` and `Block::define`, over `Fn0` to `Fn5`.
//! - 2026-12-14T07:24:47Z @AI(typewright-v1 0.2.0 Phase C E, on the owner's ruling "Yes, all of Phase C (Recommended)"): the bound of `Block::forward` and `Gap::forward`, which take the body in the same call (`Block::define` is gone); doc only.

/// A function marker a forward handle may have.
pub trait ForwardSignature: crate::rust::ty::Ty {}

impl<R: crate::rust::ty::Ty> ForwardSignature for crate::rust::fn0::Fn0<R> {}

impl<A: crate::rust::ty::Ty, R: crate::rust::ty::Ty> ForwardSignature
  for crate::rust::fn1::Fn1<A, R>
{
}

impl<A: crate::rust::ty::Ty, B: crate::rust::ty::Ty, R: crate::rust::ty::Ty> ForwardSignature
  for crate::rust::fn2::Fn2<A, B, R>
{
}

impl<A: crate::rust::ty::Ty, B: crate::rust::ty::Ty, C: crate::rust::ty::Ty, R: crate::rust::ty::Ty>
  ForwardSignature for crate::rust::fn3::Fn3<A, B, C, R>
{
}

impl<
  A: crate::rust::ty::Ty,
  B: crate::rust::ty::Ty,
  C: crate::rust::ty::Ty,
  D: crate::rust::ty::Ty,
  R: crate::rust::ty::Ty,
> ForwardSignature for crate::rust::fn4::Fn4<A, B, C, D, R>
{
}

impl<
  A: crate::rust::ty::Ty,
  B: crate::rust::ty::Ty,
  C: crate::rust::ty::Ty,
  D: crate::rust::ty::Ty,
  E: crate::rust::ty::Ty,
  R: crate::rust::ty::Ty,
> ForwardSignature for crate::rust::fn5::Fn5<A, B, C, D, E, R>
{
}
