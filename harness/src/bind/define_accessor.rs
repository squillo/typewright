//! `define_accessor`: define the accessor property `name` on `target`, with a getter and an optional setter.
//!
//! The accessor is enumerable and configurable, as a prototype accessor of the DOM is. Its functions are
//! named `get name` and `set name`, as a browser names them.
//!
//! Revision History
//! - 2026-10-24T16:55:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): moved here from `dom/` unchanged, into `crate::bind`: the DOM and the host state both bind with it, so the host binds into a world with no DOM without naming the DOM's module.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Defines `name` on `target`; with no `setter` the property is read-only.
pub fn define_accessor(
  target: &boa_engine::JsObject,
  name: &str,
  getter: boa_engine::NativeFunction,
  setter: std::option::Option<boa_engine::NativeFunction>,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  let get = boa_engine::object::FunctionObjectBuilder::new(context.realm(), getter)
    .name(boa_engine::JsString::from(
      std::format!("get {name}").as_str(),
    ))
    .length(0)
    .constructor(false)
    .build();
  let mut descriptor = boa_engine::property::PropertyDescriptor::builder()
    .get(get)
    .enumerable(true)
    .configurable(true);
  if let std::option::Option::Some(setter) = setter {
    let set = boa_engine::object::FunctionObjectBuilder::new(context.realm(), setter)
      .name(boa_engine::JsString::from(
        std::format!("set {name}").as_str(),
      ))
      .length(1)
      .constructor(false)
      .build();
    descriptor = descriptor.set(set);
  }
  target
    .define_property_or_throw(boa_engine::JsString::from(name), descriptor, context)
    .map(|_| ())
}
