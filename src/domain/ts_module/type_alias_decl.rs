//! `TypeAliasDecl`: `type Name = T;`, a second name for a type (Scott's ruling "Both", given for the declaration
//! slice the Nimble lane's ports need).
//!
//! The name is a `TypeName`, so it is never a keyword type, a DOM interface or a generic the model spells with its
//! own variant. The aliased type is any `TsType`. There is no type parameter.
//!
//! TypeScript only: the JavaScript projection erases the declaration whole (`module_item::ModuleItem`).
//!
//! Revision History
//! - 2026-11-19T03:57:44Z @AI(PRD-875-EXT, declaration slice, on Scott's rulings "Both" and "Next, after keyed record"): NEW.

/// `type name = aliased;`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TypeAliasDecl {
  name: crate::domain::ts_module::type_name::TypeName,
  aliased: crate::domain::ts_module::types::TsType,
}

impl TypeAliasDecl {
  /// `type name = aliased;`.
  pub fn new(
    name: crate::domain::ts_module::type_name::TypeName,
    aliased: crate::domain::ts_module::types::TsType,
  ) -> TypeAliasDecl {
    TypeAliasDecl { name, aliased }
  }

  /// The declared name.
  pub fn name(&self) -> &crate::domain::ts_module::type_name::TypeName {
    &self.name
  }

  /// The type the name stands for.
  pub fn aliased(&self) -> &crate::domain::ts_module::types::TsType {
    &self.aliased
  }
}
