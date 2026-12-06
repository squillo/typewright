//! `node.textContent = value`: replaces everything inside the node with that text.
//!
//! The value is a NULLABLE string: `null` and `undefined` both mean the empty string, every other value is
//! converted to its string (so `5` becomes `"5"`). For an element or a fragment ALL children are removed (each
//! detached, still holding its own children) and, when the text is not empty, ONE text node holding it is
//! added; an empty text adds none, as in a browser. For a text node the assignment sets its data. For the
//! document it does nothing.
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native setter of `Node.prototype.textContent`.
pub fn set_text_content(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let (node, kind) = crate::dom::node_receiver::node_receiver(this, context)?;
  let value = arguments
    .first()
    .cloned()
    .unwrap_or_else(boa_engine::JsValue::undefined);
  let text = if value.is_null() || value.is_undefined() {
    std::string::String::new()
  } else {
    value.to_string(context)?.to_std_string_escaped()
  };
  match kind {
    crate::dom::node_kind::NodeKind::Document => {}
    crate::dom::node_kind::NodeKind::Text => {
      crate::bind::hidden::set(
        &node,
        "__text",
        boa_engine::JsValue::from(boa_engine::JsString::from(text.as_str())),
        context,
      )?;
    }
    crate::dom::node_kind::NodeKind::Element | crate::dom::node_kind::NodeKind::Fragment => {
      for child in crate::dom::children_of::children_of(&node, context)? {
        crate::dom::unlink_node::unlink_node(&child, context)?;
      }
      if !text.is_empty() {
        let added = crate::dom::make_text::make_text(&text, context)?;
        crate::dom::link_node::link_node(&node, &added, 0, context)?;
      }
    }
  }
  std::result::Result::Ok(boa_engine::JsValue::undefined())
}
