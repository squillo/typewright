//! `TsModule`: the typed program a seam builds and `compile_native` projects to a `ScriptArtifact`.
//!
//! The program IS this value (plan D4; Scott's R-Q). It carries how the script is loaded
//! (`ScriptKind`), the house print style, and its body in order. Today a module has one form, the
//! house IIFE, built by `TsModule::iife` and printed `(function () {` … `})();` in both projections
//! and for both kinds: a `return` in the body is valid (it is a SyntaxError at the top level of a
//! classic script and of an ES module alike), every `const` and `let` stays out of the page's shared
//! global lexical scope (a classic script's top-level declarations collide across the scripts of one
//! page), and an IIFE is an expression statement in a module as much as in a classic script, so the
//! kind never changes the bytes. M1B's remaining forms (`Module::Script`, an unwrapped top level, and
//! the `export` forms) arrive with their own constructors, so `iife` keeps its meaning.
//!
//! Revision History
//! - 2026-10-15T02:40:00Z @AI(PRD-875 W0-A): NEW placeholder, no items. Owner: M1B.
//! - 2026-10-15T19:50:00Z @AI(PRD-875 M1A + M1B partial, the subset the first generated seam needs):
//!   FILLED. `TsModule { kind, style, body }` with `iife` and accessors.
//! - 2026-10-23T13:35:21Z @AI(PRD-875-EXT TW-1): the package and every path in this file renamed squillo_tsgen -> typewright (name only; no behaviour change).

/// A typed program: its kind, its print style and its statements.
#[derive(Debug, Clone, PartialEq)]
pub struct TsModule {
  /// Classic script or ES module.
  kind: crate::domain::artifact::script_kind::ScriptKind,
  /// The house style the printer formats with.
  style: crate::domain::ts_module::print_style::PrintStyle,
  /// The statements, in order.
  body: std::vec::Vec<crate::domain::ts_module::stmt::Stmt>,
}

impl TsModule {
  /// A program of `body`, loaded as `kind`, printed in `style` inside the house IIFE.
  ///
  /// ```
  /// let module = typewright::domain::ts_module::module::TsModule::iife(
  ///   typewright::domain::artifact::script_kind::ScriptKind::Classic,
  ///   typewright::domain::ts_module::print_style::PrintStyle::HouseClassic,
  ///   std::vec![],
  /// );
  /// let artifact = typewright::domain::compile_native::compile_native(&module);
  /// std::assert_eq!(artifact.js(), "(function () {})();\n");
  /// ```
  pub fn iife(
    kind: crate::domain::artifact::script_kind::ScriptKind,
    style: crate::domain::ts_module::print_style::PrintStyle,
    body: std::vec::Vec<crate::domain::ts_module::stmt::Stmt>,
  ) -> TsModule {
    TsModule { kind, style, body }
  }

  /// Classic script or ES module.
  pub fn kind(&self) -> crate::domain::artifact::script_kind::ScriptKind {
    self.kind
  }

  /// The house style the printer formats with.
  pub fn style(&self) -> crate::domain::ts_module::print_style::PrintStyle {
    self.style
  }

  /// The statements, in order.
  pub fn body(&self) -> &[crate::domain::ts_module::stmt::Stmt] {
    &self.body
  }
}
