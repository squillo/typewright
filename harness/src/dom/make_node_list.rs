//! `make_node_list`: a static `NodeList` of `items`, the result of `querySelectorAll`.
//!
//! A `NodeList` from `querySelectorAll` is a SNAPSHOT: later changes to the tree do not change it. This one is an
//! ordinary object with `NodeList.prototype`, one own read-only property per item (`"0"`, `"1"`, ...) and a
//! read-only `length`, and a hidden slot that is the brand `item` checks. It is deliberately NOT an array:
//! `Array.isArray` is false and it has no `map` or `filter`, as in a browser, so a seam that leans on an array
//! method fails here as it does there. `forEach`, the iterators and `Symbol.iterator` come from the prototype
//! (`install_node_list`), which is where the standard puts them.
//!
//! The indexed properties are non-writable and non-configurable: in a browser an assignment to `list[0]` is
//! refused (ignored in sloppy code, a `TypeError` in strict code) because a NodeList has no indexed setter.
//!
//! Revision History
//! - 2026-10-24T21:20:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind`, and the test world at `crate::test_world` (both were in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A new `NodeList` holding `items` in order.
pub fn make_node_list(
  items: &[boa_engine::JsObject],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsObject> {
  let prototype = crate::dom::protos::entry("NodeList", context)?;
  let list = boa_engine::JsObject::with_object_proto(context.intrinsics());
  list.set_prototype(std::option::Option::Some(prototype));
  for (index, item) in items.iter().enumerate() {
    list.define_property_or_throw(
      boa_engine::property::PropertyKey::from(index as u32),
      boa_engine::property::PropertyDescriptor::builder()
        .value(item.clone())
        .writable(false)
        .enumerable(true)
        .configurable(false),
      context,
    )?;
  }
  list.define_property_or_throw(
    boa_engine::JsString::from("length"),
    boa_engine::property::PropertyDescriptor::builder()
      .value(items.len() as u32)
      .writable(false)
      .enumerable(false)
      .configurable(false),
    context,
  )?;
  crate::bind::hidden::set(
    &list,
    "__nodeList",
    boa_engine::JsValue::from(true),
    context,
  )?;
  std::result::Result::Ok(list)
}

#[cfg(test)]
mod tests {
  fn items(
    world: &mut crate::test_world::World,
    count: usize,
  ) -> std::vec::Vec<boa_engine::JsObject> {
    (0..count)
      .map(
        |_| match crate::dom::make_element::make_element("div", &mut world.context) {
          std::result::Result::Ok(element) => element,
          std::result::Result::Err(error) => std::panic!("element: {error:?}"),
        },
      )
      .collect()
  }

  /// `Object.getOwnPropertyDescriptor(object, key)` as an object, called as the engine's built-in.
  fn descriptor(
    object: &boa_engine::JsObject,
    key: boa_engine::JsValue,
    context: &mut boa_engine::Context,
  ) -> boa_engine::JsObject {
    let constructor = match context
      .global_object()
      .get(boa_engine::JsString::from("Object"), context)
    {
      std::result::Result::Ok(value) => value,
      std::result::Result::Err(error) => std::panic!("Object: {error:?}"),
    };
    let function = match constructor.as_object().map(|object| {
      object.get(
        boa_engine::JsString::from("getOwnPropertyDescriptor"),
        context,
      )
    }) {
      std::option::Option::Some(std::result::Result::Ok(value)) => value,
      other => std::panic!("getOwnPropertyDescriptor: {other:?}"),
    };
    match function.as_callable().map(|callable| {
      callable.call(
        &constructor,
        &[boa_engine::JsValue::from(object.clone()), key],
        context,
      )
    }) {
      std::option::Option::Some(std::result::Result::Ok(value)) => match value.as_object() {
        std::option::Option::Some(descriptor) => descriptor,
        std::option::Option::None => std::panic!("the property does not exist"),
      },
      other => std::panic!("descriptor: {other:?}"),
    }
  }

  /// Whether the descriptor object's `field` is the boolean `expected`.
  fn flag(
    descriptor: &boa_engine::JsObject,
    field: &str,
    expected: bool,
    context: &mut boa_engine::Context,
  ) -> bool {
    matches!(
      descriptor.get(boa_engine::JsString::from(field), context),
      std::result::Result::Ok(value) if value.as_boolean() == std::option::Option::Some(expected)
    )
  }

  #[test]
  fn the_list_holds_its_items_at_read_only_indices_with_a_read_only_length() {
    // Test: a list of three has the items at 0, 1, 2 in order, `length` 3, no index 3, and every index and
    // `length` is non-writable and non-configurable (the indices enumerable, `length` not).
    // Justification: a NodeList has no indexed setter, so an assignment to `list[0]` must be refused, not
    // taken; and `length` must be a fixed number, not a property a script can grow.
    let mut world = crate::test_world::world();
    let held = items(&mut world, 3);
    let list = match super::make_node_list(&held, &mut world.context) {
      std::result::Result::Ok(list) => list,
      std::result::Result::Err(error) => std::panic!("make_node_list: {error:?}"),
    };
    for (index, item) in held.iter().enumerate() {
      let found = list.get(
        boa_engine::property::PropertyKey::from(index as u32),
        &mut world.context,
      );
      std::assert!(
        matches!(found, std::result::Result::Ok(ref value) if value.as_object() == std::option::Option::Some(item.clone())),
        "{index}"
      );
      let described = descriptor(
        &list,
        boa_engine::JsValue::from(index as u32),
        &mut world.context,
      );
      std::assert!(flag(&described, "writable", false, &mut world.context));
      std::assert!(flag(&described, "configurable", false, &mut world.context));
      std::assert!(flag(&described, "enumerable", true, &mut world.context));
    }
    std::assert!(matches!(
      list.get(boa_engine::property::PropertyKey::from(3u32), &mut world.context),
      std::result::Result::Ok(value) if value.is_undefined()
    ));
    let length = descriptor(
      &list,
      boa_engine::JsValue::from(boa_engine::JsString::from("length")),
      &mut world.context,
    );
    std::assert!(flag(&length, "writable", false, &mut world.context));
    std::assert!(flag(&length, "configurable", false, &mut world.context));
    std::assert!(flag(&length, "enumerable", false, &mut world.context));
    std::assert!(matches!(
      length.get(boa_engine::JsString::from("value"), &mut world.context),
      std::result::Result::Ok(value) if value.as_number() == std::option::Option::Some(3.0)
    ));
  }

  #[test]
  fn an_empty_list_has_length_zero_and_the_node_list_prototype() {
    // Test: no items gives length 0 and a prototype that is `NodeList.prototype`.
    // Justification: the empty case is the one a seam tests with `if (!list.length)`.
    let mut world = crate::test_world::world();
    let list = match super::make_node_list(&[], &mut world.context) {
      std::result::Result::Ok(list) => list,
      std::result::Result::Err(error) => std::panic!("make_node_list: {error:?}"),
    };
    let prototype = crate::dom::protos::entry("NodeList", &mut world.context);
    std::assert!(
      matches!(prototype, std::result::Result::Ok(ref p) if list.prototype().as_ref() == std::option::Option::Some(p))
    );
    std::assert!(matches!(
      list.get(boa_engine::JsString::from("length"), &mut world.context),
      std::result::Result::Ok(value) if value.as_number() == std::option::Option::Some(0.0)
    ));
  }
}
