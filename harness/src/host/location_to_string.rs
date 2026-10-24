//! `location.toString()`: the href.
//!
//! Revision History
//! - 2026-10-24T03:30:00Z @AI(PRD-875-EXT P1): NEW.

/// The native `toString`.
pub fn location_to_string(
  this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let url = crate::host::location_url::location_url(this, context)?;
  std::result::Result::Ok(boa_engine::JsValue::from(boa_engine::JsString::from(
    url.as_str(),
  )))
}
