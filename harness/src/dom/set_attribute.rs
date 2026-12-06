//! `element.setAttribute(name, value)`: stores the attribute, the name lowercased and the value as text.
//!
//! Revision History
//! - 2026-10-23T15:37:04Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `setAttribute`.
pub fn set_attribute(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let element = crate::bind::this_object::this_object(this, "setAttribute")?;
  let name = crate::bind::arg_string::arg_string(arguments, 0, context)?.to_ascii_lowercase();
  let value = crate::bind::arg_string::arg_string(arguments, 1, context)?;
  let attributes =
    crate::bind::hidden::get_object(&element, "__attrs", context).ok_or_else(|| {
      boa_engine::JsError::from(
        boa_engine::JsNativeError::typ()
          .with_message("setAttribute: the receiver is not an element"),
      )
    })?;
  attributes.create_data_property_or_throw(
    boa_engine::JsString::from(name.as_str()),
    boa_engine::JsValue::from(boa_engine::JsString::from(value.as_str())),
    context,
  )?;
  std::result::Result::Ok(boa_engine::JsValue::undefined())
}
