//! `write_children`: replace a node's child list with `children`, in that order.
//!
//! The list is the hidden `__children` array (elements AND text nodes). This writes only that array; it does
//! not touch any child's `__parent` (that is `link_node` / `unlink_node`, which call this).
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(PRD-875-EXT P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(PRD-875-EXT TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.

/// Makes `children` the child list of `parent`.
pub fn write_children(
  parent: &boa_engine::JsObject,
  children: &[boa_engine::JsObject],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  let rebuilt = boa_engine::object::builtins::JsArray::from_iter(
    children.iter().cloned().map(boa_engine::JsValue::from),
    context,
  );
  crate::bind::hidden::set(
    parent,
    "__children",
    boa_engine::JsValue::from(rebuilt),
    context,
  )
}
