//! `location_url`: the URL a Location object currently holds, parsed.
//!
//! The href is a hidden `__href` string on the Location object. `this` that is not a Location object has no
//! such slot and is a `TypeError` ("Illegal invocation"), which is also the brand check.
//!
//! Revision History
//! - 2026-10-24T03:30:00Z @AI(PRD-875-EXT P1): NEW.

/// The parsed URL of the Location object `this`.
pub fn location_url(
  this: &boa_engine::JsValue,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<url::Url> {
  let object = crate::dom::this_object::this_object(this, "Location")?;
  let href = crate::dom::hidden::get_string(&object, "__href", context)
    .ok_or_else(|| crate::host::type_error::type_error("Illegal invocation"))?;
  url::Url::parse(&href).map_err(|error| {
    crate::host::type_error::type_error(&std::format!("the location is not a URL: {error}"))
  })
}
