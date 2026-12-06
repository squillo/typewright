//! `read_class_tokens`: the tokens of an element's `class` attribute, parsed fresh on every call.
//!
//! A token list holds no copy of its own: the attribute is the one source of truth, so a change through
//! `setAttribute`, `removeAttribute`, `className` or the selector-visible attribute is seen at once. An
//! element with no `class` attribute has no tokens.
//!
//! Revision History
//! - 2026-10-24T16:55:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The class tokens of `element`; `method` names the caller if `element` is not an element.
pub fn read_class_tokens(
  element: &boa_engine::JsObject,
  method: &str,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<std::vec::Vec<std::string::String>> {
  let text = crate::dom::read_attribute::read_attribute(element, "class", method, context)?;
  std::result::Result::Ok(crate::dom::parse_tokens::parse_tokens(
    text.as_deref().unwrap_or(""),
  ))
}
