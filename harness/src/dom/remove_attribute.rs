//! `element.removeAttribute(name)`: removes the attribute, the name lowercased; one that is not there is not an error.
//!
//! A missing argument is a `TypeError`, as WebIDL has it. The method returns `undefined`.
//!
//! Revision History
//! - 2026-10-24T16:55:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `removeAttribute`.
pub fn remove_attribute(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let element = crate::bind::this_object::this_object(this, "removeAttribute")?;
  let name = crate::host::required_string::required_string(
    arguments,
    0,
    1,
    "Element",
    "removeAttribute",
    context,
  )?
  .to_ascii_lowercase();
  let attributes = crate::dom::attributes_of::attributes_of(&element, "removeAttribute", context)?;
  attributes.delete_property_or_throw(boa_engine::JsString::from(name.as_str()), context)?;
  std::result::Result::Ok(boa_engine::JsValue::undefined())
}
