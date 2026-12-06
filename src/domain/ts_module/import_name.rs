//! `ImportName`: one name an `import { … }` list takes from a module, and what it is called here.
//!
//! `imported` is the name the module exports; `local` is the binding the import creates. When the two
//! are equal the printer writes the name once (`a`), otherwise `imported as local`. Both are checked
//! identifiers (`JsIdent`), so a reserved word is unrepresentable in either slot: an export named
//! with a reserved word (`default`) cannot be imported through this node.
//!
//! Like `Stmt::Const`, the node does not check that a module binds a local name only once: a
//! duplicate is an early SyntaxError the oracle's parse reports, not a state the model forbids.
//!
//! Revision History
//! - 2026-10-23T18:41:00Z @AI(typewright-v1 P1): NEW. `new`, `imported`, `local`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One entry of a named import list.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ImportName {
  /// The name the module exports.
  imported: crate::domain::js_literal::js_ident::JsIdent,
  /// The name bound in the importing module.
  local: crate::domain::js_literal::js_ident::JsIdent,
}

impl ImportName {
  /// Takes `imported` from the module and binds it as `local` (the same name twice prints once).
  ///
  /// ```
  /// let imported = typewright::domain::js_literal::js_ident::JsIdent::new("start")?;
  /// let local = typewright::domain::js_literal::js_ident::JsIdent::new("begin")?;
  /// let name = typewright::domain::ts_module::import_name::ImportName::new(imported, local);
  /// std::assert_eq!(name.imported().as_str(), "start");
  /// std::assert_eq!(name.local().as_str(), "begin");
  /// # std::result::Result::Ok::<(), typewright::error::ident_error::IdentError>(())
  /// ```
  pub fn new(
    imported: crate::domain::js_literal::js_ident::JsIdent,
    local: crate::domain::js_literal::js_ident::JsIdent,
  ) -> ImportName {
    ImportName { imported, local }
  }

  /// The name the module exports.
  pub fn imported(&self) -> &crate::domain::js_literal::js_ident::JsIdent {
    &self.imported
  }

  /// The name bound in the importing module.
  pub fn local(&self) -> &crate::domain::js_literal::js_ident::JsIdent {
    &self.local
  }
}
