//! `document.createElement(tag)`: a new, detached element.
//!
//! Revision History
//! - 2026-10-23T15:37:43Z @AI(PRD-875-EXT P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(PRD-875-EXT TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.

/// The native `createElement`.
pub fn create_element(
  _this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let tag = crate::bind::arg_string::arg_string(arguments, 0, context)?;
  crate::dom::make_element::make_element(&tag, context).map(boa_engine::JsValue::from)
}
