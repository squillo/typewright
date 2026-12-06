//! `document.exitPictureInPicture()`.
//!
//! Revision History
//! - 2026-10-23T15:37:43Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `exitPictureInPicture`.
pub fn exit_picture_in_picture(
  _this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  crate::dom::exit_slot::exit_slot("pictureInPictureElement", context)
}
