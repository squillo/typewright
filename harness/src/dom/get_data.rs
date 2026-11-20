//! `text.data` read: a text node's characters.
//!
//! Only a text node has `data`; any other receiver (a plain object, an element, the prototype) is an "Illegal
//! invocation" `TypeError`, the brand check every accessor of `Text.prototype` has.
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(PRD-875-EXT P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(PRD-875-EXT TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.

/// The native getter of `Text.prototype.data`.
pub fn get_data(
  this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let data = this
    .as_object()
    .and_then(|text| crate::bind::hidden::get_string(&text, "__text", context))
    .ok_or_else(|| crate::host::type_error::type_error("Illegal invocation"))?;
  std::result::Result::Ok(boa_engine::JsValue::from(boa_engine::JsString::from(
    data.as_str(),
  )))
}
