//! `aria_getter`: the getter of the ARIA property at `index` of `ARIA_REFLECTED`.
//!
//! It returns the attribute's value, or `null` when the element has no such attribute, as a nullable reflected
//! `DOMString` does: `el.ariaPressed` is `null` until `aria-pressed` is set, where `el.className` reads `""`. An
//! attribute set to the empty string reads `""`. The row is captured by index, as `reflected_getter`'s is.
//!
//! Revision History
//! - 2026-12-01T01:48:46Z @AI(typewright-v1 G4 ARIA state, on the owner's ruling "Generated ARIA properties (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The getter for row `index` of `ARIA_REFLECTED`.
pub fn aria_getter(index: usize) -> boa_engine::NativeFunction {
  boa_engine::NativeFunction::from_copy_closure_with_captures(
    |this, _arguments, index: &usize, context| {
      let property = crate::dom::aria_reflected::ARIA_REFLECTED[*index];
      let element = crate::bind::this_object::this_object(this, property)?;
      let attribute = crate::dom::aria_attribute::aria_attribute(property);
      let value =
        crate::dom::read_attribute::read_attribute(&element, &attribute, property, context)?;
      std::result::Result::Ok(match value {
        std::option::Option::Some(text) => {
          boa_engine::JsValue::from(boa_engine::JsString::from(text.as_str()))
        }
        std::option::Option::None => boa_engine::JsValue::null(),
      })
    },
    index,
  )
}
