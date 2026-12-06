//! `arg_string`: argument `index` of a native call as a string, the way the DOM's `DOMString` coerces.
//!
//! Revision History
//! - 2026-10-23T15:37:04Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): moved here from `dom/` unchanged, into `crate::bind`: the DOM and the host state both bind with it, so the host binds into a world with no DOM without naming the DOM's module.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Argument `index` as a string (`undefined` becomes `"undefined"`, like a browser's coercion).
pub fn arg_string(
  arguments: &[boa_engine::JsValue],
  index: usize,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<std::string::String> {
  let value = arguments
    .get(index)
    .cloned()
    .unwrap_or_else(boa_engine::JsValue::undefined);
  value
    .to_string(context)
    .map(|text| text.to_std_string_escaped())
}
