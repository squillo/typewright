//! One property in an object literal. Properties take effect in source order.
//!
//! Revision History
//! - 2026-11-28T21:04:24Z @AI(typewright-v1 TW-11 L8, on the owner's ruling "Object spread, Nested rest, Class static blocks, Run-time computed key"): NEW ordered object property forms.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A named data property, a spread, or a computed data property.
#[derive(Debug, Clone, PartialEq)]
pub enum ObjectProperty<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// A static key checked at construction.
  Named(crate::domain::ts_module::object_entry::ObjectEntry<V>),
  /// Own enumerable properties copied into the new object.
  Spread(crate::domain::ts_module::expr::Expr<V>),
  /// The evaluated key and value. Brackets make even `__proto__` an own data property.
  Computed {
    /// The expression evaluated as a property key.
    key: crate::domain::ts_module::expr::Expr<V>,
    /// The value stored at that key.
    value: crate::domain::ts_module::expr::Expr<V>,
  },
}

impl ObjectProperty {
  /// A static entry. A refused `__proto__` names its zero-based position in the literal.
  pub fn named(
    key: &str,
    value: crate::domain::ts_module::expr::Expr,
    position: usize,
  ) -> std::result::Result<Self, crate::error::print_error::PrintError> {
    crate::domain::js_literal::property_key::check_property_key(key, position)?;
    std::result::Result::Ok(Self::Named(
      crate::domain::ts_module::object_entry::ObjectEntry::checked(key, value),
    ))
  }
}
