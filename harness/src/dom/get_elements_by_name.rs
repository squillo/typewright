//! `document.getElementsByName(name)`: a live `NodeList` of the document's elements whose `name` attribute is `name`.
//!
//! The list is live (`make_live_node_list`): each read sees the document as it is, in tree order, with the name
//! compared exactly (`'Choice'` is not `'choice'`). The method lives on the document alone, as lib.dom.d.ts has it on
//! `Document`: a receiver that is not the document is a `TypeError`, and so is a call with no argument.
//!
//! Revision History
//! - 2026-12-01T18:41:56Z @AI(typewright-v1 tour gap G9, on the owner's ruling "Typed list recursion (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `getElementsByName`.
pub fn get_elements_by_name(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let receiver = crate::bind::this_object::this_object(this, "getElementsByName")?;
  let document = crate::dom::protos::entry("document", context)?;
  if receiver != document {
    return std::result::Result::Err(crate::host::type_error::type_error("Illegal invocation"));
  }
  let name = crate::host::required_string::required_string(
    arguments,
    0,
    1,
    "Document",
    "getElementsByName",
    context,
  )?;
  crate::dom::make_live_node_list::make_live_node_list(&name, context)
    .map(boa_engine::JsValue::from)
}

#[cfg(test)]
mod tests {
  fn text(value: &str) -> boa_engine::JsValue {
    boa_engine::JsValue::from(boa_engine::JsString::from(value))
  }

  fn document(world: &mut crate::test_world::World) -> boa_engine::JsObject {
    match crate::dom::protos::entry("document", &mut world.context) {
      std::result::Result::Ok(document) => document,
      std::result::Result::Err(error) => std::panic!("document: {error:?}"),
    }
  }

  /// A `button` appended to `parent`, whose `name` attribute is `name` (it has none when `name` is `None`).
  fn button(
    world: &mut crate::test_world::World,
    parent: &boa_engine::JsObject,
    name: std::option::Option<&str>,
  ) -> boa_engine::JsObject {
    let element = match crate::dom::make_element::make_element("button", &mut world.context) {
      std::result::Result::Ok(element) => element,
      std::result::Result::Err(error) => std::panic!("button: {error:?}"),
    };
    if let std::option::Option::Some(name) = name {
      rename(world, &element, name);
    }
    let appended = crate::dom::append_child::append_child(
      &boa_engine::JsValue::from(parent.clone()),
      &[boa_engine::JsValue::from(element.clone())],
      &mut world.context,
    );
    if let std::result::Result::Err(error) = appended {
      std::panic!("appendChild: {error:?}");
    }
    element
  }

  /// `element.setAttribute('name', name)`.
  fn rename(world: &mut crate::test_world::World, element: &boa_engine::JsObject, name: &str) {
    let set = crate::dom::set_attribute::set_attribute(
      &boa_engine::JsValue::from(element.clone()),
      &[text("name"), text(name)],
      &mut world.context,
    );
    if let std::result::Result::Err(error) = set {
      std::panic!("setAttribute: {error:?}");
    }
  }

  /// `document.getElementsByName(name)`.
  fn named(world: &mut crate::test_world::World, name: &str) -> boa_engine::JsObject {
    let document = document(world);
    match super::get_elements_by_name(
      &boa_engine::JsValue::from(document),
      &[text(name)],
      &mut world.context,
    ) {
      std::result::Result::Ok(list) => match list.as_object() {
        std::option::Option::Some(list) => list,
        std::option::Option::None => std::panic!("the list is not an object: {list:?}"),
      },
      std::result::Result::Err(error) => std::panic!("getElementsByName: {error:?}"),
    }
  }

  /// The list's items as an iterator reads them: `length`, then each index below it.
  fn items(
    list: &boa_engine::JsObject,
    context: &mut boa_engine::Context,
  ) -> std::vec::Vec<boa_engine::JsObject> {
    let length = match list
      .get(boa_engine::JsString::from("length"), context)
      .and_then(|value| value.to_u32(context))
    {
      std::result::Result::Ok(length) => length,
      std::result::Result::Err(error) => std::panic!("length: {error:?}"),
    };
    (0..length)
      .map(|index| match list.get(index, context) {
        std::result::Result::Ok(value) => match value.as_object() {
          std::option::Option::Some(item) => item,
          std::option::Option::None => std::panic!("item {index} is not an object: {value:?}"),
        },
        std::result::Result::Err(error) => std::panic!("item {index}: {error:?}"),
      })
      .collect()
  }

