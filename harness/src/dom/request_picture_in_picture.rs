//! `video.requestPictureInPicture()`: makes the video the document's `pictureInPictureElement`.
//!
//! Revision History
//! - 2026-10-23T15:37:43Z @AI(PRD-875-EXT P1): NEW.

/// The native `requestPictureInPicture`.
pub fn request_picture_in_picture(
  this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let video = crate::dom::this_object::this_object(this, "requestPictureInPicture")?;
  crate::dom::exit_slot::enter_slot("pictureInPictureElement", video, context)
}
