//! `Assignable<P>`: a value of type `Self` may be passed where a `P` is wanted.
//!
//! It is the argument rule of the generated members, as TypeScript checks an argument. A subtype passes where its
//! ancestor is wanted (`Extends`), a non-null value passes where `T | null` is wanted (`T <: T | null`), and a
//! nullable subtype passes where a nullable ancestor is wanted. Nothing else passes: a nullable value never passes
//! where a non-null one is wanted. Sealed through `Ty`. It is compiled with `dom-core`, which every `dom-*` area turns
//! on, because only the generated members take it.
//!
//! Revision History
//! - 2026-11-22T00:23:08Z @AI(typewright-v1 TW-7 (c)-3, the plan's "`Assignable` and `T <: T|null`" mechanism): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A `Self` may be passed where a `P` is wanted.
pub trait Assignable<P: crate::rust::ty::Ty>: crate::rust::ty::Ty {}

impl<P: crate::rust::non_null::NonNull, A: crate::rust::extends::Extends<P>> Assignable<P> for A {}

impl<
  P: crate::rust::non_null::NonNull,
  A: crate::rust::extends::Extends<P> + crate::rust::non_null::NonNull,
> Assignable<crate::rust::nullable::Nullable<P>> for A
{
}

impl<
  P: crate::rust::non_null::NonNull,
  A: crate::rust::extends::Extends<P> + crate::rust::non_null::NonNull,
> Assignable<crate::rust::nullable::Nullable<P>> for crate::rust::nullable::Nullable<A>
{
}
