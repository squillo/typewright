//! `Assignable<P>`: a value of type `Self` may be passed where a `P` is wanted.
//!
//! It is the argument rule of the generated members, as TypeScript checks an argument. A subtype passes where its
//! ancestor is wanted (`Extends`), a non-null value passes where `T | null` is wanted (`T <: T | null`), and a
//! nullable subtype passes where a nullable ancestor is wanted. Nothing else passes: a nullable value never passes
//! where a non-null one is wanted. Sealed through `Ty`. It is compiled with `dom-core`, which every `dom-*` area turns
//! on, because only the generated members take it.
//!
//! Revision History
//! - 2026-11-22T00:23:08Z @AI(PRD-875-EXT TW-7 (c)-3, the plan's "`Assignable` and `T <: T|null`" mechanism): NEW.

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
