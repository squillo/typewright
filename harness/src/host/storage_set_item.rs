//! `Storage.prototype.setItem(key, value)`: store `value` (as a string) under `key`.
//!
//! Both arguments are coerced to strings (`setItem(1, true)` stores `"true"` under `"1"`). An existing key
//! keeps its position and takes the new value; a new key is appended. There is no quota: a browser's
//! `QuotaExceededError` is not modelled.
//!
//! Revision History
//! - 2026-10-24T03:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `setItem`.
pub fn storage_set_item(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let holder = crate::host::storage_holder::storage_holder(this, context)?;
  let key =
    crate::host::required_string::required_string(arguments, 0, 2, "Storage", "setItem", context)?;
  let value =
    crate::host::required_string::required_string(arguments, 1, 2, "Storage", "setItem", context)?;
  let mut pairs = crate::host::read_entries::read_entries(&holder, context)?;
  match pairs.iter_mut().find(|(stored, _)| *stored == key) {
    std::option::Option::Some(slot) => slot.1 = value,
    std::option::Option::None => pairs.push((key, value)),
  }
  crate::host::write_entries::write_entries(&holder, &pairs, context)?;
  std::result::Result::Ok(boa_engine::JsValue::undefined())
}
