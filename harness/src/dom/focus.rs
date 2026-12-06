//! `element.focus()`: makes the element the document's `activeElement` if it is in the document.
//!
//! LIMITATION, stated: a browser focuses only FOCUSABLE elements (a link, a button, an input, anything
//! with a tabindex). This host has no focusability rule, so any element in the document takes focus.
//! A detached element does not.
//!
//! Revision History
//! - 2026-10-23T15:37:43Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `focus`.
pub fn focus(
  this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let element = crate::bind::this_object::this_object(this, "focus")?;
  if crate::dom::is_attached::is_attached(&element, context)? {
    let document = crate::dom::protos::entry("document", context)?;
    document.set(
      boa_engine::JsString::from("activeElement"),
      boa_engine::JsValue::from(element),
      true,
      context,
    )?;
  }
  std::result::Result::Ok(boa_engine::JsValue::undefined())
}
