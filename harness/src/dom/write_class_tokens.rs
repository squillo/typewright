//! `write_class_tokens`: the DOM Standard's token-list UPDATE STEPS for the `class` attribute.
//!
//! If the element has no `class` attribute and the set is empty, nothing is written (a harmless call does not
//! create an attribute that was never there); otherwise the attribute becomes the set's serialization, which
//! also normalizes a messy attribute and leaves an empty `class=""` behind when the last token goes.
//!
//! Revision History
//! - 2026-10-24T16:55:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Writes `tokens` back as the `class` attribute of `element`, by the update steps.
pub fn write_class_tokens(
  element: &boa_engine::JsObject,
  tokens: &[std::string::String],
  method: &str,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  let present =
    crate::dom::read_attribute::read_attribute(element, "class", method, context)?.is_some();
  if !present && tokens.is_empty() {
    return std::result::Result::Ok(());
  }
  crate::dom::write_attribute::write_attribute(
    element,
    "class",
    &crate::dom::serialize_tokens::serialize_tokens(tokens),
    method,
    context,
  )
}
