//! `document.createRange()`: a new range, collapsed at offset 0 of the document, as the DOM standard makes one.
//!
//! Only the document has this method.
//!
//! Revision History
//! - 2026-12-01T20:39:22Z @AI(PRD-875-EXT tour gap G3, on Scott's ruling "Type Range now"): NEW.

/// The native `createRange`.
pub fn create_range(
  _this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let document = crate::dom::protos::entry("document", context)?;
  crate::dom::make_range::make_range(&document, context).map(boa_engine::JsValue::from)
}
