//! `trustedTypes.createPolicy(policyName, policyOptions)`: the enforcing host's policy factory.
//!
//! The document's header is `require-trusted-types-for 'script'; trusted-types typewright 'allow-duplicates'`, so
//! a name other than `TrustedTypesHost::POLICY` is refused with a `TypeError`, as a browser refuses a policy its
//! `trusted-types` directive does not list, and the listed name is admitted as often as it is asked for. The options
//! are a dictionary read once, here: `null` or `undefined` is no rule, any other value that is not an object is a
//! `TypeError`, and `createHTML`, when present, must be callable. The policy keeps that rule (or `undefined`) in a
//! hidden slot and has the `TrustedTypePolicy` prototype, whose `createHTML` runs it. A receiver that is not the
//! factory is a `TypeError`, as a browser's brand check makes it.
//!
//! The host binds what the printed prelude calls: `createPolicy` here and the policy's `createHTML`. The factory's
//! other members (`isHTML`, `emptyHTML`, the script and script-URL rules) have no caller, so they are not bound
//! (scoped by census, the design book ch15 §527), and calling one fails visibly.
//!
//! Revision History
//! - 2026-11-18T21:07:58Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's ruling "Per-script, closure-held"): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind`, and the test world at `crate::test_world` (both were in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `createPolicy` of the enforcing host's `trustedTypes`.
pub fn create_policy(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  match this.as_object() {
    std::option::Option::Some(factory)
      if crate::bind::hidden::get(&factory, "__is_policy_factory", context)?.to_boolean() => {}
    _ => {
      return std::result::Result::Err(crate::host::type_error::type_error(
        "createPolicy: the receiver is not the TrustedTypePolicyFactory",
      ));
    }
  }
  let name = arguments
    .first()
    .cloned()
    .unwrap_or_else(boa_engine::JsValue::undefined)
    .to_string(context)?
    .to_std_string_escaped();
  let listed = typewright::domain::vectors::host::trusted_types_host::TrustedTypesHost::POLICY;
  if name != listed {
    return std::result::Result::Err(crate::host::type_error::type_error(&std::format!(
      "createPolicy: the policy {name:?} is disallowed; this document's trusted-types directive lists only {listed:?}"
    )));
  }
  let options = arguments
    .get(1)
    .cloned()
    .unwrap_or_else(boa_engine::JsValue::undefined);
  let rule = if options.is_null_or_undefined() {
    boa_engine::JsValue::undefined()
  } else {
    options
      .as_object()
      .ok_or_else(|| {
        crate::host::type_error::type_error("createPolicy: the policy options are not an object")
      })?
      .get(boa_engine::JsString::from("createHTML"), context)?
  };
  if !rule.is_undefined() && rule.as_callable().is_none() {
    return std::result::Result::Err(crate::host::type_error::type_error(
      "createPolicy: the policy's createHTML rule is not a function",
    ));
  }
  let policy = boa_engine::JsObject::with_object_proto(context.intrinsics());
  policy.set_prototype(std::option::Option::Some(crate::host::registry::entry(
    "TrustedTypePolicy",
    context,
  )?));
  crate::bind::hidden::set(
    &policy,
    "__is_policy",
    boa_engine::JsValue::from(true),
    context,
  )?;
  crate::bind::hidden::set(&policy, "__create_html", rule, context)?;
  std::result::Result::Ok(boa_engine::JsValue::from(policy))
}

#[cfg(test)]
mod tests {
  /// The enforcing world's `trustedTypes`.
  fn factory(world: &mut crate::test_world::World) -> boa_engine::JsValue {
    match world.context.global_object().get(
      boa_engine::JsString::from("trustedTypes"),
      &mut world.context,
    ) {
      std::result::Result::Ok(factory) => factory,
      std::result::Result::Err(error) => std::panic!("trustedTypes: {error:?}"),
    }
  }

  /// `{ createHTML: rule }`.
  fn options(
    rule: boa_engine::JsValue,
    world: &mut crate::test_world::World,
  ) -> boa_engine::JsValue {
    let options = boa_engine::JsObject::with_object_proto(world.context.intrinsics());
    if let std::result::Result::Err(error) = options.create_data_property_or_throw(
      boa_engine::JsString::from("createHTML"),
      rule,
      &mut world.context,
    ) {
      std::panic!("options: {error:?}");
    }
    boa_engine::JsValue::from(options)
  }

  fn text(value: &str) -> boa_engine::JsValue {
    boa_engine::JsValue::from(boa_engine::JsString::from(value))
  }

