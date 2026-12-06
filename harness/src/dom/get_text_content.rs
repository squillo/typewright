//! `node.textContent` read: the text of the node and its descendants; `null` for the document.
//!
//! For an element or a fragment this is the data of every text node below it, concatenated in tree order; for a
//! text node it is its data. Markup that was WRITTEN through an HTML sink was only recorded, never parsed, so it
//! contributes no text here (the host holds no tree for it).
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native getter of `Node.prototype.textContent`.
pub fn get_text_content(
  this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let (node, kind) = crate::dom::node_receiver::node_receiver(this, context)?;
  if kind == crate::dom::node_kind::NodeKind::Document {
    return std::result::Result::Ok(boa_engine::JsValue::null());
  }
  let text = crate::dom::text_of::text_of(&node, context)?;
  std::result::Result::Ok(boa_engine::JsValue::from(boa_engine::JsString::from(
    text.as_str(),
  )))
}
