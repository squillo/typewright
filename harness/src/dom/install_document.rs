//! `install_document`: the global `document`, with a `body`, and the slots the media and focus
//! methods keep their state in.
//!
//! The tree is `document > html > body`, as in a browser (so `html body` matches and `body.parentNode`
//! is the `html` element). `activeElement` starts as the body, `fullscreenElement` and
//! `pictureInPictureElement` as `null`. The document has no tag: it is a parent but never an element,
//! so selectors never match it.
//!
//! Revision History
//! - 2026-10-23T15:38:18Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-23T16:20:00Z @AI(typewright-v1 P1): an `html` element between the document and the body, and
//!   `document.documentElement`: the first draft hung the body directly off the document, which no
//!   browser does. Found by the mutation gate (D21): nothing could tell "the document is a parent" from
//!   "the document is an element" while no element sat above the body.
//! - 2026-10-23T20:20:00Z @AI(typewright-v1 P1): Boa 0.22: `JsArray::new` returns a `JsResult`.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Creates and registers the document.
pub fn install_document(
  registry: &boa_engine::JsObject,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  let prototype = registry
    .get(boa_engine::JsString::from("Document"), context)?
    .as_object()
    .ok_or_else(|| {
      boa_engine::JsError::from(
        boa_engine::JsNativeError::error().with_message("no Document prototype"),
      )
    })?;
  let document = boa_engine::JsObject::with_object_proto(context.intrinsics());
  document.set_prototype(std::option::Option::Some(prototype));
  let children = boa_engine::object::builtins::JsArray::new(context)?;
  let listeners = boa_engine::object::builtins::JsArray::new(context)?;
  crate::bind::hidden::set(
    &document,
    "__children",
    boa_engine::JsValue::from(children),
    context,
  )?;
  crate::bind::hidden::set(
    &document,
    "__listeners",
    boa_engine::JsValue::from(listeners),
    context,
  )?;
  // Registered BEFORE the body exists: `is_attached` and `focus` look the document up by name.
  registry.create_data_property_or_throw(
    boa_engine::JsString::from("document"),
    boa_engine::JsValue::from(document.clone()),
    context,
  )?;
  // As in a browser, the body sits inside an `<html>` element, and `<html>` is the document's one child.
  let root = crate::dom::make_element::make_element("html", context)?;
  let body = crate::dom::make_element::make_element("body", context)?;
  crate::dom::append_child::append_child(
    &boa_engine::JsValue::from(document.clone()),
    &[boa_engine::JsValue::from(root.clone())],
    context,
  )?;
  crate::dom::append_child::append_child(
    &boa_engine::JsValue::from(root.clone()),
    &[boa_engine::JsValue::from(body.clone())],
    context,
  )?;
  document.create_data_property_or_throw(
    boa_engine::JsString::from("documentElement"),
    boa_engine::JsValue::from(root),
    context,
  )?;
  document.create_data_property_or_throw(
    boa_engine::JsString::from("body"),
    boa_engine::JsValue::from(body.clone()),
    context,
  )?;
  document.create_data_property_or_throw(
    boa_engine::JsString::from("activeElement"),
    boa_engine::JsValue::from(body),
    context,
  )?;
  document.create_data_property_or_throw(
    boa_engine::JsString::from("fullscreenElement"),
    boa_engine::JsValue::null(),
    context,
  )?;
  document.create_data_property_or_throw(
    boa_engine::JsString::from("pictureInPictureElement"),
    boa_engine::JsValue::null(),
    context,
  )?;
  context.register_global_property(
    boa_engine::JsString::from("document"),
    document,
    boa_engine::property::Attribute::WRITABLE | boa_engine::property::Attribute::CONFIGURABLE,
  )?;
  std::result::Result::Ok(())
}
