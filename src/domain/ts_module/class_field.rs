//! `ClassField`: one field of a class, `[static ]name[: T][ = init];`.
//!
//! A field with no initializer still creates its property (as `undefined`) when an instance is made, in both
//! projections. Its name is checked by `ClassDecl::new`: a field named `constructor`, or a static one named
//! `prototype`, is a SyntaxError and is refused there.
//!
//! Revision History
//! - 2026-11-18T02:30:00Z @AI(typewright-v1 TW-11 L8): NEW.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `ClassField` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One field of a class (`class_decl::ClassDecl`).
#[derive(Debug, Clone, PartialEq)]
pub struct ClassField<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// The field's name.
  pub name: crate::domain::ts_module::member_name::MemberName,
  /// Whether it is a field of the class itself (`static`) rather than of each instance.
  pub is_static: bool,
  /// The annotation, printed in TypeScript only.
  pub ty: std::option::Option<crate::domain::ts_module::types::TsType<V>>,
  /// The initial value; `None` leaves the property `undefined`.
  pub init: std::option::Option<crate::domain::ts_module::expr::Expr<V>>,
}