  #[test]
  fn a_foreign_receiver_and_a_missing_argument_are_type_errors() {
    // Test: `getElementsByName` called on an element throws "Illegal invocation"; called on the document with no
    // argument, it says one argument is required.
    // Justification: lib.dom.d.ts declares it on `Document` only, so a borrowed call must be refused; and a missing
    // name must not read as the name `undefined`.
    let mut world = crate::test_world::world();
    let element = boa_engine::JsValue::from(world.element.clone());
    let (name, message) = crate::test_world::refusal(
      super::get_elements_by_name(&element, &[text("choice")], &mut world.context),
      &mut world.context,
    );
    std::assert_eq!(name, "TypeError");
    std::assert!(message.contains("Illegal invocation"), "{message}");
    let document = boa_engine::JsValue::from(document(&mut world));
    let (name, message) = crate::test_world::refusal(
      super::get_elements_by_name(&document, &[], &mut world.context),
      &mut world.context,
    );
    std::assert_eq!(name, "TypeError");
    std::assert!(message.contains("1 argument required"), "{message}");
  }

  #[test]
  fn the_list_holds_the_named_elements_in_tree_order_and_follows_the_document() {
    // Test: with `first` (`choice`), `other` (`other`), and `nested` (`choice`, inside an unnamed button), all
    // attached, and `detached` (`choice`) never attached, `getElementsByName('choice')` holds `first` and `nested`, in
    // that order, and `item(1)` is `nested`; after `other` is renamed `choice` it holds `first`, `other`, `nested`;
    // after `first` is removed it holds `other` and `nested`; after `nested` is renamed `Choice` it holds `other`.
    // Justification: the list is live, as a browser's is: each read sees the document's tree in tree order, the
    // name compared exactly, and nothing outside the document, so a walk over it visits the elements the page holds
    // when it reads them.
    let mut world = crate::test_world::world();
    let parent = world.element.clone();
    let first = button(&mut world, &parent, std::option::Option::Some("choice"));
    let other = button(&mut world, &parent, std::option::Option::Some("other"));
    let unnamed = button(&mut world, &parent, std::option::Option::None);
    let nested = button(&mut world, &unnamed, std::option::Option::Some("choice"));
    let detached = match crate::dom::make_element::make_element("button", &mut world.context) {
      std::result::Result::Ok(element) => element,
      std::result::Result::Err(error) => std::panic!("button: {error:?}"),
    };
    rename(&mut world, &detached, "choice");
    let list = named(&mut world, "choice");
    std::assert_eq!(
      items(&list, &mut world.context),
      std::vec![first.clone(), nested.clone()]
    );
    let second = crate::dom::node_list_item::node_list_item(
      &boa_engine::JsValue::from(list.clone()),
      &[boa_engine::JsValue::from(1)],
      &mut world.context,
    );
    std::assert_eq!(
      second.ok().and_then(|value| value.as_object()),
      std::option::Option::Some(nested.clone())
    );
    rename(&mut world, &other, "choice");
    std::assert_eq!(
      items(&list, &mut world.context),
      std::vec![first.clone(), other.clone(), nested.clone()]
    );
    let removed = crate::dom::remove_child::remove_child(
      &boa_engine::JsValue::from(parent),
      &[boa_engine::JsValue::from(first)],
      &mut world.context,
    );
    std::assert!(removed.is_ok(), "{removed:?}");
    std::assert_eq!(
      items(&list, &mut world.context),
      std::vec![other.clone(), nested.clone()]
    );
    rename(&mut world, &nested, "Choice");
    std::assert_eq!(items(&list, &mut world.context), std::vec![other]);
  }

