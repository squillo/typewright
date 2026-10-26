//! `link_node`: put the (parentless) `node` into `parent`'s child list at `index`.
//!
//! `index` past the end appends. The node's `__parent` becomes `parent`. The caller has already unlinked the
//! node and validated the move (`insert_node`); this only does the two writes, so it can never be reached with
//! a half-checked tree.
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(PRD-875-EXT P1): NEW.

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
  crate::dom::hidden::set(
    node,
    "__parent",
    boa_engine::JsValue::from(parent.clone()),
    context,
  )
}
