//! `nodeList.item(index)`: the node at `index`, or `null` when there is none.
//!
//! The argument is required (a missing one is a `TypeError`, as WebIDL has it) and converts as an
//! `unsigned long` does: `ToNumber`, truncated, taken modulo 2^32, with `NaN` and the infinities as 0. So `-1`
//! becomes 4294967295, which is out of range, and `'1'` reads as 1. A receiver that is not a NodeList is an
//! "Illegal invocation" `TypeError`, the same brand check the storage and location objects have.
//!
//! Revision History
//! - 2026-10-24T21:20:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind`, and the test world at `crate::test_world` (both were in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `NodeList.prototype.item`.
pub fn node_list_item(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let list = this
    .as_object()
    .filter(|object| {
      crate::bind::hidden::get(object, "__nodeList", context)
        .map(|value| value.to_boolean())
        .unwrap_or(false)
    })
    .ok_or_else(|| crate::host::type_error::type_error("Illegal invocation"))?;
  let wanted = arguments.first().ok_or_else(|| {
    crate::host::type_error::type_error(
      "Failed to execute 'item' on 'NodeList': 1 argument required, but only 0 present.",
    )
  })?;
  let number = wanted.to_number(context)?;
  let index = if number.is_finite() {
    number.trunc().rem_euclid(4_294_967_296.0)
  } else {
    0.0
  };
  let length = list
    .get(boa_engine::JsString::from("length"), context)?
    .to_number(context)?;
  if index >= length {
    return std::result::Result::Ok(boa_engine::JsValue::null());
  }
  list.get(
    boa_engine::property::PropertyKey::from(index as u32),
    context,
  )
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_foreign_receiver_and_a_missing_argument_are_type_errors() {
    // Test: `item` on a plain object throws "Illegal invocation"; `item()` on a list says one argument is
    // required.
    // Justification: the method lives on the shared prototype, so a borrowed call must be refused; and a
    // missing index must not read as 0 (`undefined` converts to 0 in a lenient host).
    let mut world = crate::test_world::world();
    let plain = boa_engine::JsValue::from(boa_engine::JsObject::with_null_proto());
    let (name, message) = crate::test_world::refusal(
      super::node_list_item(&plain, &[boa_engine::JsValue::from(0)], &mut world.context),
      &mut world.context,
    );
    std::assert_eq!(name, "TypeError");
    std::assert!(message.contains("Illegal invocation"), "{message}");
    let list = match crate::dom::make_node_list::make_node_list(&[], &mut world.context) {
      std::result::Result::Ok(list) => boa_engine::JsValue::from(list),
      std::result::Result::Err(error) => std::panic!("list: {error:?}"),
    };
    let (name, message) = crate::test_world::refusal(
      super::node_list_item(&list, &[], &mut world.context),
      &mut world.context,
    );
    std::assert_eq!(name, "TypeError");
    std::assert!(message.contains("1 argument required"), "{message}");
  }
}
