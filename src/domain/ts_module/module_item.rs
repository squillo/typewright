//! `ModuleItem`: one top-level item of an ES module (`TsModule::module`).
//!
//! Imports and exports are legal only at the top level of a module, so they are not `Stmt`s (a
//! `Stmt` can sit inside an `if`, a block or a function body, where an `import` is a SyntaxError).
//! Every sequence of `ModuleItem`s is a valid module, whatever the order: imports are hoisted, an
//! export is a declaration, and `Run` is the house IIFE, inside which a `return` is valid.
//!
//! TypeScript-only in the sense that Python has no `export`: this node lives with the other
//! TypeScript module forms, not in the language-neutral `Stmt`.
//!
//! Revision History
//! - 2026-10-23T18:41:00Z @AI(typewright-v1 P1): NEW. `Import`, `ExportConst`, `ExportLet`, `Run`.
//! - 2026-11-15T02:05:00Z @AI(typewright-v1 TW-11 S1, L11): `ModuleItem::Comment`, appended last: a comment between items.
//! - 2026-11-15T03:40:00Z @AI(typewright-v1 TW-11 S1, L1): `ModuleItem::ExportFunction`, appended last: `export function`.
//! - 2026-11-15T06:20:00Z @AI(typewright-v1 TW-11 L9): `ModuleItem::ExportDefault`, appended last.
//! - 2026-11-18T03:20:00Z @AI(typewright-v1 TW-11 L8): `ModuleItem::ExportClass`, appended last: `export class`.
//! - 2026-11-18T13:21:00Z @AI(typewright-v1 TW-11 L9, type imports): `ModuleItem::ImportType`, appended last: `import type { … } from '…';`, erased whole in the JavaScript projection.
//! - 2026-11-19T03:57:44Z @AI(typewright-v1, declaration slice, on the owner's rulings "Both" and "Next, after keyed record"): `ExportInterface` and `ExportTypeAlias`, appended LAST: `export interface` and `export type`, TypeScript only, erased whole from the JavaScript.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `ModuleItem` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One top-level item of an ES module.
#[derive(Debug, Clone, PartialEq)]
pub enum ModuleItem<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// `import 'specifier';` or `import { … } from 'specifier';`.
  Import {
    /// The specifier, printed as a string literal by the one encoder (any text is a valid one).
    specifier: std::string::String,
    /// What the import binds.
    clause: crate::domain::ts_module::import_clause::ImportClause,
  },
  /// `export const binding = init;`.
  ExportConst {
    /// The exported name and its annotation.
    binding: crate::domain::ts_module::binding::Binding<V>,
    /// The initializer (a `const` always has one).
    init: crate::domain::ts_module::expr::Expr<V>,
  },
  /// `export let binding;` or `export let binding = init;`.
  ExportLet {
    /// The exported name and its annotation.
    binding: crate::domain::ts_module::binding::Binding<V>,
    /// The initializer, if any.
    init: std::option::Option<crate::domain::ts_module::expr::Expr<V>>,
  },
  /// The house IIFE of these statements, `(function () { … })();`.
  Run(std::vec::Vec<crate::domain::ts_module::stmt::Stmt<V>>),
  /// A block comment or a JSDoc comment between items (`comment::Comment`). Appended last (TW-11 L11).
  Comment(crate::domain::ts_module::comment::Comment),
  /// `export function name(params) { body }`. Appended last (TW-11 L1).
  ExportFunction(crate::domain::ts_module::function_decl::FunctionDecl<V>),
  /// `export default value;`: the module's default export, any expression. Appended last (TW-11 L9). A module
  /// may hold one; the model does not check that, and a second is an early syntax error the oracle's parse
  /// reports.
  ExportDefault(crate::domain::ts_module::expr::Expr<V>),
  /// `export class Name { … }` (`class_decl::ClassDecl`, checked when built). Appended last (TW-11 L8).
  ExportClass(crate::domain::ts_module::class_decl::ClassDecl<V>),
  /// `import type { A, B as C } from 'specifier';`: names a module exports, used here only as types
  /// (`types::TsType::Named`). The TypeScript projection prints it; the JavaScript projection erases it whole, as
  /// TypeScript does, since a type import loads nothing. When that erasure leaves no import or export, the
  /// JavaScript ends with `export {};`, so it is still a module (`module_item_printer`). An empty list prints
  /// `import type {} from 'specifier';`. Appended last (TW-11 L9).
  ImportType {
    /// The specifier, printed as a string literal by the one encoder.
    specifier: std::string::String,
    /// The names, each imported under a local name.
    names: std::vec::Vec<crate::domain::ts_module::import_name::ImportName>,
  },
  /// `export interface Name { … }` (`interface_decl::InterfaceDecl`). TypeScript only: the JavaScript projection
  /// erases it whole, as `ImportType`, and ends with `export {};` when no other import or export is left. Appended
  /// last.
  ExportInterface(crate::domain::ts_module::interface_decl::InterfaceDecl<V>),
  /// `export type Name = T;` (`type_alias_decl::TypeAliasDecl`). TypeScript only, erased as `ExportInterface` is.
  /// Appended last.
  ExportTypeAlias(crate::domain::ts_module::type_alias_decl::TypeAliasDecl<V>),
}
