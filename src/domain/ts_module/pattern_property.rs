//! `PatternProperty`: one property an object pattern reads (`pattern::Pattern::Object`), `key: value = default`.
//!
//! The key is a `MemberName`, so a reserved word such as `default` is a key (`{ default: chosen }`) while the value,
//! a `Pattern`, binds only checked names. When the value is the name the key spells, the printer writes the short
//! form (`{ a }`, `{ a = 1 }`), which is the same program as `{ a: a }`.
//!
//! Revision History
//! - 2026-11-18T13:30:00Z @AI(PRD-875-EXT TW-11 L8, destructuring): NEW.

/// One property of an object pattern.
#[derive(Debug, Clone, PartialEq)]
pub struct PatternProperty {
  /// The property read.
  pub key: crate::domain::ts_module::member_name::MemberName,
  /// What the property's value binds.
  pub value: crate::domain::ts_module::pattern::Pattern,
  /// The value bound when the property is `undefined`; `None` prints no default.
  pub default: std::option::Option<crate::domain::ts_module::expr::Expr>,
}