  #[test]
  fn the_empty_name_matches_only_an_empty_name_attribute() {
    // Test: with one button whose `name` is empty and one with no `name`, `getElementsByName('')` holds the first
    // alone.
    // Justification: the name is compared with the attribute's value, so an absent attribute is never the empty
    // name, as in a browser.
    let mut world = crate::test_world::world();
    let parent = world.element.clone();
    let empty = button(&mut world, &parent, std::option::Option::Some(""));
    let _unnamed = button(&mut world, &parent, std::option::Option::None);
    let list = named(&mut world, "");
    std::assert_eq!(items(&list, &mut world.context), std::vec![empty]);
  }

  #[test]
  fn has_answers_an_index_and_length_from_the_document_and_the_rest_from_the_prototype() {
    // Test: on a list of one named button, `0 in list` is true and `1 in list` false, `'length' in list` and
    // `'forEach' in list` are true, and `'map' in list` is false; after a second button is named, `1 in list` is
    // true.
    // Justification: `forEach` asks `has` before it reads each index, so an index must be present exactly when an
    // item is there now; the list's methods are the prototype's, and it has no array method.
    let mut world = crate::test_world::world();
    let parent = world.element.clone();
    let _one = button(&mut world, &parent, std::option::Option::Some("choice"));
    let two = button(&mut world, &parent, std::option::Option::None);
    let list = named(&mut world, "choice");
    let has =
      |key: boa_engine::property::PropertyKey, world: &mut crate::test_world::World| match list
        .has_property(key, &mut world.context)
      {
        std::result::Result::Ok(found) => found,
        std::result::Result::Err(error) => std::panic!("has: {error:?}"),
      };
    std::assert!(has(0.into(), &mut world));
    std::assert!(!has(1.into(), &mut world));
    std::assert!(has(boa_engine::JsString::from("length").into(), &mut world));
    std::assert!(has(
      boa_engine::JsString::from("forEach").into(),
      &mut world
    ));
    std::assert!(!has(boa_engine::JsString::from("map").into(), &mut world));
    rename(&mut world, &two, "choice");
    std::assert!(has(1.into(), &mut world));
  }

  #[test]
  fn the_list_iterates_as_a_node_list_and_reads_past_its_end_as_undefined() {
    // Test: the list's `Symbol.iterator` is `Array.prototype.values`, as a static list's is; its index past the end
    // reads `undefined`; and it is not an array.
    // Justification: `for…of` over the list is that iterator reading `length` and each index through the proxy, so
    // a walk visits the live items; a read past the end must not invent an item.
    let mut world = crate::test_world::world();
    let parent = world.element.clone();
    let _one = button(&mut world, &parent, std::option::Option::Some("choice"));
    let list = named(&mut world, "choice");
    let values = world
      .context
      .intrinsics()
      .constructors()
      .array()
      .prototype()
      .get(boa_engine::JsString::from("values"), &mut world.context);
    let iterator = list.get(boa_engine::JsSymbol::iterator(), &mut world.context);
    match (iterator, values) {
      (std::result::Result::Ok(iterator), std::result::Result::Ok(values)) => {
        std::assert!(iterator.is_callable());
        std::assert_eq!(iterator.as_object(), values.as_object());
      }
      other => std::panic!("@@iterator: {other:?}"),
    }
    let past = list.get(1, &mut world.context);
    std::assert!(
      std::matches!(&past, std::result::Result::Ok(value) if value.is_undefined()),
      "{past:?}"
    );
    std::assert!(!list.is_array());
  }

