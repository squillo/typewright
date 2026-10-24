//! `part_getter`: the getter of one `location` property, as a native function.
//!
//! It captures the index of its part in `LocationPart::ALL` and spells that part from the current URL.
//!
//! Revision History
//! - 2026-10-24T03:30:00Z @AI(PRD-875-EXT P1): NEW.

/// The getter for the part at `index` of `LocationPart::ALL`.
pub fn part_getter(index: usize) -> boa_engine::NativeFunction {
  boa_engine::NativeFunction::from_copy_closure_with_captures(
    |this, _arguments, index: &usize, context| {
      let url = crate::host::location_url::location_url(this, context)?;
      let part = crate::host::location_part::LocationPart::ALL[*index];
      std::result::Result::Ok(boa_engine::JsValue::from(boa_engine::JsString::from(
        part.value(&url).as_str(),
      )))
    },
    index,
  )
}
