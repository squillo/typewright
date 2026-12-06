//! `ScriptImport`: one import of a component's instance script.
//!
//! the owner, 2026-11-19, on a card, "Typed imports field": a component's imports are their own list, and only an import
//! can be put in it. Both forms are the module model's (`ImportClause`, `ImportName`) and print through the one module
//! printer, so a Svelte import is spelled exactly as a module's is.
//!
//! Revision History
//! - 2026-11-19T23:16:55Z @AI(typewright-v1, Svelte imports for a consumer's Layout-by-route, on the owner's ruling "Typed imports field"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One import of an instance script.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ScriptImport {
  /// `import … from 'specifier';`: named, default, namespace, or for its effects alone. Printed in both projections.
  Value {
    /// The specifier, such as `$app/state` or `./Fill.svelte`, printed as a string literal by the one encoder.
    specifier: std::string::String,
    /// What the import binds.
    clause: crate::domain::ts_module::import_clause::ImportClause,
  },
  /// `import type { … } from 'specifier';`: names used only as types. The JavaScript projection drops it.
  Type {
    /// The specifier, printed as a string literal by the one encoder.
    specifier: std::string::String,
    /// The names, each under its local name.
    names: std::vec::Vec<crate::domain::ts_module::import_name::ImportName>,
  },
}

impl ScriptImport {
  /// The import as the module model's item (`ModuleItem::Import` or `ModuleItem::ImportType`), which is what prints.
  pub fn module_item(&self) -> crate::domain::ts_module::module_item::ModuleItem {
    match self {
      ScriptImport::Value { specifier, clause } => {
        crate::domain::ts_module::module_item::ModuleItem::Import {
          specifier: specifier.clone(),
          clause: clause.clone(),
        }
      }
      ScriptImport::Type { specifier, names } => {
        crate::domain::ts_module::module_item::ModuleItem::ImportType {
          specifier: specifier.clone(),
          names: names.clone(),
        }
      }
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_form_is_the_module_models_item() {
    // Test: a value import is `ModuleItem::Import` and a type import `ModuleItem::ImportType`, with the same parts.
    // Justification: the module printer prints the item, so a crossed form would print a type import as a value
    // import (kept in the JavaScript, where it loads a module for nothing) or the reverse (dropped, so the name is
    // unbound).
    let local = crate::domain::js_literal::js_ident::JsIdent::new("Fill").unwrap();
    let value = super::ScriptImport::Value {
      specifier: std::string::String::from("./Fill.svelte"),
      clause: crate::domain::ts_module::import_clause::ImportClause::Default(local.clone()),
    };
    std::assert_eq!(
      value.module_item(),
      crate::domain::ts_module::module_item::ModuleItem::Import {
        specifier: std::string::String::from("./Fill.svelte"),
        clause: crate::domain::ts_module::import_clause::ImportClause::Default(local),
      }
    );
    let snippet = crate::domain::js_literal::js_ident::JsIdent::new("Snippet").unwrap();
    let names = std::vec![crate::domain::ts_module::import_name::ImportName::new(
      snippet.clone(),
      snippet
    )];
    let typed = super::ScriptImport::Type {
      specifier: std::string::String::from("svelte"),
      names: names.clone(),
    };
    std::assert_eq!(
      typed.module_item(),
      crate::domain::ts_module::module_item::ModuleItem::ImportType {
        specifier: std::string::String::from("svelte"),
        names,
      }
    );
  }
}
