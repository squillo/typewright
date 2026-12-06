//! `Storage.prototype.getItem(key)`: the stored string, or `null`.
//!
//! Revision History
//! - 2026-10-24T03:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `getItem`.
pub fn storage_get_item(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let holder = crate::host::storage_holder::storage_holder(this, context)?;
  let key =
    crate::host::required_string::required_string(arguments, 0, 1, "Storage", "getItem", context)?;
  let pairs = crate::host::read_entries::read_entries(&holder, context)?;
  std::result::Result::Ok(
    pairs
      .iter()
      .find(|(stored, _)| *stored == key)
      .map(|(_, value)| boa_engine::JsValue::from(boa_engine::JsString::from(value.as_str())))
      .unwrap_or_else(boa_engine::JsValue::null),
  )
}
