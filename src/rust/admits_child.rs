//! `AdmitsChild<N>`: a content model that admits a node of type `N` among its children through the node doors
//! `Block::insert_node_before` and `Block::insert_node_at_end` (the owner's ruling "Typed content model (Recommended)").
//!
//! `TextContent` admits a `Text` node, as `Admits` does, and a `Made<E>` of an `Insertable` marker: an element the
//! script made with `createElement`, so empty, from a closed list of elements that run no code and load nothing by
//! being inserted. An element found in the page is not one: its subtree is not in its type, and a clone of a
//! template's content holds scripts that have not run. `NoContent`, `ChildrenOnly`, `RawText` and `Transparent`
//! admit nothing. `Admits`, the typed range's bound, is unchanged.
//!
//! Sealed: its supertrait `ModelKind` is sealed.
//!
//! Revision History
//! - 2026-12-05T04:10:10Z @AI(typewright-v1 15-r3-elements, on the owner's ruling "Typed content model (Recommended)" and the consumer's request for element insertion): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A content model whose element may hold an `N` as a child through the node doors.
pub trait AdmitsChild<N: crate::rust::ty::Ty>: crate::rust::model_kind::ModelKind {}

impl AdmitsChild<crate::rust::dom::core::text::Text> for crate::rust::text_content::TextContent {}

impl<E: crate::rust::insertable::Insertable> AdmitsChild<crate::rust::made::Made<E>>
  for crate::rust::text_content::TextContent
{
}
