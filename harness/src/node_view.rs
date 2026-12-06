//! `NodeView`: what the selector matcher needs to know about a node, and nothing else.
//!
//! The matcher is pure over this trait, so it is tested against a plain Rust tree (`Cx = ()`); the DOM
//! host implements it over Boa objects (`Cx = boa_engine::Context`, needed to read a property). One
//! matcher, two implementations, no twin.
//!
//! Revision History
//! - 2026-10-23T15:36:12Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-23T15:36:12Z @AI(typewright-v1 P1): an associated `Cx` the reads take, so the Boa-backed view can read
//!   properties without the matcher knowing the engine.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A read-only view of one element in a tree.
pub trait NodeView: Sized {
  /// What a read needs (nothing for a plain tree; the engine context for the DOM host).
  type Cx;
  /// The element's tag name, lowercased.
  fn tag(&self, cx: &mut Self::Cx) -> std::string::String;
  /// The attribute's value, or `None` when the element has no such attribute. `name` is lowercased.
  fn attribute(&self, name: &str, cx: &mut Self::Cx) -> std::option::Option<std::string::String>;
  /// The parent ELEMENT, or `None` at the top of the tree or when the parent is not an element.
  fn parent(&self, cx: &mut Self::Cx) -> std::option::Option<Self>;
}
