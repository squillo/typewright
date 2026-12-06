//! `reflected_getter`: the getter of the reflected property at `index` of `REFLECTED`.
//!
//! It returns the attribute's value, or the empty string when the element has no such attribute (so
//! `el.className` is `''`, never `null`). The row is captured by index, the way the location parts are.
//!
//! Revision History
//! - 2026-10-24T16:55:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The getter for row `index` of `REFLECTED`.
pub fn reflected_getter(index: usize) -> boa_engine::NativeFunction {
  boa_engine::NativeFunction::from_copy_closure_with_captures(
    |this, _arguments, index: &usize, context| {
      let (property, attribute) = crate::dom::reflected::REFLECTED[*index];
      let element = crate::bind::this_object::this_object(this, property)?;
      let value =
        crate::dom::read_attribute::read_attribute(&element, attribute, property, context)?;
      std::result::Result::Ok(boa_engine::JsValue::from(boa_engine::JsString::from(
        value.unwrap_or_default().as_str(),
      )))
    },
    index,
  )
}