  #[test]
  fn the_listed_name_is_admitted_every_time_and_each_call_is_a_new_policy()
  -> boa_engine::JsResult<()> {
    // Test: two calls of `createPolicy('typewright', { createHTML })` give two distinct objects, each with the
    // `TrustedTypePolicy` prototype and the policy brand.
    // Justification: the header says `'allow-duplicates'`, and every printed script holding a sink makes its own
    // policy, so a page with two such scripts asks twice; refusing the second would break the second script.
    let mut world = crate::test_world::enforcing_world();
    let factory = factory(&mut world);
    let rule = crate::test_world::identity_rule(&mut world.context);
    let options = options(rule, &mut world);
    let first = super::create_policy(
      &factory,
      &[text("typewright"), options.clone()],
      &mut world.context,
    )?;
    let second =
      super::create_policy(&factory, &[text("typewright"), options], &mut world.context)?;
    let prototype = crate::host::registry::entry("TrustedTypePolicy", &mut world.context)?;
    let (std::option::Option::Some(first), std::option::Option::Some(second)) =
      (first.as_object(), second.as_object())
    else {
      std::panic!("createPolicy returned a value that is not an object");
    };
    std::assert!(!boa_engine::JsObject::equals(&first, &second));
    for policy in [&first, &second] {
      std::assert!(
        policy
          .prototype()
          .is_some_and(|found| boa_engine::JsObject::equals(&found, &prototype))
      );
      std::assert!(
        crate::bind::hidden::get(policy, "__is_policy", &mut world.context)?.to_boolean()
      );
    }
    std::result::Result::Ok(())
  }

  #[test]
  fn any_other_name_is_a_type_error() {
    // Test: the empty name, `default`, `Typewright`, `typewright ` (padded), `typewright2` and a missing name (which
    // converts to `undefined`) are each refused with a `TypeError` that says the policy is disallowed.
    // Justification: the directive lists one name, and a browser matches it exactly; a host that trimmed, ignored
    // case or took a prefix would admit a policy the page's header refuses.
    let mut world = crate::test_world::enforcing_world();
    let factory = factory(&mut world);
    for name in [
      std::vec![text("")],
      std::vec![text("default")],
      std::vec![text("Typewright")],
      std::vec![text("typewright ")],
      std::vec![text("typewright2")],
      std::vec![],
    ] {
      let (error, message) = crate::test_world::refusal(
        super::create_policy(&factory, &name, &mut world.context),
        &mut world.context,
      );
      std::assert_eq!(error, "TypeError", "{name:?}");
      std::assert!(message.contains("disallowed"), "{name:?}: {message}");
    }
  }

  #[test]
  fn the_options_are_read_once_and_checked() -> boa_engine::JsResult<()> {
    // Test: options of `5` are a `TypeError` (not an object), `{ createHTML: 5 }` is a `TypeError` (not a function),
    // and missing or `null` options make a policy whose rule is `undefined`.
    // Justification: these are the dictionary rules a browser applies; a host that accepted a rule it cannot call
    // would fail later, at the sink, where the cause is harder to see.
    let mut world = crate::test_world::enforcing_world();
    let factory = factory(&mut world);
    let (error, message) = crate::test_world::refusal(
      super::create_policy(
        &factory,
        &[text("typewright"), boa_engine::JsValue::from(5)],
        &mut world.context,
      ),
      &mut world.context,
    );
    std::assert_eq!(error, "TypeError");
    std::assert!(message.contains("not an object"), "{message}");
    let not_callable = options(boa_engine::JsValue::from(5), &mut world);
    let (error, message) = crate::test_world::refusal(
      super::create_policy(
        &factory,
        &[text("typewright"), not_callable],
        &mut world.context,
      ),
      &mut world.context,
    );
    std::assert_eq!(error, "TypeError");
    std::assert!(message.contains("not a function"), "{message}");
    for arguments in [
      std::vec![text("typewright")],
      std::vec![text("typewright"), boa_engine::JsValue::null()],
    ] {
      let policy = super::create_policy(&factory, &arguments, &mut world.context)?;
      let std::option::Option::Some(policy) = policy.as_object() else {
        std::panic!("createPolicy returned a value that is not an object");
      };
      std::assert!(
        crate::bind::hidden::get(&policy, "__create_html", &mut world.context)?.is_undefined()
      );
    }
    std::result::Result::Ok(())
  }

  #[test]
  fn a_receiver_that_is_not_the_factory_is_a_type_error() {
    // Test: `createPolicy` called on a plain object is a `TypeError` naming the factory.
    // Justification: a browser's brand check refuses `createPolicy.call({}, …)`; a host that did not would pass a
    // call the page cannot make.
    let mut world = crate::test_world::enforcing_world();
    let plain = boa_engine::JsValue::from(boa_engine::JsObject::with_null_proto());
    let (error, message) = crate::test_world::refusal(
      super::create_policy(&plain, &[text("typewright")], &mut world.context),
      &mut world.context,
    );
    std::assert_eq!(error, "TypeError");
    std::assert!(message.contains("TrustedTypePolicyFactory"), "{message}");
  }
}
