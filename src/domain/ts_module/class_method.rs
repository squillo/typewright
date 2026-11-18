//! `ClassMethod`: one method of a class, `[static ][async ]name(params)[: R] { body }`.
//!
//! Its name is checked by `ClassDecl::new`: a method named `constructor` would be read as the constructor, and a
//! static one named `prototype` is a SyntaxError, so both are refused there. A getter, a setter and a generator
//! are not in the model.
//!
//! Revision History
//! - 2026-11-18T02:30:00Z @AI(PRD-875-EXT TW-11 L8): NEW.

/// One method of a class (`class_decl::ClassDecl`).
#[derive(Debug, Clone, PartialEq)]
pub struct ClassMethod {
  /// The method's name.
  pub name: crate::domain::ts_module::member_name::MemberName,
  /// Whether it is a method of the class itself (`static`) rather than of its instances.
  pub is_static: bool,
  /// Whether it is an `async` method.
  pub is_async: bool,
  /// The parameters.
  pub params: std::vec::Vec<crate::domain::ts_module::binding::Binding>,
  /// The return annotation, printed in TypeScript only.
  pub returns: std::option::Option<crate::domain::ts_module::types::TsType>,
  /// The body.
  pub body: std::vec::Vec<crate::domain::ts_module::stmt::Stmt>,
}
