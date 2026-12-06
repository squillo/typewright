//! Checked JSON data in the current script.
//!
//! Revision History
//! - 2026-12-03T21:22:06Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Register checked data declarations in the current script.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Declarations and decoder roots used in one script.
#[derive(Default, Clone)]
pub(crate) struct DataRegistry {
  decls: std::collections::BTreeMap<String, crate::domain::data_model::data_decl::DataDecl>,
  roots: std::collections::BTreeMap<String, crate::domain::ts_module::type_name::TypeName>,
}
impl DataRegistry {
  pub(crate) fn add(
    &mut self,
    decls: Vec<crate::domain::data_model::data_decl::DataDecl>,
    root: &crate::domain::ts_module::type_name::TypeName,
    decode: bool,
  ) -> Result<(), crate::error::build_error::BuildError> {
    let mut next = self.clone();
    for decl in decls {
      let key = decl.name.ident().as_str().to_owned();
      if let Some(known) = next.decls.get(&key)
        && known != &decl
      {
        return Err(crate::error::build_error::BuildError::Data {
          rust: key,
          reason: "conflicting wire declarations".into(),
        });
      }
      next.decls.insert(key, decl);
    }
    if decode {
      next
        .roots
        .insert(root.ident().as_str().into(), root.clone());
    }
    *self = next;
    Ok(())
  }
  pub(crate) fn statements(
    &self,
  ) -> Result<Vec<crate::domain::ts_module::stmt::Stmt>, crate::error::build_error::BuildError> {
    type I = crate::domain::ts_module::module_item::ModuleItem;
    type S = crate::domain::ts_module::stmt::Stmt;
    let mut stmts = Vec::new();
    let fail = |error: crate::error::data_model_error::DataModelError| {
      crate::error::build_error::BuildError::Data {
        rust: "data model".into(),
        reason: error.to_string(),
      }
    };
    for decl in self.decls.values() {
      stmts.push(match decl.module_item().map_err(fail)? {
        I::ExportInterface(i) => S::LocalInterface(i),
        I::ExportTypeAlias(a) => S::LocalAlias(a),
        _ => {
          return Err(crate::error::build_error::BuildError::Data {
            rust: decl.name.ident().as_str().into(),
            reason: "expected a type declaration".into(),
          });
        }
      });
    }
    let mut helpers =
      crate::domain::data_model::decoders::Decoders::new(self.decls.values().cloned().collect());
    for root in self.roots.values() {
      helpers
        .need(&crate::domain::data_model::data_type::DataType::Named(
          root.clone(),
        ))
        .map_err(fail)?;
    }
    stmts.extend(helpers.statements());
    Ok(stmts)
  }
}
