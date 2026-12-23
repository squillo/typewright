//! `ExportSignature`: the function markers a module export may have, `Fn0` to `Fn3`. Each is spelled by its own
//! `ts_type`, the function type `(a: A, b: B) => R` the namespace type `Namespace<C>` holds. Sealed through `Ty`.
//!
//! Revision History
//! - 2026-12-05T09:37:26Z @AI(typewright-v1 16-module-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `function_type` removed: every function marker is spelled by its own `ts_type`, with the same names `a`, `b`, `c` in place, so the trait is the set of markers an export may have and nothing more; the doc says so.

/// A function marker a module export may have.
pub trait ExportSignature: crate::rust::ty::Ty {}

impl<R: crate::rust::ty::Ty> ExportSignature for crate::rust::fn0::Fn0<R> {}

impl<A: crate::rust::ty::Ty, R: crate::rust::ty::Ty> ExportSignature
  for crate::rust::fn1::Fn1<A, R>
{
}

impl<A: crate::rust::ty::Ty, B: crate::rust::ty::Ty, R: crate::rust::ty::Ty> ExportSignature
  for crate::rust::fn2::Fn2<A, B, R>
{
}

impl<A: crate::rust::ty::Ty, B: crate::rust::ty::Ty, C: crate::rust::ty::Ty, R: crate::rust::ty::Ty>
  ExportSignature for crate::rust::fn3::Fn3<A, B, C, R>
{
}
