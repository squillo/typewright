//! `IfBranch`: one condition of an `{#if}` block and the markup shown when it is the first that holds.
//!
//! Revision History
//! - 2026-11-19T23:40:58Z @AI(typewright-v1, Svelte blocks for a consumer's Layout-by-route): NEW.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `IfBranch` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
