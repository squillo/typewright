//! `clone_tree`: a detached copy of `node`, and of everything below it when `deep`.
//!
//! An element is copied with its tag and its ATTRIBUTES (the values are strings, so they are copied by value);
//! its event listeners, its token list and the state a script keeps in the element's own properties are NOT
//! copied, as in a browser. A text node copies its data; a fragment is an empty fragment, refilled with copies
//! of its children when deep. The document is not cloned (it is refused by `clone_node`, the caller).
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind`, and the test world at `crate::test_world` (both were in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A detached copy of `node`.
pub fn clone_tree(
  node: &boa_engine::JsObject,
  deep: bool,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsObject> {
  let copy = match crate::dom::node_kind::node_kind(node, context) {
    std::option::Option::Some(crate::dom::node_kind::NodeKind::Element) => {
      let tag = crate::bind::hidden::get_string(node, "__tag", context).unwrap_or_default();
      let copy = crate::dom::make_element::make_element(&tag, context)?;
      let from = crate::dom::attributes_of::attributes_of(node, "cloneNode", context)?;
      for key in from.own_property_keys(context)? {
        let value = from.get(key.clone(), context)?;
        crate::dom::write_attribute::write_attribute(
          &copy,
          &key.to_string(),
          &value.to_string(context)?.to_std_string_escaped(),
          "cloneNode",
          context,
        )?;
      }
      copy
    }
    std::option::Option::Some(crate::dom::node_kind::NodeKind::Text) => {
      let data = crate::bind::hidden::get_string(node, "__text", context).unwrap_or_default();
      crate::dom::make_text::make_text(&data, context)?
    }
    std::option::Option::Some(crate::dom::node_kind::NodeKind::Fragment) => {
      crate::dom::make_fragment::make_fragment(context)?
    }
    _ => {
      return std::result::Result::Err(crate::host::type_error::type_error(
        "cloneNode: this kind of node cannot be cloned by this host",
      ));
    }
  };
  if deep {
    for child in crate::dom::children_of::children_of(node, context)? {
      let child_copy = crate::dom::clone_tree::clone_tree(&child, true, context)?;
      crate::dom::link_node::link_node(&copy, &child_copy, usize::MAX, context)?;
    }
  }
  std::result::Result::Ok(copy)
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_document_cannot_be_cloned() {
    // Test: cloning the document is refused with a message saying this kind of node cannot be cloned.
    // Justification: the document is the one object the host registers by name; a second copy would be a
    // document nothing refers to, and the registry would still answer for the first.
    let mut world = crate::test_world::world();
    let document = match crate::dom::protos::entry("document", &mut world.context) {
      std::result::Result::Ok(document) => document,
      std::result::Result::Err(error) => std::panic!("document: {error:?}"),
    };
    let result =
      super::clone_tree(&document, true, &mut world.context).map(boa_engine::JsValue::from);
    let (_, message) = crate::test_world::refusal(result, &mut world.context);
    std::assert!(message.contains("cannot be cloned"), "{message}");
  }
}
