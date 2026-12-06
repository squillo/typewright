//! `install_node_accessors`: the accessors of `Node.prototype` and `Text.prototype`.
//!
//! On `Node.prototype`, read-only: `parentNode`, `firstChild`, `lastChild`, `nextSibling`, `previousSibling`,
//! `nodeType`, `nodeName`; and read/write: `textContent`. On `Text.prototype`, read/write: `data`. They are
//! accessors on the prototypes, as in a browser, so a node carries no copy of any of them and each read is the
//! tree's present answer.
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind`, and the test world at `crate::test_world` (both were in `crate::dom`); no behaviour changed.
//! - 2026-12-03T23:20:03Z @AI(typewright-v1 02, on the owner's ruling "Check before insert (Recommended)"): Install the read-only Range startContainer getter.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Installs the node and text accessors.
pub fn install_node_accessors(context: &mut boa_engine::Context) -> boa_engine::JsResult<()> {
  let node = crate::dom::protos::entry("Node", context)?;
  let read_only: [(&str, boa_engine::NativeFunction); 7] = [
    (
      "parentNode",
      boa_engine::NativeFunction::from_fn_ptr(crate::dom::get_parent_node::get_parent_node),
    ),
    (
      "firstChild",
      crate::dom::edge_child_getter::edge_child_getter(false),
    ),
    (
      "lastChild",
      crate::dom::edge_child_getter::edge_child_getter(true),
    ),
    ("nextSibling", crate::dom::sibling_getter::sibling_getter(1)),
    (
      "previousSibling",
      crate::dom::sibling_getter::sibling_getter(-1),
    ),
    (
      "nodeType",
      boa_engine::NativeFunction::from_fn_ptr(crate::dom::get_node_type::get_node_type),
    ),
    (
      "nodeName",
      boa_engine::NativeFunction::from_fn_ptr(crate::dom::get_node_name::get_node_name),
    ),
  ];
  for (name, getter) in read_only {
    crate::bind::define_accessor::define_accessor(
      &node,
      name,
      getter,
      std::option::Option::None,
      context,
    )?;
  }
  crate::bind::define_accessor::define_accessor(
    &node,
    "textContent",
    boa_engine::NativeFunction::from_fn_ptr(crate::dom::get_text_content::get_text_content),
    std::option::Option::Some(boa_engine::NativeFunction::from_fn_ptr(
      crate::dom::set_text_content::set_text_content,
    )),
    context,
  )?;
  let text = crate::dom::protos::entry("Text", context)?;
  crate::bind::define_accessor::define_accessor(
    &text,
    "data",
    boa_engine::NativeFunction::from_fn_ptr(crate::dom::get_data::get_data),
    std::option::Option::Some(boa_engine::NativeFunction::from_fn_ptr(
      crate::dom::set_data::set_data,
    )),
    context,
  )?;
  crate::bind::define_accessor::define_accessor(
    &crate::dom::protos::entry("Range", context)?,
    "startContainer",
    boa_engine::NativeFunction::from_fn_ptr(crate::dom::get_start_container::get_start_container),
    None,
    context,
  )
}

#[cfg(test)]
mod tests {
  #[test]
  fn every_node_accessor_refuses_a_receiver_that_is_not_a_node() {
    // Test: the getter of each Node accessor, the textContent setter, and `Text.data`'s getter and setter, called
    // on a plain object, throw a `TypeError` saying "Illegal invocation"; the Text accessors are also refused
    // on an ELEMENT (a node, but not a text node).
    // Justification: these are shared by every node through the prototype, so a borrowed call on another object
    // must be refused and not answered; the model cannot build a foreign receiver, so a direct call pins it.
    let mut world = crate::test_world::world();
    let plain = boa_engine::JsValue::from(boa_engine::JsObject::with_null_proto());
    let node_natives: [(&str, boa_engine::NativeFunction); 9] = [
      (
        "parentNode",
        boa_engine::NativeFunction::from_fn_ptr(crate::dom::get_parent_node::get_parent_node),
      ),
      (
        "firstChild",
        crate::dom::edge_child_getter::edge_child_getter(false),
      ),
      (
        "lastChild",
        crate::dom::edge_child_getter::edge_child_getter(true),
      ),
      ("nextSibling", crate::dom::sibling_getter::sibling_getter(1)),
      (
        "previousSibling",
        crate::dom::sibling_getter::sibling_getter(-1),
      ),
      (
        "nodeType",
        boa_engine::NativeFunction::from_fn_ptr(crate::dom::get_node_type::get_node_type),
      ),
      (
        "nodeName",
        boa_engine::NativeFunction::from_fn_ptr(crate::dom::get_node_name::get_node_name),
      ),
      (
        "textContent get",
        boa_engine::NativeFunction::from_fn_ptr(crate::dom::get_text_content::get_text_content),
      ),
      (
        "textContent set",
        boa_engine::NativeFunction::from_fn_ptr(crate::dom::set_text_content::set_text_content),
      ),
    ];
    for (name, native) in node_natives {
      let result = native.call(&plain, &[], &mut world.context);
      let (kind, message) = crate::test_world::refusal(result, &mut world.context);
      std::assert_eq!(kind, "TypeError", "{name}");
      std::assert!(message.contains("Illegal invocation"), "{name}: {message}");
    }
    let element = boa_engine::JsValue::from(world.element.clone());
    let data_natives: [(&str, boa_engine::NativeFunction); 2] = [
      (
        "data get",
        boa_engine::NativeFunction::from_fn_ptr(crate::dom::get_data::get_data),
      ),
      (
        "data set",
        boa_engine::NativeFunction::from_fn_ptr(crate::dom::set_data::set_data),
      ),
    ];
    for (name, native) in data_natives {
      for receiver in [&plain, &element] {
        let result = native.call(receiver, &[], &mut world.context);
        let (kind, message) = crate::test_world::refusal(result, &mut world.context);
        std::assert_eq!(kind, "TypeError", "{name}");
        std::assert!(message.contains("Illegal invocation"), "{name}: {message}");
      }
    }
  }
}
