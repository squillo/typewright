//! `make_class_list`: a new `DOMTokenList` for `element`.
//!
//! The list is an ordinary object with `DOMTokenList.prototype` and one hidden slot, `__element`. It holds no
//! tokens: every method re-reads the element's `class` attribute (see `read_class_tokens`).
//!
//! Revision History
//! - 2026-10-24T16:55:00Z @AI(PRD-875-EXT P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(PRD-875-EXT TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.

/// A token list bound to `element`.
pub fn make_class_list(
  element: &boa_engine::JsObject,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsObject> {
  let prototype = crate::dom::protos::entry("DOMTokenList", context)?;
  let list = boa_engine::JsObject::with_object_proto(context.intrinsics());
  list.set_prototype(std::option::Option::Some(prototype));
  crate::bind::hidden::set(
    &list,
    "__element",
    boa_engine::JsValue::from(element.clone()),
    context,
  )?;
  std::result::Result::Ok(list)
}
