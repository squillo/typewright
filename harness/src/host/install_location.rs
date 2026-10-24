//! `install_location`: the `Location` interface and the global `location` (and `document.location`).
//!
//! The interface is the DOM host's `install_interface`, with `assign`, `replace` and `toString` as
//! methods. The Location object holds the session's href in a hidden `__href` slot, and carries the nine
//! parts (`LocationPart::ALL`) as OWN accessor properties (a browser's `location` does the same): getters
//! spell them from the URL, the `href` setter records a navigation, the other setters throw
//! (`part_accessor`). The object is registered as the global `location` and as `document.location`.
//!
//! Revision History
//! - 2026-10-24T03:30:00Z @AI(PRD-875-EXT P1): NEW.

/// Installs `location`, holding `env`'s location.
pub fn install_location(
  env: &typewright::domain::vectors::host::host_env::HostEnv,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  let registry = crate::host::registry::object(context)?;
  let prototype = crate::dom::install_interface::install_interface(
    "Location",
    std::option::Option::None,
    &registry,
    context,
  )?;
  crate::dom::define_method::define_method(
    &prototype,
    "assign",
    crate::host::location_assign::location_assign,
    1,
    context,
  )?;
  crate::dom::define_method::define_method(
    &prototype,
    "replace",
    crate::host::location_replace::location_replace,
    1,
    context,
  )?;
  crate::dom::define_method::define_method(
    &prototype,
    "toString",
    crate::host::location_to_string::location_to_string,
    0,
    context,
  )?;
  let location = boa_engine::JsObject::with_object_proto(context.intrinsics());
  location.set_prototype(std::option::Option::Some(prototype));
  crate::dom::hidden::set(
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
  crate::dom::protos::entry("document", context)?.create_data_property_or_throw(
    boa_engine::JsString::from("location"),
    boa_engine::JsValue::from(location.clone()),
    context,
  )?;
  context.register_global_property(
    boa_engine::JsString::from("location"),
    location,
    boa_engine::property::Attribute::WRITABLE | boa_engine::property::Attribute::CONFIGURABLE,
  )?;
  std::result::Result::Ok(())
}
