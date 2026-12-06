//! `make_event`: the event object a listener receives.
//!
//! A `click` is a `MouseEvent` (its `button` and the four modifier keys), the media events plain
//! `Event`s. `isTrusted` is `false`: the harness dispatches the event, not a user. `cancelable` is true
//! for a click or keydown. Keyboard events support `preventDefault`. Other unsupported method calls
//! fail with a `TypeError` until a seam needs it (the host is scoped by a census of what the seams use).
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(typewright-v1 G10, on the owner's ruling "BOTH IN PARALLEL"): Deliver the key value and repeat flag on a cancelable keyboard event.
//! - 2026-10-23T15:41:48Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A new event object of `event`, aimed at `target`.
pub fn make_event(
  target: &boa_engine::JsObject,
  event: typewright::domain::vectors::dom_event::DomEvent,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsObject> {
  let interface = match event {
    typewright::domain::vectors::dom_event::DomEvent::MouseClick { .. } => "MouseEvent",
    typewright::domain::vectors::dom_event::DomEvent::KeyDown { .. } => "KeyboardEvent",
    _ => "Event",
  };
  let prototype = crate::dom::protos::entry(interface, context)?;
  let object = boa_engine::JsObject::with_object_proto(context.intrinsics());
  object.set_prototype(std::option::Option::Some(prototype));
  let put = |key: &str, value: boa_engine::JsValue, context: &mut boa_engine::Context| {
    object
      .create_data_property_or_throw(boa_engine::JsString::from(key), value, context)
      .map(|_| ())
  };
  put(
    "type",
    boa_engine::JsValue::from(boa_engine::JsString::from(event.type_name())),
    context,
  )?;
  put("target", boa_engine::JsValue::from(target.clone()), context)?;
  put("currentTarget", boa_engine::JsValue::null(), context)?;
  put("eventPhase", boa_engine::JsValue::from(0), context)?;
  put(
    "bubbles",
    boa_engine::JsValue::from(event.bubbles()),
    context,
  )?;
  put(
    "cancelable",
    boa_engine::JsValue::from(std::matches!(
      event,
      typewright::domain::vectors::dom_event::DomEvent::MouseClick { .. }
        | typewright::domain::vectors::dom_event::DomEvent::KeyDown { .. }
    )),
    context,
  )?;
  put(
    "defaultPrevented",
    boa_engine::JsValue::from(false),
    context,
  )?;
  put("isTrusted", boa_engine::JsValue::from(false), context)?;
  if let typewright::domain::vectors::dom_event::DomEvent::MouseClick {
    button,
    meta_key,
    ctrl_key,
    shift_key,
    alt_key,
  } = event
  {
    put(
      "button",
      boa_engine::JsValue::from(i32::from(button)),
      context,
    )?;
    put("metaKey", boa_engine::JsValue::from(meta_key), context)?;
    put("ctrlKey", boa_engine::JsValue::from(ctrl_key), context)?;
    put("shiftKey", boa_engine::JsValue::from(shift_key), context)?;
    put("altKey", boa_engine::JsValue::from(alt_key), context)?;
  }
  if let typewright::domain::vectors::dom_event::DomEvent::KeyDown { key, repeat } = event {
    put("key", boa_engine::JsString::from(key).into(), context)?;
    put("repeat", repeat.into(), context)?;
  }
  std::result::Result::Ok(object)
}
