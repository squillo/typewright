//! `node.nodeType`: 1 for an element, 3 for text, 9 for the document, 11 for a document fragment.
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(PRD-875-EXT P1): NEW.

/// The native getter of `Node.prototype.nodeType`.
pub fn get_node_type(
  this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let (_, kind) = crate::dom::node_receiver::node_receiver(this, context)?;
  std::result::Result::Ok(boa_engine::JsValue::from(match kind {
    crate::dom::node_kind::NodeKind::Element => 1,
    crate::dom::node_kind::NodeKind::Text => 3,
    crate::dom::node_kind::NodeKind::Document => 9,
    crate::dom::node_kind::NodeKind::Fragment => 11,
  }))
}
