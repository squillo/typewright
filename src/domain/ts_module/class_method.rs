//! `ClassMethod`: one method of a class, `[static ][async ]name(params)[: R] { body }`.
//!
//! Its name is checked by `ClassDecl::new`: a method named `constructor` would be read as the constructor, and a
//! static one named `prototype` is a SyntaxError, so both are refused there. A getter, a setter and a generator
//! are not in the model.
//!
//! Revision History
//! - 2026-11-18T02:30:00Z @AI(typewright-v1 TW-11 L8): NEW.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `ClassMethod` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
