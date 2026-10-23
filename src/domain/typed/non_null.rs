//! `NonNull`: a type whose values are never `null`, so `Nullable<T>` is only ever one level deep.
//!
//! `Nullable<P>` requires `P: NonNull`, which makes `T | null | null` and a nullable of a nullable
//! unrepresentable. Every marker that can never hold `null` (`Str`, `Num`, `Bool`, the interface
//! markers, `Promise`, the function markers) implements it; `Void`, `Unknown` and `Nullable` do not.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW.

/// A type that is never `null`.
pub trait NonNull: crate::domain::typed::ty::Ty {}
