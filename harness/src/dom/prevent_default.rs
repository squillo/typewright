//! Record cancellation of a cancelable keyboard event.
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(typewright-v1 G10, on the owner's ruling "BOTH IN PARALLEL"): Record cancellation of a cancelable keyboard event.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The defaultPrevented flag is sticky and changes only for cancelable events.
pub fn prevent_default(
  this: &boa_engine::JsValue,
  _: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let event = crate::bind::this_object::this_object(this, "preventDefault")?;
  if event
    .get(boa_engine::js_string!("cancelable"), context)?
    .to_boolean()
  {
    event.set(
      boa_engine::js_string!("defaultPrevented"),
      true,
      true,
      context,
    )?;
  }
  Ok(boa_engine::JsValue::undefined())
}

// Keyboard event inheritance and sticky cancellation.
#[cfg(test)]
mod tests {
  #[test]
  fn keyboard_events_inherit_event_and_cancellation_is_sticky() -> boa_engine::JsResult<()> {
    let mut world = crate::test_world::world();
    let context = &mut world.context;
    let document = crate::dom::protos::entry("document", context)?;
    let event = crate::dom::make_event::make_event(
      &document,
      typewright::domain::vectors::dom_event::DomEvent::KeyDown {
        key: " ",
        repeat: false,
      },
      context,
    )?;
    let prototype = crate::dom::protos::entry("KeyboardEvent", context)?;
    assert_eq!(event.prototype(), Some(prototype.clone()));
    assert_eq!(
      prototype.prototype(),
      Some(crate::dom::protos::entry("Event", context)?)
    );
    let receiver = boa_engine::JsValue::from(event.clone());
    for (cancelable, expected) in [(false, false), (true, true), (false, true)] {
      event.set(
        boa_engine::js_string!("cancelable"),
        cancelable,
        true,
        context,
      )?;
      assert!(super::prevent_default(&receiver, &[], context)?.is_undefined());
      assert_eq!(
        event
          .get(boa_engine::js_string!("defaultPrevented"), context)?
          .as_boolean(),
        Some(expected)
      );
    }
    Ok(())
  }
}
