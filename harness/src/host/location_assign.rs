//! `location.assign(url)`: record a navigation to `url`.
//!
//! Revision History
//! - 2026-10-24T03:30:00Z @AI(PRD-875-EXT P1): NEW.

/// The native `assign`.
pub fn location_assign(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let target =
    crate::host::required_string::required_string(arguments, 0, 1, "Location", "assign", context)?;
  crate::host::navigate::navigate(
    this,
    typewright::domain::vectors::host::navigation_api::NavigationApi::Assign,
    &target,
    context,
  )?;
  std::result::Result::Ok(boa_engine::JsValue::undefined())
}
