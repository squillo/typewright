//! `location_url`: the URL a Location object currently holds, parsed.
//!
//! The href is a hidden `__href` string on the Location object. `this` that is not a Location object has no
//! such slot and is a `TypeError` ("Illegal invocation"), which is also the brand check.
//!
//! Revision History
//! - 2026-10-24T03:30:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The parsed URL of the Location object `this`.
pub fn location_url(
  this: &boa_engine::JsValue,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<url::Url> {
  let object = crate::bind::this_object::this_object(this, "Location")?;
  let href = crate::bind::hidden::get_string(&object, "__href", context)
    .ok_or_else(|| crate::host::type_error::type_error("Illegal invocation"))?;
  url::Url::parse(&href).map_err(|error| {
    crate::host::type_error::type_error(&std::format!("the location is not a URL: {error}"))
  })
}
