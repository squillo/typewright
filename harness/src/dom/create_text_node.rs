//! `document.createTextNode(data)`: a new, detached text node.
//!
//! The argument is required (a missing one is a `TypeError`, as WebIDL has it) and is converted to a string, so
//! `createTextNode(5)` holds `"5"` and `createTextNode(null)` holds `"null"` (a plain `DOMString`, no null
//! special case). Only the document has this method.
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `createTextNode`.
pub fn create_text_node(
  _this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let data = crate::host::required_string::required_string(
    arguments,
    0,
    1,
    "Document",
    "createTextNode",
    context,
  )?;
  crate::dom::make_text::make_text(&data, context).map(boa_engine::JsValue::from)
}
