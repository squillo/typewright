//! `arg_string`: argument `index` of a native call as a string, the way the DOM's `DOMString` coerces.
//!
//! Revision History
//! - 2026-10-23T15:37:04Z @AI(PRD-875-EXT P1): NEW.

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
