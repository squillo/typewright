//! `document.exitPictureInPicture()`.
//!
//! Revision History
//! - 2026-10-23T15:37:43Z @AI(PRD-875-EXT P1): NEW.

/// The native `exitPictureInPicture`.
pub fn exit_picture_in_picture(
  _this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  crate::dom::exit_slot::exit_slot("pictureInPictureElement", context)
}
