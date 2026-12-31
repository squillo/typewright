//! `WeakKey`: a type whose values are always objects, so a `WeakSet` can hold them (TypeScript's `WeakKey`).
//!
//! lib.es2015.collection.d.ts declares `WeakSet<T extends WeakKey>`, and in the ES2022 library `WeakKey` is `object`:
//! a string, a number or a boolean in a `WeakSet` is a type error, and at run time `add` throws a `TypeError`. A marker
//! is a `WeakKey` only by an impl written by hand for a type whose every value is an object (the owner's ruling "Sealed
//! WeakKey trait (Recommended)"): never a primitive, a `Nullable` or an `OrUndefined`, `Unknown` or a JSON value.
//! Each implementor is proved by a strict-TypeScript corpus program that holds it in a `WeakSet`, and dom-gen's ES
//! agreement check proves that `WeakSet`'s type parameter is bounded by this trait where the lib's is by `WeakKey`.
//! Sealed through `Ty`. Today one marker is a `WeakKey`: `RuntimePort`.
//!
//! Revision History
//! - 2026-12-30T15:10:22Z @AI(typewright-v1 0.2.0 Phase D step (b), WeakSet, on the owner's ruling "Sealed WeakKey trait (Recommended)"): NEW.

/// A type whose values are always objects: what a `WeakSet` holds.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not a `WeakKey`: a `WeakSet` holds only objects",
  label = "not an object type",
  note = "TypeScript's `WeakSet<T extends WeakKey>` takes only objects, and `add` of a primitive throws a `TypeError`; a marker whose every value is an object is a `WeakKey` by an impl written by hand"
)]
pub trait WeakKey: crate::rust::non_null::NonNull {}
