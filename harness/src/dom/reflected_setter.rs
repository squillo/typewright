//! `reflected_setter`: the setter of the reflected property at `index` of `REFLECTED`.
//!
//! The value is converted to a string and stored as the attribute (creating it), as `el.className = 'x'` does.
//!
//! Revision History
//! - 2026-10-24T16:55:00Z @AI(PRD-875-EXT P1): NEW.

/// The setter for row `index` of `REFLECTED`.
pub fn reflected_setter(index: usize) -> boa_engine::NativeFunction {
  boa_engine::NativeFunction::from_copy_closure_with_captures(
    |this, arguments, index: &usize, context| {
      let (property, attribute) = crate::dom::reflected::REFLECTED[*index];
      let element = crate::dom::this_object::this_object(this, property)?;
      let value = crate::dom::arg_string::arg_string(arguments, 0, context)?;
      crate::dom::write_attribute::write_attribute(&element, attribute, &value, property, context)?;
      std::result::Result::Ok(boa_engine::JsValue::undefined())
    },
    index,
  )
}
