//! `Node`: one node of a component's markup. There is NO raw-HTML variant: `{@html ...}` cannot be built.
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(PRD-875-EXT TW-11 L12): NEW.
//! - 2026-11-19T23:40:58Z @AI(PRD-875-EXT, Svelte blocks for Nimble's Layout-by-route): `If`, appended last.

/// A markup node.
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
  /// An element with its attributes and children.
  Element(crate::domain::svelte::element::Element),
  /// Caller text, printed through the markup encoder.
  Text(std::string::String),
  /// `{expr}`: a model expression, printed by the one expression printer. Svelte inserts its value as
  /// TEXT, never as markup.
  Expression(crate::domain::ts_module::expr::Expr),
  /// `{#if}…{/if}`: a block of branches. Appended last.
  If(crate::domain::svelte::if_block::IfBlock),
}
