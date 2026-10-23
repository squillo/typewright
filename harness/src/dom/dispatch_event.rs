//! `dispatch_event`: dispatch a `DomEvent` at a node, the way a browser walks the tree.
//!
//! The path is the target, its parent, ... up to the document. Capture phase from the outermost ancestor
//! down to the target's parent; then the target; then, ONLY if the event bubbles, back up. So a media event
//! (which does not bubble) reaches a `capture: true` listener on the document and never a plain one, which
//! is why the shipped listeners register with `true`.
//!
//! Revision History
//! - 2026-10-23T15:41:48Z @AI(PRD-875-EXT P1): NEW.

/// Dispatches `event` at `target`.
pub fn dispatch_event(
  target: &boa_engine::JsObject,
  event: typewright::domain::vectors::dom_event::DomEvent,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  let object = crate::dom::make_event::make_event(target, event, context)?;
  let mut ancestors = std::vec::Vec::new();
  let mut cursor = crate::dom::hidden::get_object(target, "__parent", context);
  while let std::option::Option::Some(node) = cursor {
    cursor = crate::dom::hidden::get_object(&node, "__parent", context);
    ancestors.push(node);
  }
  let event_type = event.type_name();
  for node in ancestors.iter().rev() {
    crate::dom::call_listeners::call_listeners(
      node,
      &object,
      event_type,
      crate::dom::phase::Phase::Capture,
      context,
    )?;
  }
  crate::dom::call_listeners::call_listeners(
    target,
    &object,
    event_type,
    crate::dom::phase::Phase::AtTarget,
    context,
  )?;
  if event.bubbles() {
    for node in &ancestors {
      crate::dom::call_listeners::call_listeners(
        node,
        &object,
        event_type,
        crate::dom::phase::Phase::Bubble,
        context,
      )?;
    }
  }
  object.set(
    boa_engine::JsString::from("currentTarget"),
    boa_engine::JsValue::null(),
    true,
    context,
  )?;
  object.set(
    boa_engine::JsString::from("eventPhase"),
    boa_engine::JsValue::from(0),
    true,
    context,
  )?;
  std::result::Result::Ok(())
}
