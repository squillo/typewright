//! `navigate`: a script asked the page to go to `target`; resolve it and RECORD it.
//!
//! `target` is resolved against the document's current URL as a browser resolves it (a relative path, a
//! query-only reference, an absolute URL), and the absolute result is appended to the effects log as a
//! navigation through `api`. Nothing else happens: the document stays where it is and the script keeps
//! running, which is what lets a vector assert on what a script asked for. A target that does not resolve
//! throws, as `assign` of an invalid URL does in a browser.
//!
//! Revision History
//! - 2026-10-24T03:30:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Records a navigation to `target` through `api`, resolved against `this` location's URL.
pub fn navigate(
  this: &boa_engine::JsValue,
  api: typewright::domain::vectors::host::navigation_api::NavigationApi,
  target: &str,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  let base = crate::host::location_url::location_url(this, context)?;
  let resolved = base.join(target).map_err(|error| {
    crate::host::type_error::type_error(&std::format!(
      "Failed to execute '{}': the URL `{target}` is invalid ({error})",
      api.js_name()
    ))
  })?;
  crate::host::record_navigation::record_navigation(api, resolved.as_str(), context)
}
