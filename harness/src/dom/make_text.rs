//! `make_text`: a new, detached `Text` node holding `data`.
//!
//! An ordinary object with `Text.prototype` and hidden state like an element's: `__kind` `"text"`, `__text`
//! (the data), `__parent` (null) and `__listeners` (a text node is an event target, so `addEventListener` works
//! on it and an event dispatched at it walks up its parents). It has no children and no attributes.
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A detached text node with `data`.
pub fn make_text(
  data: &str,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsObject> {
  let prototype = crate::dom::protos::entry("Text", context)?;
  let text = boa_engine::JsObject::with_object_proto(context.intrinsics());
  text.set_prototype(std::option::Option::Some(prototype));
  let listeners = boa_engine::object::builtins::JsArray::new(context)?;
  crate::bind::hidden::set(
    &text,
    "__kind",
    boa_engine::JsValue::from(boa_engine::JsString::from("text")),
    context,
  )?;
  crate::bind::hidden::set(
    &text,
    "__text",
    boa_engine::JsValue::from(boa_engine::JsString::from(data)),
    context,
  )?;
  crate::bind::hidden::set(&text, "__parent", boa_engine::JsValue::null(), context)?;
  crate::bind::hidden::set(
    &text,
    "__listeners",
    boa_engine::JsValue::from(listeners),
    context,
  )?;
  std::result::Result::Ok(text)
}
