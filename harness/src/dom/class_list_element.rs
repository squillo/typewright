//! `class_list_element`: the element a `DOMTokenList` belongs to, or "Illegal invocation".
//!
//! A list keeps its element in a hidden `__element` slot. A receiver without one (a plain object, or the
//! prototype itself) is a `TypeError`, which is also the brand check, as in a browser.
//!
//! Revision History
//! - 2026-10-24T16:55:00Z @AI(PRD-875-EXT P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(PRD-875-EXT TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.

/// The element of the token list `this`.
pub fn class_list_element(
  this: &boa_engine::JsValue,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsObject> {
  this
    .as_object()
    .and_then(|list| crate::bind::hidden::get_object(&list, "__element", context))
    .ok_or_else(|| crate::host::type_error::type_error("Illegal invocation"))
}
