//! `OptionalArg<'s, T>`: what a generated member takes for an optional parameter of type `T`.
//!
//! lib.dom.d.ts declares about 1,500 optional and rest parameters (`cloneNode(subtree?: boolean)`). A generated member
//! takes each optional one as a value of this trait (the owner's ruling "Given or None"), so a script passes `&value` to
//! give it or `None` to leave it out. A given value is any `Ex` whose type is `Assignable` to `T`, as a required
//! argument is: a subtype, or a non-null value where `T | null` is wanted. `None` is an `Option<&Ex<'s, T>>`, the one
//! impl a bare `None` can match, so it needs no annotation; `Some(&value)` passes at `T` itself.
//!
//! The call prints the arguments given. One left out at the end prints nothing, and one left out before a later one
//! that is given prints `undefined`, which TypeScript and the DOM read as the parameter not passed (`Ex::call_trailing`).
//!
//! The trait is sealed by its supertrait `OptionalParts`, whose module is `pub(crate)`, as `MemberSeal` seals the
//! member traits. It is compiled with `dom-core`, which every `dom-*` area turns on, because only the generated
//! members take it.
//!
//! Revision History
//! - 2026-11-25T03:53:57Z @AI(typewright-v1 TW-7 (c) optional and rest arguments, on the owner's ruling "Given or None"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A value given for an optional parameter of type `T`, or `None` for one left out.
pub trait OptionalArg<'s, T: crate::rust::ty::Ty>:
  crate::rust::optional_parts::OptionalParts<'s>
{
}

impl<'s, T: crate::rust::ty::Ty, A: crate::rust::assignable::Assignable<T>> OptionalArg<'s, T>
  for &crate::rust::ex::Ex<'s, A>
{
}

impl<'s, T: crate::rust::ty::Ty> OptionalArg<'s, T>
  for std::option::Option<&crate::rust::ex::Ex<'s, T>>
{
}
