//! `SvelteComponent`: an instance script and markup.
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(PRD-875-EXT TW-11 L12): NEW.
//! - 2026-11-19T23:16:55Z @AI(PRD-875-EXT, Svelte imports for Nimble's Layout-by-route, on Scott's ruling "Typed imports field"): `imports`, appended last.

/// One component. Every part is a model value: the script is its imports and the statements the TypeScript printer
/// prints, and the markup is typed nodes.
#[derive(Debug, Clone, PartialEq)]
pub struct SvelteComponent {
  /// The instance script's statements, in order. With no import, no statement and no sink write, the component
  /// prints no `<script>` element.
  pub script: std::vec::Vec<crate::domain::ts_module::stmt::Stmt>,
  /// The markup's top-level nodes, in order.
  pub markup: std::vec::Vec<crate::domain::svelte::node::Node>,
  /// The instance script's imports, in order, printed before its statements. Appended last.
  pub imports: std::vec::Vec<crate::domain::svelte::script_import::ScriptImport>,
}
