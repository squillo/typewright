//! `node.removeChild(child)`: removes the child `child` from this node, and returns it.
//!
//! A `child` that is not a child of this node (including one with no parent at all) is a `NotFoundError`, as
//! in a browser: `parent.removeChild(x)` for a stale `x` throws rather than quietly doing nothing, which is
//! why the shipped seams guard it with `if (x && x.parentNode)`. The removed node keeps its own children and is
//! detached (its `parentNode` is `null`); it can be appended again.
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind`, and the test world at `crate::test_world` (both were in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `removeChild`.
pub fn remove_child(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let parent = crate::bind::this_object::this_object(this, "removeChild")?;
  if crate::dom::node_kind::node_kind(&parent, context).is_none() {
    return std::result::Result::Err(crate::host::type_error::type_error("Illegal invocation"));
  }
  let child = crate::dom::node_argument::node_argument(arguments, 0, "removeChild", context)?;
  if crate::bind::hidden::get_object(&child, "__parent", context).as_ref()
    != std::option::Option::Some(&parent)
  {
    return std::result::Result::Err(crate::host::type_error::type_error(
      "NotFoundError: removeChild: the node to be removed is not a child of this node",
    ));
  }
  crate::dom::unlink_node::unlink_node(&child, context)?;
  std::result::Result::Ok(boa_engine::JsValue::from(child))
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_receiver_that_is_not_a_node_is_an_illegal_invocation_not_a_not_found_error() {
    // Test: `removeChild` called on a plain object throws "Illegal invocation", and the message does NOT say
    // `NotFoundError`.
    // Justification: the method lives on the shared prototype, so a borrowed call must be refused for what it
    // is; without the brand check the same call would fail later as "the node is not a child", which names
    // the wrong problem.
    let mut world = crate::test_world::world();
    let plain = boa_engine::JsValue::from(boa_engine::JsObject::with_null_proto());
    let element = [boa_engine::JsValue::from(world.element.clone())];
    let (name, message) = crate::test_world::refusal(
      super::remove_child(&plain, &element, &mut world.context),
      &mut world.context,
    );
    std::assert_eq!(name, "TypeError");
    std::assert!(message.contains("Illegal invocation"), "{message}");
    std::assert!(!message.contains("NotFoundError"), "{message}");
  }
}
