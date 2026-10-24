//! `document.cookie` (the getter): `name=value` pairs joined by `; `, in the order first set.
//!
//! The empty jar reads as the empty string, so the common `document.cookie || ''` is `''`.
//!
//! Revision History
//! - 2026-10-24T03:15:00Z @AI(PRD-875-EXT P1): NEW.

/// The native getter.
pub fn cookie_get(
  this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let document = crate::dom::this_object::this_object(this, "document.cookie")?;
  let pairs = crate::host::read_cookies::read_cookies(&document, context)?;
  let joined = pairs
    .iter()
    .map(|(name, value)| std::format!("{name}={value}"))
    .collect::<std::vec::Vec<_>>()
    .join("; ");
  std::result::Result::Ok(boa_engine::JsValue::from(boa_engine::JsString::from(
    joined.as_str(),
  )))
}