  #[test]
  fn what_a_live_list_does_not_model_is_a_type_error() {
    // Test: `Object.getOwnPropertyNames(list)`, `Object.keys(list)`, `Object.getOwnPropertyDescriptor(list, '0')`, a
    // strict write to `list[0]`, a definition of `list.extra` and a deletion of `list[0]` each throw a `TypeError`
    // naming the live list.
    // Justification: each would need an answer that changes with the document; the host refuses rather than give a
    // state no browser has, so a script that leans on one fails here.
    let mut world = crate::test_world::world();
    let parent = world.element.clone();
    let _one = button(&mut world, &parent, std::option::Option::Some("choice"));
    let list = named(&mut world, "choice");
    let refused = |error: boa_engine::JsError, world: &mut crate::test_world::World| {
      let (name, message) =
        crate::test_world::refusal(std::result::Result::Err(error), &mut world.context);
      std::assert_eq!(name, "TypeError");
      std::assert!(message.contains("live NodeList"), "{message}");
    };
    let constructor = world
      .context
      .intrinsics()
      .constructors()
      .object()
      .constructor();
    let names = match constructor.get(
      boa_engine::JsString::from("getOwnPropertyNames"),
      &mut world.context,
    ) {
      std::result::Result::Ok(function) => match function.as_callable() {
        std::option::Option::Some(function) => function.call(
          &boa_engine::JsValue::from(constructor.clone()),
          &[boa_engine::JsValue::from(list.clone())],
          &mut world.context,
        ),
        std::option::Option::None => std::panic!("`Object.getOwnPropertyNames` is not callable"),
      },
      std::result::Result::Err(error) => std::panic!("Object.getOwnPropertyNames: {error:?}"),
    };
    match names {
      std::result::Result::Ok(names) => std::panic!("getOwnPropertyNames: {names:?}"),
      std::result::Result::Err(error) => refused(error, &mut world),
    }
    match crate::test_world::enumerable_keys(&list, &mut world.context) {
      std::result::Result::Ok(keys) => std::panic!("Object.keys: {keys:?}"),
      std::result::Result::Err(error) => refused(error, &mut world),
    }
    match crate::test_world::descriptor(&list, "0", &mut world.context) {
      std::result::Result::Ok(found) => std::panic!("getOwnPropertyDescriptor: {found:?}"),
      std::result::Result::Err(error) => refused(error, &mut world),
    }
    match list.set(0, text("x"), true, &mut world.context) {
      std::result::Result::Ok(done) => std::panic!("set: {done:?}"),
      std::result::Result::Err(error) => refused(error, &mut world),
    }
    let defined = list.define_property_or_throw(
      boa_engine::JsString::from("extra"),
      boa_engine::property::PropertyDescriptor::builder()
        .value(text("x"))
        .writable(true)
        .enumerable(true)
        .configurable(true),
      &mut world.context,
    );
    match defined {
      std::result::Result::Ok(done) => std::panic!("defineProperty: {done:?}"),
      std::result::Result::Err(error) => refused(error, &mut world),
    }
    match list.delete_property_or_throw(0, &mut world.context) {
      std::result::Result::Ok(done) => std::panic!("deleteProperty: {done:?}"),
      std::result::Result::Err(error) => refused(error, &mut world),
    }
  }

  #[test]
  fn a_trap_called_on_no_live_list_is_an_illegal_invocation() {
    // Test: the `get` trap called with no target, or with a plain object as its target, throws "Illegal invocation"
    // for an index and for `length`; the `has` trap does for an index, and for `length` with no target.
    // Justification: the traps read the name from their target, so a target that carries none has no items to
    // answer with; it must be refused, never read as an empty list.
    let mut world = crate::test_world::world();
    let plain = boa_engine::JsValue::from(boa_engine::JsObject::with_null_proto());
    let none = boa_engine::JsValue::undefined();
    let get: boa_engine::native_function::NativeFunctionPointer =
      crate::dom::live_list_get::live_list_get;
    let has: boa_engine::native_function::NativeFunctionPointer =
      crate::dom::live_list_has::live_list_has;
    let cases = [
      (get, none.clone(), "0"),
      (get, none.clone(), "length"),
      (get, plain.clone(), "0"),
      (get, plain.clone(), "length"),
      (has, none.clone(), "0"),
      (has, none.clone(), "length"),
      (has, plain, "0"),
    ];
    for (trap, target, key) in cases {
      let (name, message) = crate::test_world::refusal(
        trap(&none, &[target, text(key)], &mut world.context),
        &mut world.context,
      );
      std::assert_eq!(name, "TypeError", "{key}");
      std::assert!(message.contains("Illegal invocation"), "{key}: {message}");
    }
  }
}
