//! `element.hasAttribute(name)`: whether the element has the attribute, the name lowercased.
//!
//! An attribute whose value is the empty string is present. A missing argument is a `TypeError`.
//!
//! Revision History
//! - 2026-10-24T16:55:00Z @AI(PRD-875-EXT P1): NEW.

/// The native `hasAttribute`.
pub fn has_attribute(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let element = crate::dom::this_object::this_object(this, "hasAttribute")?;
  let name = crate::host::required_string::required_string(
    arguments,
    0,
    1,
    "Element",
    "hasAttribute",
    context,
  )?
  .to_ascii_lowercase();
  let value = crate::dom::read_attribute::read_attribute(&element, &name, "hasAttribute", context)?;
  std::result::Result::Ok(boa_engine::JsValue::from(value.is_some()))
}
