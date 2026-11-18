//! `ClassField`: one field of a class, `[static ]name[: T][ = init];`.
//!
//! A field with no initializer still creates its property (as `undefined`) when an instance is made, in both
//! projections. Its name is checked by `ClassDecl::new`: a field named `constructor`, or a static one named
//! `prototype`, is a SyntaxError and is refused there.
//!
//! Revision History
//! - 2026-11-18T02:30:00Z @AI(PRD-875-EXT TW-11 L8): NEW.

/// One field of a class (`class_decl::ClassDecl`).
#[derive(Debug, Clone, PartialEq)]
pub struct ClassField {
  /// The field's name.
  pub name: crate::domain::ts_module::member_name::MemberName,
  /// Whether it is a field of the class itself (`static`) rather than of each instance.
  pub is_static: bool,
  /// The annotation, printed in TypeScript only.
  pub ty: std::option::Option<crate::domain::ts_module::types::TsType>,
  /// The initial value; `None` leaves the property `undefined`.
  pub init: std::option::Option<crate::domain::ts_module::expr::Expr>,
}
