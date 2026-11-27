//! `NonNull`: a type whose values are never `null`, so `Nullable<T>` is only ever one level deep.
//!
//! `Nullable<P>` requires `P: NonNull`, which makes `T | null | null` and a nullable of a nullable
//! unrepresentable. `Str`, `Num`, `Bool`, the interface markers, `Promise`, the function markers,
//! `TsArray` and `TsReadonlyArray` implement it. These do not: `Void`, which is not a value type;
//! `Unknown` and `Nullable`, which may hold `null`; `OrUndefined`, so that `T | undefined` is one level
//! deep too; and `TsRecord`, `TsMap` and `ClassOf`, which are never null but which nothing yet holds in
//! a `Nullable` or an `OrUndefined`.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW.
//! - 2026-11-19T14:55:20Z @AI(PRD-875-EXT, the typed layer's move, on Scott's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-26T13:38:59Z @AI(PRD-875-EXT TW-7 arrays, on Scott's ruling "Make it NonNull"): docs only: the two array markers join the list of implementors, and the list of markers that are not `NonNull` names `OrUndefined`, `TsRecord`, `TsMap` and `ClassOf` with why, where it claimed every marker that is never null implements it.

/// A type that is never `null`.
pub trait NonNull: crate::rust::ty::Ty {}
