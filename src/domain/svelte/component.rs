//! `SvelteComponent`: an instance script and markup.
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(PRD-875-EXT TW-11 L12): NEW.

/// One component. Both parts are model values: the script is the statements the TypeScript printer
/// prints, and the markup is typed nodes.
#[derive(Debug, Clone, PartialEq)]
pub struct SvelteComponent {
  /// The instance script's statements, in order; empty prints no `<script>` element.
  pub script: std::vec::Vec<crate::domain::ts_module::stmt::Stmt>,
  /// The markup's top-level nodes, in order.
  pub markup: std::vec::Vec<crate::domain::svelte::node::Node>,
}
