//! `element.innerHTML` read: refused.
//!
//! A write is recorded and never parsed, so the host holds no tree to serialize and a read has nothing true
//! to return. Returning the last string written would be a plausible lie (a browser returns the
//! re-serialized parsed tree), the kind of green a harness must not give (ch15 §527: an API the host does
//! not implement is a refusal, never a pass). Generated code cannot read a sink either: `MemberName` refuses
//! the name, and the one legacy read is replaced by an emit-time `TrustedHtml` constant (plan D10, P8). A
//! receiver that is not an element is the same `TypeError` as for the setter.
//!
//! Revision History
//! - 2026-10-24T21:05:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind`, and the test world at `crate::test_world` (both were in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native getter of `Element.prototype.innerHTML`.
pub fn inner_html_get(
  this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let element = crate::bind::this_object::this_object(this, "innerHTML")?;
  crate::dom::attributes_of::attributes_of(&element, "innerHTML", context)?;
  std::result::Result::Err(crate::host::type_error::type_error(
    "innerHTML: reading an element's markup is not implemented by this host (a write is recorded, not parsed, so there is no tree to serialize); pass the markup as a TrustedHtml constant instead",
  ))
}

#[cfg(test)]
mod tests {
  #[test]
  fn reading_inner_html_is_refused_with_a_message_that_names_the_api_and_the_way_out() {
    // Test: the getter throws a `TypeError` whose message names `innerHTML`, says it is not implemented, and
    // points at `TrustedHtml`.
    // Justification: the model cannot express a read of a sink (the name is refused), so this is the only
    // place the host's refusal can be tested; the message is what a person debugging a legacy seam reads.
    let mut world = crate::test_world::world();
    let this = boa_engine::JsValue::from(world.element.clone());
    let (name, message) = crate::test_world::refusal(
      super::inner_html_get(&this, &[], &mut world.context),
      &mut world.context,
    );
    std::assert_eq!(name, "TypeError");
    for needle in ["innerHTML", "not implemented", "TrustedHtml"] {
      std::assert!(message.contains(needle), "{needle}: {message}");
    }
  }

  #[test]
  fn a_receiver_that_is_not_an_element_gets_the_element_error_not_the_read_error() {
    // Test: on a plain object the getter says the receiver is not an element, not that reading is
    // unimplemented.
    // Justification: the brand check comes first, as for every accessor of the prototype; otherwise a
    // misdirected call would be reported as a missing feature.
    let mut world = crate::test_world::world();
    let plain = boa_engine::JsValue::from(boa_engine::JsObject::with_null_proto());
    let (name, message) = crate::test_world::refusal(
      super::inner_html_get(&plain, &[], &mut world.context),
      &mut world.context,
    );
    std::assert_eq!(name, "TypeError");
    std::assert!(message.contains("not an element"), "{message}");
  }
}
