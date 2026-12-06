//! `ChildReference`: what `Block::insert_node_before` takes as the node to insert before: a child node of any kind, or
//! a nullable one, where `null` appends.
//!
//! The reference's type cannot say whose child it is, so the door checks `reference.parentNode === parent` when it
//! runs; a nullable reference passes that check when it is `null`. Sealed through `Ty`.
//!
//! Revision History
//! - 2026-12-05T04:10:10Z @AI(typewright-v1 15-r3-elements, on the owner's ruling "Typed content model (Recommended)" and the consumer's request for element insertion): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A node to insert before, or a nullable one.
pub trait ChildReference: crate::rust::ty::Ty {
  /// Whether a value may be `null`, which appends.
  const NULLABLE: bool;
}

impl ChildReference for crate::rust::dom::core::node::Node {
  const NULLABLE: bool = false;
}

impl ChildReference for crate::rust::dom::core::child_node::ChildNode {
  const NULLABLE: bool = false;
}

impl ChildReference for crate::rust::dom::core::text::Text {
  const NULLABLE: bool = false;
}

impl<E: crate::rust::ty::Ty> ChildReference for crate::rust::made::Made<E> {
  const NULLABLE: bool = false;
}

impl ChildReference for crate::rust::nullable::Nullable<crate::rust::dom::core::node::Node> {
  const NULLABLE: bool = true;
}

impl ChildReference
  for crate::rust::nullable::Nullable<crate::rust::dom::core::child_node::ChildNode>
{
  const NULLABLE: bool = true;
}

impl ChildReference for crate::rust::nullable::Nullable<crate::rust::dom::core::text::Text> {
  const NULLABLE: bool = true;
}
