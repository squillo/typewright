//! `make_fragment`: a new, empty `DocumentFragment`.
//!
//! A light container: it holds children (`__children`) and is an event target, but is never attached to a
//! document. Inserting a fragment moves its children and leaves it empty (`insert_node`).
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// An empty, detached fragment.
pub fn make_fragment(
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsObject> {
  let prototype = crate::dom::protos::entry("DocumentFragment", context)?;
  let fragment = boa_engine::JsObject::with_object_proto(context.intrinsics());
  fragment.set_prototype(std::option::Option::Some(prototype));
  let children = boa_engine::object::builtins::JsArray::new(context)?;
  let listeners = boa_engine::object::builtins::JsArray::new(context)?;
  crate::bind::hidden::set(
    &fragment,
    "__kind",
    boa_engine::JsValue::from(boa_engine::JsString::from("fragment")),
    context,
  )?;
  crate::bind::hidden::set(
    &fragment,
    "__children",
    boa_engine::JsValue::from(children),
    context,
  )?;
  crate::bind::hidden::set(&fragment, "__parent", boa_engine::JsValue::null(), context)?;
  crate::bind::hidden::set(
    &fragment,
    "__listeners",
    boa_engine::JsValue::from(listeners),
    context,
  )?;
  std::result::Result::Ok(fragment)
}
