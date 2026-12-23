//! `InstanceClass`: a type that names a global class, so it can be the right side of `instanceof`.
//!
//! `interface` is the class's entry in the one spelling table, `DomInterface::text`, and `class_read` the model node
//! that reads it (`Expr::dom_class`), so the typed layer never spells a class name itself.
//! Sealed through `Ty`.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `interface`, appended last, is the one item an implementation gives, and `class_read` is provided from it, so `ClassOf<C>` is spelled `typeof C` from `C`'s interface for every class, with no other read to fall back from; the doc says so.

/// A type with a global class an `instanceof` test can name.
pub trait InstanceClass: crate::rust::ty::Ty {
  /// The expression that reads this type's global class: `Expr::dom_class` of its `interface`.
  fn class_read() -> crate::domain::ts_module::expr::Expr {
    crate::domain::ts_module::expr::Expr::dom_class(Self::interface())
  }

  /// The DOM interface whose global class this type names: the class `class_read` reads, and the one a class's own
  /// value (`ClassOf<C>`) is spelled after (`typeof C`).
  fn interface() -> crate::domain::ts_module::dom_interface::DomInterface;
}
