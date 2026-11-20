//! `IfBranch`: one condition of an `{#if}` block and the markup shown when it is the first that holds.
//!
//! Revision History
//! - 2026-11-19T23:40:58Z @AI(PRD-875-EXT, Svelte blocks for Nimble's Layout-by-route): NEW.

/// `{#if condition}nodes` or `{:else if condition}nodes`.
#[derive(Debug, Clone, PartialEq)]
pub struct IfBranch {
  /// The condition: a model expression, printed by the one expression printer in the JavaScript projection.
  pub condition: crate::domain::ts_module::expr::Expr,
  /// The markup shown when the condition is the first of its block that holds, in order.
  pub nodes: std::vec::Vec<crate::domain::svelte::node::Node>,
}
