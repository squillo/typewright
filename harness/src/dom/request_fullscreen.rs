//! `element.requestFullscreen()`: makes the element the document's `fullscreenElement`.
//!
//! Revision History
//! - 2026-10-23T15:37:43Z @AI(PRD-875-EXT P1): NEW.

/// The native `requestFullscreen`.
pub fn request_fullscreen(
  this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let element = crate::dom::this_object::this_object(this, "requestFullscreen")?;
  crate::dom::exit_slot::enter_slot("fullscreenElement", element, context)
}
