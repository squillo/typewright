//! `attributes_of`: an element's attribute table, or the `TypeError` for a receiver that is not an element.
//!
//! The table is the hidden `__attrs` object (names lowercased, values strings). Every attribute method and
//! every reflected property reads and writes through it, so the check that the receiver IS an element lives
//! in one place; `method` names the caller in the error.
//!
//! Revision History
//! - 2026-10-24T16:50:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The attribute table of `element`.
pub fn attributes_of(
  element: &boa_engine::JsObject,
  method: &str,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsObject> {
  crate::bind::hidden::get_object(element, "__attrs", context).ok_or_else(|| {
    boa_engine::JsError::from(
      boa_engine::JsNativeError::typ()
        .with_message(std::format!("{method}: the receiver is not an element")),
    )
  })
}
