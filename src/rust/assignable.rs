//! `Assignable<P>`: a value of type `Self` may be passed where a `P` is wanted.
//!
//! It is the argument rule of the generated members, as TypeScript checks an argument. A subtype passes where its
//! ancestor is wanted (`Extends`), a non-null value passes where `T | null` is wanted (`T <: T | null`), a nullable
//! subtype passes where a nullable ancestor is wanted, and a bare `null` (`TsNull`) passes where any `T | null` is
//! wanted (the owner's ruling "Where T | null wanted (Recommended)"). Nothing else passes: a nullable value never
//! passes where a non-null one is wanted, nor a bare `null`. Sealed through `Ty`. It is compiled with `dom-core`, which
//! every `dom-*` area turns on, because only the generated members take it.
//!
//! Revision History
//! - 2026-11-22T00:23:08Z @AI(typewright-v1 TW-7 (c)-3, the plan's "`Assignable` and `T <: T|null`" mechanism): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T04:04:31Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): a bare `null` (`TsNull`) is `Assignable` to every `Nullable<P>`, appended last; the impl is `do_not_recommend`, so a refusal of another value lists the impls it listed before.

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

#[diagnostic::do_not_recommend]
impl<P: crate::rust::non_null::NonNull> Assignable<crate::rust::nullable::Nullable<P>>
  for crate::rust::ts_null::TsNull
{
}
