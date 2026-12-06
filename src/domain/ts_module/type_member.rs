//! `TypeMember`: one property of an object type, `name: T` or `name?: T`.
//!
//! The name is a `MemberName`, so a property of an object type is spelled the way a `.` would read it and
//! never needs quotes. A computed, `readonly` or method member is not in the model.
//!
//! Revision History
//! - 2026-11-18T01:00:00Z @AI(typewright-v1 TW-11 L10): NEW.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `TypeMember` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One property of an object type (`TsType::ObjectOf`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TypeMember<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// The property's name.
  pub name: crate::domain::ts_module::member_name::MemberName,
  /// The property's type.
  pub ty: crate::domain::ts_module::types::TsType<V>,
  /// Whether the property may be absent: `name?: T`.
  pub optional: bool,
}

impl TypeMember {
  /// `name: ty`, a property that is always present.
  pub fn required(
    name: crate::domain::ts_module::member_name::MemberName,
    ty: crate::domain::ts_module::types::TsType,
  ) -> TypeMember {
    TypeMember {
      name,
      ty,
      optional: false,
    }
  }

  /// `name?: ty`, a property that may be absent.
  pub fn optional(
    name: crate::domain::ts_module::member_name::MemberName,
    ty: crate::domain::ts_module::types::TsType,
  ) -> TypeMember {
    TypeMember {
      name,
      ty,
      optional: true,
    }
  }
}
