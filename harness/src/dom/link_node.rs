//! `link_node`: put the (parentless) `node` into `parent`'s child list at `index`.
//!
//! `index` past the end appends. The node's `__parent` becomes `parent`. The caller has already unlinked the
//! node and validated the move (`insert_node`); this only does the two writes, so it can never be reached with
//! a half-checked tree.
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Inserts `node` at `index` among `parent`'s children.
pub fn link_node(
  parent: &boa_engine::JsObject,
  node: &boa_engine::JsObject,
  index: usize,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  let mut children = crate::dom::children_of::children_of(parent, context)?;
  children.insert(index.min(children.len()), node.clone());
  crate::dom::write_children::write_children(parent, &children, context)?;
  crate::bind::hidden::set(
    node,
    "__parent",
    boa_engine::JsValue::from(parent.clone()),
    context,
  )
}
