//! `node.insertBefore(node, child)`: inserts `node` before the child `child` (at the end when `child` is
//! `null`), and returns `node`.
//!
//! Both arguments are required (a missing second one is a `TypeError`, as WebIDL has it), and the second is a
//! nullable node: `null` and `undefined` both mean "append". The shipped seams pass `btn.nextSibling` here,
//! which is `null` for the last child. A `child` that is not a child of this node is a `NotFoundError`. The
//! rest is `insert_node`'s.
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `insertBefore`.
pub fn insert_before(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let parent = crate::bind::this_object::this_object(this, "insertBefore")?;
  if arguments.len() < 2 {
    return std::result::Result::Err(crate::host::type_error::type_error(&std::format!(
      "Failed to execute 'insertBefore' on 'Node': 2 arguments required, but only {} present.",
      arguments.len()
    )));
  }
  let node = crate::dom::node_argument::node_argument(arguments, 0, "insertBefore", context)?;
  let reference = if arguments[1].is_null() || arguments[1].is_undefined() {
    std::option::Option::None
  } else {
    std::option::Option::Some(crate::dom::node_argument::node_argument(
      arguments,
      1,
      "insertBefore",
      context,
    )?)
  };
  crate::dom::insert_node::insert_node(
    &parent,
    &node,
    reference.as_ref(),
    "insertBefore",
    context,
  )?;
  std::result::Result::Ok(boa_engine::JsValue::from(node))
}
