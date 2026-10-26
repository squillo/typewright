//! `node.nodeName`: the tag in upper case for an HTML element, `#text`, `#document`, `#document-fragment`.
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(PRD-875-EXT P1): NEW.

/// The native getter of `Node.prototype.nodeName`.
pub fn get_node_name(
  this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let (node, kind) = crate::dom::node_receiver::node_receiver(this, context)?;
  let name = match kind {
    crate::dom::node_kind::NodeKind::Element => {
      crate::dom::hidden::get_string(&node, "__tag", context)
        .unwrap_or_default()
        .to_ascii_uppercase()
    }
    crate::dom::node_kind::NodeKind::Text => std::string::String::from("#text"),
    crate::dom::node_kind::NodeKind::Document => std::string::String::from("#document"),
    crate::dom::node_kind::NodeKind::Fragment => std::string::String::from("#document-fragment"),
  };
  std::result::Result::Ok(boa_engine::JsValue::from(boa_engine::JsString::from(
    name.as_str(),
  )))
}
