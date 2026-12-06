//! `location.replace(url)`: record a navigation to `url` that replaces the current history entry.
//!
//! The history entry itself is not modelled; the recorded API (`location.replace`) is what tells a vector
//! it was a replace and not an assign.
//!
//! Revision History
//! - 2026-10-24T03:30:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `replace`.
pub fn location_replace(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let target =
    crate::host::required_string::required_string(arguments, 0, 1, "Location", "replace", context)?;
  crate::host::navigate::navigate(
    this,
    typewright::domain::vectors::host::navigation_api::NavigationApi::Replace,
    &target,
    context,
  )?;
  std::result::Result::Ok(boa_engine::JsValue::undefined())
}
