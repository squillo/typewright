//! `NodeKind`: what sort of node an object is, read from its hidden state.
//!
//! An element has a `__tag`; a text node and a document fragment carry a `__kind` slot of `"text"` or
//! `"fragment"`; the document is the one object the registry holds under `document`. Anything else (a plain
//! object, the window, a token list) is not a node. Every tree operation asks this first, so "is this a
//! node" has one answer in one place.
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind`, and the test world at `crate::test_world` (both were in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The kinds of node the host has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
  /// An element (`__tag`).
  Element,
  /// A text node.
  Text,
  /// A document fragment.
  Fragment,
  /// The document.
  Document,
}

/// The kind of `node`, or `None` when it is not a node of this host.
pub fn node_kind(
  node: &boa_engine::JsObject,
  context: &mut boa_engine::Context,
) -> std::option::Option<NodeKind> {
  if crate::bind::hidden::get_string(node, "__tag", context).is_some() {
    return std::option::Option::Some(NodeKind::Element);
  }
  match crate::bind::hidden::get_string(node, "__kind", context).as_deref() {
    std::option::Option::Some("text") => return std::option::Option::Some(NodeKind::Text),
    std::option::Option::Some("fragment") => return std::option::Option::Some(NodeKind::Fragment),
    _ => {}
  }
  match crate::dom::protos::entry("document", context) {
    std::result::Result::Ok(document) if document == *node => {
      std::option::Option::Some(NodeKind::Document)
    }
    _ => std::option::Option::None,
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_kind_is_recognised_and_nothing_else_is_a_node() {
    // Test: an element, a text node, a fragment and the document are each their kind; a plain object, a token
    // list, the prototype and the global object (the window) are not nodes.
    // Justification: every tree operation asks this first; a wrong answer would let a window, a NodeList or a
    // plain object be inserted into the tree, or refuse a real node.
    let mut world = crate::test_world::world();
    let kind = |object: &boa_engine::JsObject, world: &mut crate::test_world::World| {
      super::node_kind(object, &mut world.context)
    };
    let element = world.element.clone();
    std::assert_eq!(
      kind(&element, &mut world),
      std::option::Option::Some(super::NodeKind::Element)
    );
    let text = match crate::dom::make_text::make_text("x", &mut world.context) {
      std::result::Result::Ok(text) => text,
      std::result::Result::Err(error) => std::panic!("text: {error:?}"),
    };
    std::assert_eq!(
      kind(&text, &mut world),
      std::option::Option::Some(super::NodeKind::Text)
    );
    let fragment = match crate::dom::make_fragment::make_fragment(&mut world.context) {
      std::result::Result::Ok(fragment) => fragment,
      std::result::Result::Err(error) => std::panic!("fragment: {error:?}"),
    };
    std::assert_eq!(
      kind(&fragment, &mut world),
      std::option::Option::Some(super::NodeKind::Fragment)
    );
    let document = match crate::dom::protos::entry("document", &mut world.context) {
      std::result::Result::Ok(document) => document,
      std::result::Result::Err(error) => std::panic!("document: {error:?}"),
    };
    std::assert_eq!(
      kind(&document, &mut world),
      std::option::Option::Some(super::NodeKind::Document)
    );
    let plain = boa_engine::JsObject::with_null_proto();
    std::assert_eq!(kind(&plain, &mut world), std::option::Option::None);
    let global = world.context.global_object();
    std::assert_eq!(kind(&global, &mut world), std::option::Option::None);
    let node_prototype = match crate::dom::protos::entry("Node", &mut world.context) {
      std::result::Result::Ok(prototype) => prototype,
      std::result::Result::Err(error) => std::panic!("Node.prototype: {error:?}"),
    };
    std::assert_eq!(kind(&node_prototype, &mut world), std::option::Option::None);
  }
}
