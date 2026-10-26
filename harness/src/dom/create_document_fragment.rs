//! `document.createDocumentFragment()`: a new, empty fragment.
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(PRD-875-EXT P1): NEW.

/// The native `createDocumentFragment`.
pub fn create_document_fragment(
  _this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  crate::dom::make_fragment::make_fragment(context).map(boa_engine::JsValue::from)
}
