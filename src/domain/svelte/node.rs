//! `Node`: one node of a component's markup. There is NO raw-HTML variant: `{@html ...}` cannot be built.
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(typewright-v1 TW-11 L12): NEW.
//! - 2026-11-19T23:40:58Z @AI(typewright-v1, Svelte blocks for a consumer's Layout-by-route): `If`, appended last.
//! - 2026-11-20T02:45:46Z @AI(typewright-v1, Svelte component and render tags for a consumer's Layout-by-route): `Component` and `Render`, appended last.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `Node` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A markup node.
#[derive(Debug, Clone, PartialEq)]
pub enum Node<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// An element with its attributes and children.
  Element(crate::domain::svelte::element::Element<V>),
  /// Caller text, printed through the markup encoder.
  Text(std::string::String),
  /// `{expr}`: a model expression, printed by the one expression printer. Svelte inserts its value as
  /// TEXT, never as markup.
  Expression(crate::domain::ts_module::expr::Expr<V>),
  /// `{#if}…{/if}`: a block of branches. Appended last.
  If(crate::domain::svelte::if_block::IfBlock<V>),
  /// `<Name />`: a child component. Appended last.
  Component(crate::domain::svelte::component_tag::ComponentTag),
  /// `{@render call}`: a snippet rendered in place. Appended last.
  Render(crate::domain::svelte::render_tag::RenderTag<V>),
}
