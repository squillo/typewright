//! `install_storage`: the `Storage` interface and the globals `localStorage` and `sessionStorage`.
//!
//! The interface is the binding toolkit's `install_interface` (a global constructor that throws when called, a
//! prototype, a registry entry), with `getItem`, `setItem`, `removeItem`, `clear` and `key` as methods and
//! `length` as a getter. The two areas are made from the session's seeds (`make_storage`) and registered
//! as writable, configurable globals.
//!
//! Revision History
//! - 2026-10-24T03:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`), and the prose names it; no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Installs the Storage interface and both areas, seeded from `env`.
pub fn install_storage(
  env: &typewright::domain::vectors::host::host_env::HostEnv,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  let registry = crate::host::registry::object(context)?;
  let prototype = crate::bind::install_interface::install_interface(
    "Storage",
    std::option::Option::None,
    &registry,
    context,
  )?;
  crate::bind::define_method::define_method(
    &prototype,
    "getItem",
    crate::host::storage_get_item::storage_get_item,
    1,
    context,
  )?;
  crate::bind::define_method::define_method(
    &prototype,
    "setItem",
    crate::host::storage_set_item::storage_set_item,
    2,
    context,
  )?;
  crate::bind::define_method::define_method(
    &prototype,
    "removeItem",
    crate::host::storage_remove_item::storage_remove_item,
    1,
    context,
  )?;
  crate::bind::define_method::define_method(
    &prototype,
    "clear",
    crate::host::storage_clear::storage_clear,
    0,
    context,
  )?;
  crate::bind::define_method::define_method(
    &prototype,
    "key",
    crate::host::storage_key::storage_key,
    1,
    context,
  )?;
  let getter = boa_engine::object::FunctionObjectBuilder::new(
    context.realm(),
    boa_engine::NativeFunction::from_fn_ptr(crate::host::storage_length::storage_length),
  )
  .name(boa_engine::JsString::from("get length"))
  .length(0)
  .constructor(false)
  .build();
  prototype.define_property_or_throw(
    boa_engine::JsString::from("length"),
    boa_engine::property::PropertyDescriptor::builder()
      .get(getter)
      .enumerable(false)
      .configurable(true),
    context,
  )?;
  for (name, seed) in [
    ("localStorage", &env.local_storage),
    ("sessionStorage", &env.session_storage),
  ] {
    let area = crate::host::make_storage::make_storage(&prototype, seed, context)?;
    // Kept in the registry too, so the outcome is read from the real area even if a script reassigns the
    // global (`globalThis.localStorage = {}`): the global is writable, as in a browser.
    registry.create_data_property_or_throw(
      boa_engine::JsString::from(name),
      boa_engine::JsValue::from(area.clone()),
      context,
    )?;
    context.register_global_property(
      boa_engine::JsString::from(name),
      area,
      boa_engine::property::Attribute::WRITABLE | boa_engine::property::Attribute::CONFIGURABLE,
    )?;
  }
  std::result::Result::Ok(())
}
