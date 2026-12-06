//! `TsModule`: the typed program a seam builds and `compile_native` projects to a `ScriptArtifact`.
//!
//! The program IS this value (plan D4; the owner's R-Q). It carries how the script is loaded
//! (`ScriptKind`), the print style, and its body in order. A module has two forms. The house
//! IIFE, built by `TsModule::iife`, is printed `(function () {` … `})();` in both projections and
//! for both kinds: a `return` in the body is valid (it is a SyntaxError at the top level of a
//! classic script and of an ES module alike), every `const` and `let` stays out of the page's shared
//! global lexical scope (a classic script's top-level declarations collide across the scripts of one
//! page), and an IIFE is an expression statement in a module as much as in a classic script, so the
//! kind never changes the bytes. The ES module form, built by `TsModule::module`, is a list of
//! `ModuleItem`s (imports, exports and IIFEs) printed one per line with no wrapper, and its kind is
//! always `Module`. M1B's other forms (`Module::Script`, a bare unwrapped top level) arrive with
//! their own constructors, so `iife` and `module` keep their meaning.
//!
//! Revision History
//! - 2026-10-15T02:40:00Z @AI(typewright-v1 W0-A): NEW placeholder, no items. Owner: M1B.
//! - 2026-10-15T19:50:00Z @AI(typewright-v1 M1A + M1B partial, the subset the first generated seam needs):
//!   FILLED. `TsModule { kind, style, body }` with `iife` and accessors.
//! - 2026-10-23T13:35:21Z @AI(typewright-v1 TW-1): the package and every path in this file renamed the predecessor generator -> typewright (name only; no behaviour change).
//! - 2026-10-23T18:41:00Z @AI(typewright-v1 P1): the ES module form: `TsModule::module` and `items`
//!   (a LAST-POSITION field; `iife` leaves it `None`, so no existing program changes).
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `TsModule` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): the accessors are at every vocabulary, for the generic printer; `house_iife` (crate-private) builds the IIFE form at any vocabulary, and `iife`, its Page door, calls it.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-28T21:05:19Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Support consumer-declared globals and constant script URLs.
//! - 2026-11-30T18:29:45Z @AI(typewright-v1 the typed-layer provenance flag, on the owner's ruling "Provenance flag (Recommended)"): `from_typed_layer`, a crate-private field appended LAST that only `Script` sets, and its read-only accessor, appended LAST.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A typed program: its kind, its print style and its statements.
#[derive(Debug, Clone, PartialEq)]
pub struct TsModule<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// Classic script or ES module.
  kind: crate::domain::artifact::script_kind::ScriptKind,
  /// The print style the printer formats with.
  style: crate::domain::ts_module::print_style::PrintStyle,
  /// The statements of the house IIFE form, in order (empty for the ES module form).
  body: std::vec::Vec<crate::domain::ts_module::stmt::Stmt<V>>,
  /// The items of the ES module form, in order; `None` for the house IIFE form.
  items: std::option::Option<std::vec::Vec<crate::domain::ts_module::module_item::ModuleItem<V>>>,
  pub(crate) foreign: std::vec::Vec<crate::domain::ts_module::decl::ForeignDecl>,
  /// Whether the typed layer built this module: `rust::script::Script` sets it, and nothing else does.
  pub(crate) from_typed_layer: bool,
}

impl TsModule {
  /// A program of `body`, loaded as `kind`, printed in `style` inside the house IIFE.
  ///
  /// ```
  /// let module = typewright::domain::ts_module::module::TsModule::iife(
  ///   typewright::domain::artifact::script_kind::ScriptKind::Classic,
  ///   typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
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
    TsModule::house_iife(kind, style, body)
  }

  /// An ES module of `items`, printed in `style` with no wrapper (an empty module prints
  /// `export {};`). Its kind is always `Module`.
  ///
  /// ```
  /// let module = typewright::domain::ts_module::module::TsModule::module(
  ///   typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
  ///   std::vec![],
  /// );
  /// let artifact = typewright::domain::compile_native::compile_native(&module);
  /// std::assert_eq!(artifact.js(), "export {};\n");
  /// std::assert_eq!(
  ///   artifact.kind(),
  ///   typewright::domain::artifact::script_kind::ScriptKind::Module
  /// );
  /// ```
  pub fn module(
    style: crate::domain::ts_module::print_style::PrintStyle,
    items: std::vec::Vec<crate::domain::ts_module::module_item::ModuleItem>,
  ) -> TsModule {
    TsModule {
      kind: crate::domain::artifact::script_kind::ScriptKind::Module,
      style,
      body: std::vec::Vec::new(),
      items: std::option::Option::Some(items),
      foreign: std::vec::Vec::new(),
      from_typed_layer: false,
    }
  }

  /// Declares the host value for this module. Conflicting contracts for one name are refused.
  pub fn declare_foreign(
    &mut self,
    declaration: &crate::domain::ts_module::decl::ForeignDecl,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    declaration.register(&mut self.foreign)
  }
}

impl<V: crate::domain::ts_module::vocabulary::Vocabulary> TsModule<V> {
  /// A program of `body`, loaded as `kind`, printed in `style` inside the house IIFE, in any vocabulary. `iife`
  /// is its public door, which keeps a caller's program in `Page`.
  pub(crate) fn house_iife(
    kind: crate::domain::artifact::script_kind::ScriptKind,
    style: crate::domain::ts_module::print_style::PrintStyle,
    body: std::vec::Vec<crate::domain::ts_module::stmt::Stmt<V>>,
  ) -> TsModule<V> {
    TsModule {
      kind,
      style,
      body,
      items: std::option::Option::None,
      foreign: std::vec::Vec::new(),
      from_typed_layer: false,
    }
  }

  /// The items of the ES module form; `None` for the house IIFE form.
  pub fn items(
    &self,
  ) -> std::option::Option<&[crate::domain::ts_module::module_item::ModuleItem<V>]> {
    self.items.as_deref()
  }

  /// Classic script or ES module.
  pub fn kind(&self) -> crate::domain::artifact::script_kind::ScriptKind {
    self.kind
  }

  /// The print style the printer formats with.
  pub fn style(&self) -> crate::domain::ts_module::print_style::PrintStyle {
    self.style
  }

  /// The statements of the house IIFE form, in order (empty for the ES module form, see `items`).
  pub fn body(&self) -> &[crate::domain::ts_module::stmt::Stmt<V>] {
    &self.body
  }

  /// The ambient declarations in their registration order.
  pub fn foreign_globals(&self) -> &[crate::domain::ts_module::decl::ForeignDecl] {
    &self.foreign
  }

  /// Whether the typed layer built this module (`rust::script::Script`). A module made with `iife` or `module` is
  /// not, even when its statements were copied from one that is; a writer that labels a program by its layer reads
  /// this, not the statements.
  pub fn from_typed_layer(&self) -> bool {
    self.from_typed_layer
  }
}
