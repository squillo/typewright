//! `storage_holder`: the object that holds a storage area's entries, found through its Storage object.
//!
//! A storage object is wrapped in a proxy whose traps throw on any property write (see `storage_guard`),
//! so its entries cannot live in a property of the proxied object: a native writing them would hit its own
//! trap. They live in a plain HOLDER object, reachable through a hidden `__state` slot (a read through the
//! proxy forwards to the target), and the natives mutate the holder, which is not proxied.
//!
//! This is also the brand check: `Storage.prototype.getItem.call({})` finds no holder and throws a
//! `TypeError`, as a browser's "Illegal invocation" does.
//!
//! Revision History
//! - 2026-10-24T03:00:00Z @AI(PRD-875-EXT P1): NEW.

/// The holder of the storage area `this`, or a `TypeError` when `this` is not a Storage object.
pub fn storage_holder(
  this: &boa_engine::JsValue,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsObject> {
  let object = crate::dom::this_object::this_object(this, "Storage")?;
  crate::dom::hidden::get(&object, "__state", context)?
    .as_object()
    .ok_or_else(|| crate::host::type_error::type_error("Illegal invocation"))
}
