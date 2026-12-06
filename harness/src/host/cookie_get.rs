//! `document.cookie` (the getter): `name=value` pairs joined by `; `, in the order first set.
//!
//! The empty jar reads as the empty string, so the common `document.cookie || ''` is `''`.
//!
//! Revision History
//! - 2026-10-24T03:15:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native getter.
pub fn cookie_get(
  this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let document = crate::bind::this_object::this_object(this, "document.cookie")?;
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
