//! `SvelteComponent`: an instance script and markup.
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(typewright-v1 TW-11 L12): NEW.
//! - 2026-11-19T23:16:55Z @AI(typewright-v1, Svelte imports for a consumer's Layout-by-route, on the owner's ruling "Typed imports field"): `imports`, appended last.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `SvelteComponent` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One component. Every part is a model value: the script is its imports and the statements the TypeScript printer
/// prints, and the markup is typed nodes.
#[derive(Debug, Clone, PartialEq)]
pub struct SvelteComponent<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// The instance script's statements, in order. With no import, no statement and no sink write, the component
  /// prints no `<script>` element.
  pub script: std::vec::Vec<crate::domain::ts_module::stmt::Stmt<V>>,
  /// The markup's top-level nodes, in order.
  pub markup: std::vec::Vec<crate::domain::svelte::node::Node<V>>,
  /// The instance script's imports, in order, printed before its statements. Appended last.
  pub imports: std::vec::Vec<crate::domain::svelte::script_import::ScriptImport>,
}
