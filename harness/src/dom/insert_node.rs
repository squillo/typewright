//! `insert_node`: the DOM's "pre-insert" for `appendChild` and `insertBefore`, in one place.
//!
//! `node` goes into `parent` before `reference` (at the end when there is none). The checks, in order, each with
//! the browser's error NAME in the message (Boa has no `DOMException`, so it is a `TypeError` carrying the name):
//!
//! 1. the receiver must be able to hold children: an element, a document fragment or the document
//!    (`HierarchyRequestError`);
//! 2. `node` must be a node of this host, and not a document (`TypeError`, `HierarchyRequestError`);
//! 3. a text node cannot be a child of the document (`HierarchyRequestError`);
//! 4. a node cannot be put into itself or into its own descendant ("a node cannot contain itself");
//! 5. `reference`, when given, must be a child of `parent` (`NotFoundError`).
//!
//! A reference that is `node` itself means "before my own next sibling" (the standard's rule, so moving a node
//! before itself is a no-op). A node already in a tree is moved: it is unlinked first and the position is found
//! AFTER that, so moving a node within one parent lands where the caller meant. A document fragment is replaced
//! by its children, inserted in order, and left empty.
//!
//! NOT CHECKED (not needed by the shipped seams, and said here so it is not mistaken for done): a document with
//! two element children, and a doctype. The document keeps whatever elements it is given.
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind`, and the test world at `crate::test_world` (both were in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Inserts `node` into `parent` before `reference`; `method` names the caller in a message.
pub fn insert_node(
  parent: &boa_engine::JsObject,
  node: &boa_engine::JsObject,
  reference: std::option::Option<&boa_engine::JsObject>,
  method: &str,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  let refuse = |name: &str, what: &str| {
    crate::host::type_error::type_error(&std::format!("{name}: {method}: {what}"))
  };
  match crate::dom::node_kind::node_kind(parent, context) {
    std::option::Option::Some(
      crate::dom::node_kind::NodeKind::Element
      | crate::dom::node_kind::NodeKind::Fragment
      | crate::dom::node_kind::NodeKind::Document,
    ) => {}
    _ => {
      return std::result::Result::Err(refuse(
        "HierarchyRequestError",
        "the receiver cannot hold children",
      ));
    }
  }
  let kind = match crate::dom::node_kind::node_kind(node, context) {
    std::option::Option::Some(crate::dom::node_kind::NodeKind::Document) => {
      return std::result::Result::Err(refuse(
        "HierarchyRequestError",
        "a document cannot be inserted",
      ));
    }
    std::option::Option::Some(kind) => kind,
    std::option::Option::None => {
      return std::result::Result::Err(crate::host::type_error::type_error(&std::format!(
        "{method}: parameter 1 is not of type 'Node'"
      )));
    }
  };
  if kind == crate::dom::node_kind::NodeKind::Text
    && crate::dom::node_kind::node_kind(parent, context)
      == std::option::Option::Some(crate::dom::node_kind::NodeKind::Document)
  {
    return std::result::Result::Err(refuse(
      "HierarchyRequestError",
      "a text node cannot be a child of the document",
    ));
  }
  let mut cursor = std::option::Option::Some(parent.clone());
  while let std::option::Option::Some(ancestor) = cursor {
    if ancestor == *node {
      return std::result::Result::Err(refuse(
        "HierarchyRequestError",
        "a node cannot contain itself",
      ));
    }
    cursor = crate::bind::hidden::get_object(&ancestor, "__parent", context);
  }
  if let std::option::Option::Some(known) = reference
    && crate::bind::hidden::get_object(known, "__parent", context).as_ref()
      != std::option::Option::Some(parent)
  {
    return std::result::Result::Err(refuse(
      "NotFoundError",
      "the reference node is not a child of this node",
    ));
  }
  let moved: std::vec::Vec<boa_engine::JsObject> =
    if kind == crate::dom::node_kind::NodeKind::Fragment {
      crate::dom::children_of::children_of(node, context)?
    } else {
      std::vec![node.clone()]
    };
  let mut reference = reference.cloned();
  if reference.as_ref() == std::option::Option::Some(node) {
    reference = crate::dom::sibling_of::sibling_of(node, 1, context)?;
  }
  for item in &moved {
    crate::dom::unlink_node::unlink_node(item, context)?;
  }
  let mut index = match &reference {
    std::option::Option::Some(known) => crate::dom::children_of::children_of(parent, context)?
      .iter()
      .position(|child| child == known)
      .unwrap_or(usize::MAX),
    std::option::Option::None => usize::MAX,
  };
  for item in &moved {
    crate::dom::link_node::link_node(parent, item, index, context)?;
    if index != usize::MAX {
      index += 1;
    }
  }
  std::result::Result::Ok(())
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_document_cannot_be_inserted_and_a_plain_object_cannot_hold_children() {
    // Test: inserting the document into an element throws a `HierarchyRequestError`; inserting into a plain
    // object, and inserting a plain object into an element, are refused, and the element is left unchanged.
    // Justification: `node_argument` already filters non-nodes for the natives, so these two are reached only
    // through this function directly; it must hold the rules itself and not rely on its callers.
    let mut world = crate::test_world::world();
    let element = world.element.clone();
    let document = match crate::dom::protos::entry("document", &mut world.context) {
      std::result::Result::Ok(document) => document,
      std::result::Result::Err(error) => std::panic!("document: {error:?}"),
    };
    let plain = boa_engine::JsObject::with_null_proto();
    let refused =
      |result: boa_engine::JsResult<()>, world: &mut crate::test_world::World| match result {
        std::result::Result::Err(error) => {
          crate::test_world::refusal(std::result::Result::Err(error), &mut world.context)
        }
        std::result::Result::Ok(()) => std::panic!("expected a refusal"),
      };
    let (_, message) = refused(
      super::insert_node(
        &element,
        &document,
        std::option::Option::None,
        "appendChild",
        &mut world.context,
      ),
      &mut world,
    );
    std::assert!(
      message.contains("HierarchyRequestError") && message.contains("document"),
      "{message}"
    );
    let (_, message) = refused(
      super::insert_node(
        &plain,
        &element,
        std::option::Option::None,
        "appendChild",
        &mut world.context,
      ),
      &mut world,
    );
    std::assert!(message.contains("cannot hold children"), "{message}");
    let (_, message) = refused(
      super::insert_node(
        &element,
        &plain,
        std::option::Option::None,
        "appendChild",
        &mut world.context,
      ),
      &mut world,
    );
    std::assert!(message.contains("not of type 'Node'"), "{message}");
    std::assert!(matches!(
      crate::dom::children_of::children_of(&element, &mut world.context),
      std::result::Result::Ok(children) if children.is_empty()
    ));
  }
}
