//! `document.createElement(tag)`: a new, detached element.
//!
//! Revision History
//! - 2026-10-23T15:37:43Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `createElement`.
pub fn create_element(
  _this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let tag = crate::bind::arg_string::arg_string(arguments, 0, context)?;
  crate::dom::make_element::make_element(&tag, context).map(boa_engine::JsValue::from)
}
