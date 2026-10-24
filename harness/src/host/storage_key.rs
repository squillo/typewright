//! `Storage.prototype.key(index)`: the key at `index` in insertion order, or `null`.
//!
//! The index is converted as WebIDL's `unsigned long` is (`ToUint32`), so `key(-1)` is the key at 4294967295,
//! which does not exist, and `key('1')` is `key(1)`.
//!
//! Revision History
//! - 2026-10-24T03:00:00Z @AI(PRD-875-EXT P1): NEW.

/// The native `key`.
pub fn storage_key(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let holder = crate::host::storage_holder::storage_holder(this, context)?;
  if arguments.is_empty() {
    return std::result::Result::Err(crate::host::type_error::type_error(
      "Failed to execute 'key' on 'Storage': 1 argument required, but only 0 present.",
    ));
  }
  let index = arguments[0].to_u32(context)?;
  let pairs = crate::host::read_entries::read_entries(&holder, context)?;
  std::result::Result::Ok(
    pairs
      .get(index as usize)
      .map(|(key, _)| boa_engine::JsValue::from(boa_engine::JsString::from(key.as_str())))
      .unwrap_or_else(boa_engine::JsValue::null),
  )
}
