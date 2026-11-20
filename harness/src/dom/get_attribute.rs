//! `element.getAttribute(name)`: the attribute's value, or `null` when it is not set.
//!
//! Revision History
//! - 2026-10-23T15:37:04Z @AI(PRD-875-EXT P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(PRD-875-EXT TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.

/// The native `getAttribute`.
pub fn get_attribute(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let element = crate::bind::this_object::this_object(this, "getAttribute")?;
  let name = crate::bind::arg_string::arg_string(arguments, 0, context)?.to_ascii_lowercase();
  let attributes =
    crate::bind::hidden::get_object(&element, "__attrs", context).ok_or_else(|| {
      boa_engine::JsError::from(
        boa_engine::JsNativeError::typ()
          .with_message("getAttribute: the receiver is not an element"),
      )
    })?;
  let value = attributes.get(boa_engine::JsString::from(name.as_str()), context)?;
  std::result::Result::Ok(if value.is_undefined() {
    boa_engine::JsValue::null()
  } else {
    value
  })
}
