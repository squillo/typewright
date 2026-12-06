//! `UntypedArg`: an argument passed where TypeScript's `Function` accepts anything.
//!
//! TypeScript types a `Function` call as `any` in and `any` out; that is unsound by TypeScript's own
//! design, and it is the ONE place the typed layer lets a value of any type through. It is spelled out
//! (`value.untyped()`) so a reader sees the escape at the call, and it is the only constructor: nothing
//! else produces an `UntypedArg`, and the only consumer is `Ex::<AnyFunction>::call_untyped`.
//!
//! Revision History
//! - 2026-10-23T00:40:00Z @AI(typewright-v1 TW-4): NEW.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A value of any type, passed to an untyped call.
#[derive(Debug, Clone)]
pub struct UntypedArg {
  expr: crate::domain::ts_module::expr::Expr,
  refs: std::vec::Vec<crate::rust::decl_ref::DeclRef>,
}

impl UntypedArg {
  /// The body-model expression.
  pub(crate) fn expr(&self) -> &crate::domain::ts_module::expr::Expr {
    &self.expr
  }

  /// The declarations it reads.
  pub(crate) fn refs(&self) -> &[crate::rust::decl_ref::DeclRef] {
    &self.refs
  }
}

impl<'s, T: crate::rust::ty::Ty> crate::rust::ex::Ex<'s, T> {
  /// This value as an argument to an untyped call: the visible escape from the type system.
  pub fn untyped(&self) -> UntypedArg {
    UntypedArg {
      expr: self.expr().clone(),
      refs: self.refs().to_vec(),
    }
  }
}
