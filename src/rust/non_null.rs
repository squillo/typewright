//! `NonNull`: a type whose values are never `null`, so `Nullable<T>` is only ever one level deep.
//!
//! `Nullable<P>` requires `P: NonNull`, which makes `T | null | null` and a nullable of a nullable
//! unrepresentable. `Str`, `Num`, `Bool`, the interface markers, `Promise`, the function markers,
//! `TsArray`, `TsReadonlyArray` and `TsRecord` implement it. These do not: `Void`, which is not a value type;
//! `Unknown` and `Nullable`, which may hold `null`; `OrUndefined`, so that `T | undefined` is one level
//! deep too; and `TsMap` and `ClassOf`, which are never null but which nothing yet holds in
//! a `Nullable` or an `OrUndefined`.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-26T13:38:59Z @AI(typewright-v1 TW-7 arrays, on the owner's ruling "Make it NonNull"): docs only: the two array markers join the list of implementors, and the list of markers that are not `NonNull` names `OrUndefined`, `TsRecord`, `TsMap` and `ClassOf` with why, where it claimed every marker that is never null implements it.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-30T19:32:29Z @AI(typewright-v1 0.2.0 Phase D step (b), TsRecord NonNull for the web i18n store, on the owner's ruling "Make it NonNull (Recommended)"): docs only: `TsRecord` joins the implementors.

/// A type that is never `null`.
pub trait NonNull: crate::rust::ty::Ty {}
