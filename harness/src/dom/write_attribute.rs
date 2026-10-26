//! `write_attribute`: set the attribute `name` of `element` to the string `value`.
//!
//! `name` is already lowercased by the caller. This is the write `setAttribute`, `className`, `id` and the
//! token-list update steps all end in.
//!
//! Revision History
//! - 2026-10-24T16:50:00Z @AI(PRD-875-EXT P1): NEW.

/// Stores `value` as the attribute `name` of `element`; `method` names the caller if it is not an element.
pub fn write_attribute(
  element: &boa_engine::JsObject,
  name: &str,
  value: &str,
  method: &str,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  let attributes = crate::dom::attributes_of::attributes_of(element, method, context)?;
  attributes.create_data_property_or_throw(
    boa_engine::JsString::from(name),
    boa_engine::JsValue::from(boa_engine::JsString::from(value)),
    context,
  )?;
  std::result::Result::Ok(())
}
