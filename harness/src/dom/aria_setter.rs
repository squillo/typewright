//! `aria_setter`: the setter of the ARIA property at `index` of `ARIA_REFLECTED`.
//!
//! `null` removes the attribute; so does `undefined`, which WebIDL converts to `null` for a nullable `DOMString`.
//! Any other value is converted to a string and stored as the attribute (creating it), as
//! `el.ariaPressed = 'true'` does. Removing an attribute the element does not have is not an error.
//!
//! Revision History
//! - 2026-12-01T01:48:46Z @AI(typewright-v1 G4 ARIA state, on the owner's ruling "Generated ARIA properties (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The setter for row `index` of `ARIA_REFLECTED`.
pub fn aria_setter(index: usize) -> boa_engine::NativeFunction {
  boa_engine::NativeFunction::from_copy_closure_with_captures(
    |this, arguments, index: &usize, context| {
      let property = crate::dom::aria_reflected::ARIA_REFLECTED[*index];
      let element = crate::bind::this_object::this_object(this, property)?;
      let attribute = crate::dom::aria_attribute::aria_attribute(property);
      let value = arguments
        .first()
        .cloned()
        .unwrap_or_else(boa_engine::JsValue::undefined);
      if value.is_null() || value.is_undefined() {
        let attributes = crate::dom::attributes_of::attributes_of(&element, property, context)?;
        attributes
          .delete_property_or_throw(boa_engine::JsString::from(attribute.as_str()), context)?;
      } else {
        let text = value.to_string(context)?.to_std_string_escaped();
        crate::dom::write_attribute::write_attribute(
          &element, &attribute, &text, property, context,
        )?;
      }
      std::result::Result::Ok(boa_engine::JsValue::undefined())
    },
    index,
  )
}
