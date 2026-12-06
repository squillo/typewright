//! `make_storage`: one storage area, seeded, behind the proxy that refuses named properties.
//!
//! The area is an ordinary object whose prototype is `Storage.prototype`, with a hidden `__state` holder
//! (`storage_holder`) carrying its entries. It is wrapped in a proxy whose `set` and `defineProperty` traps
//! are `storage_guard`, so `localStorage.x = 1` throws instead of creating a property nothing reports. A
//! seed with a repeated key follows `setItem`'s rule, so the last value wins and the key keeps the position
//! of its first write.
//!
//! Revision History
//! - 2026-10-24T03:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A storage area holding `seed`, whose prototype is `prototype`.
pub fn make_storage(
  prototype: &boa_engine::JsObject,
  seed: &typewright::domain::vectors::host::storage_seed::StorageSeed,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsObject> {
  let target = boa_engine::JsObject::with_object_proto(context.intrinsics());
  target.set_prototype(std::option::Option::Some(prototype.clone()));
  let holder = boa_engine::JsObject::with_null_proto();
  let mut pairs: std::vec::Vec<(std::string::String, std::string::String)> = std::vec::Vec::new();
  for entry in &seed.entries {
    match pairs.iter_mut().find(|(stored, _)| *stored == entry.key) {
      std::option::Option::Some(slot) => slot.1 = entry.value.clone(),
      std::option::Option::None => pairs.push((entry.key.clone(), entry.value.clone())),
    }
  }
  crate::host::write_entries::write_entries(&holder, &pairs, context)?;
  crate::bind::hidden::set(
    &target,
    "__state",
    boa_engine::JsValue::from(holder),
    context,
  )?;
  let proxy = boa_engine::object::builtins::JsProxy::builder(target)
    .set(crate::host::storage_guard::storage_guard)
    .define_property(crate::host::storage_guard::storage_guard)
    .build(context)?;
  std::result::Result::Ok(boa_engine::JsObject::from(proxy))
}
