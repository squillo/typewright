//! `record_navigation`: append a navigation to the effects log, in the engine heap.
//!
//! A row is `['navigation', <the API's script spelling>, <the absolute URL>]`; `read_effects` reads it back
//! through the core's closed `NavigationApi` set. The navigation is RECORDED and never performed: the
//! document stays where it is, which is what lets a vector assert on what a script asked for.
//!
//! Revision History
//! - 2026-10-24T03:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Records that the script asked, through `api`, to navigate to the absolute `url`.
pub fn record_navigation(
  api: typewright::domain::vectors::host::navigation_api::NavigationApi,
  url: &str,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  let effects = boa_engine::object::builtins::JsArray::from_object(crate::host::registry::entry(
    "effects", context,
  )?)?;
  let row = boa_engine::object::builtins::JsArray::from_iter(
    [
      boa_engine::JsValue::from(boa_engine::JsString::from("navigation")),
      boa_engine::JsValue::from(boa_engine::JsString::from(api.js_name())),
      boa_engine::JsValue::from(boa_engine::JsString::from(url)),
    ],
    context,
  );
  effects.push(row, context)?;
  std::result::Result::Ok(())
}
