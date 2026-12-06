//! `unlink_node`: take `node` out of its parent, if it has one.
//!
//! The node is removed from the parent's child list and its `__parent` becomes `null`. A node with no parent
//! is left as it is. Returns the parent it had, so a caller can tell whether anything moved.
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-03T23:20:03Z @AI(typewright-v1 02, on the owner's ruling "Check before insert (Recommended)"): Move live range starts before unlinking the subtree.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Detaches `node`; returns its former parent.
pub fn unlink_node(
  node: &boa_engine::JsObject,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<std::option::Option<boa_engine::JsObject>> {
  let parent = match crate::bind::hidden::get_object(node, "__parent", context) {
    std::option::Option::Some(parent) => parent,
    std::option::Option::None => return std::result::Result::Ok(std::option::Option::None),
  };
  let kept: std::vec::Vec<boa_engine::JsObject> =
    crate::dom::children_of::children_of(&parent, context)?
      .into_iter()
      .filter(|sibling| sibling != node)
      .collect();
  crate::dom::retarget_ranges::retarget_ranges(node, &parent, context)?;
  crate::dom::write_children::write_children(&parent, &kept, context)?;
  crate::bind::hidden::set(node, "__parent", boa_engine::JsValue::null(), context)?;
  std::result::Result::Ok(std::option::Option::Some(parent))
}
