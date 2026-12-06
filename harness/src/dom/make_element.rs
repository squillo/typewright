//! `make_element`: a new, detached element with the prototype its tag selects.
//!
//! `video` gets `HTMLVideoElement.prototype`, paragraphs and spans get their HTML prototypes, and other tags get `HTMLElement.prototype`. A video starts
//! `muted: false`, `paused: true`, `currentTime: 0`. The public properties are data properties on the
//! element (a browser puts accessors on the prototype); the host never reads them back as logic.
//!
//! Revision History
//! - 2026-10-23T15:36:36Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-23T20:20:00Z @AI(typewright-v1 P1): Boa 0.22: `JsArray::new` returns a `JsResult`.
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): no `parentNode` data property: it is an accessor on
//!   `Node.prototype` that reads the hidden parent (a data property here would shadow it and go stale).
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-03T20:58:46Z @AI(typewright-v1 tour rebuild, on the owner's ruling "Rebuild on typed layer"): Exercise the typed programs against the existing tour pages.
//! - 2026-12-03T21:24:35Z @AI(typewright-v1 tour rebuild, on the owner's ruling "Rebuild on typed layer"): Decode before rendering the next page of results.
//! - 2026-12-05T04:10:10Z @AI(typewright-v1 15-r3-elements, on the owner's ruling "Typed content model (Recommended)" and the consumer's request for element insertion): a `div` is an `HTMLDivElement`.
//! - 2026-12-05T14:54:13Z @AI(typewright-v1 17-r3-tag, on the owner's ruling "Typed content model (Recommended)" and the consumer's request for a found section parent): an element carries its `localName`, the lower-case tag, as it carries `tagName`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A detached element for `tag`.
pub fn make_element(
  tag: &str,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsObject> {
  let lowered = tag.to_ascii_lowercase();
  let is_video = lowered == "video";
  let prototype = crate::dom::protos::entry(
    match lowered.as_str() {
      "video" => "HTMLVideoElement",
      "p" => "HTMLParagraphElement",
      "ul" => "HTMLUListElement",
      "span" => "HTMLSpanElement",
      "div" => "HTMLDivElement",
      _ => "HTMLElement",
    },
    context,
  )?;
  let element = boa_engine::JsObject::with_object_proto(context.intrinsics());
  element.set_prototype(std::option::Option::Some(prototype));
  let attributes = boa_engine::JsObject::with_null_proto();
  let children = boa_engine::object::builtins::JsArray::new(context)?;
  let listeners = boa_engine::object::builtins::JsArray::new(context)?;
  crate::bind::hidden::set(
    &element,
    "__tag",
    boa_engine::JsValue::from(boa_engine::JsString::from(lowered.as_str())),
    context,
  )?;
  crate::bind::hidden::set(
    &element,
    "__attrs",
    boa_engine::JsValue::from(attributes),
    context,
  )?;
  crate::bind::hidden::set(
    &element,
    "__children",
    boa_engine::JsValue::from(children),
    context,
  )?;
  crate::bind::hidden::set(
    &element,
    "__listeners",
    boa_engine::JsValue::from(listeners),
    context,
  )?;
  crate::bind::hidden::set(&element, "__parent", boa_engine::JsValue::null(), context)?;
  element.create_data_property_or_throw(
    boa_engine::JsString::from("tagName"),
    boa_engine::JsValue::from(boa_engine::JsString::from(
      lowered.to_ascii_uppercase().as_str(),
    )),
    context,
  )?;
  element.create_data_property_or_throw(
    boa_engine::JsString::from("localName"),
    boa_engine::JsValue::from(boa_engine::JsString::from(lowered.as_str())),
    context,
  )?;
  if is_video {
    element.create_data_property_or_throw(
      boa_engine::JsString::from("muted"),
      boa_engine::JsValue::from(false),
      context,
    )?;
    element.create_data_property_or_throw(
      boa_engine::JsString::from("paused"),
      boa_engine::JsValue::from(true),
      context,
    )?;
    element.create_data_property_or_throw(
      boa_engine::JsString::from("currentTime"),
      boa_engine::JsValue::from(0),
      context,
    )?;
  }
  std::result::Result::Ok(element)
}
