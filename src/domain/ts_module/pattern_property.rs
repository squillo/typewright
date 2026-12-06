//! `PatternProperty`: one property an object pattern reads (`pattern::Pattern::Object`), `key: value = default`.
//!
//! The key is a `MemberName`, so a reserved word such as `default` is a key (`{ default: chosen }`) while the value,
//! a `Pattern`, binds only checked names. When the value is the name the key spells, the printer writes the short
//! form (`{ a }`, `{ a = 1 }`), which is the same program as `{ a: a }`.
//!
//! Revision History
//! - 2026-11-18T13:30:00Z @AI(typewright-v1 TW-11 L8, destructuring): NEW.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `PatternProperty` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One property of an object pattern.
#[derive(Debug, Clone, PartialEq)]
pub struct PatternProperty<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// The property read.
  pub key: crate::domain::ts_module::member_name::MemberName,
  /// What the property's value binds.
  pub value: crate::domain::ts_module::pattern::Pattern<V>,
  /// The value bound when the property is `undefined`; `None` prints no default.
  pub default: std::option::Option<crate::domain::ts_module::expr::Expr<V>>,
}
