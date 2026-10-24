//! `Storage.prototype.clear()`: remove every entry.
//!
//! Revision History
//! - 2026-10-24T03:00:00Z @AI(PRD-875-EXT P1): NEW.

/// The native `clear`.
pub fn storage_clear(
  this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let holder = crate::host::storage_holder::storage_holder(this, context)?;
  crate::host::write_entries::write_entries(&holder, &[], context)?;
  std::result::Result::Ok(boa_engine::JsValue::undefined())
}
