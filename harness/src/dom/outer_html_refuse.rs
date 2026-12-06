//! `element.outerHTML`, read or written: refused.
//!
//! The host binds an HTML sink only where the census of the shipped seams found a call (the design book ch15
//! §527): `innerHTML` and `insertAdjacentHTML`. `outerHTML` has no call, so it is a refusal and not an
//! absent property: an absent one would let `el.outerHTML = x` create a plain data property and pass, which
//! is the silent green the census rule exists to stop. This one native serves as both getter and setter.
//!
//! Revision History
//! - 2026-10-24T21:05:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind`, and the test world at `crate::test_world` (both were in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native getter and setter of `Element.prototype.outerHTML`.
pub fn outer_html_refuse(
  this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let element = crate::bind::this_object::this_object(this, "outerHTML")?;
  crate::dom::attributes_of::attributes_of(&element, "outerHTML", context)?;
  std::result::Result::Err(crate::host::type_error::type_error(
    "outerHTML: not implemented by this host (no shipped seam uses it); bind it from a census that does",
  ))
}

#[cfg(test)]
mod tests {
  #[test]
  fn outer_html_is_refused_as_read_and_as_write_on_an_element() {
    // Test: called as getter and as setter on an element, it throws a `TypeError` naming `outerHTML` and
    // "not implemented"; on a plain object it says the receiver is not an element.
    // Justification: one native serves both directions, so both are pinned; and an unbound API must refuse
    // rather than read as `undefined`, which a seam could mistake for an empty value.
    let mut world = crate::test_world::world();
    let this = boa_engine::JsValue::from(world.element.clone());
    for arguments in [
      std::vec![],
      std::vec![boa_engine::JsValue::from(boa_engine::JsString::from("x"))],
    ] {
      let (name, message) = crate::test_world::refusal(
        super::outer_html_refuse(&this, &arguments, &mut world.context),
        &mut world.context,
      );
      std::assert_eq!(name, "TypeError");
      std::assert!(
        message.contains("outerHTML") && message.contains("not implemented"),
        "{message}"
      );
    }
    let plain = boa_engine::JsValue::from(boa_engine::JsObject::with_null_proto());
    let (_, message) = crate::test_world::refusal(
      super::outer_html_refuse(&plain, &[], &mut world.context),
      &mut world.context,
    );
    std::assert!(message.contains("not an element"), "{message}");
  }
}
