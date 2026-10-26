//! `read_attribute`: the value of the attribute `name` of `element`, or `None` when it has none.
//!
//! `name` is already lowercased by the caller. A stored value is always a string, so an absent entry is the
//! only way to read `None`.
//!
//! Revision History
//! - 2026-10-24T16:50:00Z @AI(PRD-875-EXT P1): NEW.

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
