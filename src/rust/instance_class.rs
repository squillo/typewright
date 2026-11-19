//! `InstanceClass`: a type that names a global class, so it can be the right side of `instanceof`.
//!
//! `class_read` is the model node that reads the class (`Expr::dom_class` for a DOM interface), so the
//! typed layer never spells a class name itself: the one spelling table stays `DomInterface::text`.
//! Sealed through `Ty`.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW.
//! - 2026-11-19T14:55:20Z @AI(PRD-875-EXT, the typed layer's move, on Scott's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).

/// A type with a global class an `instanceof` test can name.
pub trait InstanceClass: crate::rust::ty::Ty {
  /// The expression that reads this type's global class.
  fn class_read() -> crate::domain::ts_module::expr::Expr;
}
