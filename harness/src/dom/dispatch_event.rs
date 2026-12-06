//! `dispatch_event`: dispatch a `DomEvent` at a node, the way a browser walks the tree.
//!
//! The path is the target, its parent, ... up to the document, and then the window: the window sits above the
//! document in every ATTACHED tree. A detached tree's path ends at its own root (it is not on the page, so
//! page-level listeners do not see it). Capture phase from the outermost ancestor down to the target's
//! parent; then the target; then, ONLY if the event bubbles, back up. So a media event (which does not
//! bubble) reaches a `capture: true` listener on the document or the window and never a plain one, which is
//! why the shipped listeners register with `true`.
//!
//! Revision History
//! - 2026-10-23T15:41:48Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T15:40:00Z @AI(typewright-v1 P1): the window is the last node of an attached tree's path (and a
//!   dispatch at the document has it as its only ancestor).
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Dispatches `event` at `target`.
pub fn dispatch_event(
  target: &boa_engine::JsObject,
  event: typewright::domain::vectors::dom_event::DomEvent,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  let object = crate::dom::make_event::make_event(target, event, context)?;
  let mut ancestors = std::vec::Vec::new();
  let mut cursor = crate::bind::hidden::get_object(target, "__parent", context);
  while let std::option::Option::Some(node) = cursor {
    cursor = crate::bind::hidden::get_object(&node, "__parent", context);
    ancestors.push(node);
  }
  let document = crate::dom::protos::entry("document", context)?;
  if *ancestors.last().unwrap_or(target) == document {
    ancestors.push(context.global_object());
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
