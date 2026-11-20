//! `IfBranch`: one condition of an `{#if}` block and the markup shown when it is the first that holds.
//!
//! Revision History
//! - 2026-11-19T23:40:58Z @AI(PRD-875-EXT, Svelte blocks for Nimble's Layout-by-route): NEW.
//! - 2026-11-20T03:37:20Z @AI(PRD-875-EXT TW-10 E8, the vocabulary parameter, on Scott's ruling "Generic now, Page in core"): `IfBranch` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.

/// `{#if condition}nodes` or `{:else if condition}nodes`.
#[derive(Debug, Clone, PartialEq)]
pub struct IfBranch<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// The condition: a model expression, printed by the one expression printer in the JavaScript projection.
  pub condition: crate::domain::ts_module::expr::Expr<V>,
  /// The markup shown when the condition is the first of its block that holds, in order.
  pub nodes: std::vec::Vec<crate::domain::svelte::node::Node<V>>,
}
