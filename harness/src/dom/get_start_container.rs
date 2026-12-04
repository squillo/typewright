//! The live start container of a range.
//!
//! Revision History
//! - 2026-12-03T23:20:03Z @AI(PRD-875-EXT 02, on Scott's ruling "Check before insert (Recommended)"): Expose the current range start.

pub(crate) fn get_start_container(
  this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let (_, start) = crate::dom::range_receiver::range_receiver(this, context)?;
  Ok(start.into())
}
