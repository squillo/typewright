//! `video.requestPictureInPicture()`: makes the video the document's `pictureInPictureElement`.
//!
//! Revision History
//! - 2026-10-23T15:37:43Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `requestPictureInPicture`.
pub fn request_picture_in_picture(
  this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let video = crate::bind::this_object::this_object(this, "requestPictureInPicture")?;
  crate::dom::exit_slot::enter_slot("pictureInPictureElement", video, context)
}
