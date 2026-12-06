//! `Admits<N>`: a content model that admits a node of type `N` among its children, the bound of
//! the typed `Range::insert_node` (the owner's ruling "Type Range now").
//!
//! One impl today: `TextContent` admits a `Text` node, the node `createTextNode` makes. A text node has no
//! children, and its data is shown as text, never parsed, wherever a `TextContent` element is.
//!
//! No model admits an element yet. An element's subtree is not in its type: a `HTMLSpanElement` may hold a script
//! (a clone of a template's content holds scripts that have not run), and that script runs once the element is
//! connected. So inserting an element is a script sink until subtrees are typed. `NoContent`, `ChildrenOnly`,
//! `RawText` and `Transparent` admit nothing.
//!
//! Sealed: its supertrait `ModelKind` is sealed, so a downstream crate cannot make a model, and the orphan rule keeps
//! it from implementing this trait for a model of this crate. Compiled with `dom-core`, where `Text` is.
//!
//! Revision History
//! - 2026-12-01T19:47:53Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Type Range now"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A content model whose element may hold an `N` as a child.
pub trait Admits<N: crate::rust::ty::Ty>: crate::rust::model_kind::ModelKind {}

impl Admits<crate::rust::dom::core::text::Text> for crate::rust::text_content::TextContent {}
