//! `Storage.prototype.removeItem(key)`: remove `key`, if present.
//!
//! Revision History
//! - 2026-10-24T03:00:00Z @AI(PRD-875-EXT P1): NEW.

/// The native `removeItem`.
pub fn storage_remove_item(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let holder = crate::host::storage_holder::storage_holder(this, context)?;
  let key = crate::host::required_string::required_string(
    arguments,
    0,
    1,
    "Storage",
    "removeItem",
    context,
  )?;
  let mut pairs = crate::host::read_entries::read_entries(&holder, context)?;
  pairs.retain(|(stored, _)| *stored != key);
  crate::host::write_entries::write_entries(&holder, &pairs, context)?;
  std::result::Result::Ok(boa_engine::JsValue::undefined())
}
