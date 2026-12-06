//! `DeclRef`: one use of a declaration by an expression, kept so a statement can be checked.
//!
//! An `Ex` carries the declarations it reads (the id for the check, the printed name for the
//! refusal message). When a statement is pushed, every ref it carries must be declared in a scope
//! that is still open; a ref to a closed scope is `BuildError::OutOfScope`.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-28T22:21:01Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): carry the validated name through reads and narrowing.
//! - 2026-11-29T17:32:59Z @AI(typewright-v1 FS, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Carry the validated source on a script loader’s document read.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One use of a declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclRef {
  id: crate::rust::decl_id::DeclId,
  name: crate::domain::js_literal::name::Name,
  /// The validated source when a loader uses the document to attach its script.
  pub(crate) script_url: std::option::Option<&'static str>,
}

impl DeclRef {
  /// A use of the declaration `id`, printed as `name`.
  pub(crate) fn new(
    id: crate::rust::decl_id::DeclId,
    name: impl Into<crate::domain::js_literal::name::Name>,
  ) -> DeclRef {
    DeclRef {
      id,
      name: name.into(),
      script_url: None,
    }
  }

  /// The declaration used.
  pub(crate) fn id(&self) -> crate::rust::decl_id::DeclId {
    self.id
  }

  /// The printed name.
  pub(crate) fn name(&self) -> &crate::domain::js_literal::name::Name {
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
    let id = crate::rust::decl_id::DeclId::new(7);
    let used = super::DeclRef::new(id, name.clone());
    std::assert_eq!(used.id(), id);
    std::assert_eq!(used.name(), &name);
  }
}
