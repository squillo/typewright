//! `install_location`: the `Location` interface and the global `location` (and `document.location`).
//!
//! The interface is the binding toolkit's `install_interface`, with `assign`, `replace` and `toString` as
//! methods. The Location object holds the session's href in a hidden `__href` slot, and carries the nine
//! parts (`LocationPart::ALL`) as OWN accessor properties (a browser's `location` does the same): getters
//! spell them from the URL, the `href` setter records a navigation, the other setters throw
//! (`part_accessor`). The object is registered as the global `location`, and as `document.location` where
//! the world has a document.
//!
//! Revision History
//! - 2026-10-24T03:30:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:01:21Z @AI(typewright-v1 TW-10 E4, the per-environment world): the document is a parameter, `None` in a world without the DOM, so the host names no DOM module and a worker's `location` is installed without one; the toolkit is `crate::bind`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Installs `location`, holding `env`'s location, as a global and, in a world with the DOM, as `document.location`.
pub fn install_location(
  env: &typewright::domain::vectors::host::host_env::HostEnv,
  document: std::option::Option<&boa_engine::JsObject>,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  let registry = crate::host::registry::object(context)?;
  let prototype = crate::bind::install_interface::install_interface(
    "Location",
    std::option::Option::None,
    &registry,
    context,
  )?;
  crate::bind::define_method::define_method(
    &prototype,
    "assign",
    crate::host::location_assign::location_assign,
    1,
    context,
  )?;
  crate::bind::define_method::define_method(
    &prototype,
    "replace",
    crate::host::location_replace::location_replace,
    1,
    context,
  )?;
  crate::bind::define_method::define_method(
    &prototype,
    "toString",
    crate::host::location_to_string::location_to_string,
    0,
    context,
  )?;
  let location = boa_engine::JsObject::with_object_proto(context.intrinsics());
  location.set_prototype(std::option::Option::Some(prototype));
  crate::bind::hidden::set(
    &location,
    "__href",
    boa_engine::JsValue::from(boa_engine::JsString::from(env.location.href())),
    context,
  )?;
  for (index, part) in crate::host::location_part::LocationPart::ALL
    .into_iter()
    .enumerate()
  {
    let getter = boa_engine::object::FunctionObjectBuilder::new(
      context.realm(),
      crate::host::part_getter::part_getter(index),
    )
    .name(boa_engine::JsString::from(
      std::format!("get {}", part.name()).as_str(),
    ))
    .length(0)
    .constructor(false)
    .build();
    let setter = boa_engine::object::FunctionObjectBuilder::new(
      context.realm(),
      crate::host::part_setter::part_setter(index),
    )
    .name(boa_engine::JsString::from(
      std::format!("set {}", part.name()).as_str(),
    ))
    .length(1)
    .constructor(false)
    .build();
    location.define_property_or_throw(
      boa_engine::JsString::from(part.name()),
      boa_engine::property::PropertyDescriptor::builder()
        .get(getter)
        .set(setter)
        .enumerable(true)
        .configurable(false),
      context,
    )?;
  }
  registry.create_data_property_or_throw(
    boa_engine::JsString::from("location"),
    boa_engine::JsValue::from(location.clone()),
    context,
  )?;
  if let std::option::Option::Some(document) = document {
    document.create_data_property_or_throw(
      boa_engine::JsString::from("location"),
      boa_engine::JsValue::from(location.clone()),
      context,
    )?;
  }
  context.register_global_property(
    boa_engine::JsString::from("location"),
    location,
    boa_engine::property::Attribute::WRITABLE | boa_engine::property::Attribute::CONFIGURABLE,
  )?;
  std::result::Result::Ok(())
}
