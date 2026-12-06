//! `registry`: the host's one hidden global, holding the effects log and the interface prototypes.
//!
//! A native function reaches the host's state through `this` where it has one (a storage object, the
//! document), and through this registry where it does not (recording an effect). The registry is a
//! non-writable, non-enumerable global like the DOM's, so a script cannot replace it by accident; a script
//! that goes looking for it can still read it, which is the same convention the DOM host has.
//!
//! Revision History
//! - 2026-10-24T03:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:20:00Z @AI(typewright-v1 P1): the `refusals` list (what the host declined: fetches, today).
//! - 2026-10-24T05:00:00Z @AI(typewright-v1 P1): the timer table (`timers`) and its two counters
//!   (`next_timer_id`, `next_timer_seq`).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The registry's global name.
pub const REGISTRY: &str = "__typewright_host";

/// Registers the registry (with an empty effects log) and returns it.
pub fn install(context: &mut boa_engine::Context) -> boa_engine::JsResult<boa_engine::JsObject> {
  let registry = boa_engine::JsObject::with_null_proto();
  let effects = boa_engine::object::builtins::JsArray::new(context)?;
  registry.create_data_property_or_throw(
    boa_engine::JsString::from("effects"),
    boa_engine::JsValue::from(effects),
    context,
  )?;
  let refusals = boa_engine::object::builtins::JsArray::new(context)?;
  registry.create_data_property_or_throw(
    boa_engine::JsString::from("refusals"),
    boa_engine::JsValue::from(refusals),
    context,
  )?;
  let timers = boa_engine::object::builtins::JsArray::new(context)?;
  registry.create_data_property_or_throw(
    boa_engine::JsString::from("timers"),
    boa_engine::JsValue::from(timers),
    context,
  )?;
  for counter in ["next_timer_id", "next_timer_seq"] {
    registry.create_data_property_or_throw(
      boa_engine::JsString::from(counter),
      boa_engine::JsValue::from(0),
      context,
    )?;
  }
  context.register_global_property(
    boa_engine::JsString::from(REGISTRY),
    registry.clone(),
    boa_engine::property::Attribute::empty(),
  )?;
  std::result::Result::Ok(registry)
}

/// The registry itself, as `install` registered it.
pub fn object(context: &mut boa_engine::Context) -> boa_engine::JsResult<boa_engine::JsObject> {
  context
    .global_object()
    .get(boa_engine::JsString::from(REGISTRY), context)?
    .as_object()
    .ok_or_else(|| crate::host::type_error::type_error("the host registry is missing"))
}

/// The registry's own object `name` (`effects`, or an interface's prototype).
pub fn entry(
  name: &str,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsObject> {
  let registry = object(context)?;
  registry
    .get(boa_engine::JsString::from(name), context)?
    .as_object()
    .ok_or_else(|| {
      crate::host::type_error::type_error(&std::format!("the host registry has no `{name}`"))
    })
}
