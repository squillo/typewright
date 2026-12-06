//! `install_interface`: one global constructor and its prototype, linked to its parent's.
//!
//! The constructor throws if called (see `illegal_constructor`); it exists so `instanceof` has a
//! right-hand side and `X.prototype` is the real prototype elements are built from.
//!
//! Revision History
//! - 2026-10-23T15:38:18Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): moved here from `dom/` unchanged, into `crate::bind`: the DOM and the host state both bind with it, so the host binds into a world with no DOM without naming the DOM's module.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Builds the interface `name` (extending `parent`, already installed) and returns its prototype.
pub fn install_interface(
  name: &str,
  parent: std::option::Option<&boa_engine::JsObject>,
  registry: &boa_engine::JsObject,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsObject> {
  let prototype = boa_engine::JsObject::with_object_proto(context.intrinsics());
  if let std::option::Option::Some(parent) = parent {
    prototype.set_prototype(std::option::Option::Some(parent.clone()));
  }
  let constructor = boa_engine::object::FunctionObjectBuilder::new(
    context.realm(),
    boa_engine::NativeFunction::from_fn_ptr(crate::bind::illegal_constructor::illegal_constructor),
  )
  .name(boa_engine::JsString::from(name))
  .length(0)
  .constructor(true)
  .build();
  constructor.define_property_or_throw(
    boa_engine::JsString::from("prototype"),
    boa_engine::property::PropertyDescriptor::builder()
      .value(prototype.clone())
      .writable(false)
      .enumerable(false)
      .configurable(false),
    context,
  )?;
  prototype.define_property_or_throw(
    boa_engine::JsString::from("constructor"),
    boa_engine::property::PropertyDescriptor::builder()
      .value(constructor.clone())
      .writable(true)
      .enumerable(false)
      .configurable(true),
    context,
  )?;
  context.register_global_property(
    boa_engine::JsString::from(name),
    constructor,
    boa_engine::property::Attribute::WRITABLE | boa_engine::property::Attribute::CONFIGURABLE,
  )?;
  registry.create_data_property_or_throw(
    boa_engine::JsString::from(name),
    boa_engine::JsValue::from(prototype.clone()),
    context,
  )?;
  std::result::Result::Ok(prototype)
}
