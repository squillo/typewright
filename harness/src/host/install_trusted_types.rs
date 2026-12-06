//! `install_trusted_types`: the enforcing host's `trustedTypes`, or nothing for a host with no Trusted Types.
//!
//! The fixture's `trusted_types` decides. `Absent` installs nothing: no global, no registry entry. That is the host
//! every vector had before Trusted Types, and the printed prelude then passes each string through. `Enforcing`
//! installs the document the owner's header describes (`require-trusted-types-for 'script'; trusted-types typewright
//! 'allow-duplicates'`):
//!
//! - the registry's `trusted_html` list, which records every value the policies mint and is how a sink knows
//!   the document enforces;
//! - the `TrustedHTML` and `TrustedTypePolicy` prototypes, the second carrying `createHTML`;
//! - the global `trustedTypes`, a factory whose `createPolicy` admits the one listed name.
//!
//! The global is writable, non-enumerable and configurable, as `fetch` is. It is installed after `publish`, so
//! every global an empty host has keeps its place in the global object's own-key order. Only an enforcing host
//! adds anything.
//!
//! Revision History
//! - 2026-11-18T21:07:58Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's ruling "Per-script, closure-held"): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind`, and the test world at `crate::test_world` (both were in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Installs `trustedTypes` when `fixture`'s document enforces Trusted Types.
pub fn install_trusted_types(
  fixture: &typewright::domain::vectors::host::host_fixture::HostFixture,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  match fixture.trusted_types {
    typewright::domain::vectors::host::trusted_types_host::TrustedTypesHost::Absent => {
      return std::result::Result::Ok(());
    }
    typewright::domain::vectors::host::trusted_types_host::TrustedTypesHost::Enforcing => {}
  }
  let registry = crate::host::registry::object(context)?;
  let minted = boa_engine::object::builtins::JsArray::new(context)?;
  registry.create_data_property_or_throw(
    boa_engine::JsString::from("trusted_html"),
    boa_engine::JsValue::from(minted),
    context,
  )?;
  let trusted_html = boa_engine::JsObject::with_object_proto(context.intrinsics());
  registry.create_data_property_or_throw(
    boa_engine::JsString::from("TrustedHTML"),
    boa_engine::JsValue::from(trusted_html),
    context,
  )?;
  let policy = boa_engine::JsObject::with_object_proto(context.intrinsics());
  crate::bind::define_method::define_method(
    &policy,
    "createHTML",
    crate::host::policy_create_html::policy_create_html,
    1,
    context,
  )?;
  registry.create_data_property_or_throw(
    boa_engine::JsString::from("TrustedTypePolicy"),
    boa_engine::JsValue::from(policy),
    context,
  )?;
  let factory = boa_engine::JsObject::with_object_proto(context.intrinsics());
  crate::bind::define_method::define_method(
    &factory,
    "createPolicy",
    crate::host::create_policy::create_policy,
    1,
    context,
  )?;
  crate::bind::hidden::set(
    &factory,
    "__is_policy_factory",
    boa_engine::JsValue::from(true),
    context,
  )?;
  context.register_global_property(
    boa_engine::JsString::from("trustedTypes"),
    factory,
    boa_engine::property::Attribute::WRITABLE | boa_engine::property::Attribute::CONFIGURABLE,
  )?;
  std::result::Result::Ok(())
}

#[cfg(test)]
mod tests {
  /// The string keys of the global object's own properties, in creation order.
  fn global_keys(
    world: &mut crate::test_world::World,
  ) -> boa_engine::JsResult<std::vec::Vec<std::string::String>> {
    let keys = world
      .context
      .global_object()
      .own_property_keys(&mut world.context)?;
    std::result::Result::Ok(
      keys
        .iter()
        .filter_map(|key| match key {
          boa_engine::property::PropertyKey::String(name) => {
            std::option::Option::Some(name.to_std_string_escaped())
          }
          _ => std::option::Option::None,
        })
        .collect(),
    )
  }

  #[test]
  fn a_host_with_no_trusted_types_has_no_global_and_no_list() -> boa_engine::JsResult<()> {
    // Test: in the default world, the global object has no own `trustedTypes`, and the registry has no
    // `trusted_html` list.
    // Justification: the printed prelude tests `typeof trustedTypes === 'undefined'`; a global here would send every
    // existing vector down the enforcing path, and the list is how a sink decides to refuse a string.
    let mut world = crate::test_world::world();
    std::assert!(
      !global_keys(&mut world)?
        .iter()
        .any(|key| key == "trustedTypes")
    );
    let registry = crate::host::registry::object(&mut world.context)?;
    std::assert!(
      registry
        .get(
          boa_engine::JsString::from("trusted_html"),
          &mut world.context
        )?
        .is_undefined()
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn an_enforcing_host_has_a_hidden_trusted_types_global_installed_last() -> boa_engine::JsResult<()>
  {
    // Test: in the enforcing world, `trustedTypes` is the last string key of the global object, is not enumerable,
    // and has a `createPolicy` function of one declared argument; the registry holds an empty `trusted_html` list.
    // Justification: installing it last keeps every other global where an empty host has it. A browser's
    // `createPolicy` declares one argument (the options are optional), and no page lists `trustedTypes` in
    // `Object.keys(globalThis)`.
    let mut world = crate::test_world::enforcing_world();
    std::assert_eq!(
      global_keys(&mut world)?
        .last()
        .map(std::string::String::as_str),
      std::option::Option::Some("trustedTypes")
    );
    let global = world.context.global_object();
    std::assert!(
      !crate::test_world::enumerable_keys(&global, &mut world.context)?
        .iter()
        .any(|key| key == "trustedTypes")
    );
    let factory = global
      .get(
        boa_engine::JsString::from("trustedTypes"),
        &mut world.context,
      )?
      .as_object();
    let std::option::Option::Some(factory) = factory else {
      std::panic!("trustedTypes is not an object");
    };
    let create_policy = factory.get(
      boa_engine::JsString::from("createPolicy"),
      &mut world.context,
    )?;
    std::assert!(create_policy.as_callable().is_some());
    let length = create_policy
      .as_object()
      .map(|function| function.get(boa_engine::JsString::from("length"), &mut world.context))
      .transpose()?;
    std::assert_eq!(
      length.and_then(|length| length.as_number()),
      std::option::Option::Some(1.0)
    );
    let minted = boa_engine::object::builtins::JsArray::from_object(crate::host::registry::entry(
      "trusted_html",
      &mut world.context,
    )?)?;
    std::assert_eq!(minted.length(&mut world.context)?, 0);
    std::result::Result::Ok(())
  }
}
