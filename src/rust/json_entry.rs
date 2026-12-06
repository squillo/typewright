//! `JsonEntry`: one entry of a typed JSON object, a string key evaluated at run time and a `JsonText` value.
//!
//! Revision History
//! - 2026-12-05T03:12:52Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"; and G8 "Guard NaN and blank (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A key and its JSON value, for `Block::json_object`.
pub struct JsonEntry<'s> {
  key: crate::domain::ts_module::expr::Expr,
  value: crate::domain::ts_module::expr::Expr,
  refs: std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  brand: std::marker::PhantomData<fn(&'s ()) -> &'s ()>,
}

impl<'s> JsonEntry<'s> {
  /// The entry `[key]: value`. The key may be any string, a computed one or `__proto__` among them: it is written
  /// as a computed key, which makes an own data property and never sets the object's prototype.
  pub fn new<T: crate::rust::json_text::JsonText>(
    key: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    value: &crate::rust::ex::Ex<'s, T>,
  ) -> JsonEntry<'s> {
    JsonEntry {
      key: key.expr().clone(),
      value: value.expr().clone(),
      refs: [key.refs(), value.refs()].concat(),
      brand: std::marker::PhantomData,
    }
  }

  /// The computed property, and the declarations it reads; only `Block::json_object` calls this.
  pub(crate) fn into_parts(
    self,
  ) -> (
    crate::domain::ts_module::object_property::ObjectProperty,
    std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  ) {
    (
      crate::domain::ts_module::object_property::ObjectProperty::Computed {
        key: self.key,
        value: self.value,
      },
      self.refs,
    )
  }
}
