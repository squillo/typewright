//! `reflected_setter`: the setter of the reflected property at `index` of `REFLECTED`.
//!
//! The value is converted to a string and stored as the attribute (creating it), as `el.className = 'x'` does.
//!
//! Revision History
//! - 2026-10-24T16:55:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The setter for row `index` of `REFLECTED`.
pub fn reflected_setter(index: usize) -> boa_engine::NativeFunction {
  boa_engine::NativeFunction::from_copy_closure_with_captures(
    |this, arguments, index: &usize, context| {
      let (property, attribute) = crate::dom::reflected::REFLECTED[*index];
      let element = crate::bind::this_object::this_object(this, property)?;
      let value = crate::bind::arg_string::arg_string(arguments, 0, context)?;
      crate::dom::write_attribute::write_attribute(&element, attribute, &value, property, context)?;
      std::result::Result::Ok(boa_engine::JsValue::undefined())
    },
    index,
  )
}
