//! `ClassMethod`: one method of a class, `[static ][async ]name(params)[: R] { body }`.
//!
//! Its name is checked by `ClassDecl::new`: a method named `constructor` would be read as the constructor, and a
//! static one named `prototype` is a SyntaxError, so both are refused there. A getter, a setter and a generator
//! are not in the model.
//!
//! Revision History
//! - 2026-11-18T02:30:00Z @AI(PRD-875-EXT TW-11 L8): NEW.
//! - 2026-11-20T03:37:20Z @AI(PRD-875-EXT TW-10 E8, the vocabulary parameter, on Scott's ruling "Generic now, Page in core"): `ClassMethod` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.

/// One method of a class (`class_decl::ClassDecl`).
#[derive(Debug, Clone, PartialEq)]
pub struct ClassMethod<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// The method's name.
  pub name: crate::domain::ts_module::member_name::MemberName,
  /// Whether it is a method of the class itself (`static`) rather than of its instances.
  pub is_static: bool,
  /// Whether it is an `async` method.
  pub is_async: bool,
  /// The parameters.
  pub params: std::vec::Vec<crate::domain::ts_module::binding::Binding<V>>,
  /// The return annotation, printed in TypeScript only.
  pub returns: std::option::Option<crate::domain::ts_module::types::TsType<V>>,
  /// The body.
  pub body: std::vec::Vec<crate::domain::ts_module::stmt::Stmt<V>>,
}
