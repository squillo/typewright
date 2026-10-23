//! `DeclRef`: one use of a declaration by an expression, kept so a statement can be checked.
//!
//! An `Ex` carries the declarations it reads (the id for the check, the printed name for the
//! refusal message). When a statement is pushed, every ref it carries must be declared in a scope
//! that is still open; a ref to a closed scope is `BuildError::OutOfScope`.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW.

/// One use of a declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclRef {
  id: crate::domain::typed::decl_id::DeclId,
  name: crate::domain::js_literal::js_ident::JsIdent,
}

impl DeclRef {
  /// A use of the declaration `id`, printed as `name`.
  pub(crate) fn new(
    id: crate::domain::typed::decl_id::DeclId,
    name: crate::domain::js_literal::js_ident::JsIdent,
  ) -> DeclRef {
    DeclRef { id, name }
  }

  /// The declaration used.
  pub(crate) fn id(&self) -> crate::domain::typed::decl_id::DeclId {
    self.id
  }

  /// The printed name.
  pub(crate) fn name(&self) -> &crate::domain::js_literal::js_ident::JsIdent {
    &self.name
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_ref_keeps_its_id_and_name() {
    // Test: the accessors return what the constructor was given.
    // Justification: the scope check reads the id and the refusal message reads the name.
    let name = match crate::domain::js_literal::js_ident::JsIdent::new("film") {
      std::result::Result::Ok(name) => name,
      std::result::Result::Err(refusal) => std::panic!("fixture name: {refusal}"),
    };
    let id = crate::domain::typed::decl_id::DeclId::new(7);
    let used = super::DeclRef::new(id, name.clone());
    std::assert_eq!(used.id(), id);
    std::assert_eq!(used.name(), &name);
  }
}
