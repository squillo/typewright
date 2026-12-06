//! `make_live_node_list`: a LIVE `NodeList` of the document's elements named `name`, the result of
//! `getElementsByName`.
//!
//! Unlike `querySelectorAll`'s snapshot (`make_node_list`), this list follows the document: an element named after
//! the call is in it and one renamed or removed is gone. It is a proxy over a target whose prototype is
//! `NodeList.prototype`, carrying the brand `item` checks (`__nodeList`) and the name (`__name`); its `get` and `has`
//! traps answer an index and `length` from the document at the moment of the read (`live_list_get`,
//! `live_list_has`), so `item`, `forEach` and `for…of`, which read through them, see the tree as it is. What the host
//! does not model of a live list (its own keys and descriptors, writes, definitions, deletions) is refused with a
//! `TypeError` (`live_list_refuse`), never answered from a state that is not the document's. As in a browser, it is
//! not an array: `Array.isArray` is false and it has no `map` or `filter`.
//!
//! Revision History
//! - 2026-12-01T18:41:56Z @AI(typewright-v1 tour gap G9, on the owner's ruling "Typed list recursion (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A new live `NodeList` of the elements named `name`.
pub fn make_live_node_list(
  name: &str,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsObject> {
  let prototype = crate::dom::protos::entry("NodeList", context)?;
  let target = boa_engine::JsObject::with_object_proto(context.intrinsics());
  target.set_prototype(std::option::Option::Some(prototype));
  crate::bind::hidden::set(
    &target,
    "__nodeList",
    boa_engine::JsValue::from(true),
    context,
  )?;
  crate::bind::hidden::set(
    &target,
    "__name",
    boa_engine::JsValue::from(boa_engine::JsString::from(name)),
    context,
  )?;
  let proxy = boa_engine::object::builtins::JsProxy::builder(target)
    .get(crate::dom::live_list_get::live_list_get)
    .has(crate::dom::live_list_has::live_list_has)
    .own_keys(crate::dom::live_list_refuse::live_list_refuse)
    .get_own_property_descriptor(crate::dom::live_list_refuse::live_list_refuse)
    .define_property(crate::dom::live_list_refuse::live_list_refuse)
    .delete_property(crate::dom::live_list_refuse::live_list_refuse)
    .build(context)?;
  std::result::Result::Ok(boa_engine::JsObject::from(proxy))
}
