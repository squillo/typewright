//! `node.appendChild(child)`: moves `child` to the end of this node's children, and returns it.
//!
//! `child` may be an element, a text node or a document fragment (whose children move, in order, leaving it
//! empty); a node already in a tree is first removed from its old parent. The checks and their error names are
//! `insert_node`'s: appending a node into itself or into its own descendant is refused ("a node cannot contain
//! itself"), as is a receiver that cannot hold children and an argument that is not a node.
//!
//! Revision History
//! - 2026-10-23T15:37:04Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): the body is `insert_node` (one validated insert for
//!   `appendChild` and `insertBefore`), so a text node or a fragment can be appended. `parentNode` is no longer a
//!   data property written here: it is an accessor on `Node.prototype` that reads the hidden parent.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `appendChild`.
pub fn append_child(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let parent = crate::bind::this_object::this_object(this, "appendChild")?;
  let child = crate::dom::node_argument::node_argument(arguments, 0, "appendChild", context)?;
  crate::dom::insert_node::insert_node(
    &parent,
    &child,
    std::option::Option::None,
    "appendChild",
    context,
  )?;
  std::result::Result::Ok(boa_engine::JsValue::from(child))
}
