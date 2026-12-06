//! `range.insertNode(node)`: `node` goes in at the range's start, before the child at offset 0 of the node the range
//! starts in.
//!
//! The DOM standard's steps, as far as the host's ranges reach (each starts at offset 0 of its node, `make_range`):
//! the argument must be a node of this host; the reference is the start node's first child (none when it has no
//! children); and `node` is pre-inserted into the start node before it, through `insert_node`, so every check of
//! `appendChild` and `insertBefore` holds here too (a node cannot go into itself, the document takes no text, a
//! fragment is replaced by its children).
//!
//! NOT DONE (said here so it is not mistaken for done): a range that starts in a text node. The standard splits the
//! text node at the offset and inserts between the halves; the host refuses it with a `TypeError` naming the limit,
//! so a vector that needs it fails rather than passing on behaviour the host does not have. The range's end, which
//! the standard moves when the range was collapsed, is not kept.
//!
//! Revision History
//! - 2026-12-01T20:39:22Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Type Range now"): NEW.
//! - 2026-12-03T23:23:59Z @AI(typewright-v1 02, on the owner's ruling "Check before insert (Recommended)"): Refuse raw insertion at an unmodelled removal offset.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `insertNode`.
pub fn range_insert_node(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let (state, start) = crate::dom::range_receiver::range_receiver(this, context)?;
  if crate::bind::hidden::get(&state, "__retargeted", context)?.to_boolean() {
    return Err(crate::host::type_error::type_error(
      "insertNode: the host does not model the offset after removal",
    ));
  }
  let node = crate::dom::node_argument::node_argument(arguments, 0, "insertNode", context)?;
  if crate::dom::node_kind::node_kind(&start, context)
    == std::option::Option::Some(crate::dom::node_kind::NodeKind::Text)
  {
    return std::result::Result::Err(crate::host::type_error::type_error(
      "insertNode: a range that starts in a text node is not supported by this host",
    ));
  }
  let reference = crate::dom::children_of::children_of(&start, context)?
    .into_iter()
    .next();
  crate::dom::insert_node::insert_node(&start, &node, reference.as_ref(), "insertNode", context)?;
  std::result::Result::Ok(boa_engine::JsValue::undefined())
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_node_goes_in_before_the_first_child_and_the_limits_are_refused() {
    // Test: a range over the contents of the world's `div`, which holds a text node `tail`, inserts a new text node
    // `head` before `tail`; a range over the contents of a text node refuses an insertion, naming the host's limit; a
    // plain object is refused as a node; and a plain object as the receiver is an illegal invocation.
    // Justification: the start is offset 0, so the node must go before the existing children, not after them; the
    // host must refuse what it does not do rather than do something else; and a receiver or argument of the wrong
    // sort must not reach the tree.
    let mut world = crate::test_world::world();
    let element = world.element.clone();
    let context = &mut world.context;
    let made =
      |data: &str, context: &mut boa_engine::Context| match crate::dom::make_text::make_text(
        data, context,
      ) {
        std::result::Result::Ok(text) => text,
        std::result::Result::Err(error) => std::panic!("text: {error:?}"),
      };
    let tail = made("tail", context);
    let head = made("head", context);
    if let std::result::Result::Err(error) = crate::dom::insert_node::insert_node(
      &element,
      &tail,
      std::option::Option::None,
      "appendChild",
      context,
    ) {
      std::panic!("append: {error:?}");
    }
    let range = match crate::dom::make_range::make_range(&element, context) {
      std::result::Result::Ok(range) => boa_engine::JsValue::from(range),
      std::result::Result::Err(error) => std::panic!("range: {error:?}"),
    };
    if let std::result::Result::Err(error) =
      super::range_insert_node(&range, &[boa_engine::JsValue::from(head.clone())], context)
    {
      std::panic!("insertNode: {error:?}");
    }
    std::assert!(matches!(
      crate::dom::children_of::children_of(&element, context),
      std::result::Result::Ok(children) if children == std::vec![head.clone(), tail.clone()]
    ));
    let in_text = match crate::dom::make_range::make_range(&tail, context) {
      std::result::Result::Ok(range) => boa_engine::JsValue::from(range),
      std::result::Result::Err(error) => std::panic!("range: {error:?}"),
    };
    let fresh = made("fresh", context);
    let (_, message) = crate::test_world::refusal(
      super::range_insert_node(&in_text, &[boa_engine::JsValue::from(fresh)], context),
      context,
    );
    std::assert!(message.contains("starts in a text node"), "{message}");
    let plain = boa_engine::JsValue::from(boa_engine::JsObject::with_null_proto());
    let (_, message) = crate::test_world::refusal(
      super::range_insert_node(&range, std::slice::from_ref(&plain), context),
      context,
    );
    std::assert!(message.contains("not of type 'Node'"), "{message}");
    let (_, message) = crate::test_world::refusal(
      super::range_insert_node(&plain, &[boa_engine::JsValue::from(head)], context),
      context,
    );
    std::assert!(message.contains("Illegal invocation"), "{message}");
  }
}
