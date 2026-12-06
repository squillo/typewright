//! `text.data = value`: sets a text node's characters.
//!
//! `data` reads `null` as the empty string when written (`[LegacyNullToEmptyString]`), so `text.data = null`
//! empties it and `text.data = undefined` writes `"undefined"`; any other value is converted to its string.
//! Only a text node has it; any other receiver is an "Illegal invocation" `TypeError`.
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native setter of `Text.prototype.data`.
pub fn set_data(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let text = this
    .as_object()
    .filter(|object| crate::bind::hidden::get_string(object, "__text", context).is_some())
    .ok_or_else(|| crate::host::type_error::type_error("Illegal invocation"))?;
  let value = arguments
    .first()
    .cloned()
    .unwrap_or_else(boa_engine::JsValue::undefined);
  let data = if value.is_null() {
    std::string::String::new()
  } else {
    value.to_string(context)?.to_std_string_escaped()
  };
  crate::bind::hidden::set(
    &text,
    "__text",
    boa_engine::JsValue::from(boa_engine::JsString::from(data.as_str())),
    context,
  )?;
  std::result::Result::Ok(boa_engine::JsValue::undefined())
}
