//! Checked JSON data in the current script.
//!
//! Revision History
//! - 2026-12-03T21:22:06Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Register checked data declarations in the current script.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-09T03:30:58Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): `shared`, `share` and `imports`, appended last behind the `ts-rs` feature: declarations imported from ts-rs's bindings are not declared again, and print as `import type`.
//! - 2026-12-22T03:42:34Z @AI(typewright-v1 0.2.0 Phase C TsRs, on the owner's ruling "Everywhere, bytes kept (Recommended)"): `aliases`, appended last behind the `ts-rs` feature: the local form of `imports`, `type N = import('specifier').N;` for each imported declaration, for a script that does not import at its top level.

/// Declarations and decoder roots used in one script.
#[derive(Default, Clone)]
pub(crate) struct DataRegistry {
  decls: std::collections::BTreeMap<String, crate::domain::data_model::data_decl::DataDecl>,
  roots: std::collections::BTreeMap<String, crate::domain::ts_module::type_name::TypeName>,
  /// The declarations imported from ts-rs's bindings instead of declared here: each name's specifier.
  #[cfg(feature = "ts-rs")]
  shared: std::collections::BTreeMap<String, String>,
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
      #[cfg(feature = "ts-rs")]
      if self.shared.contains_key(decl.name.ident().as_str()) {
        continue;
      }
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

  /// Imports each name of `imports` from its specifier instead of declaring it; refused when a name is already
  /// imported from another specifier.
  #[cfg(feature = "ts-rs")]
  pub(crate) fn share(
    &mut self,
    imports: std::collections::BTreeMap<String, String>,
  ) -> Result<(), crate::error::build_error::BuildError> {
    for (name, specifier) in &imports {
      if let Some(known) = self.shared.get(name)
        && known != specifier
      {
        return Err(crate::error::build_error::BuildError::Data {
          rust: name.clone(),
          reason: format!("imported from both {known:?} and {specifier:?}"),
        });
      }
    }
    self.shared.extend(imports);
    Ok(())
  }

  /// `import type { N } from 'specifier';` for each imported declaration, in the order of their names.
  #[cfg(feature = "ts-rs")]
  pub(crate) fn imports(
    &self,
  ) -> Result<
    Vec<crate::domain::ts_module::module_item::ModuleItem>,
    crate::error::build_error::BuildError,
  > {
    let mut items = Vec::with_capacity(self.shared.len());
    for (name, specifier) in &self.shared {
      let ident = crate::domain::js_literal::js_ident::JsIdent::new(name)?;
      items.push(
        crate::domain::ts_module::module_item::ModuleItem::ImportType {
          specifier: specifier.clone(),
          names: vec![crate::domain::ts_module::import_name::ImportName::new(
            ident.clone(),
            ident,
          )],
        },
      );
    }
    Ok(items)
  }

  /// `type N = import('specifier').N;` for each imported declaration, in the order of their names, from the specifier
  /// `imports` would import it from: the local form of `imports`, for the top of the body of a script that does not
  /// import at its top level (every script but `Script::module_iife`'s). An import type is a type, so the script needs
  /// no import declaration and stays what it is.
  #[cfg(feature = "ts-rs")]
  pub(crate) fn aliases(
    &self,
  ) -> Result<Vec<crate::domain::ts_module::stmt::Stmt>, crate::error::build_error::BuildError> {
    let mut stmts = Vec::with_capacity(self.shared.len());
    for (name, specifier) in &self.shared {
      let ident = crate::domain::js_literal::js_ident::JsIdent::new(name)?;
      let aliased = crate::domain::ts_module::types::TsType::Import {
        specifier: specifier.clone(),
        name: ident.clone(),
      };
      stmts.push(crate::domain::ts_module::stmt::Stmt::LocalAlias(
        crate::domain::ts_module::type_alias_decl::TypeAliasDecl::new(
          crate::domain::ts_module::type_name::TypeName::new(ident)?,
          aliased,
        ),
      ));
    }
    Ok(stmts)
  }
}
