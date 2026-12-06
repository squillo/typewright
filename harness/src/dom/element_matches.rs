//! `element.matches(selector)`: whether the element itself satisfies the selector list.
//!
//! The element is tested alone (not its descendants, unlike `querySelector`, and not its ancestors, unlike
//! `closest`), against the same selector grammar every other entry point uses (`parse_selector`): a comma list
//! of descendant chains with tags, attributes, classes and ids. A selector outside the grammar is a
//! `SyntaxError` naming where, never a quiet `false`. A missing argument is a `TypeError`; a receiver that is
//! not an element is a `TypeError`.
//!
//! Revision History
//! - 2026-10-24T20:30:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind`, and the test world at `crate::test_world` (both were in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `matches`.
pub fn element_matches(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let element = crate::bind::this_object::this_object(this, "matches")?;
  crate::dom::attributes_of::attributes_of(&element, "matches", context)?;
  if arguments.is_empty() {
    return std::result::Result::Err(crate::host::type_error::type_error(
      "Failed to execute 'matches' on 'Element': 1 argument required, but only 0 present.",
    ));
  }
  let selector = crate::dom::parse_selector::parse_selector(arguments, context)?;
  let node = crate::dom::boa_node::BoaNode(element);
  std::result::Result::Ok(boa_engine::JsValue::from(
    crate::selector_matches::matches_list(&selector, &node, context),
  ))
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_receiver_that_is_not_an_element_is_a_type_error() {
    // Test: on a plain object `matches` throws a `TypeError` saying the receiver is not an element, and on a
    // real element it answers.
    // Justification: the method lives on the shared prototype, so a borrowed call on another object must be
    // refused and not answered `false`; the model cannot build a foreign receiver, so a direct call pins it.
    let mut world = crate::test_world::world();
    let plain = boa_engine::JsValue::from(boa_engine::JsObject::with_null_proto());
    let selector = [boa_engine::JsValue::from(boa_engine::JsString::from("div"))];
    let (name, message) = crate::test_world::refusal(
      super::element_matches(&plain, &selector, &mut world.context),
      &mut world.context,
    );
    std::assert_eq!(name, "TypeError");
    std::assert!(message.contains("not an element"), "{message}");
    let element = boa_engine::JsValue::from(world.element.clone());
    std::assert!(matches!(
      super::element_matches(&element, &selector, &mut world.context),
      Ok(value) if value.as_boolean() == Some(true)
    ));
  }
}
