//! `ImportClause`: what an `import` declaration takes from its module.
//!
//! Two forms today: `SideEffect` (`import 'specifier';`, the module is loaded and evaluated, nothing
//! is bound) and `Named` (`import { a, b as c } from 'specifier';`, an empty list is `import {} from
//! 'specifier';`, which also binds nothing but is a different program). Default and namespace imports
//! are LAST-POSITION variants when a seam needs them.
//!
//! Revision History
//! - 2026-10-23T18:41:00Z @AI(typewright-v1 P1): NEW. `SideEffect`, `Named`.
//! - 2026-11-15T06:20:00Z @AI(typewright-v1 TW-11 L9): `Default` and `Namespace`, appended last.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// What one `import` declaration binds.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ImportClause {
  /// `import 'specifier';`: load the module for its effects and bind nothing.
  SideEffect,
  /// `import { a, b as c } from 'specifier';`.
  Named(std::vec::Vec<crate::domain::ts_module::import_name::ImportName>),
  /// `import local from 'specifier';`: the module's default export. Appended last (TW-11 L9).
  Default(crate::domain::js_literal::js_ident::JsIdent),
  /// `import * as local from 'specifier';`: the module's namespace object. Appended last (TW-11 L9).
  Namespace(crate::domain::js_literal::js_ident::JsIdent),
}
