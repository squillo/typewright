//! `descendants`: every element below a node, in document order (pre-order, depth first).
//!
//! Iterative, with an explicit stack: the tree is host-built and acyclic (`appendChild` refuses a cycle),
//! but a deep chain must not overflow the Rust stack.
//!
//! Revision History
//! - 2026-10-23T15:37:04Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): children can be text now, so only ELEMENTS are returned.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The elements below `root` (not `root` itself), in document order.
pub fn descendants(
  root: &boa_engine::JsObject,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<std::vec::Vec<boa_engine::JsObject>> {
  let mut ordered = std::vec::Vec::new();
  let mut stack: std::vec::Vec<boa_engine::JsObject> =
    crate::dom::children_of::children_of(root, context)?
      .into_iter()
      .rev()
      .collect();
  while let std::option::Option::Some(node) = stack.pop() {
    for child in crate::dom::children_of::children_of(&node, context)?
      .into_iter()
      .rev()
    {
      stack.push(child);
    }
    // Text nodes are walked (they have no children) but never returned: a selector matches ELEMENTS.
    if crate::dom::node_kind::node_kind(&node, context)
      == std::option::Option::Some(crate::dom::node_kind::NodeKind::Element)
    {
      ordered.push(node);
    }
  }
  std::result::Result::Ok(ordered)
}
