//! `Storage.prototype.length`: the number of entries (the getter's body).
//!
//! Revision History
//! - 2026-10-24T03:00:00Z @AI(PRD-875-EXT P1): NEW.

/// The native getter for `length`.
pub fn storage_length(
  this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let holder = crate::host::storage_holder::storage_holder(this, context)?;
  let pairs = crate::host::read_entries::read_entries(&holder, context)?;
  std::result::Result::Ok(boa_engine::JsValue::from(pairs.len() as i32))
}
