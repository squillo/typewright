//! `read_attribute`: the value of the attribute `name` of `element`, or `None` when it has none.
//!
//! `name` is already lowercased by the caller. A stored value is always a string, so an absent entry is the
//! only way to read `None`.
//!
//! Revision History
//! - 2026-10-24T16:50:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The attribute `name` of `element`; `method` names the caller if `element` is not an element.
pub fn read_attribute(
  element: &boa_engine::JsObject,
  name: &str,
  method: &str,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<std::option::Option<std::string::String>> {
  let attributes = crate::dom::attributes_of::attributes_of(element, method, context)?;
  let value = attributes.get(boa_engine::JsString::from(name), context)?;
  std::result::Result::Ok(value.as_string().map(|text| text.to_std_string_escaped()))
}
