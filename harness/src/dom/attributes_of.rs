//! `attributes_of`: an element's attribute table, or the `TypeError` for a receiver that is not an element.
//!
//! The table is the hidden `__attrs` object (names lowercased, values strings). Every attribute method and
//! every reflected property reads and writes through it, so the check that the receiver IS an element lives
//! in one place; `method` names the caller in the error.
//!
//! Revision History
//! - 2026-10-24T16:50:00Z @AI(PRD-875-EXT P1): NEW.

/// The attribute table of `element`.
pub fn attributes_of(
  element: &boa_engine::JsObject,
  method: &str,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsObject> {
  crate::dom::hidden::get_object(element, "__attrs", context).ok_or_else(|| {
    boa_engine::JsError::from(
      boa_engine::JsNativeError::typ()
        .with_message(std::format!("{method}: the receiver is not an element")),
    )
  })
}
