//! `video.pause()`: marks the video paused.
//!
//! Revision History
//! - 2026-10-23T15:37:43Z @AI(PRD-875-EXT P1): NEW.

/// The native `pause`.
pub fn pause(
  this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let video = crate::dom::this_object::this_object(this, "pause")?;
  video.set(
    boa_engine::JsString::from("paused"),
    boa_engine::JsValue::from(true),
    true,
    context,
  )?;
  std::result::Result::Ok(boa_engine::JsValue::undefined())
}
